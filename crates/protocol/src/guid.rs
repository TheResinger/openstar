//! GUIDs on the login path.
//!
//! STS hands out the user id (`LoginFinish` `UserId`) and the game token
//! (`RequestGameToken` `Token`) as GUID text; the client parses both with
//! `UuidFromStringA` and sends them as `guid_a` / `guid_b` of 0x0592
//! LoginRequest (`spec/protocol/_STS.md`, `spec/protocol/0x0592-LoginRequest.md`).
//! On the wire a `Guid16` is Data1 (32 bits), Data2 (16), Data3 (16), then the
//! eight Data4 bytes (`_STRUCTS.md`), which is the GUID's memory order.

use openstar_wire::Guid16;

/// Convert GUID text (`"e88d09e6-eced-85e4-d577-13cb1b2ea955"`) to its 16
/// bytes in memory order, as `UuidFromStringA` lays it out: the first three
/// groups little-endian, the last two as written.
pub fn game_token_from_guid(guid: &str) -> Option<[u8; 16]> {
    let groups: Vec<&str> = guid.trim().split('-').collect();
    if groups.len() != 5 {
        return None;
    }
    let expect = [8, 4, 4, 4, 12];
    let mut bytes: Vec<u8> = Vec::with_capacity(16);
    for (i, g) in groups.iter().enumerate() {
        if g.len() != expect[i] {
            return None;
        }
        let mut group_bytes = hex_to_bytes(g)?;
        if i < 3 {
            group_bytes.reverse(); // little-endian for the first three groups
        }
        bytes.extend_from_slice(&group_bytes);
    }
    bytes.try_into().ok()
}

/// The wire `Guid16` of 16 bytes in memory order.
pub fn guid16_from_bytes(b: &[u8; 16]) -> Guid16 {
    let mut data4 = [0u8; 8];
    data4.copy_from_slice(&b[8..]);
    Guid16 {
        data1: u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        data2: u16::from_le_bytes([b[4], b[5]]),
        data3: u16::from_le_bytes([b[6], b[7]]),
        data4,
    }
}

fn hex_to_bytes(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_wire::{BitWriter, SessionKey, Wire};

    #[test]
    fn guid_text_to_memory_order() {
        let t = game_token_from_guid("00112233-4455-6677-8899-aabbccddeeff").unwrap();
        assert_eq!(
            t,
            [
                0x33, 0x22, 0x11, 0x00, // group 1 reversed
                0x55, 0x44, // group 2 reversed
                0x77, 0x66, // group 3 reversed
                0x88, 0x99, // group 4 as-is
                0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, // group 5 as-is
            ]
        );
    }

    #[test]
    fn guid_rejects_malformed() {
        assert!(game_token_from_guid("not-a-guid").is_none());
        assert!(game_token_from_guid("00112233-4455-6677-8899-aabbccddee").is_none());
    }

    #[test]
    fn guid16_puts_memory_order_on_the_wire() {
        let bytes = game_token_from_guid("00112233-4455-6677-8899-aabbccddeeff").unwrap();
        let g = guid16_from_bytes(&bytes);
        assert_eq!(g.data1, 0x0011_2233);
        let mut w = BitWriter::new();
        g.encode(&mut w).unwrap();
        assert_eq!(w.into_bytes(), bytes);
        // And the session key the cipher hashes is the same byte order.
        assert_eq!(SessionKey::from_guid(&g).0, bytes);
    }
}
