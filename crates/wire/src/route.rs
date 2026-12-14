//! Router types: which opcode is legal in which connection state. The table is generated
//! ([`crate::generated::router::ROUTES`]).
//!
//! Connection states follow the client's handler objects (`_MACHINERY.md` section 4) and the corrected flow of
//! section 5 : the world is entered on the *same* realm connection after
//! 0x00AD, with no second hello. Carriers follow `_CIPHER.md` "Frame boundaries".

use crate::generated::router::ROUTES;
use crate::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConnState {
    /// Login server connection (client handler `FUN_1400370d0`).
    Login,
    /// Realm connection before SessionAuth (hello handled by `FUN_140038120` / `FUN_140046340`).
    RealmAuth,
    /// Realm list (`FUN_140045a70`).
    RealmSelect,
    /// Character screen (`FUN_140020ea0`).
    CharacterSelect,
    /// In world, same connection after 0x00AD (`FUN_1403ec6a0`).
    World,
    /// Released by the client (0x036A reason screen).
    Closed,
}

/// Where a message is handled. The BLUEPRINT's service and map scopes are not assigned in the schema yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    Session,
    /// The transport base ids 0-2 (`_TRANSPORT-PING.md`): handled by the connection itself before any handler, in
    /// every state, as bare clear frames.
    Transport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub opcode: u16,
    pub name: &'static str,
    pub direction: Direction,
    pub scope: Scope,
    /// The 0x038C selector the client's sender writes for this C2S world message (`senders-world.tsv`: 3 =
    /// `FUN_1403f4900`, gameplay; 11 = `FUN_1403f4740`, social).
    pub selector: Option<u8>,
    /// Connection states in which the receiving side accepts it.
    pub states: &'static [ConnState],
    /// Envelopes it travels in; empty: a top-level frame (the envelopes themselves, the transport base ids and
    /// 0x0003). C2S messages travel only in their carrier. For S2C messages this list is the schema's and is not
    /// what decides the envelope: that is the connection ([`crate::envelope::s2c_envelope`]: 0x0076 on the login
    /// connection, 0x03DC on a realm connection, its hello included), because the client chooses the cipher by the
    /// envelope id (`FUN_140014f10`) and reports an error for every bare frame but its login connection's 0x0003.
    pub carriers: &'static [u16],
    /// The state the connection moves to once it is handled, where the spec names the change.
    pub next_state: Option<ConnState>,
    /// The client registers a reader / writer for it (registry.tsv).
    pub client_reads: bool,
    pub client_writes: bool,
}

/// The route of `opcode`.
pub fn route(opcode: u16) -> Option<&'static Route> {
    ROUTES.binary_search_by_key(&opcode, |r| r.opcode).ok().map(|i| &ROUTES[i])
}

/// Whether `opcode` may arrive in `direction` while the connection is in `state`.
pub fn is_legal(opcode: u16, direction: Direction, state: ConnState) -> bool {
    route(opcode).is_some_and(|r| r.direction.allows(direction) && r.states.contains(&state))
}

/// Whether `opcode` is a transport base message (ping, pong, no-op).
pub fn is_transport(opcode: u16) -> bool {
    route(opcode).is_some_and(|r| r.scope == Scope::Transport)
}

/// Whether envelope `carrier` may carry message `inner`.
pub fn may_carry(carrier: u16, inner: u16) -> bool {
    route(inner).is_some_and(|r| r.carriers.contains(&carrier))
}
