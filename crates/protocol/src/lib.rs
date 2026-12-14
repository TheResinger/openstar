//! Openstar's message layer over the generated wire codec.
//!
//! The codec itself (frames, the LSB-first bit stream, the envelopes, the
//! connection cipher, connection-state routing and a struct for every
//! specified message) is [`openstar_wire`], generated from `spec/protocol`
//! and re-exported here as [`wire`]. See `spec/protocol/_MACHINERY.md`
//! (framing, envelopes, states) and `spec/protocol/_CIPHER.md` (cipher and
//! rekey).
//!
//! What this crate adds on top:
//!
//! - [`pregame`]: the views the client works with for the character list
//!   (`0x0117`) and world entry (`0x00AD`), whose wire fields are still mostly
//!   `unknown_*` in the spec;
//! - [`commands`]: entity-command and chat helpers for building and reading
//!   `0x0637` / `0x0638` / `0x01C3` / `0x01C8`;
//! - [`guid`]: GUID text to the `Guid16` the login request carries;
//! - the STS sign-in crypto, [`srp6`] and [`rc4`] (`spec/protocol/_STS.md`),
//!   which is a separate text protocol the wire codec does not cover.
//!
//! No I/O: the connections live in `openstar-net`.

pub use openstar_wire as wire;

pub mod commands;
pub mod guid;
pub mod pregame;
pub mod rc4;
pub mod srp6;

pub use guid::{game_token_from_guid, guid16_from_bytes};
pub use pregame::{CharacterSummary, ChangeWorld, ItemVisual};
pub use rc4::Rc4;
pub use srp6::{respond as srp6_respond, Srp6Response};
