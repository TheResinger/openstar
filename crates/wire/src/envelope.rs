//! The embedded frames the envelope messages carry (0x0244, 0x025C, 0x038C, 0x0076, 0x03DC) and the complete
//! on-wire sequences for each connection state (spec `protocol/_CIPHER.md` "Frame boundaries", `_MACHINERY.md`
//! section 3).
//!
//! An envelope's payload is: byte-align (`FUN_1403365e0` / the reader clearing its partial-byte cursor), then a
//! complete inner frame copied verbatim, its own u32 size word first; the copy is exactly `size` bytes. Bytes 4.. of
//! the inner frame may be ciphertext, so [`InnerFrame`] holds bytes, and [`InnerFrame::frame`] only reads the header
//! once the caller has opened it.
//!
//! What is encrypted (each with **one** transform of the connection's [`FrameCipher`], from byte 4 to the end):
//!
//! | sequence | clear | encrypted |
//! |---|---|---|
//! | C2S pregame `0x0244{m}` | outer 0x0244 header, `m`'s size word | `m`'s id and payload |
//! | C2S character creation `0x0244{0x025C{0x025B}}` | outer header, 0x025C size | 0x025C id and payload, including the whole 0x025B frame |
//! | C2S world `0x0244{0x038C{m}}` | outer header, 0x038C size | 0x038C id, 5-bit selector, padding, the whole `m` frame |
//! | S2C wrapped `0x0076{m}` (login connection) / `0x03DC{m}` (realm connection) | outer header, `m`'s size word | `m`'s id and payload |
//! | S2C bare `m` (transport base ids; 0x0003 on the login connection) | everything | nothing |
//!
//! The 0x038C selector names the server-side service (`_MACHINERY.md` section 6): 3 = gameplay (`FUN_1403f4900`),
//! 11 = social (`FUN_1403f4740`, `FUN_140016010`), 19 = friends / account (`FUN_1400161d0`); the client writes no other
//! value. [`world_selector`] gives each known message's selector from its route (`senders-world.tsv`); on open, a
//! selector outside {3, 11, 19}, or a known message under a selector other than its own, is refused.
//!
//! Transport base ids 0-2 (Ping, Pong, NoOp; `_TRANSPORT-PING.md`) are bare clear frames in both directions and in
//! every state: [`open_c2s`] returns them with [`C2sPath::Transport`], [`seal_s2c`] sends them bare.
//!
//! Which S2C envelope: the client's receive entry `FUN_140014f10` opens a 0x0076 with the cipher of its login
//! connection (kind 0, app+0x1720) and a 0x03DC with the cipher of its realm connection (kind 1, app+0x1728), whatever
//! connection the frame came in on. It takes a bare 0x0003 only from the login connection, and reports an error for
//! every other bare id (the transport base ids never reach it). So the envelope is the connection's
//! ([`s2c_envelope`]), and a realm connection's hello is `0x03DC{0x0003}` under the startup seed. Observed
//! 2026-11-16 with an unmodified client: a bare hello on the realm connection is never answered; the wrapped one is
//! answered with 0x058F, and the character screen then works over 0x03DC.
//!
//! Routing: a message the router knows must be legal in the direction and state, and travel in the carrier it
//! arrived in. An opcode the router does not know yet passes through structurally (the state picks its carrier), and
//! [`Opened::message`] then reports `UnknownOpcode`.
//!
//! Rekey: the realm connection uses [`FrameCipher::startup`] up to and including 0x058F; the client switches to
//! [`FrameCipher::session`] immediately after sending it, so the server switches once it has opened 0x058F
//! ([`crate::cipher::SessionKey::from_session_auth`]). The login connection keeps the startup cipher.

use crate::bits::{BitReader, BitWriter};
use crate::cipher::{open_frame, seal_frame, FrameCipher};
use crate::error::{DecodeError, EncodeError, WireError};
use crate::frame::{self, decode_payload, encode_frame, parse_frame, FrameRef, FRAME_HEADER_LEN, MAX_FRAME_LEN};
use crate::generated::messages::{
    EncryptedEnvelope, InboundPregameEnvelope, InboundWorldEnvelope, PlainEnvelope, WorldEnvelope,
};
use crate::route::{self, ConnState};
use crate::{AnyMessage, Direction, Message};

/// C2S outer envelope (`0x0244`), always clear.
pub const C2S_OUTER: u16 = EncryptedEnvelope::OPCODE;
/// C2S character-creation envelope (`0x025C`).
pub const C2S_CHARACTER_CREATE: u16 = PlainEnvelope::OPCODE;
/// C2S world envelope (`0x038C`).
pub const C2S_WORLD: u16 = WorldEnvelope::OPCODE;
/// S2C pregame envelope (`0x0076`).
pub const S2C_PREGAME: u16 = InboundPregameEnvelope::OPCODE;
/// S2C world envelope (`0x03DC`).
pub const S2C_WORLD: u16 = InboundWorldEnvelope::OPCODE;
const ENVELOPES: [u16; 5] = [C2S_OUTER, C2S_CHARACTER_CREATE, C2S_WORLD, S2C_PREGAME, S2C_WORLD];

/// 0x038C selector written by `FUN_1403f4740` (social: chat channels, friends, guild, group).
pub const SELECTOR_WORLD_SEND: u8 = 11;
/// 0x038C selector written by `FUN_1403f4900` (gameplay: movement, casts, target, world entry, logout).
pub const SELECTOR_TARGET_SEND: u8 = 3;
/// 0x038C selector written by `FUN_1400161d0` (friends / account-level calls); no per-opcode list in the spec.
pub const SELECTOR_ACCOUNT: u8 = 19;
/// Every selector the client writes.
pub const SELECTORS: [u8; 3] = [SELECTOR_TARGET_SEND, SELECTOR_WORLD_SEND, SELECTOR_ACCOUNT];

/// The 0x038C selector the client writes for `opcode`: the route's (from `senders-world.tsv`), or 11 for a message
/// the router does not know.
pub fn world_selector(opcode: u16) -> u8 {
    if matches!(opcode, 0x012B | 0x056F | 0x0571) {
        return SELECTOR_TARGET_SEND;
    }
    route::route(opcode).and_then(|r| r.selector).unwrap_or(SELECTOR_WORLD_SEND)
}

/// A complete inner frame (size word, id, payload), possibly encrypted from byte 4.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InnerFrame(pub Vec<u8>);

impl InnerFrame {
    /// Frame `msg` (plaintext).
    pub fn from_message<M: Message>(msg: &M) -> Result<Self, EncodeError> {
        Ok(Self(frame::encode_frame(msg)?))
    }

    /// Encrypt bytes 4.. in place.
    pub fn seal(&mut self, cipher: &FrameCipher) {
        seal_frame(cipher, &mut self.0);
    }

    /// Decrypt bytes 4.. in place.
    pub fn open(&mut self, cipher: &FrameCipher) {
        open_frame(cipher, &mut self.0);
    }

    /// The (plaintext) inner frame's header and payload.
    pub fn frame(&self) -> Result<FrameRef<'_>, DecodeError> {
        match frame::parse_frame(&self.0)? {
            Some(f) if f.len == self.0.len() => Ok(f),
            _ => Err(DecodeError::BadFrameSize { size: self.size_word() }),
        }
    }

    /// The (plaintext) inner frame's id.
    pub fn opcode(&self) -> Result<u16, DecodeError> {
        Ok(self.frame()?.opcode)
    }

    fn size_word(&self) -> u32 {
        self.0.get(..4).map_or(0, |b| u32::from_le_bytes(b.try_into().expect("4 bytes")))
    }

    pub(crate) fn encode(&self, w: &mut BitWriter, field: &'static str) -> Result<(), EncodeError> {
        let size = self.size_word();
        if self.0.len() < FRAME_HEADER_LEN || size as usize != self.0.len() || self.0.len() > MAX_FRAME_LEN {
            return Err(EncodeError::BadInnerFrame { field, len: self.0.len(), size });
        }
        w.write_bytes_aligned(&self.0);
        Ok(())
    }

    /// Size word 0 (the 0x03DC reader's null branch) is refused: the receive handler dereferences the frame, so it
    /// is not a usable envelope (spec 0x03DC).
    pub(crate) fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        r.align();
        let rest = r.peek_aligned();
        if rest.len() < 4 {
            return Err(DecodeError::UnexpectedEnd { bit: r.bit_pos(), needed: (4 - rest.len()) * 8 });
        }
        let size = u32::from_le_bytes(rest[..4].try_into().expect("4 bytes"));
        if !(FRAME_HEADER_LEN..=MAX_FRAME_LEN).contains(&(size as usize)) {
            return Err(DecodeError::BadFrameSize { size });
        }
        Ok(Self(r.read_bytes(size as usize)?))
    }
}

/// How a C2S application message travelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum C2sPath {
    /// `0x0244{m}`.
    Pregame,
    /// `0x0244{0x025C{m}}`.
    CharacterCreate,
    /// `0x0244{0x038C{m}}` with the 0x038C selector.
    World { selector: u8 },
    /// A bare, clear transport base frame (ids 0-2), legal in every state.
    Transport,
}

/// How an S2C application message travelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum S2cPath {
    /// A top-level frame, clear.
    Bare,
    /// `0x0076{m}`.
    Pregame,
    /// `0x03DC{m}`.
    World,
}

/// One opened on-wire sequence: the plaintext application frame, how it travelled, and how many bytes of the
/// receive buffer it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened<P> {
    pub path: P,
    pub frame: InnerFrame,
    pub consumed: usize,
}

impl<P> Opened<P> {
    pub fn opcode(&self) -> u16 {
        u16::from_le_bytes([self.frame.0[4], self.frame.0[5]])
    }

    pub fn payload(&self) -> &[u8] {
        &self.frame.0[FRAME_HEADER_LEN..]
    }

    /// Decode the application message.
    pub fn message(&self) -> Result<AnyMessage, DecodeError> {
        AnyMessage::decode(self.opcode(), self.payload())
    }
}

fn check_legal(opcode: u16, direction: Direction, state: ConnState) -> Result<(), WireError> {
    match route::route(opcode) {
        Some(_) if !route::is_legal(opcode, direction, state) => Err(WireError::NotLegal { opcode, direction, state }),
        _ => Ok(()),
    }
}

/// Known messages must name `carrier` (0 = bare: no carriers).
fn check_carrier(carrier: u16, inner: u16) -> Result<(), WireError> {
    match route::route(inner) {
        Some(r) if (carrier == 0 && !r.carriers.is_empty()) || (carrier != 0 && !r.carriers.contains(&carrier)) => {
            Err(WireError::WrongCarrier { carrier, inner })
        }
        _ => Ok(()),
    }
}

fn check_application(inner: &InnerFrame) -> Result<u16, WireError> {
    let op = inner.opcode()?;
    if ENVELOPES.contains(&op) {
        return Err(WireError::UnexpectedEnvelope { opcode: op });
    }
    Ok(op)
}

fn c2s_path_for(op: u16, state: ConnState) -> C2sPath {
    if route::is_transport(op) {
        return C2sPath::Transport;
    }
    if op == crate::KeyBindingSetData::OPCODE && state == ConnState::World {
        return C2sPath::World { selector: world_selector(op) };
    }
    let carriers = route::route(op).map(|r| r.carriers);
    match carriers {
        Some(c) if c.contains(&C2S_CHARACTER_CREATE) => C2sPath::CharacterCreate,
        Some(c) if c.contains(&C2S_WORLD) => C2sPath::World { selector: world_selector(op) },
        Some(_) => C2sPath::Pregame,
        None if state == ConnState::World => C2sPath::World { selector: world_selector(op) },
        None => C2sPath::Pregame,
    }
}

/// Seal a C2S message as the client sends it in `state` (see the module table). A transport base message is sent
/// bare and clear.
pub fn seal_c2s<M: Message>(cipher: &FrameCipher, state: ConnState, msg: &M) -> Result<Vec<u8>, WireError> {
    seal_c2s_frame(cipher, state, InnerFrame::from_message(msg)?)
}

/// [`seal_c2s`] for an already framed (plaintext) application message.
pub fn seal_c2s_frame(cipher: &FrameCipher, state: ConnState, app: InnerFrame) -> Result<Vec<u8>, WireError> {
    let op = check_application(&app)?;
    // The route lists 0x056F as the server's, but the client also sends it in world (spec 0x056F, `FUN_1404db030`).
    if op != crate::KeyBindingSetData::OPCODE || state != ConnState::World {
        check_legal(op, Direction::C2s, state)?;
    }
    let mut mid = match c2s_path_for(op, state) {
        C2sPath::Transport => return Ok(app.0),
        C2sPath::Pregame => app,
        C2sPath::CharacterCreate => {
            check_legal(C2S_CHARACTER_CREATE, Direction::C2s, state)?;
            InnerFrame::from_message(&PlainEnvelope { frame: app })?
        }
        C2sPath::World { selector } => {
            check_legal(C2S_WORLD, Direction::C2s, state)?;
            InnerFrame::from_message(&WorldEnvelope { unknown_0: selector, frame: app })?
        }
    };
    check_legal(C2S_OUTER, Direction::C2s, state)?;
    mid.seal(cipher);
    Ok(encode_frame(&EncryptedEnvelope { frame: mid })?)
}

/// Open one C2S sequence from the start of `buf` (a receive buffer). `Ok(None)`: more bytes are needed.
pub fn open_c2s(cipher: &FrameCipher, state: ConnState, buf: &[u8]) -> Result<Option<Opened<C2sPath>>, WireError> {
    let Some(outer) = parse_frame(buf)? else { return Ok(None) };
    if route::is_transport(outer.opcode) {
        check_legal(outer.opcode, Direction::C2s, state)?;
        return Ok(Some(Opened { path: C2sPath::Transport, frame: InnerFrame(buf[..outer.len].to_vec()), consumed: outer.len }));
    }
    if outer.opcode != C2S_OUTER {
        return Err(WireError::UnexpectedEnvelope { opcode: outer.opcode });
    }
    check_legal(C2S_OUTER, Direction::C2s, state)?;
    let mut mid = decode_payload::<EncryptedEnvelope>(outer.payload)?.frame;
    mid.open(cipher);
    let mid_op = mid.opcode()?;
    let (path, app) = match mid_op {
        C2S_CHARACTER_CREATE => {
            check_legal(mid_op, Direction::C2s, state)?;
            (C2sPath::CharacterCreate, decode_payload::<PlainEnvelope>(mid.frame()?.payload)?.frame)
        }
        C2S_WORLD => {
            check_legal(mid_op, Direction::C2s, state)?;
            let w = decode_payload::<WorldEnvelope>(mid.frame()?.payload)?;
            (C2sPath::World { selector: w.unknown_0 }, w.frame)
        }
        _ => (C2sPath::Pregame, mid),
    };
    let op = check_application(&app)?;
    if route::is_transport(op) {
        return Err(WireError::UnexpectedEnvelope { opcode: op });
    }
    if let C2sPath::World { selector } = path {
        let own = route::route(op).and_then(|r| r.selector);
        if !SELECTORS.contains(&selector) || own.is_some_and(|s| s != selector) {
            return Err(WireError::WrongSelector { opcode: op, selector });
        }
    }
    let carrier = match path {
        C2sPath::Pregame | C2sPath::Transport => C2S_OUTER,
        C2sPath::CharacterCreate => C2S_CHARACTER_CREATE,
        C2sPath::World { .. } => C2S_WORLD,
    };
    // An id the router knows only as S2C but the client also writes (client_writes), sent in the world envelope:
    // the client's own send of a server message (0x056F key bindings when the player changes them, spec
    // 0x056F-KeyBindingSetData.md: C2S through 0x038C selector 3). The consuming service verifies the body.
    let client_sent_s2c = matches!(path, C2sPath::World { .. })
        && route::route(op).is_some_and(|r| r.direction == Direction::S2c && r.client_writes);
    if client_sent_s2c {
        return Ok(Some(Opened { path, frame: app, consumed: outer.len }));
    }
    match route::route(op) {
        Some(_) => check_carrier(carrier, op)?,
        // An opcode the router does not know yet: world sends always go through 0x038C, pregame ones directly in
        // 0x0244 (0x025C carries only 0x025B).
        None => {
            let expect = if state == ConnState::World { C2S_WORLD } else { C2S_OUTER };
            if carrier != expect {
                return Err(WireError::WrongCarrier { carrier, inner: op });
            }
        }
    }
    check_legal(op, Direction::C2s, state)?;
    Ok(Some(Opened { path, frame: app, consumed: outer.len }))
}

/// The envelope every S2C message of a connection in `state` travels in. The client picks the cipher by the
/// envelope's id, not by the connection the frame arrived on (`FUN_140014f10`): it opens a 0x0076 with the cipher of
/// its login connection (the connection created with kind 0, app+0x1720) and a 0x03DC with the cipher of its realm
/// connection (kind 1, app+0x1728: created by the 0x03DB handler `FUN_140037f30`, which also installs the startup
/// seed on it before anything is received). So a realm connection sends 0x03DC from its first frame to its last,
/// on the realm list and the character screen as much as in the world.
pub fn s2c_envelope(state: ConnState) -> u16 {
    if state == ConnState::Login { S2C_PREGAME } else { S2C_WORLD }
}

/// 0x0003 ServerHello.
const HELLO: u16 = crate::generated::messages::ServerHello::OPCODE;

fn s2c_carrier_for(op: u16, state: ConnState) -> Option<u16> {
    match route::route(op) {
        // The transport base ids are bare everywhere. The hello is bare on the login connection only: the client
        // takes a bare 0x0003 from its login connection and from no other (`FUN_140014f10`, the id-3 branch compares
        // the connection id with app+0x1720's and reports an error otherwise), so a realm connection's hello is
        // 0x03DC{0x0003}, sealed with the startup seed the client has already installed there.
        Some(r) if r.carriers.is_empty() && !(op == HELLO && state != ConnState::Login) => None,
        _ => Some(s2c_envelope(state)),
    }
}

/// Seal an S2C message for `state`: in the connection's envelope ([`s2c_envelope`]) with its id and payload
/// encrypted, or bare and clear (the transport base ids, and 0x0003 on the login connection).
pub fn seal_s2c<M: Message>(cipher: &FrameCipher, state: ConnState, msg: &M) -> Result<Vec<u8>, WireError> {
    seal_s2c_frame(cipher, state, InnerFrame::from_message(msg)?)
}

/// [`seal_s2c`] for an already framed (plaintext) application message.
pub fn seal_s2c_frame(cipher: &FrameCipher, state: ConnState, mut app: InnerFrame) -> Result<Vec<u8>, WireError> {
    let op = check_application(&app)?;
    check_legal(op, Direction::S2c, state)?;
    let Some(carrier) = s2c_carrier_for(op, state) else { return Ok(app.0) };
    app.seal(cipher);
    Ok(if carrier == S2C_WORLD {
        encode_frame(&InboundWorldEnvelope { frame: app })?
    } else {
        encode_frame(&InboundPregameEnvelope { frame: app })?
    })
}

/// Send an S2C message as a bare, clear frame (the client's bare receive path).
pub fn seal_s2c_bare<M: Message>(state: ConnState, msg: &M) -> Result<Vec<u8>, WireError> {
    check_legal(M::OPCODE, Direction::S2c, state)?;
    let app = InnerFrame::from_message(msg)?;
    check_application(&app)?;
    Ok(app.0)
}

/// Open one S2C sequence from the start of `buf` as the client does: the connection's envelope ([`s2c_envelope`],
/// inner frame decrypted from byte 4), or a bare frame where the client takes one (a transport base id; 0x0003 on
/// the login connection). `Ok(None)`: more bytes are needed.
pub fn open_s2c(cipher: &FrameCipher, state: ConnState, buf: &[u8]) -> Result<Option<Opened<S2cPath>>, WireError> {
    let Some(outer) = parse_frame(buf)? else { return Ok(None) };
    let (path, app) = match outer.opcode {
        S2C_PREGAME | S2C_WORLD => {
            if outer.opcode != s2c_envelope(state) {
                return Err(WireError::NotLegal { opcode: outer.opcode, direction: Direction::S2c, state });
            }
            let mut f = if outer.opcode == S2C_WORLD {
                decode_payload::<InboundWorldEnvelope>(outer.payload)?.frame
            } else {
                decode_payload::<InboundPregameEnvelope>(outer.payload)?.frame
            };
            f.open(cipher);
            let p = if outer.opcode == S2C_WORLD { S2cPath::World } else { S2cPath::Pregame };
            (p, f)
        }
        _ => (S2cPath::Bare, InnerFrame(buf[..outer.len].to_vec())),
    };
    let op = check_application(&app)?;
    // The client reports an error for every bare frame but a transport base id and its login connection's hello
    // (`FUN_140014f10`), and for no wrapped one: a wrapped message only has to be in its connection's envelope.
    let bare_ok = s2c_carrier_for(op, state).is_none();
    if (path == S2cPath::Bare) != bare_ok {
        let carrier = if path == S2cPath::Bare { 0 } else { outer.opcode };
        return Err(WireError::WrongCarrier { carrier, inner: op });
    }
    check_legal(op, Direction::S2c, state)?;
    Ok(Some(Opened { path, frame: app, consumed: outer.len }))
}
