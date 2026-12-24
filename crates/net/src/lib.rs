//! Openstar networking: the login and realm connections and the handshake.
//!
//! Faithful to the reverse-engineered `CNetworkDriverIOCompletion`:
//! - raw TCP (`AF_INET`, `SOCK_STREAM`, `IPPROTO_TCP`),
//! - **`TCP_NODELAY` enabled** (app-level framing, no Nagle),
//! - messages framed, enveloped, encrypted and decoded by `openstar_wire`
//!   (through [`openstar_protocol::wire`]; see [`conn`]).
//!
//! The flow (`spec/protocol/_MACHINERY.md` sections 4-5):
//!
//! 1. **Login connection** (`ConnState::Login`, the configured `port`): bare
//!    0x0003 ServerHello, STS sign-in (port `sts_port`), 0x0592 LoginRequest,
//!    then 0x0591 LoginFlag and 0x03DB RealmRedirect.
//! 2. **Realm connection** (the redirect's port): `0x03DC{0x0003}`, 0x058F
//!    SessionAuth under the startup cipher, rekey to the session cipher,
//!    0x07E0 CharacterListRequest -> 0x0117 CharacterList, 0x07DD
//!    CharacterSelect -> 0x00AD WorldEntryPrepare, and the world on the same
//!    connection.
//!
//! The original client uses overlapped I/O with an IOCP completion port. Here a
//! dedicated blocking I/O thread runs the connections and surfaces their state
//! to the UI over channels — same observable behaviour, far simpler, and it
//! keeps the Vulkan render loop non-blocking.

mod conn;
pub mod sts;

use conn::{Conn, Incoming};
use openstar_protocol::pregame::decode_character_list;
use openstar_protocol::wire::{
    bits::BitReader, route::ConnState, AnyMessage, CharacterListRequest, CharacterSelect, ControlAck,
    EncodeError, FixedWString, FrameCipher, InnerFrame, LoginRequest, Message,
    RealmRedirect, SessionAuth, SessionKey, SetControlledUnit, UnitCommands, WString,
    WireError, WorldLoaded, WorldSettings, CLIENT_BUILD, MESSAGE_TABLE_HASH,
};
use openstar_protocol::guid16_from_bytes;
use serde::{Deserialize, Serialize};

pub use openstar_protocol::CharacterSummary as Character;
pub use openstar_protocol::ChangeWorld;
pub use openstar_protocol::ItemVisual;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::Duration;

/// Where to connect. Defaults point at the LAN private server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    /// STS auth server port (NCSoft platform login that issues the game token).
    #[serde(default = "default_sts_port")]
    pub sts_port: u16,
    /// Protocol version advertised in the ClientHello. PROVISIONAL.
    #[serde(default = "default_protocol_version")]
    pub protocol_version: u32,
    #[serde(default = "default_connect_timeout_ms")]
    pub connect_timeout_ms: u64,
}

fn default_sts_port() -> u16 {
    6600
}
fn default_protocol_version() -> u32 {
    1
}
fn default_connect_timeout_ms() -> u64 {
    5000
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig {
            // Target server for now, per project MVP.
            host: "192.168.1.11".to_string(),
            // Login server (sign-in, realm redirect). Auth/STS = 6600; the
            // realm server's port comes from the redirect.
            port: 23115,
            sts_port: default_sts_port(),
            protocol_version: default_protocol_version(),
            connect_timeout_ms: default_connect_timeout_ms(),
        }
    }
}

impl ServerConfig {
    pub fn load_or_default(path: &str) -> Self {
        match std::fs::read_to_string(path) {
            Ok(s) => toml::from_str(&s).unwrap_or_else(|e| {
                log::warn!("config parse error ({e}); using defaults");
                ServerConfig::default()
            }),
            Err(_) => ServerConfig::default(),
        }
    }
}

/// High-level connection state, mirroring the client's +0x118 state field
/// (2 = connecting, 4 = established, 5 = error) plus the login phases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Idle,
    Connecting,
    /// TCP is up; waiting for the server's hello.
    Handshaking,
    /// Hello received — ready for credentials.
    Connected,
    /// Credentials submitted, authenticating (STS + login request).
    Authenticating,
    /// Login accepted; connecting to the realm server for the character list.
    ConnectingWorld,
    /// The realm server returned the character list — the selection screen.
    CharacterList,
    /// A character was selected; world entry has begun.
    EnteringWorld,
    /// The player has fully spawned in the world (loading screen dismissed).
    InWorld,
    Authenticated,
    Failed(String),
}

/// Events pushed from the I/O thread to the UI.
#[derive(Debug, Clone)]
pub enum NetEvent {
    Status(Status),
    Log(String),
    /// 0x03DB RealmRedirect: the realm we are sent to, by name, and its `realm_token`. The client keeps both
    /// (`DAT_140c635f0 + 0x1678` / `+ 0x1668`); with the login account name they name the addon save folders.
    Realm { account: String, name: String, token: u32 },
    /// 0x0117 CharacterList: the account's characters, for the selection screen.
    Characters(Vec<Character>),
    /// 0x0117 CharacterList's first field: the server's Win32 `FILETIME` (100 ns ticks since 1601 UTC), from which
    /// the client keeps its server time offset (`FUN_140021540`, `DAT_140c658b8`).
    ServerTime(u64),
    /// The current realm id (`DAT_140c635f0 + 0x1680`): 0x0003 ServerHello's `realm_id` when the hello comes from
    /// the realm server (`FUN_140038120`; the login server's is ignored, `FUN_140037b70`), and 0x0117 CharacterList's
    /// `realm_id`, which the client copies there when a character is selected (`FUN_140023400`).
    RealmId(u16),
    /// 0x00AD WorldEntryPrepare: load this `World.tbl` world, the player at
    /// this position. Sent at login and on every world change. The net thread
    /// has already answered with 0x00F2 WorldLoaded.
    ChangeWorld(ChangeWorld),
    /// 0x019B AssignLocalPlayer: the player's own unit id.
    PlayerUnit(u32),
    /// 0x00F1 WorldSettings (carries the movement send interval).
    InstanceSettings(WorldSettings),
    /// 0x0636 SetControlledUnit: the unit the player now controls (0 = none).
    /// The net thread has already acknowledged it with 0x0635.
    MovementControl(SetControlledUnit),
    /// 0x0638 UnitCommands: commands for a unit (others' movement, or a
    /// correction of our own).
    EntityCommand(UnitCommands),
    /// Every other S2C message the codec decodes (combat, units, inventory,
    /// …), for the client to take as it learns to. Also, whole, the ones the character screen reads more of than the
    /// events above carry: 0x0591 LoginFlag, 0x03DB RealmRedirect, 0x0117 CharacterList (right before
    /// [`NetEvent::Characters`]) and 0x0162 CharacterSelectFail. The results of creating, deleting and renaming a
    /// character (0x00DC, 0x00E6, 0x014B) come this way too; the requests go out through [`NetHandle::send`].
    Message(Box<AnyMessage>),
}

/// Commands pushed from the UI to the I/O thread.
#[derive(Clone)]
pub enum NetCommand {
    SubmitCredentials { username: String, password: String },
    /// Enter the world with the character of this id.
    SelectCharacter { id: u64 },
    /// Send one application message (a plaintext inner frame) on the realm
    /// connection, sealed for its current state. Ignored before the realm
    /// connection is up; refused (and logged) where the router does not allow
    /// the message.
    Send(InnerFrame),
    Disconnect,
}

// By hand, so the password never reaches a log.
impl std::fmt::Debug for NetCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NetCommand::SubmitCredentials { username, .. } => {
                f.debug_struct("SubmitCredentials").field("username", username).finish_non_exhaustive()
            }
            NetCommand::SelectCharacter { id } => f.debug_struct("SelectCharacter").field("id", id).finish(),
            NetCommand::Send(frame) => f.debug_tuple("Send").field(frame).finish(),
            NetCommand::Disconnect => f.write_str("Disconnect"),
        }
    }
}

/// The I/O thread's commands from the UI. Commands that arrive while a
/// connection waits for its hello are held and handed out first once it
/// is up: the UI may send credentials before the hello arrives.
struct Commands {
    rx: Receiver<NetCommand>,
    held: std::cell::RefCell<std::collections::VecDeque<NetCommand>>,
}

impl Commands {
    fn new(rx: Receiver<NetCommand>) -> Commands {
        Commands { rx, held: Default::default() }
    }

    /// The next held command, else the next from the UI.
    fn try_recv(&self) -> Result<NetCommand, TryRecvError> {
        match self.held.borrow_mut().pop_front() {
            Some(c) => Ok(c),
            None => self.rx.try_recv(),
        }
    }

    fn hold(&self, cmd: NetCommand) {
        self.held.borrow_mut().push_back(cmd);
    }
}

/// UI-side handle to a live connection.
pub struct NetHandle {
    pub events: Receiver<NetEvent>,
    cmds: Sender<NetCommand>,
    join: Option<thread::JoinHandle<()>>,
}

impl NetHandle {
    pub fn submit_credentials(&self, username: String, password: String) {
        let _ = self.cmds.send(NetCommand::SubmitCredentials { username, password });
    }
    pub fn select_character(&self, id: u64) {
        let _ = self.cmds.send(NetCommand::SelectCharacter { id });
    }
    /// Send a message on the realm connection (see [`NetCommand::Send`]).
    pub fn send<M: Message>(&self, msg: &M) {
        match InnerFrame::from_message(msg) {
            Ok(f) => {
                let _ = self.cmds.send(NetCommand::Send(f));
            }
            Err(e) => log::warn!("not sending {}: {e}", M::NAME),
        }
    }
    pub fn disconnect(&self) {
        let _ = self.cmds.send(NetCommand::Disconnect);
    }
}

impl Drop for NetHandle {
    fn drop(&mut self) {
        let _ = self.cmds.send(NetCommand::Disconnect);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

/// Spawn the I/O thread and begin connecting.
pub fn connect(cfg: ServerConfig) -> NetHandle {
    let (ev_tx, ev_rx) = mpsc::channel();
    let (cmd_tx, cmd_rx) = mpsc::channel();

    let join = thread::Builder::new()
        .name("openstar-net".into())
        .spawn(move || io_thread(cfg, ev_tx, cmd_rx))
        .expect("spawn net thread");

    NetHandle { events: ev_rx, cmds: cmd_tx, join: Some(join) }
}

fn emit(tx: &Sender<NetEvent>, ev: NetEvent) {
    let _ = tx.send(ev);
}

fn io_thread(cfg: ServerConfig, tx: Sender<NetEvent>, cmds: Receiver<NetCommand>) {
    let cmds = Commands::new(cmds);
    emit(&tx, NetEvent::Status(Status::Connecting));
    emit(&tx, NetEvent::Log(format!("connecting to {}:{}", cfg.host, cfg.port)));

    let stream = match tcp_connect(&cfg.host, cfg.port, &cfg) {
        Ok(s) => s,
        Err(e) => {
            emit(&tx, NetEvent::Log(format!("connect failed: {e}")));
            emit(&tx, NetEvent::Status(Status::Failed(e.to_string())));
            return;
        }
    };

    if let Err(e) = run_login(Conn::new(stream, ConnState::Login), &cfg, &tx, &cmds) {
        emit(&tx, NetEvent::Log(format!("session ended: {e}")));
        emit(&tx, NetEvent::Status(Status::Failed(e.to_string())));
    }
}

/// Connect to `host:port`, trying each address the name resolves to in turn.
/// `localhost` often resolves to `::1` before `127.0.0.1`, and a server that
/// listens on IPv4 only refuses the first; taking just the first address made
/// such a setup fail with "Connection refused".
pub(crate) fn connect_host(host: &str, port: u16, timeout: Duration) -> anyhow::Result<TcpStream> {
    let mut last_err = None;
    for addr in (host, port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(stream) => return Ok(stream),
            Err(e) => {
                log::debug!("connect {addr} failed: {e}");
                last_err = Some(e);
            }
        }
    }
    Err(match last_err {
        Some(e) => anyhow::anyhow!("connect to {host}:{port} failed: {e}"),
        None => anyhow::anyhow!("no address for {host}:{port}"),
    })
}

fn tcp_connect(host: &str, port: u16, cfg: &ServerConfig) -> anyhow::Result<TcpStream> {
    let stream = connect_host(host, port, Duration::from_millis(cfg.connect_timeout_ms))?;
    // Match CNetworkDriverIOCompletion::CreateSocket: TCP_NODELAY on.
    stream.set_nodelay(true)?;
    // Give reads a cadence so we can also poll UI commands: a read that finds nothing gives up after this long,
    // which is the longest a message waits to be sent while the server is quiet.
    stream.set_read_timeout(Some(Duration::from_millis(10)))?;
    Ok(stream)
}

/// The UI asked to stop (or went away).
fn disconnect_requested(cmds: &Commands, tx: &Sender<NetEvent>) -> bool {
    match cmds.rx.try_recv() {
        Ok(NetCommand::Disconnect) | Err(TryRecvError::Disconnected) => {
            emit(tx, NetEvent::Log("disconnecting".into()));
            true
        }
        // Nothing else can be acted on before the hello: hold it for after.
        Ok(other) => {
            log::debug!("holding {other:?} until the hello");
            cmds.hold(other);
            false
        }
        Err(TryRecvError::Empty) => false,
    }
}

/// Wait for the server's 0x0003 ServerHello and check it as the client's
/// handlers do (`FUN_140037b70`, `FUN_140038120`: build 0x3EAA and the
/// message-table hash, else "versions do not match"). `Ok(None)`: the UI
/// disconnected first.
fn await_hello<S: Read + Write>(
    conn: &mut Conn<S>,
    what: &str,
    tx: &Sender<NetEvent>,
    cmds: &Commands,
) -> anyhow::Result<Option<()>> {
    loop {
        if disconnect_requested(cmds, tx) {
            return Ok(None);
        }
        match conn.poll()? {
            None => {}
            Some(Incoming::Message(m)) => {
                let AnyMessage::ServerHello(h) = *m else {
                    anyhow::bail!("expected ServerHello (0x0003), got {} (0x{:04X})", m.name(), m.opcode());
                };
                check_hello(h.build, h.message_table_hash)?;
                if what == "realm" {
                    emit(tx, NetEvent::RealmId(h.realm_id as u16));
                }
                emit(
                    tx,
                    NetEvent::Log(format!(
                        "<- {what} ServerHello (0x0003): build {} realm {} table 0x{:08X}",
                        h.build, h.realm_id, h.message_table_hash
                    )),
                );
                return Ok(Some(()));
            }
            // Not the spec's 389 bits: the handlers read only build, realm id
            // and hash, which sit in the first 261, so check those and go on.
            Some(Incoming::Undecoded { opcode: 0x0003, payload, error }) => {
                log::warn!("{what} ServerHello of {} bytes does not match the spec: {error}", payload.len());
                let (build, hash) = hello_prefix(&payload)
                    .ok_or_else(|| anyhow::anyhow!("{what} ServerHello too short ({} bytes)", payload.len()))?;
                check_hello(build, hash)?;
                emit(tx, NetEvent::Log(format!("<- {what} ServerHello (0x0003), {} bytes", payload.len())));
                return Ok(Some(()));
            }
            Some(other) => anyhow::bail!("expected ServerHello (0x0003), got {}", describe(&other)),
        }
    }
}

fn check_hello(build: u32, message_table_hash: u32) -> anyhow::Result<()> {
    if build != CLIENT_BUILD || message_table_hash != MESSAGE_TABLE_HASH {
        anyhow::bail!(
            "server hello build {build} table 0x{message_table_hash:08X} does not match the client's build {} table 0x{:08X}",
            CLIENT_BUILD,
            MESSAGE_TABLE_HASH
        );
    }
    Ok(())
}

/// `build` and `message_table_hash` of a hello whose whole layout did not
/// decode: fields 0 and 7 of `spec/protocol/0x0003-ServerHello.md`.
fn hello_prefix(payload: &[u8]) -> Option<(u32, u32)> {
    let mut r = BitReader::new(payload);
    let build = r.read_u32().ok()?;
    for bits in [32, 32, 32, 64, 16, 5] {
        r.read_bits(bits).ok()?;
    }
    Some((build, r.read_u32().ok()?))
}

fn describe(i: &Incoming) -> String {
    match i {
        Incoming::Message(m) => format!("{} (0x{:04X})", m.name(), m.opcode()),
        Incoming::Undecoded { opcode, payload, error } => {
            let hex: String = payload.iter().take(96).map(|b| format!("{b:02x}")).collect();
            format!("0x{opcode:04X} ({} bytes, not decoded: {error}): {hex}", payload.len())
        }
    }
}

/// The value this client has always sent in 0x0592's `unknown_8`, which the
/// spec describes as the client's file-digest accumulator (`DAT_140c635f0 +
/// 0x1628`, `[unproven]`). **PROVISIONAL** until the digest is traced.
const LOGIN_DIGEST: u64 = 0x1588;

/// 0x0592 LoginRequest (`spec/protocol/0x0592-LoginRequest.md`). The machine
/// description blocks and telemetry words are sent empty.
fn login_request(account: &str, sts: &sts::StsLogin) -> LoginRequest {
    LoginRequest {
        build: CLIENT_BUILD as i32,
        unknown_8: LOGIN_DIGEST,
        account: FixedWString::from_str_terminated(account),
        guid_a: sts.user_id.as_ref().map(guid16_from_bytes).unwrap_or_default(),
        guid_b: guid16_from_bytes(&sts.game_token),
        ..Default::default()
    }
}

/// 0x058F SessionAuth (`spec/protocol/0x058F-SessionAuth.md`): the redirect's
/// token and session GUID, and the login account name. The generated struct
/// still calls that string `realm_name`; the spec's second reading
/// corrected it to the account name (`DAT_140c635f0 + 0x1670`).
fn session_auth(redirect: &RealmRedirect, account: &str) -> SessionAuth {
    let s = &redirect.session;
    SessionAuth {
        realm_token: redirect.realm_token,
        session_d0: s.data1,
        session_d1_lo: s.data2,
        session_d1_hi: s.data3,
        session_tail: s.data4,
        zero: 0,
        realm_name: WString::from(account),
        constant_3: 3,
    }
}

/// The redirect's IPv4 address as dotted text (the u32 read as a big-endian
/// address, most significant byte first).
fn redirect_ipv4(r: &RealmRedirect) -> String {
    std::net::Ipv4Addr::from(r.ip).to_string()
}

/// Login connection: hello, STS + 0x0592, then 0x0591 and 0x03DB, and hand
/// over to the realm connection.
fn run_login(
    mut conn: Conn,
    cfg: &ServerConfig,
    tx: &Sender<NetEvent>,
    cmds: &Commands,
) -> anyhow::Result<()> {
    emit(tx, NetEvent::Status(Status::Handshaking));
    if await_hello(&mut conn, "login", tx, cmds)?.is_none() {
        return Ok(());
    }
    emit(tx, NetEvent::Status(Status::Connected));

    let mut account: Option<String> = None;
    let mut accepted = false;
    let mut redirect: Option<RealmRedirect> = None;

    loop {
        conn.ping_if_due()?;
        match cmds.try_recv() {
            Ok(NetCommand::SubmitCredentials { username, password }) => {
                emit(tx, NetEvent::Status(Status::Authenticating));
                let log_tx = tx.clone();
                let logger = move |m: String| emit(&log_tx, NetEvent::Log(m));
                let timeout = Duration::from_millis(cfg.connect_timeout_ms.max(1) + 5000);
                match sts::obtain_game_token(&cfg.host, cfg.sts_port, &username, &password, timeout, &logger) {
                    Ok(login) => {
                        if login.user_id.is_none() {
                            log::warn!("STS LoginFinish had no UserId; sending a zero guid_a");
                        }
                        conn.send(&login_request(&username, &login))?;
                        account = Some(username.clone());
                        emit(tx, NetEvent::Log(format!("-> LoginRequest (0x0592) for '{username}'")));
                    }
                    Err(e) => {
                        emit(tx, NetEvent::Log(format!("STS auth failed: {e}")));
                        emit(tx, NetEvent::Status(Status::Failed(format!("login failed: {e}"))));
                    }
                }
            }
            Ok(NetCommand::SelectCharacter { .. }) => {} // not in character select yet
            Ok(NetCommand::Send(_)) => {}               // no realm connection yet
            Ok(NetCommand::Disconnect) => {
                emit(tx, NetEvent::Log("disconnecting".into()));
                return Ok(());
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => return Ok(()),
        }

        match conn.poll()? {
            None => {}
            Some(Incoming::Message(m)) => match *m {
                AnyMessage::LoginFlag(f) => {
                    accepted = true;
                    emit(tx, NetEvent::Log(format!("<- LoginFlag (0x0591): flags {:#x}", f.flags)));
                    emit(tx, NetEvent::Message(Box::new(AnyMessage::LoginFlag(f))));
                }
                AnyMessage::LoginFailure(f) => {
                    emit(
                        tx,
                        NetEvent::Status(Status::Failed(format!(
                            "login refused (0x063D code {:#x} detail {})",
                            f.code, f.detail
                        ))),
                    );
                }
                AnyMessage::RealmRedirect(r) => {
                    emit(
                        tx,
                        NetEvent::Log(format!(
                            "<- RealmRedirect (0x03DB): realm '{}', {}:{}",
                            r.realm_name.to_string_lossy(),
                            redirect_ipv4(&r),
                            r.port
                        )),
                    );
                    emit(
                        tx,
                        NetEvent::Realm {
                            account: account.clone().unwrap_or_default(),
                            name: r.realm_name.to_string_lossy(),
                            token: r.realm_token,
                        },
                    );
                    emit(tx, NetEvent::Message(Box::new(AnyMessage::RealmRedirect(r.clone()))));
                    redirect = Some(r);
                }
                m => {
                    emit(tx, NetEvent::Log(format!("<- {} (0x{:04X})", m.name(), m.opcode())));
                    emit(tx, NetEvent::Message(Box::new(m)));
                }
            },
            Some(other) => emit(tx, NetEvent::Log(format!("<- {}", describe(&other)))),
        }

        if accepted {
            if let Some(r) = redirect.take() {
                let account = account.clone().unwrap_or_default();
                drop(conn); // close the login connection; the realm one takes over
                return run_realm(r, account, cfg, tx, cmds);
            }
        }
    }
}

/// Realm connection: hello, 0x058F, rekey, the character list, character
/// selection and the world.
fn run_realm(
    redirect: RealmRedirect,
    account: String,
    cfg: &ServerConfig,
    tx: &Sender<NetEvent>,
    cmds: &Commands,
) -> anyhow::Result<()> {
    emit(tx, NetEvent::Status(Status::ConnectingWorld));

    // The redirect names an address, but on a LAN it is often one the server
    // sees itself as; connect to the host we know reaches it, on the
    // redirect's port.
    let host = cfg.host.clone();
    emit(
        tx,
        NetEvent::Log(format!(
            "realm server advertised {}:{}; connecting to {host}:{}",
            redirect_ipv4(&redirect),
            redirect.port,
            redirect.port
        )),
    );
    let mut conn = Conn::new(tcp_connect(&host, redirect.port, cfg)?, ConnState::RealmAuth);
    if await_hello(&mut conn, "realm", tx, cmds)?.is_none() {
        return Ok(());
    }

    // 0x058F under the startup cipher, then the session cipher at once
    // (`_CIPHER.md`, `FUN_140038120`).
    conn.send(&session_auth(&redirect, &account))?;
    emit(tx, NetEvent::Log("-> SessionAuth (0x058F)".into()));
    let session = SessionKey::from_guid(&redirect.session);
    conn.rekey(FrameCipher::session(&session).map_err(|e| anyhow::anyhow!("{e}"))?);
    conn.state = ConnState::CharacterSelect;

    conn.send(&CharacterListRequest {})?;
    emit(tx, NetEvent::Log("-> CharacterListRequest (0x07E0)".into()));

    loop {
        conn.ping_if_due()?;
        // Everything asked for goes out before the next read: one message a turn left the rest waiting on the
        // socket, so a burst (a dash's movement every frame) held what followed it back for seconds.
        loop {
            match cmds.try_recv() {
                Ok(NetCommand::SelectCharacter { id }) => {
                    conn.send(&CharacterSelect { character_id: id })?;
                    emit(tx, NetEvent::Status(Status::EnteringWorld));
                    emit(tx, NetEvent::Log(format!("-> CharacterSelect (character {id})")));
                }
                Ok(NetCommand::Send(frame)) => send_or_log(&mut conn, frame)?,
                Ok(NetCommand::Disconnect) => {
                    emit(tx, NetEvent::Log("disconnecting".into()));
                    return Ok(());
                }
                Ok(NetCommand::SubmitCredentials { .. }) => {} // already signed in
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }

        if let Some(incoming) = conn.poll()? {
            for reply in realm_incoming(incoming, tx) {
                send_or_log(&mut conn, reply)?;
            }
        }
    }
}

/// Send a client-built message; a message the router does not allow in this
/// state is dropped with a warning instead of ending the session.
fn send_or_log<S: Read + Write>(conn: &mut Conn<S>, frame: InnerFrame) -> anyhow::Result<()> {
    let opcode = frame.opcode().unwrap_or(0xFFFF);
    match conn.send_frame(frame) {
        Err(e) if e.is::<WireError>() || e.is::<EncodeError>() => {
            log::warn!("not sending 0x{opcode:04X} in {:?}: {e}", conn.state);
            Ok(())
        }
        other => other,
    }
}

/// Turn one realm-connection message into events, and return the replies
/// the client sends on its own.
fn realm_incoming(incoming: Incoming, tx: &Sender<NetEvent>) -> Vec<InnerFrame> {
    let mut replies = Vec::new();
    let mut reply = |m: InnerFrame| replies.push(m);
    let msg = match incoming {
        Incoming::Message(m) => *m,
        // A character list whose tail does not match the spec: the entries
        // are still usable.
        Incoming::Undecoded { opcode: 0x0117, payload, error } => {
            match decode_character_list(&payload) {
                Ok((entries, _)) => {
                    log::warn!("CharacterList tail does not match the spec ({error}); using the entries");
                    // The first field is 64 bits at bit 0, LSB first: little-endian bytes.
                    if let Some(b) = payload.get(..8) {
                        emit(tx, NetEvent::ServerTime(u64::from_le_bytes(b.try_into().expect("8 bytes"))));
                    }
                    emit_characters(tx, entries.iter().map(Character::from).collect());
                }
                Err(e) => emit(tx, NetEvent::Log(format!("CharacterList did not decode: {e}"))),
            }
            return replies;
        }
        other => {
            log::debug!("<- {}", describe(&other));
            emit(tx, NetEvent::Log(format!("<- {}", describe(&other))));
            return replies;
        }
    };
    match msg {
        AnyMessage::CharacterList(list) => {
            emit(tx, NetEvent::ServerTime(list.unknown_0));
            // Kept at `character_select + 0x1e0` and made current on select (`FUN_140023400`); the selection that
            // follows is the only one this client makes, so it is current from here.
            emit(tx, NetEvent::RealmId(list.realm_id));
            let characters = list.characters.iter().map(Character::from).collect();
            emit(tx, NetEvent::Message(Box::new(AnyMessage::CharacterList(list))));
            emit_characters(tx, characters);
        }
        AnyMessage::WorldEntryPrepare(m) => {
            let cw = ChangeWorld::from(&m);
            let [x, y, z] = cw.position;
            emit(
                tx,
                NetEvent::Log(format!(
                    "<- WorldEntryPrepare (0x00AD): world {} at ({x:.1}, {y:.1}, {z:.1}) yaw {:.3}",
                    cw.world_id, cw.yaw
                )),
            );
            emit(tx, NetEvent::ChangeWorld(cw));
            emit(tx, NetEvent::Status(Status::EnteringWorld));
            // The server spawns the player once the client reports the world
            // loaded. The client sends 0x00F2 after its assets and 0x00F1
            // (spec 0x00AD "Behaviour"); we report at once, and the zone id
            // of the controlled unit is not known yet: **PROVISIONAL** 0.
            reply(frame_of(&WorldLoaded { zone_id: 0 }));
            emit(tx, NetEvent::Log("-> WorldLoaded (0x00F2)".into()));
        }
        AnyMessage::WorldEntered(_) => {
            emit(tx, NetEvent::Log("<- WorldEntered (0x0061) — in world".into()));
            emit(tx, NetEvent::Status(Status::InWorld));
        }
        AnyMessage::AssignLocalPlayer(p) => {
            emit(tx, NetEvent::Log(format!("<- AssignLocalPlayer (0x019B): unit {:#x}", p.unit_id)));
            emit(tx, NetEvent::PlayerUnit(p.unit_id));
        }
        AnyMessage::WorldSettings(s) => emit(tx, NetEvent::InstanceSettings(s)),
        AnyMessage::SetControlledUnit(m) => {
            emit(
                tx,
                NetEvent::Log(format!(
                    "<- SetControlledUnit (0x0636): token {} unit {:#x} reset {}",
                    m.token, m.unit_id, m.reset_commands
                )),
            );
            // The client acknowledges with the token before it takes control
            // (spec 0x0635 ControlAck).
            reply(frame_of(&ControlAck { token: m.token }));
            emit(tx, NetEvent::MovementControl(m));
        }
        AnyMessage::UnitCommands(c) => emit(tx, NetEvent::EntityCommand(c)),
        AnyMessage::CharacterSelectFail(f) => {
            // The client stays on the character screen (`FUN_140020ea0`).
            emit(tx, NetEvent::Log(format!("<- CharacterSelectFail (0x0162): result {}", f.result)));
            emit(tx, NetEvent::Status(Status::CharacterList));
            emit(tx, NetEvent::Message(Box::new(AnyMessage::CharacterSelectFail(f))));
        }
        other => {
            log::trace!("<- {} (0x{:04X})", other.name(), other.opcode());
            emit(tx, NetEvent::Message(Box::new(other)));
        }
    }
    replies
}

fn emit_characters(tx: &Sender<NetEvent>, chars: Vec<Character>) {
    emit(tx, NetEvent::Log(format!("<- CharacterList (0x0117): {} character(s)", chars.len())));
    emit(tx, NetEvent::Characters(chars));
    emit(tx, NetEvent::Status(Status::CharacterList));
}

fn frame_of<M: Message>(m: &M) -> InnerFrame {
    InnerFrame::from_message(m).expect("fixed-size client message encodes")
}

#[cfg(test)]
mod tests;
