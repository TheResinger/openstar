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
//! 5. `POST /Auth/LoginFinish` — completes login (unless the account has 2-step
//!    verification, which this client does not yet drive); the reply's
//!    `<UserId>` GUID is 0x0592's `guid_a`.
//! 6. `POST /Auth/RequestGameToken` — reply `<Token>` is a GUID; its 16 bytes
//!    (`UuidFromStringA` memory order) are 0x0592's `guid_b`.

use base64::Engine as _;
use openstar_protocol::{game_token_from_guid, srp6_respond, Rc4};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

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

/// Run the full STS login and return the user id and game token on success.
pub fn obtain_game_token(
    host: &str,
    port: u16,
    email: &str,
    password: &str,
    timeout: Duration,
    log: &Logger,
) -> anyhow::Result<StsLogin> {
    log(format!("STS: connecting to {host}:{port}"));
    let stream = crate::connect_host(host, port, timeout)?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(Duration::from_millis(250)))?;

    let mut client = StsClient::new(stream, timeout);

    // 1. Connect (no reply).
    let connect_xml = format!(
        "<Connect>\n<ConnType>400</ConnType>\n<Address>{host}</Address>\n\
         <ProductType>0</ProductType>\n<AppIndex>1</AppIndex>\n<Epoch>1</Epoch>\n\
         <Program>4</Program>\n<Build>16042</Build>\n<Process>1</Process>\n</Connect>\n"
    );
    client.send("/Sts/Connect", &connect_xml)?;

    // 2. LoginStart → salt + B.
    log(format!("STS: LoginStart for {email}"));
    let body = format!("<Request>\n<LoginName>{email}</LoginName>\n</Request>\n");
    let (status, reply) = client.request("/Auth/LoginStart", &body)?;
    if status != 200 {
        anyhow::bail!("STS LoginStart refused: {}", describe(status, &reply));
    }
    let key_data = extract_tag(&reply, "KeyData")
        .ok_or_else(|| anyhow::anyhow!("STS LoginStart reply had no <KeyData>"))?;
    let (salt, b) = decode_salt_and_b(&B64.decode(key_data.trim())?)?;

    // 3. SRP6 client response.
    let srp = srp6_respond(email, password, &salt, &b);

    // 4. KeyData → proof; arm RC4 afterwards.
    log("STS: KeyData (SRP6 proof)".into());
    let mut data = Vec::new();
    data.extend_from_slice(&(srp.a.len() as u32).to_le_bytes());
    data.extend_from_slice(&srp.a);
    data.extend_from_slice(&(srp.m1.len() as u32).to_le_bytes());
    data.extend_from_slice(&srp.m1);
    let body = format!("<Request>\n<KeyData>{}</KeyData>\n</Request>\n", B64.encode(&data));
    let (status, reply) = client.request("/Auth/KeyData", &body)?;
    if status != 200 {
        anyhow::bail!("STS KeyData refused (bad password?): {}", describe(status, &reply));
    }
    // The KeyData reply was the last plaintext message; everything after is RC4.
    client.arm_rc4(&srp.key);

    // 5. LoginFinish.
    log("STS: LoginFinish".into());
    let (status, reply) = client.request("/Auth/LoginFinish", "<Request>\n</Request>\n")?;
    if reply.contains("<AuthType>5</AuthType>") {
        anyhow::bail!("account requires 2-step verification, which this client does not support yet");
    }
    if status != 200 {
        anyhow::bail!("STS LoginFinish refused: {}", describe(status, &reply));
    }
    let user_id = extract_tag(&reply, "UserId").and_then(game_token_from_guid);

    // 6. RequestGameToken.
    log("STS: RequestGameToken".into());
    let (status, reply) = client.request("/Auth/RequestGameToken", "<Request>\n</Request>\n")?;
    if status != 200 {
        anyhow::bail!("STS RequestGameToken refused: {}", describe(status, &reply));
    }
    let guid = extract_tag(&reply, "Token")
        .ok_or_else(|| anyhow::anyhow!("STS reply had no <Token>"))?;
    let token = game_token_from_guid(guid.trim())
        .ok_or_else(|| anyhow::anyhow!("malformed game token GUID: {guid:?}"))?;
    log("STS: game token obtained".into());
    Ok(StsLogin { user_id, game_token: token })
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
    fn send(&mut self, uri: &str, body: &str) -> anyhow::Result<()> {
        let packet = format!(
            "POST {uri} STS/1.0\r\nl:{}\r\ns:{}\r\n\r\n{body}",
            body.len(),
            self.seq
        );
        self.seq += 1;
        let mut bytes = packet.into_bytes();
        if let Some(rc4) = self.rc4_out.as_mut() {
            rc4.apply(&mut bytes);
        }
        self.stream.write_all(&bytes)?;
        self.stream.flush()?;
        Ok(())
    }

    /// Send a request and read one reply: `(status_code, body)`.
    fn request(&mut self, uri: &str, body: &str) -> anyhow::Result<(u16, String)> {
        self.send(uri, body)?;
        self.read_reply()
    }

    fn read_reply(&mut self) -> anyhow::Result<(u16, String)> {
        let start = Instant::now();
        loop {
            if let Some(reply) = self.try_parse()? {
                return Ok(reply);
            }
            if start.elapsed() > self.deadline {
                anyhow::bail!("STS reply timed out");
            }
            let mut buf = [0u8; 4096];
            match self.stream.read(&mut buf) {
                Ok(0) => anyhow::bail!("STS connection closed by server"),
                Ok(n) => {
                    let mut chunk = buf[..n].to_vec();
                    // RC4 is a stream cipher: decrypt each chunk exactly once on
                    // arrival so the plaintext buffer stays consistent.
                    if let Some(rc4) = self.rc4_in.as_mut() {
                        rc4.apply(&mut chunk);
                    }
                    self.plain.extend_from_slice(&chunk);
                }
                Err(e) if is_timeout(&e) => continue,
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// Try to split one complete STS response out of the plaintext buffer.
    fn try_parse(&mut self) -> anyhow::Result<Option<(u16, String)>> {
        let Some(hdr_end) = find_subslice(&self.plain, b"\r\n\r\n") else {
            return Ok(None);
        };
        let head = String::from_utf8_lossy(&self.plain[..hdr_end]).to_string();
        let mut lines = head.split("\r\n");
        let status_line = lines.next().unwrap_or("");
        // "STS/1.0 200  OK" — the status code is the first all-digit field.
        let status = status_line
            .split_whitespace()
            .find_map(|t| t.parse::<u16>().ok())
            .ok_or_else(|| anyhow::anyhow!("bad STS status line: {status_line:?}"))?;
        let content_len = lines
            .find_map(|l| l.strip_prefix("l:").and_then(|v| v.trim().parse::<usize>().ok()))
            .unwrap_or(0);

        let body_start = hdr_end + 4;
        if self.plain.len() < body_start + content_len {
            return Ok(None); // body not fully arrived yet
        }
        let body = String::from_utf8_lossy(&self.plain[body_start..body_start + content_len]).to_string();
        self.plain.drain(..body_start + content_len);
        Ok(Some((status, body)))
    }
}

fn is_timeout(e: &std::io::Error) -> bool {
    matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut)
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

/// Human-readable reason for a non-200 reply, mapping STS error codes.
fn describe(status: u16, body: &str) -> String {
    let code = extract_attr(body, "code");
    match code.as_deref() {
        Some("3002") => "invalid account name or password".into(),
        Some("3320") => "email address not verified".into(),
        Some("3023") => "account suspended".into(),
        Some(c) => format!("HTTP {status}, STS error {c}"),
        None => format!("HTTP {status}"),
    }
}

fn extract_attr(xml: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = xml.find(&needle)? + needle.len();
    let end = xml[start..].find('"')? + start;
    Some(xml[start..end].to_string())
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn describes_known_error_codes() {
        assert_eq!(describe(401, "<Error code=\"3002\"/>"), "invalid account name or password");
        assert_eq!(describe(403, "<Error code=\"3023\"/>"), "account suspended");
    }
}
