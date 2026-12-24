//! Client-side views of the pregame messages the screens use.
//!
//! The generated structs keep the wire's `unknown_<offset>` names until the
//! spec names a field; these views give the fields the meaning the spec's
//! handler notes establish, so the rest of the client does not depend on the
//! offsets.

use openstar_wire::bits::BitReader;
use openstar_wire::{CharacterEntry, CharacterList, DecodeError, Visual16, Wire, WorldEntryPrepare};

/// One visual item slot of a character (`Visual16`, `spec/protocol/_STRUCTS.md`):
/// `FUN_1400201f0` copies the display id to the character entry by slot and
/// resolves the dye colour from the colour set or the packed dye word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemVisual {
    /// Equipment slot (7 bits).
    pub slot: u16,
    /// `ItemDisplay.tbl` id (15 bits).
    pub display_id: u32,
    /// `ItemColorSet.tbl` id (14 bits).
    pub colour_set_id: u32,
    /// Packed dye channels (32 bits).
    pub dye_data: u32,
}

impl From<&Visual16> for ItemVisual {
    fn from(v: &Visual16) -> Self {
        ItemVisual {
            slot: v.unknown_0.into(),
            display_id: v.unknown_4.into(),
            colour_set_id: v.unknown_8.into(),
            dye_data: v.unknown_c,
        }
    }
}

/// A character as the selection screen shows it: one `CharacterEntry` of
/// 0x0117 CharacterList with its fields named after the Lua `tChar` keys
/// `FUN_1400235d0` pushes (`spec/protocol/_STRUCTS.md` "CharacterEntry").
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterSummary {
    pub id: u64,
    pub name: String,
    /// `idGender`.
    pub sex: u8,
    /// `idRace`.
    pub race: u8,
    /// `idClass`.
    pub class: u8,
    /// `idFaction`.
    pub faction: u32,
    /// `nLevel`.
    pub level: u32,
    /// Base visuals (`visuals_a`).
    pub appearance: Vec<ItemVisual>,
    /// Equipment visuals (`visuals_b`).
    pub gear: Vec<ItemVisual>,
    /// `idWorld` (`World.tbl`).
    pub world_id: u32,
    /// `WorldZone.tbl` zone id.
    pub world_zone_id: u32,
    /// 14-bit location id at `+0x48`, meaning `[unproven]` in the spec.
    pub realm_id: u32,
    /// World position `(x, y, z)`.
    pub position: [f32; 3],
    /// The fourth and fifth floats; the spec infers yaw and pitch.
    pub yaw: f32,
    pub pitch: f32,
    /// `idPath`.
    pub path: u8,
    /// `bDisabled`.
    pub is_locked: bool,
    /// `bRequiresRename`.
    pub requires_rename: bool,
    /// The entry's 32 bits at `+0x6c` (client record `+0x2cc`): a bit for each of the slots 1 to 6 and 20 that shows its gear.
    pub gear_mask: u32,
    /// Customization `(label, value)` pairs.
    pub customization: Vec<(u32, u32)>,
    /// How the face's bones differ from its model's (`spec/rules/character-customization.md` §4.4).
    pub bones: Vec<f32>,
    /// `fLastLoggedOutDays`.
    pub last_logged_out_days: f32,
}

impl From<&CharacterEntry> for CharacterSummary {
    fn from(e: &CharacterEntry) -> Self {
        let [x, y, z, yaw, pitch] = e.unknown_4c;
        CharacterSummary {
            id: e.character_id,
            name: e.name.to_string_lossy(),
            sex: e.unknown_10,
            race: e.unknown_14,
            class: e.unknown_18,
            faction: e.unknown_1c,
            level: e.unknown_20,
            appearance: e.visuals_a.iter().map(ItemVisual::from).collect(),
            gear: e.visuals_b.iter().map(ItemVisual::from).collect(),
            world_id: e.unknown_40.into(),
            world_zone_id: e.unknown_44.into(),
            realm_id: e.unknown_48.into(),
            position: [x, y, z],
            yaw,
            pitch,
            path: e.unknown_60,
            is_locked: e.unknown_64,
            requires_rename: e.unknown_68,
            gear_mask: e.unknown_6c,
            customization: e.custom_labels.iter().copied().zip(e.custom_values.iter().copied()).collect(),
            bones: e.bones.iter().map(|&b| f32::from_bits(b)).collect(),
            last_logged_out_days: f32::from_bits(e.unknown_98),
        }
    }
}

/// The characters of a 0x0117 payload. The whole message is decoded when it
/// matches the spec; when only its tail does not (the fields after the
/// character entries), the entries are still returned and `complete` is false.
pub fn decode_character_list(payload: &[u8]) -> Result<(Vec<CharacterEntry>, bool), DecodeError> {
    match openstar_wire::frame::decode_payload::<CharacterList>(payload) {
        Ok(list) => Ok((list.characters, true)),
        Err(full) => {
            let mut r = BitReader::new(payload);
            let entries = (|| {
                r.read_bits(64)?;
                let n = r.read_count(32, CharacterEntry::MIN_BITS, "CharacterList.character_count")?;
                (0..n).map(|_| CharacterEntry::decode(&mut r)).collect::<Result<Vec<_>, _>>()
            })();
            entries.map(|e| (e, false)).map_err(|_| full)
        }
    }
}

/// 0x00AD WorldEntryPrepare: the `World.tbl` world to load and where the
/// player stands in it (`spec/protocol/0x00AD-WorldEntryPrepare.md`). The
/// client resolves the id through `DB\World.tbl` (see `docs/WORLD_LOADING.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChangeWorld {
    /// `World.tbl` row id.
    pub world_id: u32,
    pub position: [f32; 3],
    /// **PROVISIONAL**: the fourth float. The spec says neither handler reads
    /// floats 3 and 4; we take them as the facing until a handler is found
    /// that does.
    pub yaw: f32,
    pub pitch: f32,
}

impl From<&WorldEntryPrepare> for ChangeWorld {
    fn from(m: &WorldEntryPrepare) -> Self {
        let [x, y, z, yaw, pitch] = m.unknown_4;
        ChangeWorld { world_id: m.unknown_0.into(), position: [x, y, z], yaw, pitch }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_wire::bits::BitWriter;
    use openstar_wire::frame::{decode_payload, encode_payload};
    use openstar_wire::WString;

    fn entry() -> CharacterEntry {
        CharacterEntry {
            character_id: 777,
            name: WString::from("Aurora"),
            unknown_10: 1,
            unknown_14: 4,
            unknown_18: 3,
            unknown_1c: 167,
            unknown_20: 30,
            visuals_b: vec![Visual16 { unknown_0: 2, unknown_4: 1234, unknown_8: 5, unknown_c: 0xdead }],
            unknown_40: 426,
            unknown_44: 50,
            unknown_48: 1,
            unknown_4c: [1.0, 2.0, 3.0, 0.5, 0.0],
            unknown_60: 2,
            custom_labels: vec![1, 2],
            custom_values: vec![10, 20],
            bones: vec![0.25f32.to_bits()],
            unknown_98: 1.5f32.to_bits(),
            ..Default::default()
        }
    }

    #[test]
    fn character_list_view() {
        let list = CharacterList { characters: vec![entry()], ..Default::default() };
        let bytes = encode_payload(&list).unwrap();
        let (entries, complete) = decode_character_list(&bytes).unwrap();
        assert!(complete);
        let c = CharacterSummary::from(&entries[0]);
        assert_eq!((c.id, c.name.as_str(), c.sex, c.race, c.class), (777, "Aurora", 1, 4, 3));
        assert_eq!((c.faction, c.level, c.world_id, c.world_zone_id), (167, 30, 426, 50));
        assert_eq!(c.position, [1.0, 2.0, 3.0]);
        assert_eq!(c.yaw, 0.5);
        assert_eq!(c.gear, vec![ItemVisual { slot: 2, display_id: 1234, colour_set_id: 5, dye_data: 0xdead }]);
        assert_eq!(c.customization, vec![(1, 10), (2, 20)]);
        assert_eq!(c.bones, vec![0.25]);
        assert_eq!(c.last_logged_out_days, 1.5);
    }

    #[test]
    fn character_list_without_the_specified_tail_still_yields_entries() {
        // server time, one entry, and nothing after it.
        let mut w = BitWriter::new();
        w.put(5, 64);
        w.put(1, 32);
        entry().encode(&mut w).unwrap();
        let bytes = w.into_bytes();
        assert!(decode_payload::<CharacterList>(&bytes).is_err());
        let (entries, complete) = decode_character_list(&bytes).unwrap();
        assert!(!complete);
        assert_eq!(entries, vec![entry()]);
    }

    #[test]
    fn world_entry_view() {
        // Hand-packed: 15-bit world id 51, then the f32s straight on from bit 15.
        let mut w = BitWriter::new();
        w.put(51, 15);
        for v in [-3830.5f32, -886.25, -5370.0, 1.5, 0.0] {
            w.put(v.to_bits() as u64, 32);
        }
        let bytes = w.into_bytes();
        assert_eq!(bytes.len(), 22); // 175 bits
        let m: WorldEntryPrepare = decode_payload(&bytes).unwrap();
        let cw = ChangeWorld::from(&m);
        assert_eq!(cw.world_id, 51);
        assert_eq!(cw.position, [-3830.5, -886.25, -5370.0]);
        assert_eq!(cw.yaw, 1.5);
        assert!(decode_payload::<WorldEntryPrepare>(&bytes[..21]).is_err());
    }
}
