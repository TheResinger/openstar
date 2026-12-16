// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

//! Generated message and structure codecs (from the specs in spec/protocol/).
//! `ext_*` and the lists in `any` and `router` come from `tools/gen_wire.py`.

pub mod any;
pub mod ext_messages;
pub mod ext_structs;
pub mod messages;
pub mod router;
pub mod structs;

#[cfg(test)]
mod arb;
#[cfg(test)]
mod ext_arb;
#[cfg(test)]
mod ext_tests;
#[cfg(test)]
mod tests;
