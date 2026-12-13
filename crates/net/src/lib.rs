//! Openstar networking: the realm/game-server connection and login handshake.
//!
//! Faithful to the reverse-engineered `CNetworkDriverIOCompletion`:
//! - raw TCP (`AF_INET`, `SOCK_STREAM`, `IPPROTO_TCP`),
//! - **`TCP_NODELAY` enabled** (app-level framing, no Nagle),
//! - application messages framed by [`openstar_protocol::Frame`].
//!
//! The original client uses overlapped I/O with an IOCP completion port. For the
//! Rust MVP we use a dedicated blocking I/O thread per connection and surface its
//! state to the UI over channels — same observable behaviour, far simpler, and
//! it keeps the Vulkan render loop non-blocking.

pub mod sts;

use openstar_protocol::{
    key_from_auth_build, key_from_ticket, parse_character_list, unwrap_encrypted, wrap_encrypted,
    ClientHelloAuth, ClientHelloRealm, Frame, OpCode, PacketCrypt, ServerHelloMsg, ServerRealmInfo,
};
use openstar_protocol::world::movement_control_ack;
use serde::{Deserialize, Serialize};

pub use openstar_protocol::CharacterSummary as Character;
pub use openstar_protocol::ItemVisual;
pub use openstar_protocol::ServerChangeWorld as ChangeWorld;
pub use openstar_protocol::{
    ServerChat, ServerEntityCommand, ServerInstanceSettings, ServerMovementControl,
};
use std::io::{BufReader, BufWriter, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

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
            // Realm server (realm select + character list). Auth/STS = 6600,
            // World = 24000. The MVP handshake targets the realm server.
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
    /// TCP is up; performing the protocol handshake (ClientHello/ServerHello).
    Handshaking,
    /// Handshake complete — ready for credentials. **This is the MVP goal.**
    Connected,
    /// Credentials submitted, authenticating (STS + realm hello).
    Authenticating,
    /// Realm accepted us; connecting to the world server for the character list.
    ConnectingWorld,
    /// World server returned the character list — the selection screen.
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
    /// The account's characters, for the selection screen.
    Characters(Vec<Character>),
    /// `ServerChangeWorld`: load this `World.tbl` world, the player at this
    /// position. Sent at login and on every teleport.
    ChangeWorld(ChangeWorld),
    /// `ServerPlayerChanged`: the player's own unit (entity guid).
    PlayerUnit(u32),
    /// `ServerInstanceSettings` (carries the movement send interval).
    InstanceSettings(ServerInstanceSettings),
    /// `ServerMovementControl`: the unit the player now controls (0 = none).
    /// The net thread has already acknowledged it.
    MovementControl(ServerMovementControl),
    /// `ServerEntityCommand`: commands for a unit (others' movement, or a
    /// correction of our own).
    EntityCommand(ServerEntityCommand),
    /// `ServerChat`: a chat line (command replies arrive on the System channel).
    Chat(ServerChat),
}

/// Commands pushed from the UI to the I/O thread.
#[derive(Debug, Clone)]
pub enum NetCommand {
    SubmitCredentials { username: String, password: String },
    /// Enter the world with the character of this id.
    SelectCharacter { id: u64 },
    /// Send one in-world message, wrapped in `ClientEncrypted` with the
    /// session key. Ignored before the world connection is up.
    SendWorld { opcode: u16, payload: Vec<u8> },
    Disconnect,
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
    /// Send an in-world message (see [`NetCommand::SendWorld`]).
    pub fn send_world(&self, opcode: OpCode, payload: Vec<u8>) {
        let _ = self.cmds.send(NetCommand::SendWorld { opcode: opcode as u16, payload });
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
    emit(&tx, NetEvent::Status(Status::Connecting));
    emit(&tx, NetEvent::Log(format!("connecting to {}:{}", cfg.host, cfg.port)));

    let stream = match tcp_connect(&cfg) {
        Ok(s) => s,
        Err(e) => {
            emit(&tx, NetEvent::Log(format!("connect failed: {e}")));
            emit(&tx, NetEvent::Status(Status::Failed(e.to_string())));
            return;
        }
    };

    if let Err(e) = run_session(stream, &cfg, &tx, &cmds) {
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

fn tcp_connect(cfg: &ServerConfig) -> anyhow::Result<TcpStream> {
    let stream =
        connect_host(&cfg.host, cfg.port, Duration::from_millis(cfg.connect_timeout_ms))?;

    // Match CNetworkDriverIOCompletion::CreateSocket: TCP_NODELAY on.
    stream.set_nodelay(true)?;
    // Give reads a cadence so we can also poll UI commands.
    stream.set_read_timeout(Some(Duration::from_millis(200)))?;
    Ok(stream)
}

fn run_session(
    stream: TcpStream,
    cfg: &ServerConfig,
    tx: &Sender<NetEvent>,
    cmds: &Receiver<NetCommand>,
) -> anyhow::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = BufWriter::new(stream);

    // The auth/realm connection encrypts with a key derived from the client
    // build number (the world connection would instead derive it from the
    // session key the realm server hands back). The cipher is stateless per
    // packet, so one instance serves the whole connection.
    let crypt = PacketCrypt::new(key_from_auth_build());

    // ---- Handshake: the SERVER greets first with ServerHello ------------
    // On the WildStar realm/world TCP connection the server sends ServerHello
    // (0x0003) immediately on connect; the client only replies afterwards.
    // Receiving it is the MVP's "successful handshake".
    emit(tx, NetEvent::Status(Status::Handshaking));
    match read_frame_blocking(&mut reader)? {
        Some(f) if f.opcode() == Some(OpCode::ServerHello) => {
            match ServerHelloMsg::decode(&f.payload) {
                Ok(h) => emit(
                    tx,
                    NetEvent::Log(format!(
                        "<- ServerHello (0x0003): build={} realm={} conn_type={} auth_msg=0x{:07X}",
                        h.auth_version, h.realm_id, h.connection_type, h.auth_message
                    )),
                ),
                Err(e) => emit(
                    tx,
                    NetEvent::Log(format!(
                        "<- ServerHello (0x0003), {} bytes (decode: {e})",
                        f.payload.len()
                    )),
                ),
            }
            emit(tx, NetEvent::Status(Status::Connected));
        }
        Some(f) => {
            anyhow::bail!(
                "expected ServerHello (0x0003), got opcode 0x{:04x} ({} bytes)",
                f.opcode,
                f.payload.len()
            );
        }
        None => anyhow::bail!("server closed before ServerHello"),
    }

    // ---- Realm phase: credentials → STS → ClientHelloAuth, collect the
    // ServerAuthAccepted + ServerRealmInfo, then hand off to the world server.
    let mut email: Option<String> = None;
    let mut accepted = false;
    let mut realm_info: Option<ServerRealmInfo> = None;

    loop {
        match cmds.try_recv() {
            Ok(NetCommand::SubmitCredentials { username, password }) => {
                emit(tx, NetEvent::Status(Status::Authenticating));
                // Full login: authenticate with the STS auth server (port 6600)
                // to obtain the 16-byte game token, then send the real realm
                // ClientHelloAuth (0x0592) carrying the account email + token.
                let log_tx = tx.clone();
                let logger = move |m: String| emit(&log_tx, NetEvent::Log(m));
                let timeout = Duration::from_millis(cfg.connect_timeout_ms.max(1) + 5000);
                match sts::obtain_game_token(
                    &cfg.host,
                    cfg.sts_port,
                    &username,
                    &password,
                    timeout,
                    &logger,
                ) {
                    Ok(token) => {
                        let hello = ClientHelloAuth::new(username.clone(), token);
                        let body = hello.encode();
                        Frame::new(OpCode::ClientHelloAuth, body.clone()).write(&mut writer)?;
                        writer.flush()?;
                        email = Some(username.clone());
                        emit(
                            tx,
                            NetEvent::Log(format!(
                                "-> ClientHelloAuth (0x0592) for '{username}' ({} byte body, real game token)",
                                body.len()
                            )),
                        );
                    }
                    Err(e) => {
                        emit(tx, NetEvent::Log(format!("STS auth failed: {e}")));
                        emit(tx, NetEvent::Status(Status::Failed(format!("login failed: {e}"))));
                    }
                }
            }
            Ok(NetCommand::SelectCharacter { .. }) => {} // not in character-select yet
            Ok(NetCommand::SendWorld { .. }) => {}      // no world connection yet
            Ok(NetCommand::Disconnect) => {
                emit(tx, NetEvent::Log("disconnecting".into()));
                return Ok(());
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => return Ok(()),
        }

        if let Some(f) = read_frame_nonblocking(&mut reader)? {
            match f.opcode() {
                Some(OpCode::ServerAuthEncrypted) | Some(OpCode::ServerRealmEncrypted) => {
                    match unwrap_encrypted(&crypt, &f.payload) {
                        Ok((inner_op, inner_payload)) => {
                            emit(
                                tx,
                                NetEvent::Log(format!(
                                    "<- encrypted {:?} (0x{:04x}, {} bytes)",
                                    OpCode::from_u16(inner_op),
                                    inner_op,
                                    inner_payload.len()
                                )),
                            );
                            match OpCode::from_u16(inner_op) {
                                Some(OpCode::ServerAuthAccepted) => {
                                    accepted = true;
                                    emit(tx, NetEvent::Log("<- realm auth accepted".into()));
                                }
                                Some(OpCode::ServerAuthDenied) => {
                                    emit(tx, NetEvent::Status(Status::Failed("realm auth denied".into())));
                                }
                                Some(OpCode::ServerRealmInfo) => match ServerRealmInfo::decode(&inner_payload) {
                                    Ok(info) => {
                                        emit(
                                            tx,
                                            NetEvent::Log(format!(
                                                "<- ServerRealmInfo: realm '{}', world {}:{}",
                                                info.realm_name,
                                                info.address_ipv4(),
                                                info.port
                                            )),
                                        );
                                        realm_info = Some(info);
                                    }
                                    Err(e) => emit(tx, NetEvent::Log(format!("ServerRealmInfo decode failed: {e}"))),
                                },
                                _ => {}
                            }
                        }
                        Err(e) => emit(tx, NetEvent::Log(format!("<- encrypted frame (decrypt failed: {e})"))),
                    }
                }
                Some(OpCode::ServerAuthDenied) => {
                    emit(tx, NetEvent::Status(Status::Failed("auth denied".into())));
                }
                Some(OpCode::Ping) => answer_ping(&f, &mut writer),
                other => emit(
                    tx,
                    NetEvent::Log(format!("<- frame {:?} (0x{:04x}, {} bytes)", other, f.opcode, f.payload.len())),
                ),
            }
        }

        // Realm accepted us and told us where the world server is: hand off.
        if accepted {
            if let Some(info) = realm_info.take() {
                let email = email.clone().unwrap_or_default();
                drop(reader);
                drop(writer); // close the realm connection; the world one takes over
                return run_world(info, email, cfg, tx, cmds);
            }
        }
    }
}

/// World-server phase: connect, hello with the session key, fetch the character
/// list, then drive character selection / world entry.
fn run_world(
    info: ServerRealmInfo,
    email: String,
    cfg: &ServerConfig,
    tx: &Sender<NetEvent>,
    cmds: &Receiver<NetCommand>,
) -> anyhow::Result<()> {
    emit(tx, NetEvent::Status(Status::ConnectingWorld));

    // The realm advertises a world address, but on a LAN it is often a loopback
    // or internal address the realm sees itself as; connect to the host we know
    // reaches the server and reuse the advertised port.
    let advertised = info.address_ipv4();
    let host = cfg.host.clone();
    emit(
        tx,
        NetEvent::Log(format!(
            "world server advertised {advertised}:{}; connecting to {host}:{}",
            info.port, info.port
        )),
    );

    let stream = connect_host(&host, info.port, Duration::from_millis(cfg.connect_timeout_ms))?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(Duration::from_millis(200)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = BufWriter::new(stream);

    // Until ClientHelloRealm is accepted, the world connection also uses the
    // build-derived key (the ServerHello is wrapped in ServerRealmEncrypted).
    let auth_crypt = PacketCrypt::new(key_from_auth_build());
    match read_frame_blocking(&mut reader)? {
        Some(f) => match f.opcode() {
            Some(OpCode::ServerRealmEncrypted) | Some(OpCode::ServerAuthEncrypted) => {
                match unwrap_encrypted(&auth_crypt, &f.payload) {
                    Ok((inner, _)) if OpCode::from_u16(inner) == Some(OpCode::ServerHello) => {
                        emit(tx, NetEvent::Log("<- world ServerHello (encrypted)".into()));
                    }
                    Ok((inner, _)) => emit(
                        tx,
                        NetEvent::Log(format!("world: unexpected inner opcode 0x{inner:04x}")),
                    ),
                    Err(e) => emit(tx, NetEvent::Log(format!("world ServerHello decrypt failed: {e}"))),
                }
            }
            Some(OpCode::ServerHello) => emit(tx, NetEvent::Log("<- world ServerHello (plain)".into())),
            other => emit(tx, NetEvent::Log(format!("world: unexpected first frame {:?}", other))),
        },
        None => anyhow::bail!("world server closed before ServerHello"),
    }

    // Plaintext ClientHelloRealm carrying the session key.
    let hello = ClientHelloRealm::new(info.account_id, info.session_key, &email);
    Frame::new(OpCode::ClientHelloRealm, hello.encode()).write(&mut writer)?;
    writer.flush()?;
    emit(tx, NetEvent::Log("-> ClientHelloRealm (0x058F)".into()));

    // From here the server re-keys to the session key; so do we.
    let session = PacketCrypt::new(key_from_ticket(&info.session_key));

    // Request the character list (encrypted, empty body).
    let req = wrap_encrypted(&session, OpCode::ClientCharacterList as u16, &[]);
    Frame::new(OpCode::ClientEncrypted, req).write(&mut writer)?;
    writer.flush()?;
    emit(tx, NetEvent::Log("-> ClientCharacterList (0x07E0)".into()));

    // The client sends a small keepalive ping roughly twice a second once in
    // world; without it the server treats the session as idle.
    let mut last_ping = Instant::now();
    let mut ping_seq: u8 = 1;

    loop {
        if last_ping.elapsed() >= Duration::from_millis(500) {
            let _ = Frame::new(OpCode::Ping, vec![ping_seq])
                .write(&mut writer)
                .and_then(|_| Ok(writer.flush()?));
            ping_seq = if ping_seq >= 19 { 1 } else { ping_seq + 1 };
            last_ping = Instant::now();
        }

        match cmds.try_recv() {
            Ok(NetCommand::SelectCharacter { id }) => {
                let body = id.to_le_bytes().to_vec();
                let w = wrap_encrypted(&session, OpCode::ClientCharacterSelect as u16, &body);
                Frame::new(OpCode::ClientEncrypted, w).write(&mut writer)?;
                writer.flush()?;
                emit(tx, NetEvent::Status(Status::EnteringWorld));
                emit(tx, NetEvent::Log(format!("-> ClientCharacterSelect (character {id})")));
            }
            Ok(NetCommand::Disconnect) => {
                emit(tx, NetEvent::Log("disconnecting".into()));
                return Ok(());
            }
            Ok(NetCommand::SendWorld { opcode, payload }) => {
                let w = wrap_encrypted(&session, opcode, &payload);
                Frame::new(OpCode::ClientEncrypted, w).write(&mut writer)?;
                writer.flush()?;
                log::trace!("-> world 0x{opcode:04x} ({} bytes)", payload.len());
            }
            Ok(NetCommand::SubmitCredentials { .. }) => {} // already logged in
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => return Ok(()),
        }

        if let Some(f) = read_frame_nonblocking(&mut reader)? {
            match f.opcode() {
                Some(OpCode::ServerRealmEncrypted) | Some(OpCode::ServerAuthEncrypted) => {
                    match unwrap_encrypted(&session, &f.payload) {
                        Ok((inner_op, inner_payload)) => match world_inner(inner_op, &inner_payload, tx) {
                            WorldReaction::None => {}
                            WorldReaction::AckEnteredWorld => {
                                // The client has "loaded" the world it was sent;
                                // acknowledge so the server spawns the player.
                                let w = wrap_encrypted(&session, OpCode::ClientEnteredWorld as u16, &[]);
                                Frame::new(OpCode::ClientEncrypted, w).write(&mut writer)?;
                                writer.flush()?;
                                emit(tx, NetEvent::Log("-> ClientEnteredWorld (0x00F2)".into()));
                            }
                            WorldReaction::AckMovementControl(ticket) => {
                                // The client acks before taking control (bezgelor
                                // movement_control_ack_handler.ex, WildStar64.exe
                                // 0x14057a630); the emulator drops our movement
                                // after a correction until it does.
                                let w = wrap_encrypted(
                                    &session,
                                    OpCode::ClientMovementControlAck as u16,
                                    &movement_control_ack(ticket),
                                );
                                Frame::new(OpCode::ClientEncrypted, w).write(&mut writer)?;
                                writer.flush()?;
                                log::debug!("-> movement control ack (ticket {ticket})");
                            }
                        },
                        Err(e) => emit(tx, NetEvent::Log(format!("<- world frame decrypt failed: {e}"))),
                    }
                }
                Some(OpCode::Ping) => answer_ping(&f, &mut writer),
                other => emit(
                    tx,
                    NetEvent::Log(format!("<- world frame {:?} (0x{:04x}, {} bytes)", other, f.opcode, f.payload.len())),
                ),
            }
        }
    }
}

/// What the world read loop should do after an inner packet.
#[derive(Debug, PartialEq, Eq)]
enum WorldReaction {
    None,
    /// Reply with `ClientEnteredWorld` to finish loading.
    AckEnteredWorld,
    /// Acknowledge a `ServerMovementControl` with its ticket (0x0635).
    AckMovementControl(u32),
}

/// Act on the inner opcode of a decrypted world-server wrapper.
fn world_inner(inner_op: u16, payload: &[u8], tx: &Sender<NetEvent>) -> WorldReaction {
    match OpCode::from_u16(inner_op) {
        Some(OpCode::ServerCharacterList) => {
            match parse_character_list(payload) {
                Ok(chars) => {
                    emit(tx, NetEvent::Log(format!("<- ServerCharacterList: {} character(s)", chars.len())));
                    emit(tx, NetEvent::Characters(chars));
                    emit(tx, NetEvent::Status(Status::CharacterList));
                }
                Err(e) => emit(tx, NetEvent::Log(format!("ServerCharacterList parse failed: {e}"))),
            }
            WorldReaction::None
        }
        Some(OpCode::ServerChangeWorld) => {
            match ChangeWorld::decode(payload) {
                Ok(cw) => {
                    let [x, y, z] = cw.position;
                    emit(
                        tx,
                        NetEvent::Log(format!(
                            "<- ServerChangeWorld: world {} at ({x:.1}, {y:.1}, {z:.1}) yaw {:.3} pitch {:.3}",
                            cw.world_id, cw.yaw, cw.pitch
                        )),
                    );
                    emit(tx, NetEvent::ChangeWorld(cw));
                }
                // Still ack: the server only spawns the player once we do.
                Err(e) => emit(
                    tx,
                    NetEvent::Log(format!("ServerChangeWorld parse failed ({} bytes): {e}", payload.len())),
                ),
            }
            emit(tx, NetEvent::Status(Status::EnteringWorld));
            WorldReaction::AckEnteredWorld
        }
        Some(OpCode::ServerPlayerEnteredWorld) => {
            emit(tx, NetEvent::Log("<- ServerPlayerEnteredWorld — in world".into()));
            emit(tx, NetEvent::Status(Status::InWorld));
            WorldReaction::None
        }
        Some(OpCode::ServerPlayerChanged) => {
            match openstar_protocol::ServerPlayerChanged::decode(payload) {
                Ok(p) => {
                    emit(tx, NetEvent::Log(format!("<- ServerPlayerChanged: unit {:#x}", p.guid)));
                    emit(tx, NetEvent::PlayerUnit(p.guid));
                }
                Err(e) => emit(tx, NetEvent::Log(format!("ServerPlayerChanged parse failed: {e}"))),
            }
            WorldReaction::None
        }
        Some(OpCode::ServerInstanceSettings) => {
            match ServerInstanceSettings::decode(payload) {
                Ok(s) => emit(tx, NetEvent::InstanceSettings(s)),
                Err(e) => emit(tx, NetEvent::Log(format!("ServerInstanceSettings parse failed: {e}"))),
            }
            WorldReaction::None
        }
        Some(OpCode::ServerMovementControl) => match ServerMovementControl::decode(payload) {
            Ok(m) => {
                emit(
                    tx,
                    NetEvent::Log(format!(
                        "<- ServerMovementControl: ticket {} unit {:#x} immediate {}",
                        m.ticket, m.unit_id, m.immediate
                    )),
                );
                emit(tx, NetEvent::MovementControl(m));
                WorldReaction::AckMovementControl(m.ticket)
            }
            Err(e) => {
                emit(tx, NetEvent::Log(format!("ServerMovementControl parse failed: {e}")));
                WorldReaction::None
            }
        },
        Some(OpCode::ServerEntityCommand) => {
            match ServerEntityCommand::decode(payload) {
                Ok(c) => emit(tx, NetEvent::EntityCommand(c)),
                Err(e) => log::debug!("ServerEntityCommand parse failed: {e}"),
            }
            WorldReaction::None
        }
        Some(OpCode::ServerChat) => {
            match ServerChat::decode(payload) {
                Ok(c) => emit(tx, NetEvent::Chat(c)),
                Err(e) => emit(tx, NetEvent::Log(format!("ServerChat parse failed: {e}"))),
            }
            WorldReaction::None
        }
        Some(OpCode::ServerChatAccept) => WorldReaction::None,
        Some(OpCode::ServerCharacterSelectFail) => {
            emit(tx, NetEvent::Status(Status::Failed("character select refused by server".into())));
            WorldReaction::None
        }
        other => {
            emit(
                tx,
                NetEvent::Log(format!("<- (world) {:?} (0x{:04x}, {} bytes)", other, inner_op, payload.len())),
            );
            WorldReaction::None
        }
    }
}

/// Echo a bare Ping's sequence byte back as a Pong.
fn answer_ping(f: &Frame, writer: &mut BufWriter<TcpStream>) {
    let _ = Frame::new(OpCode::Pong, f.payload.clone())
        .write(writer)
        .and_then(|_| Ok(writer.flush()?));
}

/// Blocking read that tolerates the read timeout we set for the socket.
fn read_frame_blocking(reader: &mut BufReader<TcpStream>) -> anyhow::Result<Option<Frame>> {
    loop {
        match Frame::read(reader) {
            Ok(f) => return Ok(Some(f)),
            Err(openstar_protocol::ProtocolError::Closed) => return Ok(None),
            Err(openstar_protocol::ProtocolError::Io(e)) if is_timeout(&e) => continue,
            Err(e) => return Err(e.into()),
        }
    }
}

/// Non-blocking read: returns `Ok(None)` if nothing is ready yet.
fn read_frame_nonblocking(reader: &mut BufReader<TcpStream>) -> anyhow::Result<Option<Frame>> {
    match Frame::read(reader) {
        Ok(f) => Ok(Some(f)),
        Err(openstar_protocol::ProtocolError::Closed) => anyhow::bail!("connection closed"),
        Err(openstar_protocol::ProtocolError::Io(e)) if is_timeout(&e) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn is_timeout(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_targets_lan_server() {
        let cfg = ServerConfig::default();
        assert_eq!(cfg.host, "192.168.1.11");
    }
}
