//! STS (NCSoft platform) auth client — the WildStar launcher's login to the
//! auth server (port 6600) that yields the user id and **game token** the
//! login server requires in 0x0592 LoginRequest.
//!
//! STS is an HTTP-like line protocol (`STS/1.0`) over TCP. The flow
//! (`spec/protocol/_STS.md`, from `StsConnLib64.MT.dll` and the executable):
//!
//! 1. `POST /Sts/Connect` — a `<Connect>` XML blob; the server sends **no reply**.
//! 2. `POST /Auth/LoginStart` — `<LoginName>`; reply carries the SRP6 `salt` + `B`.
//! 3. client computes SRP6 `A`, `M1`, session key.
//! 4. `POST /Auth/KeyData` — `A` + `M1`; a 200 reply means the password proof was
//!    accepted. **Both sides switch to RC4** (keyed by the session key) *after*
//!    this reply — it is the last plaintext message.
//! 5. `POST /Auth/LoginFinish` — completes login; the reply's `<UserId>` GUID is 0x0592's `guid_a`. Its `<AuthType>`
//!    may ask for more first ([`Step`]): 5 a one-time password, 8 the code mailed for an address the account was not
//!    used from before. `POST /Auth/VerifySecondaryAuth` answers either, and `LoginFinish` goes out again.
//! 6. `POST /Auth/RequestGameToken` — reply `<Token>` is a GUID; its 16 bytes
//!    (`UuidFromStringA` memory order) are 0x0592's `guid_b`.
//!
//! The connection then stays open for as long as the session lasts ([`SignIn::poll`]): the server says on it, with
//! `POST /Presence/UserLogout`, that the account was kicked or that another client signed in to it.

use base64::Engine as _;
use openstar_protocol::{game_token_from_guid, srp6_respond, Rc4};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use crate::failure::{Failure, Phase, TIMED_OUT};

const B64: base64::engine::general_purpose::GeneralPurpose = base64::engine::general_purpose::STANDARD;

/// A step-by-step log callback so the UI can show progress.
pub type Logger<'a> = dyn Fn(String) + 'a;

/// What a successful STS login yields for 0x0592 LoginRequest, each GUID as
/// 16 bytes in memory order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StsLogin {
    /// `LoginFinish` `UserId` (0x0592 `guid_a`); `None` when the reply has none.
    pub user_id: Option<[u8; 16]>,
    /// `RequestGameToken` `Token` (0x0592 `guid_b`).
    pub game_token: [u8; 16],
}

/// Where a sign-in stands after a [`SignIn`] call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Signed in, with the game token.
    Done(StsLogin),
    /// The account wants its one-time password (`AuthType` 5, `FUN_1400b3360`).
    OneTimePassword,
    /// The account wants the code mailed for this address (`AuthType` 8, `FUN_1400b3480`).
    IpVerification,
}

/// `AuthType` of the two verifications.
const AUTH_ONE_TIME_PASSWORD: u32 = 5;
const AUTH_IP: u32 = 8;
/// The client pings the STS server this often while it waits (`_STS.md`).
pub(crate) const PING_INTERVAL: Duration = Duration::from_secs(30);

/// What the connection brought since the last [`SignIn::poll`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Polled {
    Quiet,
    /// The server ended the account's session.
    Kicked(Failure),
    /// The connection is gone.
    Lost(Failure),
}

/// A sign-in under way, or done and kept for what the server says later.
pub struct SignIn {
    client: StsClient,
    last_ping: Instant,
    /// The verification asked for, if any.
    wants: Option<u32>,
}

impl SignIn {
    /// Connect and sign in with `email` and `password`.
    pub fn start(
        host: &str,
        port: u16,
        email: &str,
        password: &str,
        timeout: Duration,
        log: &Logger,
    ) -> Result<(SignIn, Step), Failure> {
        log(format!("STS: connecting to {host}:{port}"));
        let stream = crate::connect_host(host, port, timeout).map_err(|e| Failure::sts_unreachable(e.to_string()))?;
        let lost = |e: std::io::Error| Failure::sts_lost(e.to_string());
        stream.set_nodelay(true).map_err(lost)?;
        stream.set_read_timeout(Some(Duration::from_millis(250))).map_err(lost)?;
        let mut client = StsClient::new(stream, timeout);
        // The client signs in with the name in lower case (`FUN_1400b4500`), the password as typed.
        let email = email.to_lowercase();

        // 1. Connect (no reply).
        let connect_xml = format!(
            "<Connect>\n<ConnType>400</ConnType>\n<Address>{host}</Address>\n\
             <ProductType>0</ProductType>\n<AppIndex>1</AppIndex>\n<Epoch>1</Epoch>\n\
             <Program>4</Program>\n<Build>16042</Build>\n<Process>1</Process>\n</Connect>\n"
        );
        client.send("/Sts/Connect", &connect_xml)?;

        // 2. LoginStart → salt + B.
        log(format!("STS: LoginStart for {email}"));
        let body = format!("<Request>\n<LoginName>{}</LoginName>\n</Request>\n", escape(&email));
        let reply = client.request(Phase::Start, "/Auth/LoginStart", &body)?;
        let bad = |what: &str| Failure::sts_reply(format!("STS LoginStart reply: {what}"));
        let key_data = extract_tag(&reply, "KeyData").ok_or_else(|| bad("no <KeyData>"))?;
        let key_data = B64.decode(key_data.trim()).map_err(|e| bad(&e.to_string()))?;
        let (salt, b) = decode_salt_and_b(&key_data).map_err(|e| bad(&e.to_string()))?;

        // 3. SRP6 client response.
        let srp = srp6_respond(&email, password, &salt, &b);

        // 4. KeyData → proof; arm RC4 afterwards.
        log("STS: KeyData (SRP6 proof)".into());
        let mut data = Vec::new();
        data.extend_from_slice(&(srp.a.len() as u32).to_le_bytes());
        data.extend_from_slice(&srp.a);
        data.extend_from_slice(&(srp.m1.len() as u32).to_le_bytes());
        data.extend_from_slice(&srp.m1);
        let body = format!("<Request>\n<KeyData>{}</KeyData>\n</Request>\n", B64.encode(&data));
        client.request(Phase::Start, "/Auth/KeyData", &body)?;
        // The KeyData reply was the last plaintext message; everything after is RC4.
        client.arm_rc4(&srp.key);

        let mut sign_in = SignIn { client, last_ping: Instant::now(), wants: None };
        let step = sign_in.finish(None, log)?;
        Ok((sign_in, step))
    }

    /// Steps 5 and 6. `register_ip`, after a one-time password: whether to trust this address from now on.
    fn finish(&mut self, register_ip: Option<bool>, log: &Logger) -> Result<Step, Failure> {
        log("STS: LoginFinish".into());
        let register = register_ip
            .map(|on| format!("<RegisterVerifiedIp>{}</RegisterVerifiedIp>\n", u8::from(on)))
            .unwrap_or_default();
        let body = format!("<Request>\n{register}</Request>\n");
        let reply = self.client.request(Phase::Finish, "/Auth/LoginFinish", &body)?;
        let auth_type = extract_tag(&reply, "AuthType").and_then(|t| t.trim().parse().ok()).unwrap_or(0);
        match auth_type {
            0 => {}
            AUTH_ONE_TIME_PASSWORD => {
                self.wants = Some(auth_type);
                return Ok(Step::OneTimePassword);
            }
            AUTH_IP => {
                self.wants = Some(auth_type);
                return Ok(Step::IpVerification);
            }
            other => return Err(Failure::auth_type(other)),
        }
        let user_id = extract_tag(&reply, "UserId").and_then(game_token_from_guid);

        log("STS: RequestGameToken".into());
        let reply = self.client.request(Phase::Token, "/Auth/RequestGameToken", "<Request>\n</Request>\n")?;
        let game_token = extract_tag(&reply, "Token")
            .and_then(|guid| game_token_from_guid(guid.trim()))
            .ok_or_else(|| Failure::sts_reply("STS RequestGameToken reply: no token".into()))?;
        log("STS: game token obtained".into());
        Ok(Step::Done(StsLogin { user_id, game_token }))
    }

    /// Answer the verification asked for (`DAT_140c67080` slot `+0x68`). `remember`: trust this address from now on.
    /// An empty code is refused without asking (`FUN_1400b3360`, `FUN_1400b3480`).
    ///
    /// **PROVISIONAL**: no server that asks for one was at hand; the request is as `StsConnLib64.MT.dll` writes it
    /// (`0x180004670`).
    pub fn verify(&mut self, code: &str, remember: bool, log: &Logger) -> Result<Step, Failure> {
        let auth_type = self.wants.take().unwrap_or(AUTH_ONE_TIME_PASSWORD);
        if code.is_empty() {
            return Err(Failure::sts(Phase::Verify, 3002));
        }
        log(format!("STS: VerifySecondaryAuth, type {auth_type}"));
        self.client.request(Phase::Verify, "/Auth/VerifySecondaryAuth", &verify_body(auth_type, code))?;
        self.finish((auth_type == AUTH_ONE_TIME_PASSWORD).then_some(remember), log)
    }

    /// Have the code for a new address mailed (`FUN_1400b4840`). Its reply is not waited for by the login screen.
    ///
    /// **PROVISIONAL**: the client hands `IpAuthz` / `SendIpAuthCode` to its STS library as a request to another
    /// service (30002, `FUN_1400b19c0`); how that is addressed on the wire is not traced.
    pub fn send_ip_code(&mut self, locale: &str) -> Result<(), Failure> {
        let body = format!("<Request><Locale>{locale}</Locale></Request>\n");
        self.client.request(Phase::Token, "/IpAuthz/SendIpAuthCode", &body).map(|_| ())
    }

    /// `/Sts/Ping`, no reply.
    pub fn ping(&mut self) -> Result<(), Failure> {
        self.last_ping = Instant::now();
        self.client.send_raw("POST /Sts/Ping STS/1.0\r\nl:0\r\n\r\n".to_owned())
    }

    /// Ping when it is time to, and take what the server sent, without waiting for it.
    pub(crate) fn poll(&mut self) -> Polled {
        if self.last_ping.elapsed() >= PING_INTERVAL {
            if let Err(e) = self.ping() {
                return Polled::Lost(e);
            }
        }
        // What came right before the connection closed still counts.
        let received = self.client.receive_ready();
        match (self.client.take_kick(), received) {
            (Err(e), _) => Polled::Lost(e),
            (Ok(Some(reason)), _) => Polled::Kicked(Failure::kicked(reason)),
            (Ok(None), Err(e)) => Polled::Lost(e),
            (Ok(None), Ok(())) => Polled::Quiet,
        }
    }
}

/// `VerifySecondaryAuth`'s body (`0x180004670`).
fn verify_body(auth_type: u32, code: &str) -> String {
    format!("<Request>\n<AuthType>{auth_type}</AuthType>\n<Value>{}</Value>\n</Request>\n", escape(code))
}

/// Text for an XML element.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// A minimal STS/1.0 client over one TCP connection.
struct StsClient {
    stream: TcpStream,
    seq: u32,
    rc4_out: Option<Rc4>,
    rc4_in: Option<Rc4>,
    /// Plaintext bytes received but not yet consumed by a parse.
    plain: Vec<u8>,
    deadline: Duration,
}

impl StsClient {
    fn new(stream: TcpStream, deadline: Duration) -> Self {
        StsClient { stream, seq: 1, rc4_out: None, rc4_in: None, plain: Vec::new(), deadline }
    }

    fn arm_rc4(&mut self, key: &[u8]) {
        self.rc4_out = Some(Rc4::new(key));
        self.rc4_in = Some(Rc4::new(key));
    }

    /// Send a request (encrypting once RC4 is armed); does not read a reply.
    fn send(&mut self, uri: &str, body: &str) -> Result<(), Failure> {
        let packet = format!(
            "POST {uri} STS/1.0\r\nl:{}\r\ns:{}\r\n\r\n{body}",
            body.len(),
            self.seq
        );
        self.seq += 1;
        self.send_raw(packet)
    }

    fn send_raw(&mut self, packet: String) -> Result<(), Failure> {
        let mut bytes = packet.into_bytes();
        if let Some(rc4) = self.rc4_out.as_mut() {
            rc4.apply(&mut bytes);
        }
        let sent = self.stream.write_all(&bytes).and_then(|_| self.stream.flush());
        sent.map_err(|e| Failure::sts_lost(format!("STS: {e}")))
    }

    /// Send a request and read its reply's body. A refusal is told by its error code.
    fn request(&mut self, phase: Phase, uri: &str, body: &str) -> Result<String, Failure> {
        self.send(uri, body)?;
        let (status, reply) = self.read_reply(phase)?;
        if status == 200 {
            return Ok(reply);
        }
        match extract_attr(&reply, "code").and_then(|c| c.trim().parse().ok()) {
            Some(code) => Err(Failure::sts(phase, code)),
            None => Err(Failure::sts_reply(format!("STS {uri} refused: status {status}"))),
        }
    }

    fn read_reply(&mut self, phase: Phase) -> Result<(u16, String), Failure> {
        let start = Instant::now();
        loop {
            while let Some(m) = self.next_message()? {
                if let Some(reason) = m.kick_reason() {
                    return Err(Failure::kicked(reason));
                }
                if !m.is_request() {
                    return Ok((m.status()?, m.body));
                }
                log::debug!("STS: {:?} ignored", m.start_line);
            }
            if start.elapsed() > self.deadline {
                return Err(Failure::sts(phase, TIMED_OUT));
            }
            self.receive()?;
        }
    }

    /// Read once. `Ok(false)`: nothing came within the socket's read timeout.
    fn receive(&mut self) -> Result<bool, Failure> {
        let mut buf = [0u8; 4096];
        match self.stream.read(&mut buf) {
            Ok(0) => Err(Failure::sts_lost("STS connection closed by server".into())),
            Ok(n) => {
                // RC4 is a stream cipher: decrypt each chunk exactly once on
                // arrival so the plaintext buffer stays consistent.
                if let Some(rc4) = self.rc4_in.as_mut() {
                    rc4.apply(&mut buf[..n]);
                }
                self.plain.extend_from_slice(&buf[..n]);
                Ok(true)
            }
            Err(e) if is_timeout(&e) => Ok(false),
            Err(e) => Err(Failure::sts_lost(format!("STS: {e}"))),
        }
    }

    /// Read what is there already.
    fn receive_ready(&mut self) -> Result<(), Failure> {
        let lost = |e: std::io::Error| Failure::sts_lost(format!("STS: {e}"));
        self.stream.set_nonblocking(true).map_err(lost)?;
        let received = loop {
            match self.receive() {
                Ok(true) => {}
                Ok(false) => break Ok(()),
                Err(e) => break Err(e),
            }
        };
        self.stream.set_nonblocking(false).map_err(lost)?;
        received
    }

    /// Go through the messages received, up to one that ends the account's session: its reason.
    fn take_kick(&mut self) -> Result<Option<u32>, Failure> {
        while let Some(m) = self.next_message()? {
            if let Some(reason) = m.kick_reason() {
                return Ok(Some(reason));
            }
            log::debug!("STS: {:?} ignored", m.start_line);
        }
        Ok(None)
    }

    /// Split one complete STS message off the plaintext buffer.
    fn next_message(&mut self) -> Result<Option<StsMessage>, Failure> {
        let Some((message, len)) = StsMessage::parse(&self.plain) else { return Ok(None) };
        self.plain.drain(..len);
        Ok(Some(message))
    }
}

/// A reply, or a request of the server's own.
struct StsMessage {
    start_line: String,
    body: String,
}

impl StsMessage {
    /// The first message in `bytes` and its length there; `None` until it has arrived whole.
    fn parse(bytes: &[u8]) -> Option<(StsMessage, usize)> {
        let hdr_end = find_subslice(bytes, b"\r\n\r\n")?;
        let head = String::from_utf8_lossy(&bytes[..hdr_end]);
        let mut lines = head.split("\r\n");
        let start_line = lines.next().unwrap_or("").to_owned();
        let body_len = lines
            .find_map(|l| l.strip_prefix("l:").and_then(|v| v.trim().parse::<usize>().ok()))
            .unwrap_or(0);
        let body_start = hdr_end + 4;
        let end = body_start.checked_add(body_len)?;
        let body = String::from_utf8_lossy(bytes.get(body_start..end)?).into_owned();
        Some((StsMessage { start_line, body }, end))
    }

    fn is_request(&self) -> bool {
        self.start_line.starts_with("POST ")
    }

    /// "STS/1.0 200  OK": the status code is the first all-digit field.
    fn status(&self) -> Result<u16, Failure> {
        let status = self.start_line.split_whitespace().find_map(|t| t.parse().ok());
        status.ok_or_else(|| Failure::sts_reply(format!("bad STS status line: {:?}", self.start_line)))
    }

    /// The `Reason` of a `/Presence/UserLogout` (`StsConnLib64.MT.dll` `0x180002c90`, read at `0x180008460`, which
    /// drops one without `UserId` or `Reason`).
    fn kick_reason(&self) -> Option<u32> {
        let path = self.start_line.strip_prefix("POST ")?.split_whitespace().next()?;
        if !path.eq_ignore_ascii_case("/Presence/UserLogout") {
            return None;
        }
        extract_tag(&self.body, "UserId")?;
        // A reason that is no number is an unknown one.
        Some(extract_tag(&self.body, "Reason")?.trim().parse().unwrap_or(u32::MAX))
    }
}

fn is_timeout(e: &std::io::Error) -> bool {
    crate::conn::is_timeout(e)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn extract_tag<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(&xml[start..end])
}

/// Decode the LoginStart `KeyData`: `[u32 salt_len][salt][u32 b_len][B]` (LE).
fn decode_salt_and_b(data: &[u8]) -> anyhow::Result<(Vec<u8>, Vec<u8>)> {
    let rd_u32 = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
    if data.len() < 4 {
        anyhow::bail!("KeyData too short");
    }
    let salt_len = rd_u32(&data[0..]);
    let s0 = 4;
    let s1 = s0 + salt_len;
    if data.len() < s1 + 4 {
        anyhow::bail!("KeyData salt overruns buffer");
    }
    let salt = data[s0..s1].to_vec();
    let b_len = rd_u32(&data[s1..]);
    let b0 = s1 + 4;
    let b1 = b0 + b_len;
    if data.len() < b1 {
        anyhow::bail!("KeyData B overruns buffer");
    }
    let b = data[b0..b1].to_vec();
    Ok((salt, b))
}

fn extract_attr(xml: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = xml.find(&needle)? + needle.len();
    let end = xml[start..].find('"')? + start;
    Some(xml[start..end].to_string())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn parses_salt_and_b() {
        let mut data = Vec::new();
        data.extend_from_slice(&3u32.to_le_bytes());
        data.extend_from_slice(&[1, 2, 3]);
        data.extend_from_slice(&2u32.to_le_bytes());
        data.extend_from_slice(&[9, 8]);
        let (salt, b) = decode_salt_and_b(&data).unwrap();
        assert_eq!(salt, vec![1, 2, 3]);
        assert_eq!(b, vec![9, 8]);
    }

    #[test]
    fn extracts_tags_and_attrs() {
        assert_eq!(extract_tag("<Reply><Token>abc-def</Token></Reply>", "Token"), Some("abc-def"));
        assert_eq!(
            extract_attr("<Error code=\"3002\" server=\"0\"/>", "code").as_deref(),
            Some("3002")
        );
    }

    /// A signed-in connection, and the server's end of it.
    pub(crate) fn signed_in() -> (SignIn, TcpStream) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (server, _) = listener.accept().unwrap();
        let mut client = StsClient::new(stream, Duration::from_secs(1));
        client.arm_rc4(b"key");
        (SignIn { client, last_ping: Instant::now(), wants: None }, server)
    }

    /// What the server of [`signed_in`] sends to end the session, after a message of no interest.
    pub(crate) fn user_logout(reason: u32) -> Vec<u8> {
        let body = format!("<Request>\n<UserId>A</UserId>\n<Reason>{reason}</Reason>\n</Request>\n");
        let mut bytes = format!(
            "POST /Friend/NotifyFriend STS/1.0\r\nl:0\r\n\r\nPOST /Presence/UserLogout STS/1.0\r\nl:{}\r\n\r\n{body}",
            body.len()
        )
        .into_bytes();
        Rc4::new(b"key").apply(&mut bytes);
        bytes
    }

    /// Poll until the connection has something to say.
    fn poll_until_told(sign_in: &mut SignIn) -> Polled {
        let start = Instant::now();
        loop {
            match sign_in.poll() {
                Polled::Quiet if start.elapsed() < Duration::from_secs(5) => std::thread::sleep(Duration::from_millis(1)),
                other => return other,
            }
        }
    }

    #[test]
    fn another_client_signing_in_ends_the_session() {
        let (mut sign_in, mut server) = signed_in();
        assert_eq!(sign_in.poll(), Polled::Quiet);
        let bytes = user_logout(2);
        // In two pieces, and with the connection closed right after.
        let (first, second) = bytes.split_at(60);
        server.write_all(first).unwrap();
        assert_eq!(sign_in.poll(), Polled::Quiet);
        server.write_all(second).unwrap();
        drop(server);
        assert_eq!(poll_until_told(&mut sign_in), Polled::Kicked(Failure::kicked(2)));
    }

    #[test]
    fn a_closed_connection_is_lost() {
        let (mut sign_in, server) = signed_in();
        drop(server);
        assert!(matches!(poll_until_told(&mut sign_in), Polled::Lost(_)));
    }

    #[test]
    fn a_logout_needs_its_user_and_reason() {
        let reason = |line: &str, body: &str| {
            StsMessage { start_line: line.into(), body: body.into() }.kick_reason()
        };
        let logout = "POST /Presence/UserLogout STS/1.0";
        assert_eq!(reason(logout, "<R><UserId>A</UserId><Reason>0</Reason></R>"), Some(0));
        assert_eq!(reason(logout, "<R><Reason>2</Reason></R>"), None);
        assert_eq!(reason(logout, "<R><UserId>A</UserId></R>"), None);
        assert_eq!(reason("STS/1.0 200 OK", "<R><UserId>A</UserId><Reason>2</Reason></R>"), None);
    }

    #[test]
    fn the_body_of_a_verification() {
        assert_eq!(
            verify_body(5, "12<3"),
            "<Request>\n<AuthType>5</AuthType>\n<Value>12&lt;3</Value>\n</Request>\n"
        );
    }
}
