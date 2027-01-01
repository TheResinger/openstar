//! Offline checks of the connection layer: frames as a server seals them
//! (`openstar_wire::seal_s2c`) go in through [`Conn`], and what [`Conn`]
//! sends is opened again as a server would (`open_c2s`). No sockets.

use super::*;
use crate::conn::server_frame;
use openstar_protocol::commands::{chat_line, chat_channel, set_position};
use openstar_protocol::wire::{
    ServerHello,
    envelope::{self, C2sPath},
    frame::frame_bytes,
    CharacterEntry, CharacterList, ClientUnitCommands, Guid16, LoginFlag, Ping, Pong, UnitCombatState,
    WorldEntered, WorldEntryPrepare,
};
use std::collections::VecDeque;
use std::io;

/// An in-memory socket: reads drain `input` (then report a timeout), writes
/// collect in `output`.
#[derive(Default)]
struct Pipe {
    input: VecDeque<u8>,
    output: Vec<u8>,
}

impl Read for Pipe {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.input.is_empty() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        let n = buf.len().min(self.input.len());
        for (b, v) in buf.iter_mut().zip(self.input.drain(..n)) {
            *b = v;
        }
        Ok(n)
    }
}

impl Write for Pipe {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.output.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Conn<Pipe> {
    fn push(&mut self, bytes: &[u8]) {
        self.stream_mut().input.extend(bytes);
    }

    fn next_message(&mut self) -> AnyMessage {
        match self.poll().unwrap() {
            Some(Incoming::Message(m)) => *m,
            other => panic!("expected a message, got {other:?}"),
        }
    }

    /// Open everything the connection sent, as a server in `state` with `cipher`.
    fn sent(&mut self, cipher: &FrameCipher, state: ConnState) -> Vec<(C2sPath, AnyMessage)> {
        let out = std::mem::take(&mut self.stream_mut().output);
        let mut at = 0;
        let mut msgs = Vec::new();
        while at < out.len() {
            let o = envelope::open_c2s(cipher, state, &out[at..]).unwrap().expect("a whole frame");
            msgs.push((o.path, o.message().unwrap()));
            at += o.consumed;
        }
        msgs
    }
}

fn session() -> Guid16 {
    Guid16 { data1: 0x1122_3344, data2: 0x5566, data3: 0x7788, data4: [1, 2, 3, 4, 5, 6, 7, 8] }
}

fn hello() -> ServerHello {
    ServerHello { build: CLIENT_BUILD, realm_id: 1, message_table_hash: MESSAGE_TABLE_HASH, ..Default::default() }
}

#[test]
fn login_connection_opens_hello_flag_and_redirect() {
    let startup = FrameCipher::startup();
    let mut c = Conn::new(Pipe::default(), ConnState::Login);
    // The login connection's hello is bare and clear.
    let bare = server_frame(&startup, ConnState::Login, &hello());
    assert_eq!(&bare[4..6], &0x0003u16.to_le_bytes());
    c.push(&bare);
    c.push(&server_frame(&startup, ConnState::Login, &LoginFlag { flags: 1 }));
    let redirect = RealmRedirect {
        ip: u32::from(std::net::Ipv4Addr::new(127, 0, 0, 1)),
        port: 24000,
        session: session(),
        realm_token: 42,
        realm_name: "Nexus".into(),
        ..Default::default()
    };
    c.push(&server_frame(&startup, ConnState::Login, &redirect));

    assert!(matches!(c.next_message(), AnyMessage::ServerHello(h) if check_hello(h.build, h.message_table_hash).is_ok()));
    assert_eq!(c.next_message(), AnyMessage::LoginFlag(LoginFlag { flags: 1 }));
    match c.next_message() {
        AnyMessage::RealmRedirect(r) => {
            assert_eq!(redirect_ipv4(r.ip), "127.0.0.1");
            assert_eq!(r, redirect);
        }
        other => panic!("{other:?}"),
    }
    assert!(c.poll().unwrap().is_none());
}

#[test]
fn login_request_goes_out_in_0244_under_the_startup_cipher() {
    let startup = FrameCipher::startup();
    let mut c = Conn::new(Pipe::default(), ConnState::Login);
    let token = openstar_protocol::game_token_from_guid("e88d09e6-eced-85e4-d577-13cb1b2ea955").unwrap();
    let login = sts::StsLogin { user_id: None, game_token: token };
    c.send(&login_request("Player@Example.com", &login)).unwrap();

    let out = c.stream_mut().output.clone();
    assert_eq!(&out[4..6], &0x0244u16.to_le_bytes());
    match c.sent(&startup, ConnState::Login).as_slice() {
        [(C2sPath::Pregame, AnyMessage::LoginRequest(m))] => {
            assert_eq!(m.build, 16042);
            assert_eq!(m.account.text(), "Player@Example.com");
            assert_eq!(m.guid_b, guid16_from_bytes(&token));
            assert_eq!(m.guid_a, Guid16::default());
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn realm_handshake_rekeys_and_reaches_the_world() {
    let startup = FrameCipher::startup();
    let session_cipher = FrameCipher::session(&SessionKey::from_guid(&session())).unwrap();
    let redirect = RealmRedirect { session: session(), realm_token: 42, ..Default::default() };
    let mut c = Conn::new(Pipe::default(), ConnState::RealmAuth);

    // A realm connection's hello is 0x03DC{0x0003} under the startup cipher.
    let wrapped = server_frame(&startup, ConnState::RealmAuth, &hello());
    assert_eq!(&wrapped[4..6], &0x03DCu16.to_le_bytes());
    c.push(&wrapped);
    assert!(matches!(c.next_message(), AnyMessage::ServerHello(_)));

    c.send(&session_auth(redirect.realm_token, &redirect.session, "player@example.com")).unwrap();
    match c.sent(&startup, ConnState::RealmAuth).as_slice() {
        [(C2sPath::Pregame, AnyMessage::SessionAuth(m))] => {
            assert_eq!(m.realm_token, 42);
            assert_eq!(SessionKey::from_session_auth(m), SessionKey::from_guid(&session()));
            assert_eq!(m.realm_name.to_string_lossy(), "player@example.com");
            assert_eq!(m.constant_3, 3);
        }
        other => panic!("{other:?}"),
    }

    c.rekey(session_cipher.clone());
    c.state = ConnState::CharacterSelect;
    c.send(&CharacterListRequest {}).unwrap();
    c.send(&CharacterSelect { character_id: 1001 }).unwrap();
    let sent = c.sent(&session_cipher, ConnState::CharacterSelect);
    assert_eq!(sent[1], (C2sPath::Pregame, AnyMessage::CharacterSelect(CharacterSelect { character_id: 1001 })));

    let entry = CharacterEntry { character_id: 1001, name: "Explorer".into(), unknown_40: 990, ..Default::default() };
    let list = CharacterList { characters: vec![entry], realm_id: 7, ..Default::default() };
    c.push(&server_frame(&session_cipher, ConnState::CharacterSelect, &list));
    let prepare = WorldEntryPrepare { unknown_0: 990, unknown_4: [-771.8, -904.3, -2269.6, 2.0, 0.0] };
    c.push(&server_frame(&session_cipher, ConnState::CharacterSelect, &prepare));
    c.push(&server_frame(&session_cipher, ConnState::World, &WorldEntered {}));
    c.push(&server_frame(&session_cipher, ConnState::World, &UnitCombatState { unit_id: 77, in_combat: true }));

    let (tx, rx) = mpsc::channel();
    let mut replies = Vec::new();
    for _ in 0..4 {
        replies.extend(realm_incoming(c.poll().unwrap().expect("a message"), &tx));
    }
    // 0x00AD moved the connection into the world.
    assert_eq!(c.state, ConnState::World);
    assert_eq!(replies.len(), 1);
    for r in replies {
        c.send_frame(r).unwrap();
    }
    assert_eq!(
        c.sent(&session_cipher, ConnState::World),
        vec![(C2sPath::World { selector: 3 }, AnyMessage::WorldLoaded(WorldLoaded { zone_id: 0 }))]
    );

    let events: Vec<NetEvent> = rx.try_iter().collect();
    let chars = events.iter().find_map(|e| match e {
        NetEvent::Characters(c) => Some(c.clone()),
        _ => None,
    });
    let chars = chars.expect("characters");
    assert_eq!((chars[0].id, chars[0].name.as_str(), chars[0].world_id), (1001, "Explorer", 990));
    assert!(events.iter().any(|e| matches!(e, NetEvent::ChangeWorld(cw) if cw.world_id == 990 && cw.yaw == 2.0)));
    assert!(events.iter().any(|e| matches!(e, NetEvent::Status(Status::InWorld))));
    // 0x0117's realm id becomes the current one (`FUN_140023400`).
    assert!(events.iter().any(|e| matches!(e, NetEvent::RealmId(7))));
    // A message the client has no special handling for arrives typed.
    assert!(events.iter().any(|e| matches!(e,
        NetEvent::Message(m) if **m == AnyMessage::UnitCombatState(UnitCombatState { unit_id: 77, in_combat: true }))));
}

#[test]
fn the_character_lists_requests_and_answers() {
    use openstar_protocol::wire::{
        CharacterCreate, CharacterCreateResult, CharacterDelete, CharacterRename, CharacterSelectFail,
    };
    let cipher = FrameCipher::session(&SessionKey::from_guid(&session())).unwrap();
    let mut c = Conn::new(Pipe::default(), ConnState::CharacterSelect);
    c.rekey(cipher.clone());
    let create = CharacterCreate {
        creation_id: 510,
        name: "Ztest Alpha".into(),
        path: 2,
        custom_labels: vec![1, 25],
        custom_values: vec![4, 2],
        bones: vec![0.5f32.to_bits()],
    };
    let delete = CharacterDelete { character_id: 77 };
    let rename = CharacterRename { character_id: 77, new_name: "Ztest Beta".into() };
    send_or_log(&mut c, InnerFrame::from_message(&create).unwrap()).unwrap();
    send_or_log(&mut c, InnerFrame::from_message(&delete).unwrap()).unwrap();
    send_or_log(&mut c, InnerFrame::from_message(&rename).unwrap()).unwrap();
    // The creation alone goes in 0x025C.
    assert_eq!(
        c.sent(&cipher, ConnState::CharacterSelect),
        vec![
            (C2sPath::CharacterCreate, AnyMessage::CharacterCreate(create)),
            (C2sPath::Pregame, AnyMessage::CharacterDelete(delete)),
            (C2sPath::Pregame, AnyMessage::CharacterRename(rename)),
        ]
    );

    let result = CharacterCreateResult { character_id: 77, unknown_8: 0, result: 3 };
    c.push(&server_frame(&cipher, ConnState::CharacterSelect, &result));
    c.push(&server_frame(&cipher, ConnState::CharacterSelect, &CharacterList { list_b: vec![510], ..Default::default() }));
    c.push(&server_frame(&cipher, ConnState::CharacterSelect, &CharacterSelectFail { result: 2 }));
    let (tx, rx) = mpsc::channel();
    for _ in 0..3 {
        realm_incoming(c.poll().unwrap().expect("a message"), &tx);
    }
    let messages: Vec<AnyMessage> = rx
        .try_iter()
        .filter_map(|e| match e {
            NetEvent::Message(m) => Some(*m),
            NetEvent::Status(Status::Failed(e)) => panic!("{e}"),
            _ => None,
        })
        .collect();
    assert!(matches!(&messages[..], [
        AnyMessage::CharacterCreateResult(r),
        AnyMessage::CharacterList(l),
        AnyMessage::CharacterSelectFail(f),
    ] if *r == result && l.list_b == [510] && f.result == 2));
}

#[test]
fn world_sends_go_in_038c_with_their_selector() {
    let cipher = FrameCipher::session(&SessionKey::from_guid(&session())).unwrap();
    let mut c = Conn::new(Pipe::default(), ConnState::World);
    c.rekey(cipher.clone());
    let movement = ClientUnitCommands { time: 9, commands: vec![set_position([1.0, 2.0, 3.0], false)] };
    send_or_log(&mut c, InnerFrame::from_message(&movement).unwrap()).unwrap();
    send_or_log(&mut c, InnerFrame::from_message(&chat_line(chat_channel::SAY, "!where", 1)).unwrap()).unwrap();
    let sent = c.sent(&cipher, ConnState::World);
    assert_eq!(sent[0], (C2sPath::World { selector: 3 }, AnyMessage::ClientUnitCommands(movement)));
    assert!(matches!(&sent[1], (C2sPath::World { selector: 11 }, AnyMessage::ChatSend(m)) if m.text.message_id == 1));

    // Not legal before the world: dropped with a warning, the session goes on.
    let mut early = Conn::new(Pipe::default(), ConnState::CharacterSelect);
    let frame = InnerFrame::from_message(&ClientUnitCommands::default()).unwrap();
    send_or_log(&mut early, frame).unwrap();
    assert!(early.stream_mut().output.is_empty());
}

#[test]
fn movement_control_is_acknowledged_with_its_token() {
    let (tx, rx) = mpsc::channel();
    let m = SetControlledUnit { token: 5, reset_commands: true, unit_id: 0x2000_0001 };
    let replies = realm_incoming(Incoming::Message(Box::new(AnyMessage::SetControlledUnit(m.clone()))), &tx);
    let f = replies[0].frame().unwrap();
    assert_eq!(AnyMessage::decode(f.opcode, f.payload).unwrap(), AnyMessage::ControlAck(ControlAck { token: 5 }));
    assert!(matches!(rx.try_recv().unwrap(), NetEvent::Log(_)));
    assert!(matches!(rx.try_recv().unwrap(), NetEvent::MovementControl(got) if got == m));
}

#[test]
fn transport_ping_pong() {
    let mut c = Conn::new(Pipe::default(), ConnState::World);
    // A server ping is answered at once, bare and clear.
    c.push(&frame_bytes(0x0000, &[7]).unwrap());
    assert!(c.poll().unwrap().is_none());
    assert_eq!(c.stream_mut().output, frame_bytes(0x0001, &[7]).unwrap());
    c.stream_mut().output.clear();

    // Our pings: slot 0, then nothing until it is answered.
    c.ping_if_due().unwrap();
    assert_eq!(c.stream_mut().output, frame_bytes(0x0000, &[0]).unwrap());
    c.stream_mut().output.clear();
    c.ping_if_due().unwrap();
    assert!(c.stream_mut().output.is_empty());
    let pong = server_frame(&FrameCipher::startup(), ConnState::World, &Pong { index: 0 });
    c.push(&pong);
    assert!(c.poll().unwrap().is_none());
    // One round trip of 0 ms or so, the other 19 slots still 0.
    assert!(c.latency_ms() < 5);
    // Answered, but the 500 ms interval still holds.
    c.ping_if_due().unwrap();
    assert!(c.stream_mut().output.is_empty());
    let _ = Ping { index: 0 };
}

#[test]
fn bare_realm_hello_and_unknown_opcodes_still_come_through() {
    let mut c = Conn::new(Pipe::default(), ConnState::RealmAuth);
    // The router wants the realm hello in 0x03DC; a bare one is taken anyway.
    c.push(&frame_bytes(0x0003, &openstar_protocol::wire::frame::encode_payload(&hello()).unwrap()).unwrap());
    assert!(matches!(c.next_message(), AnyMessage::ServerHello(_)));

    // A hello that ends after the hash (261 bits, not the spec's 389):
    // undecoded, but its build and hash still check.
    let mut w = openstar_protocol::wire::BitWriter::new();
    for (v, bits) in [(16042u64, 32), (1, 32), (21, 32), (0, 32), (0, 64), (0, 16), (3, 5), (0x0979_98A0, 32)] {
        w.put(v, bits);
    }
    c.push(&frame_bytes(0x0003, &w.into_bytes()).unwrap());
    match c.poll().unwrap() {
        Some(Incoming::Undecoded { opcode: 0x0003, payload, .. }) => {
            assert_eq!(hello_prefix(&payload), Some((16042, 0x0979_98A0)));
        }
        other => panic!("{other:?}"),
    }
    assert!(check_hello(16042, 1).is_err());
}

#[test]
fn character_list_with_an_unexpected_tail_still_lists_characters() {
    use openstar_protocol::wire::{BitWriter, Wire};
    let mut w = BitWriter::new();
    w.put(0, 64);
    w.put(1, 32);
    CharacterEntry { character_id: 3, name: "Short".into(), ..Default::default() }.encode(&mut w).unwrap();
    let payload = w.into_bytes();
    let error = openstar_protocol::wire::frame::decode_payload::<CharacterList>(&payload).unwrap_err();

    let (tx, rx) = mpsc::channel();
    realm_incoming(Incoming::Undecoded { opcode: 0x0117, payload, error }, &tx);
    let chars = rx.try_iter().find_map(|e| match e {
        NetEvent::Characters(c) => Some(c),
        _ => None,
    });
    assert_eq!(chars.unwrap()[0].name, "Short");
}

#[test]
fn default_targets_localhost() {
    let cfg = ServerConfig::default();
    assert_eq!(cfg.host, "localhost");
}

/// A login over an in-memory connection that already holds what the server says.
fn login_with(frames: &[Vec<u8>]) -> (anyhow::Result<Option<RealmRedirect>>, Vec<NetEvent>) {
    let mut c = Conn::new(Pipe::default(), ConnState::Login);
    c.push(&server_frame(&FrameCipher::startup(), ConnState::Login, &hello()));
    for f in frames {
        c.push(f);
    }
    let (tx, rx) = mpsc::channel();
    let (_ui, cmds) = mpsc::channel();
    let login = sts::StsLogin { user_id: None, game_token: [0; 16] };
    let out = run_login(c, "player@example.com", &login, &tx, &Commands::new(cmds));
    (out, rx.try_iter().collect())
}

#[test]
fn another_client_signing_in_ends_the_connection() {
    let (sign_in, mut sts_server) = sts::tests::signed_in();
    let (tx, _rx) = mpsc::channel();
    let (_ui, cmds) = mpsc::channel();
    let cmds = Commands::new(cmds);
    *cmds.sts.borrow_mut() = Some(sign_in);
    sts_server.write_all(&sts::tests::user_logout(2)).unwrap();
    let login = sts::StsLogin { user_id: None, game_token: [0; 16] };
    // The login server says nothing: only the STS connection can end this.
    let out = run_login(Conn::new(Pipe::default(), ConnState::Login), "player@example.com", &login, &tx, &cmds);
    assert_eq!(Failure::of(out.unwrap_err()).text_id, 0x62f75);
}

#[test]
fn a_login_ends_in_a_redirect_or_the_clients_words() {
    use openstar_protocol::wire::{LoginFailure, QueueFinished, RealmMessageGroup, RealmMessages};
    let startup = FrameCipher::startup();
    let redirect = RealmRedirect { port: 24000, realm_name: "Nexus".into(), ..Default::default() };
    let messages = RealmMessages { messages: vec![RealmMessageGroup { unknown_0: 0, messages: vec!["Hi".into()] }] };
    let (out, events) = login_with(&[
        server_frame(&startup, ConnState::Login, &messages),
        server_frame(&startup, ConnState::Login, &redirect),
        server_frame(&startup, ConnState::Login, &LoginFlag { flags: 1 }),
    ]);
    assert_eq!(out.unwrap(), Some(redirect));
    assert!(events.iter().any(|e| matches!(e, NetEvent::Message(m) if m.opcode() == 0x0763)));

    let refused = LoginFailure { code: 18, detail: 0, retry_seconds: 0.0 };
    let (out, _) = login_with(&[server_frame(&startup, ConnState::Login, &refused)]);
    assert_eq!(Failure::of(out.unwrap_err()).text_id, 0x7bec6);

    let (out, _) = login_with(&[frame_bytes(QueueFinished::OPCODE, &[]).unwrap()]);
    let failure = Failure::of(out.unwrap_err());
    assert_eq!((failure.text_id, failure.arg), (0x801b2, FailureArg::First(0x0715.to_string())));
}

#[test]
fn picking_another_realm_leaves_with_its_redirect() {
    use openstar_protocol::wire::{HostPort, RealmList, SelectRealm};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let cipher = FrameCipher::session(&SessionKey::from_guid(&session())).unwrap();
    let join = RealmJoinRedirect {
        session: Guid16 { data1: 9, ..session() },
        address: HostPort { ip: 0x7f00_0001, port: 24001 },
        realm_name: "Entity".into(),
        ..Default::default()
    };
    let server = {
        let (cipher, join) = (cipher.clone(), join.clone());
        thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            s.write_all(&server_frame(&FrameCipher::startup(), ConnState::RealmAuth, &hello())).unwrap();
            let mut buf = Vec::new();
            let mut state = ConnState::RealmAuth;
            let mut got = Vec::new();
            while got.last() != Some(&SelectRealm::OPCODE) {
                let mut chunk = [0u8; 4096];
                let n = s.read(&mut chunk).unwrap();
                assert!(n > 0, "closed after {got:x?}");
                buf.extend_from_slice(&chunk[..n]);
                loop {
                    let startup = FrameCipher::startup();
                    let c = if state == ConnState::RealmAuth { &startup } else { &cipher };
                    let Ok(Some(o)) = envelope::open_c2s(c, state, &buf) else { break };
                    let opcode = o.message().unwrap().opcode();
                    let used = o.consumed;
                    buf.drain(..used);
                    match opcode {
                        SessionAuth::OPCODE => state = ConnState::CharacterSelect,
                        RealmListRefreshRequest::OPCODE => {
                            state = ConnState::RealmSelect;
                            s.write_all(&server_frame(&cipher, state, &RealmList::default())).unwrap();
                        }
                        SelectRealm::OPCODE => s.write_all(&server_frame(&cipher, state, &join)).unwrap(),
                        _ => {}
                    }
                    if opcode > 2 {
                        got.push(opcode);
                    }
                }
            }
            got
        })
    };

    let cfg = ServerConfig { host: "127.0.0.1".into(), ..Default::default() };
    let (tx, rx) = mpsc::channel();
    let (ui, cmds) = mpsc::channel();
    ui.send(NetCommand::Send(frame_of(&RealmListRefreshRequest {}))).unwrap();
    ui.send(NetCommand::Send(frame_of(&SelectRealm { realm_id: 2 }))).unwrap();
    let target = RealmTarget { ip: 0, port, session: session() };
    let next = run_realm(&target, 42, "player@example.com", &cfg, &tx, &Commands::new(cmds)).unwrap();
    assert_eq!(next, Some(join));
    let got = server.join().unwrap();
    assert_eq!(got, [0x058F, 0x07E0, 0x07A4, 0x07DF]);
    let progress = |e: &NetEvent| matches!(e, NetEvent::Progress(Progress::RetrievingCharacters));
    assert!(rx.try_iter().any(|e| progress(&e)));
}

#[test]
fn a_logout_leaves_asking_for_the_characters_to_the_character_screen() {
    use openstar_protocol::wire::LeaveWorld;
    let (tx, rx) = mpsc::channel();
    let leave = AnyMessage::LeaveWorld(LeaveWorld { to_character_select: true, reason: 0 });
    // Asked for at once, the server's list has the time of the logout before.
    assert!(realm_incoming(Incoming::Message(Box::new(leave)), &tx).is_empty());
    assert!(rx.try_iter().any(|e| matches!(e, NetEvent::Message(m) if matches!(*m, AnyMessage::LeaveWorld(_)))));

    let mut c = Conn::new(Pipe::default(), ConnState::World);
    send_or_log(&mut c, frame_of(&CharacterListRequest {})).unwrap();
    assert_eq!(c.state, ConnState::CharacterSelect);
}
