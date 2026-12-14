// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

#![allow(unused_imports)]

use crate::bits::{BitReader, BitWriter};
use crate::error::{DecodeError, EncodeError};
use crate::wstring::{FixedWString, WString};
use crate::Wire;
use crate::envelope::InnerFrame;
use crate::half::F16;
use crate::{Direction, Message};
use super::structs::*;

/// 0x0000 Ping (BOTH).
///
/// Spec: `spec/protocol/_TRANSPORT-PING.md` (status derived).
///
/// Client functions: read `LAB_14007b1d0`; write `FUN_140330000`; registered_by `FUN_140333850`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ping {
    /// sender's sample slot, 0..19 from the client. The receiver echoes it
    /// Wire: 8 bits.
    pub index: u8,
}

impl Wire for Ping {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.index as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_index = r.read_bits(8)? as u8;
        Ok(Self { index: f_index })
    }
}

impl Message for Ping {
    const OPCODE: u16 = 0x0000;
    const NAME: &'static str = "Ping";
    const DIRECTION: Direction = Direction::Both;
}

/// 0x0001 Pong (BOTH).
///
/// Spec: `spec/protocol/_TRANSPORT-PING.md` (status derived).
///
/// Client functions: read `LAB_14007b1d0`; write `FUN_140330000`; registered_by `FUN_140333850`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pong {
    /// the `index` of the Ping being answered. The client ignores values >= 20
    /// Wire: 8 bits.
    pub index: u8,
}

impl Wire for Pong {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.index as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_index = r.read_bits(8)? as u8;
        Ok(Self { index: f_index })
    }
}

impl Message for Pong {
    const OPCODE: u16 = 0x0001;
    const NAME: &'static str = "Pong";
    const DIRECTION: Direction = Direction::Both;
}

/// 0x0002 NoOp (BOTH).
///
/// Spec: `spec/protocol/_TRANSPORT-PING.md` (status derived).
///
/// Client functions: read `LAB_14007d8e0`; write `FUN_140001ba0`; registered_by `FUN_140333850`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NoOp {
}

impl Wire for NoOp {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for NoOp {
    const OPCODE: u16 = 0x0002;
    const NAME: &'static str = "NoOp";
    const DIRECTION: Direction = Direction::Both;
}

/// 0x0003 ServerHello (S2C).
///
/// Spec: `spec/protocol/0x0003-ServerHello.md` (status derived).
///
/// Client functions: read `FUN_1400a9140`; write `FUN_1400a8e10`; handlers `FUN_140037b70 (login), FUN_140038120 (realm, from login), FUN_140046340 (realm, from realm select)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerHello {
    /// client build; FUN_140037b70 requires 0x3EAA (16042) and logs "Client(%d) Auth(%d) versions do not match" otherwise
    /// Wire: 32 bits.
    pub build: u32,
    /// FUN_140038120 stores this (msg+4) as the current realm id (DAT_140c635f0+0x1680) when the hello comes from a realm server
    /// Wire: 32 bits.
    pub realm_id: u32,
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// Wire: 32 bits.
    pub unknown_c: u32,
    /// Wire: 64 bits.
    pub unknown_10: u64,
    /// Wire: 16 bits.
    pub unknown_18: u16,
    /// Wire: 5 bits.
    pub unknown_1c: u8,
    /// FUN_140037b70 requires 0x097998A0 and logs "Client(0x%8X) Auth(0x%8X) messages do not match" otherwise; the client's constant for its registered message set
    /// Wire: 32 bits.
    pub message_table_hash: u32,
    /// Wire: 32 bits.
    pub unknown_24: u32,
    /// Wire: 64 bits.
    pub unknown_28: u64,
    /// Wire: 32 bits.
    pub unknown_30: u32,
}

impl Wire for ServerHello {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 64 + 16 + 5 + 32 + 32 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.build as u64, 32);
        w.put(self.realm_id as u64, 32);
        w.put(self.unknown_8 as u64, 32);
        w.put(self.unknown_c as u64, 32);
        w.put(self.unknown_10 as u64, 64);
        w.put(self.unknown_18 as u64, 16);
        w.write_uint(self.unknown_1c as u64, 5, "ServerHello.unknown_1c")?;
        w.put(self.message_table_hash as u64, 32);
        w.put(self.unknown_24 as u64, 32);
        w.put(self.unknown_28 as u64, 64);
        w.put(self.unknown_30 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_build = r.read_bits(32)? as u32;
        let f_realm_id = r.read_bits(32)? as u32;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_unknown_c = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(64)? as u64;
        let f_unknown_18 = r.read_bits(16)? as u16;
        let f_unknown_1c = r.read_bits(5)? as u8;
        let f_message_table_hash = r.read_bits(32)? as u32;
        let f_unknown_24 = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(64)? as u64;
        let f_unknown_30 = r.read_bits(32)? as u32;
        Ok(Self { build: f_build, realm_id: f_realm_id, unknown_8: f_unknown_8, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, message_table_hash: f_message_table_hash, unknown_24: f_unknown_24, unknown_28: f_unknown_28, unknown_30: f_unknown_30 })
    }
}

impl Message for ServerHello {
    const OPCODE: u16 = 0x0003;
    const NAME: &'static str = "ServerHello";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0036 MaxCharacterLevelAchieved (S2C).
///
/// Spec: `spec/protocol/0x0036-MaxCharacterLevelAchieved.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_140020ea0 stores it at +0x16c and fires MaxCharacterLevelAchieved`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaxCharacterLevelAchieved {
    /// Wire: 32 bits.
    pub level: u32,
}

impl Wire for MaxCharacterLevelAchieved {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.level as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_level = r.read_bits(32)? as u32;
        Ok(Self { level: f_level })
    }
}

impl Message for MaxCharacterLevelAchieved {
    const OPCODE: u16 = 0x0036;
    const NAME: &'static str = "MaxCharacterLevelAchieved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0061 WorldEntered (S2C).
///
/// Spec: `spec/protocol/0x0061-WorldEntered.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0 (no fields)`; handler `FUN_1403c74d0 (world dispatcher case 0x1403ec9ff)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldEntered {
}

impl Wire for WorldEntered {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for WorldEntered {
    const OPCODE: u16 = 0x0061;
    const NAME: &'static str = "WorldEntered";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0068 PetSpawned (S2C).
///
/// Spec: `spec/protocol/0x0068-PetSpawned.md` (status derived).
///
/// Client functions: read `FUN_14008ce70`; handler `FUN_1403c08d0 (world dispatcher case 0x1403f0b50)`; uses `FUN_14008cdf0, FUN_14050a030, FUN_14050a130`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetSpawned {
    /// world unit ID of the spawned pet (`+0x00`, key of `world + 0x6fa0` and argument to `PetSpawned`)
    /// Wire: 32 bits.
    pub pet_unit_id: u32,
    /// 18-bit pet identifier (`+0x04`, stored at `entry + 0x00`; candidate `Spell4.tbl` / `Spell4Base.tbl` ID)
    /// Wire: 18 bits.
    pub pet_spell_or_object_id: u32,
    /// bitmask of stances supported by this pet (`+0x08`, stored at `entry + 0x04`; exposed via `Pet_GetValidStances` `FUN_14050a030`)
    /// Wire: 5 bits.
    pub valid_stances_mask: u8,
    /// initial active stance bit (`+0x0c`, read via `FUN_14006be30`, stored at `entry + 0x08`; exposed via `Pet_GetStance` `FUN_14050a130`)
    /// Wire: 5 bits.
    pub stance_mask: u8,
}

impl Wire for PetSpawned {
    const MIN_BITS: usize = 32 + 18 + 5 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.pet_unit_id as u64, 32);
        w.write_uint(self.pet_spell_or_object_id as u64, 18, "PetSpawned.pet_spell_or_object_id")?;
        w.write_uint(self.valid_stances_mask as u64, 5, "PetSpawned.valid_stances_mask")?;
        w.write_uint(self.stance_mask as u64, 5, "PetSpawned.stance_mask")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pet_unit_id = r.read_bits(32)? as u32;
        let f_pet_spell_or_object_id = r.read_bits(18)? as u32;
        let f_valid_stances_mask = r.read_bits(5)? as u8;
        let f_stance_mask = r.read_bits(5)? as u8;
        Ok(Self { pet_unit_id: f_pet_unit_id, pet_spell_or_object_id: f_pet_spell_or_object_id, valid_stances_mask: f_valid_stances_mask, stance_mask: f_stance_mask })
    }
}

impl Message for PetSpawned {
    const OPCODE: u16 = 0x0068;
    const NAME: &'static str = "PetSpawned";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0073 ActionBarPetCommand (C2S).
///
/// Spec: `spec/protocol/0x0073-ActionBarPetCommand.md` (status derived).
///
/// Client functions: write `FUN_14007ec70`; size `FUN_14007d830`; sender `FUN_1405c9b90 (case 12, shortcut_type == 12)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionBarPetCommand {
    /// `ActionSetLib.CodeEnumShortcutSet` bar index (`shortcut + 0x1f8`, e.g. `1` `PrimaryPetBar` or `2..8`)
    /// Wire: 32 bits.
    pub bar_index: u32,
    /// 0-based slot index within the bar (`(shortcut + 0x1fc) % 12`, `0..11`)
    /// Wire: 32 bits.
    pub slot_index: u32,
}

impl Wire for ActionBarPetCommand {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.bar_index as u64, 32);
        w.put(self.slot_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_bar_index = r.read_bits(32)? as u32;
        let f_slot_index = r.read_bits(32)? as u32;
        Ok(Self { bar_index: f_bar_index, slot_index: f_slot_index })
    }
}

impl Message for ActionBarPetCommand {
    const OPCODE: u16 = 0x0073;
    const NAME: &'static str = "ActionBarPetCommand";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0076 InboundPregameEnvelope (S2C).
///
/// Spec: `spec/protocol/0x0076-InboundPregameEnvelope.md` (status verified).
///
/// Client functions: read `FUN_140079f70`; receive `FUN_140014f10`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InboundPregameEnvelope {
    /// complete inner frame: u32 inner_size (LE, includes itself), then inner_size - 4 bytes (u16 id + payload). With a cipher, bytes 4.. are transformed in place before decode (FUN_140014f10). inner_size 0 is rejected: the receive handler dereferences the frame pointer.
    pub frame: InnerFrame,
}

impl Wire for InboundPregameEnvelope {
    const MIN_BITS: usize = 48;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.align();
        self.frame.encode(w, "InboundPregameEnvelope.frame")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        r.align();
        let f_frame = InnerFrame::decode(r)?;
        Ok(Self { frame: f_frame })
    }
}

impl Message for InboundPregameEnvelope {
    const OPCODE: u16 = 0x0076;
    const NAME: &'static str = "InboundPregameEnvelope";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x007E ItemTraders (S2C).
///
/// Spec: `spec/protocol/0x007E-ItemTraders.md` (status verified).
///
/// Client functions: read `FUN_1400a0a50 (nested FUN_1400a0960)`; handler `world dispatcher case 0x1403eef04 -> FUN_14056ac90`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemTraders {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// item+0x128
    pub traders: Vec<ItemCharacterIdentity>,
    /// item+0x138 = now + this
    /// Wire: 32 bits.
    pub trade_window_ms: u32,
}

impl Wire for ItemTraders {
    const MIN_BITS: usize = 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        let n_trader_count = self.traders.len();
        w.write_count(n_trader_count, 32, "ItemTraders.trader_count")?;
        for e in self.traders.iter() {
            (*e).encode(w)?;
        }
        w.put(self.trade_window_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let n_trader_count = r.read_count(32, <ItemCharacterIdentity as Wire>::MIN_BITS, "ItemTraders.trader_count")?;
        let mut f_traders = Vec::with_capacity(n_trader_count);
        for _ in 0..n_trader_count { f_traders.push(ItemCharacterIdentity::decode(r)?); }
        let f_trade_window_ms = r.read_bits(32)? as u32;
        Ok(Self { item_guid: f_item_guid, traders: f_traders, trade_window_ms: f_trade_window_ms })
    }
}

impl Message for ItemTraders {
    const OPCODE: u16 = 0x007E;
    const NAME: &'static str = "ItemTraders";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0092 LogoutUpdate (S2C).
///
/// Spec: `spec/protocol/0x0092-LogoutUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400a4fe0 (nested FUN_1400ad1b0)`; handler `FUN_14054ef90 (exit manager vtable +0x10, world dispatcher case 0x1403f103d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LogoutUpdate {
    /// countdown length in milliseconds; the manager stores `clock + value` and `GetGameExitInfo().fTimeRemaining` counts down to it. 0 with nothing pending, or 0 with `cancel` set, cancels
    /// Wire: 32 bits.
    pub time_remaining_ms: u32,
    /// with `time_remaining_ms == 0`: cancel even when the client itself asked for the logout
    pub cancel: bool,
    /// 0x118 bytes copied to the manager (+0x20) on a start; `GetGameExitInfo` reads them (see LogoutInfo)
    pub info: LogoutInfo,
}

impl Wire for LogoutUpdate {
    const MIN_BITS: usize = 32 + 1 + <LogoutInfo as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.time_remaining_ms as u64, 32);
        w.write_bool(self.cancel);
        self.info.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_time_remaining_ms = r.read_bits(32)? as u32;
        let f_cancel = r.read_bool()?;
        let f_info = LogoutInfo::decode(r)?;
        Ok(Self { time_remaining_ms: f_time_remaining_ms, cancel: f_cancel, info: f_info })
    }
}

impl Message for LogoutUpdate {
    const OPCODE: u16 = 0x0092;
    const NAME: &'static str = "LogoutUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0096 CastIndexedAction (C2S).
///
/// Spec: `spec/protocol/0x0096-CastIndexedAction.md` (status verified).
///
/// Client functions: write `FUN_140093d30`; size `FUN_140093d20`; sender `FUN_14039ac90 (action executor case 3; FUN_1404d8db0, FUN_1405c9b90, FUN_140559920)`; send `FUN_1403f4900`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CastIndexedAction {
    /// client cast counter (`+0x00`) `[code]`
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// 0-based slot within the bar (`0..11`, computed mod `12` in `FUN_1405c9b90`; `+0x04`, cached at `world + 0x66A0`) `[code]`
    /// Wire: 4 bits.
    pub slot_index: u8,
    /// `ActionSetLib.CodeEnumShortcutSet` bar selector (`+0x08`, cached at `world + 0x66B8`): shortcut kind `6` / `10` passes `shortcut[0x3F]`, and shortcut kind `7` (vehicle/taxi bar, `vehicle->kind` in `{3, 9}`) passes `raw_slot / 12` `[code]`
    /// Wire: 4 bits.
    pub bar_group: u8,
    /// target unit ID chosen by `FUN_14055bdc0` (`+0x0C`, `0` for none) `[code]`
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// target unit position (`unit + 0x11E0..`) or ground-reticle position (`world + 0x6D10..`, `+0x10`) `[code]`
    pub position: Vector3,
}

impl Wire for CastIndexedAction {
    const MIN_BITS: usize = 32 + 4 + 4 + 32 + <Vector3 as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.write_uint(self.slot_index as u64, 4, "CastIndexedAction.slot_index")?;
        w.write_uint(self.bar_group as u64, 4, "CastIndexedAction.bar_group")?;
        w.put(self.target_unit_id as u64, 32);
        self.position.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_slot_index = r.read_bits(4)? as u8;
        let f_bar_group = r.read_bits(4)? as u8;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_position = Vector3::decode(r)?;
        Ok(Self { client_cast_id: f_client_cast_id, slot_index: f_slot_index, bar_group: f_bar_group, target_unit_id: f_target_unit_id, position: f_position })
    }
}

impl Message for CastIndexedAction {
    const OPCODE: u16 = 0x0096;
    const NAME: &'static str = "CastIndexedAction";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0097 ActivateTarget (C2S).
///
/// Spec: `spec/protocol/0x0097-ActivateTarget.md` (status verified).
///
/// Client functions: write `FUN_14007ec70`; size `FUN_14007d830`; sender `FUN_14039c430 (action executor case 0; FUN_14039d0f0, FUN_14039d4a0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActivateTarget {
    /// client cast counter: the interaction is run as a spell cast
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// the unit being activated: the controlled unit's current target (unit+0x108)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for ActivateTarget {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { client_cast_id: f_client_cast_id, target_unit_id: f_target_unit_id })
    }
}

impl Message for ActivateTarget {
    const OPCODE: u16 = 0x0097;
    const NAME: &'static str = "ActivateTarget";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0098 ActivateUnit (C2S).
///
/// Spec: `spec/protocol/0x0098-ActivateUnit.md` (status verified).
///
/// Client functions: write `FUN_14007ec70`; size `FUN_14007d830`; sender `FUN_14039c1e0 (action executor case 2; FUN_14039d840)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActivateUnit {
    /// client cast counter
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// the unit passed to FUN_14039c1e0 (cast object +0x158)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for ActivateUnit {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { client_cast_id: f_client_cast_id, target_unit_id: f_target_unit_id })
    }
}

impl Message for ActivateUnit {
    const OPCODE: u16 = 0x0098;
    const NAME: &'static str = "ActivateUnit";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0099 CastTableSpell (C2S).
///
/// Spec: `spec/protocol/0x0099-CastTableSpell.md` (status verified).
///
/// Client functions: write `FUN_140093af0`; size `FUN_140093ae0`; sender `FUN_14039bf20 (action executor case 6; from the Explorer path action FUN_14056fbe0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CastTableSpell {
    /// client cast counter
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// Which of the three Explorer 'Searching' spells of GameFormula 1012 (client table row FUN_140200220(0x3F4), columns +4, +8, +0xc) the client casts, by how close the player is to the dig clue (ratio = 1 - distance / radius of the clue's 0x06B8 location): 0 = ratio <= 0 (spell 27712, 1 s cast), 1 = inside the radius (27713, 2 s), 2 = above the client's 'close' constant (27714, 3 s).
    /// Wire: 2 bits.
    pub proximity: u8,
    /// PathExplorerScavengerClue row id of the Dig (type 2) clue the cast is for: one of the clues the server located with 0x06B8 (the closest is assumed; the sort order was not read).
    /// Wire: 14 bits.
    pub clue_id: u16,
}

impl Wire for CastTableSpell {
    const MIN_BITS: usize = 32 + 2 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.write_uint(self.proximity as u64, 2, "CastTableSpell.proximity")?;
        w.write_uint(self.clue_id as u64, 14, "CastTableSpell.clue_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_proximity = r.read_bits(2)? as u8;
        let f_clue_id = r.read_bits(14)? as u16;
        Ok(Self { client_cast_id: f_client_cast_id, proximity: f_proximity, clue_id: f_clue_id })
    }
}

impl Message for CastTableSpell {
    const OPCODE: u16 = 0x0099;
    const NAME: &'static str = "CastTableSpell";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x009A CastAbilitySlot (C2S).
///
/// Spec: `spec/protocol/0x009A-CastAbilitySlot.md` (status derived).
///
/// Client functions: write `FUN_140093360`; size `FUN_140093350`; sender `FUN_14039a040 (action executor FUN_14039eaf0 case 4; also FUN_140559920, FUN_1405c8ec0, FUN_1405c9900, FUN_1403bd6d0, FUN_1403bdb90, FUN_1403be120, FUN_1404d8db0, Lua ExplorerApplyRelicSpell)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CastAbilitySlot {
    /// client cast counter (see above); the server's replies were not derived in this batch
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// index into the client's ability list (world+0xa90, count at world+0xa98: the location-4 records of 0x025E / 0x0111), not an action-bar slot. With default options a bar key sends 0x04DB; 0x009A comes from reticle spells, property-3/4/5/10 spells and holdToContinueCasting off
    /// Wire: 16 bits.
    pub slot: u16,
    /// the cast's target (cast object +0x158 = cast params +0x24): the unit the client's targeting chose (FUN_14055bdc0), normally the current target; 0 for none
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// 1 when the client option at DAT_140c45e90[..] is off or world+0x6364 != 0, else 0 (candidate: cast on key-down vs. key-up handling)
    pub unknown_c: bool,
}

impl Wire for CastAbilitySlot {
    const MIN_BITS: usize = 32 + 16 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.put(self.slot as u64, 16);
        w.put(self.target_unit_id as u64, 32);
        w.write_bool(self.unknown_c);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_slot = r.read_bits(16)? as u16;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_unknown_c = r.read_bool()?;
        Ok(Self { client_cast_id: f_client_cast_id, slot: f_slot, target_unit_id: f_target_unit_id, unknown_c: f_unknown_c })
    }
}

impl Message for CastAbilitySlot {
    const OPCODE: u16 = 0x009A;
    const NAME: &'static str = "CastAbilitySlot";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x009B CastAbilitySlotAtPosition (C2S).
///
/// Spec: `spec/protocol/0x009B-CastAbilitySlotAtPosition.md` (status verified).
///
/// Client functions: write `FUN_140093950`; size `FUN_140093940`; sender `FUN_14039a040 (same call sites as 0x009A)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CastAbilitySlotAtPosition {
    /// client cast counter
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// ability slot index, as in 0x009A
    /// Wire: 16 bits.
    pub slot: u16,
    /// world+0x6d10..0x6d18: the position the client's ground targeting last stored
    pub position: Vector3,
}

impl Wire for CastAbilitySlotAtPosition {
    const MIN_BITS: usize = 32 + 16 + <Vector3 as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.put(self.slot as u64, 16);
        self.position.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_slot = r.read_bits(16)? as u16;
        let f_position = Vector3::decode(r)?;
        Ok(Self { client_cast_id: f_client_cast_id, slot: f_slot, position: f_position })
    }
}

impl Message for CastAbilitySlotAtPosition {
    const OPCODE: u16 = 0x009B;
    const NAME: &'static str = "CastAbilitySlotAtPosition";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x009D CastSpell (C2S).
///
/// Spec: `spec/protocol/0x009D-CastSpell.md` (status verified).
///
/// Client functions: write `FUN_140093f80`; size `FUN_140093f70`; sender `FUN_14039b340 (action executor case 5; FUN_14039b930, FUN_1404d8db0, FUN_1405c97a0, FUN_140559920)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CastSpell {
    /// client cast counter
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// the spell id FUN_14039b340 was called with (18 bits wide, as spell ids are elsewhere on the wire)
    /// Wire: 18 bits.
    pub spell_id: u32,
    /// the unit chosen by the client's targeting (FUN_14055bdc0), 0 for none
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// the target unit's position (unit+0x11e0..) when there is a target, else the stored ground position world+0x6d10..
    pub position: Vector3,
}

impl Wire for CastSpell {
    const MIN_BITS: usize = 32 + 18 + 32 + <Vector3 as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.write_uint(self.spell_id as u64, 18, "CastSpell.spell_id")?;
        w.put(self.target_unit_id as u64, 32);
        self.position.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_spell_id = r.read_bits(18)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_position = Vector3::decode(r)?;
        Ok(Self { client_cast_id: f_client_cast_id, spell_id: f_spell_id, target_unit_id: f_target_unit_id, position: f_position })
    }
}

impl Message for CastSpell {
    const OPCODE: u16 = 0x009D;
    const NAME: &'static str = "CastSpell";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00AD WorldEntryPrepare (S2C).
///
/// Spec: `spec/protocol/0x00AD-WorldEntryPrepare.md` (status derived).
///
/// Client functions: read `FUN_14007e9e0`; handler `FUN_140022480 (only in state 4 = after CharacterSelect; stores six dwords at +0x1c8.., builds a 0x500-byte object with FUN_140033e00/FUN_140034330, state -> 5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldEntryPrepare {
    /// 15-bit id; world key passed to the world loader
    /// Wire: 15 bits.
    pub unknown_0: u16,
    /// five 32-bit reads (FUN_1400ab810); the first three are the position passed to the world loader
    pub unknown_4: [f32; 5],
}

impl Wire for WorldEntryPrepare {
    const MIN_BITS: usize = 15 + 5 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 15, "WorldEntryPrepare.unknown_0")?;
        for e in self.unknown_4.iter() {
            w.write_f32(*e);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(15)? as u16;
        let f_unknown_4 = [r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?];
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4 })
    }
}

impl Message for WorldEntryPrepare {
    const OPCODE: u16 = 0x00AD;
    const NAME: &'static str = "WorldEntryPrepare";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00AE AchievementList (S2C).
///
/// Spec: `spec/protocol/0x00AE-AchievementSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14008c4d0`; handler `ends in FUN_140643f00 (the tech tree is achievements of category type 5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AchievementList {
    pub achievements: Vec<AchievementRecord>,
}

impl Wire for AchievementList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.achievements.len();
        w.write_count(n_count, 32, "AchievementList.count")?;
        for e in self.achievements.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <AchievementRecord as Wire>::MIN_BITS, "AchievementList.count")?;
        let mut f_achievements = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_achievements.push(AchievementRecord::decode(r)?); }
        Ok(Self { achievements: f_achievements })
    }
}

impl Message for AchievementList {
    const OPCODE: u16 = 0x00AE;
    const NAME: &'static str = "AchievementList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00AF AchievementUpdate (S2C).
///
/// Spec: `spec/protocol/0x00AF-AchievementUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008c590`; handler `FUN_140611f20 -> FUN_140643f00; fires TradeskillAchievementUpdate / Complete, ProfessionAchievementUpdated`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AchievementUpdate {
    /// not named here
    pub flag: bool,
    pub achievements: Vec<AchievementRecord>,
}

impl Wire for AchievementUpdate {
    const MIN_BITS: usize = 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.flag);
        let n_count = self.achievements.len();
        w.write_count(n_count, 32, "AchievementUpdate.count")?;
        for e in self.achievements.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_flag = r.read_bool()?;
        let n_count = r.read_count(32, <AchievementRecord as Wire>::MIN_BITS, "AchievementUpdate.count")?;
        let mut f_achievements = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_achievements.push(AchievementRecord::decode(r)?); }
        Ok(Self { flag: f_flag, achievements: f_achievements })
    }
}

impl Message for AchievementUpdate {
    const OPCODE: u16 = 0x00AF;
    const NAME: &'static str = "AchievementUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00B0 ItemCreatedFloater (S2C).
///
/// Spec: `spec/protocol/0x00B0-ItemCreatedFloater.md` (status verified).
///
/// Client functions: read `FUN_140080d30`; handler `FUN_1403c6a90 (world dispatcher case 0x1403ef063)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemCreatedFloater {
    /// item row (FUN_1400b5df0 on the item store DAT_140c658f0); unknown id: nothing is shown
    /// Wire: 18 bits.
    pub item_id: u32,
}

impl Wire for ItemCreatedFloater {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "ItemCreatedFloater.item_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        Ok(Self { item_id: f_item_id })
    }
}

impl Message for ItemCreatedFloater {
    const OPCODE: u16 = 0x00B0;
    const NAME: &'static str = "ItemCreatedFloater";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00B1 RequestActionSetChanges (C2S).
///
/// Spec: `spec/protocol/0x00B1-RequestActionSetChanges.md` (status verified).
///
/// Client functions: write `FUN_14008a9f0 (4-bit count, count x 32 raw bytes; 3 bits; 5-bit count, count x FUN_14008a810 {18, 8}; 7-bit count, count x 16)`; size `FUN_14008a990`; sender `FUN_1403bb480, only from Lua ActionSetLib.RequestActionSetChanges (FUN_1407580e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestActionSetChanges {
    /// the Limited Action Set: entries 0-7 the abilities (Spell4Base ids, 0 = empty), 8 the gadget, 9 the path ability, 10-11 zero (AbilitiesBuilder.lua 284-292)
    pub slot_ids: Vec<u32>,
    /// the client's current spec (world+0x6DEC): a client never commits another spec's set
    /// Wire: 3 bits.
    pub spec_index: u8,
    /// the staged tier edits (tree world+0x1458) of abilities active in the current spec, requested tier below 10: absolute tiers
    pub tiers: Vec<ActionSetTierRequest>,
    /// the current spec's committed AMPs followed by the pending additions: the whole desired list (`EldanAugmentation` ids)
    pub amp_ids: Vec<u16>,
}

impl Wire for RequestActionSetChanges {
    const MIN_BITS: usize = 4 + 3 + 5 + 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_slot_count = self.slot_ids.len();
        w.write_count(n_slot_count, 4, "RequestActionSetChanges.slot_count")?;
        for e in self.slot_ids.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.spec_index as u64, 3, "RequestActionSetChanges.spec_index")?;
        let n_tier_count = self.tiers.len();
        w.write_count(n_tier_count, 5, "RequestActionSetChanges.tier_count")?;
        for e in self.tiers.iter() {
            (*e).encode(w)?;
        }
        let n_amp_count = self.amp_ids.len();
        w.write_count(n_amp_count, 7, "RequestActionSetChanges.amp_count")?;
        for e in self.amp_ids.iter() {
            w.put(*e as u64, 16);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_slot_count = r.read_count(4, 32, "RequestActionSetChanges.slot_count")?;
        let mut f_slot_ids = Vec::with_capacity(n_slot_count);
        for _ in 0..n_slot_count { f_slot_ids.push(r.read_bits(32)? as u32); }
        let f_spec_index = r.read_bits(3)? as u8;
        let n_tier_count = r.read_count(5, <ActionSetTierRequest as Wire>::MIN_BITS, "RequestActionSetChanges.tier_count")?;
        let mut f_tiers = Vec::with_capacity(n_tier_count);
        for _ in 0..n_tier_count { f_tiers.push(ActionSetTierRequest::decode(r)?); }
        let n_amp_count = r.read_count(7, 16, "RequestActionSetChanges.amp_count")?;
        let mut f_amp_ids = Vec::with_capacity(n_amp_count);
        for _ in 0..n_amp_count { f_amp_ids.push(r.read_bits(16)? as u16); }
        Ok(Self { slot_ids: f_slot_ids, spec_index: f_spec_index, tiers: f_tiers, amp_ids: f_amp_ids })
    }
}

impl Message for RequestActionSetChanges {
    const OPCODE: u16 = 0x00B1;
    const NAME: &'static str = "RequestActionSetChanges";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00B2 ActionSetCacheClear (S2C).
///
/// Spec: `spec/protocol/0x00B2-ActionSetCacheClear.md` (status verified).
///
/// Client functions: read `FUN_1400807f0 (one 1-bit read)`; handler `FUN_1403cd9e0 (world dispatcher case 0x1403f0f36)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionSetCacheClear {
    /// when set the client also writes a combat-log record of type 0x1F for the player (FUN_14060afe0); see 0x0247 for the record types
    pub log_change: bool,
}

impl Wire for ActionSetCacheClear {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.log_change);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_log_change = r.read_bool()?;
        Ok(Self { log_change: f_log_change })
    }
}

impl Message for ActionSetCacheClear {
    const OPCODE: u16 = 0x00B2;
    const NAME: &'static str = "ActionSetCacheClear";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00B3 ActivateUnitNoSpell (C2S).
///
/// Spec: `spec/protocol/0x00B3-ActivateUnitNoSpell.md` (status verified).
///
/// Client functions: write `FUN_14007d010`; size `FUN_14007d000`; sender `FUN_14039d4a0 (the default 'activate' method of 16 unit classes; vtables 0x140c48220 ..)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActivateUnitNoSpell {
    /// the unit
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for ActivateUnitNoSpell {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id })
    }
}

impl Message for ActivateUnitNoSpell {
    const OPCODE: u16 = 0x00B3;
    const NAME: &'static str = "ActivateUnitNoSpell";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00B6 BankQuickMoveRequest (C2S).
///
/// Spec: `spec/protocol/0x00B6-BankQuickMoveRequest.md` (status derived).
///
/// Client functions: write `FUN_140082c10`; size `FUN_140082c00`; sender `FUN_1406d34c0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BankQuickMoveRequest {
    /// The clicked item instance GUID.
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// Deposit from inventory when true, otherwise withdraw from the active bank.
    pub to_bank: bool,
}

impl Wire for BankQuickMoveRequest {
    const MIN_BITS: usize = 64 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.write_bool(self.to_bank);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_to_bank = r.read_bool()?;
        Ok(Self { item_guid: f_item_guid, to_bank: f_to_bank })
    }
}

impl Message for BankQuickMoveRequest {
    const OPCODE: u16 = 0x00B6;
    const NAME: &'static str = "BankQuickMoveRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00B8 FriendshipSetLock (C2S).
///
/// Spec: `spec/protocol/0x00B8-FriendshipSetLock.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; size `FUN_14007e600`; sender `FUN_1405e39e0 (/friendBlock), FUN_14070e010 (FriendshipLib.SetLock)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSetLock {
    /// `1` to block/lock friend requests (`"on"`), `0` to unlock (`"off"`); omitting argument toggles `~(world+0x6328 >> 1) & 1`
    pub locked: bool,
}

impl Wire for FriendshipSetLock {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.locked);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_locked = r.read_bool()?;
        Ok(Self { locked: f_locked })
    }
}

impl Message for FriendshipSetLock {
    const OPCODE: u16 = 0x00B8;
    const NAME: &'static str = "FriendshipSetLock";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00BA BuybackItemAdded (S2C).
///
/// Spec: `spec/protocol/0x00BA-BuybackItemAdded.md` (status derived).
///
/// Client functions: read `FUN_14008e3e0`; handler `FUN_1403b8790 (world dispatcher case 0x1403ed268)`; uses `FUN_1403b8a60 (builds the 0x100-byte entry in world+0x6330); Lua `Unit:GetBuybackItems` FUN_14065b2b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuybackItemAdded {
    /// the entry
    pub item: VendorBuybackItem,
}

impl Wire for BuybackItemAdded {
    const MIN_BITS: usize = <VendorBuybackItem as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.item.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item = VendorBuybackItem::decode(r)?;
        Ok(Self { item: f_item })
    }
}

impl Message for BuybackItemAdded {
    const OPCODE: u16 = 0x00BA;
    const NAME: &'static str = "BuybackItemAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00BB VendorBuyback (C2S).
///
/// Spec: `spec/protocol/0x00BB-VendorBuyback.md` (status verified).
///
/// Client functions: write `FUN_14007d010`; size `FUN_14007d000`; sender `FUN_1403c2850 (Lua `BuybackItemFromVendor(idUnique)` FUN_14050ce20)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorBuyback {
    /// the entry's `buyback_id` (Lua `idUnique`) from 0x00BA / 0x00BC
    /// Wire: 32 bits.
    pub buyback_id: u32,
}

impl Wire for VendorBuyback {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.buyback_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_buyback_id = r.read_bits(32)? as u32;
        Ok(Self { buyback_id: f_buyback_id })
    }
}

impl Message for VendorBuyback {
    const OPCODE: u16 = 0x00BB;
    const NAME: &'static str = "VendorBuyback";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00BC BuybackItemList (S2C).
///
/// Spec: `spec/protocol/0x00BC-BuybackItemList.md` (status derived).
///
/// Client functions: read `FUN_14008e560 (record FUN_14008e3e0)`; handler `FUN_1403b8630 (world dispatcher case 0x1403ed256)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuybackItemList {
    /// the entries
    pub items: Vec<VendorBuybackItem>,
}

impl Wire for BuybackItemList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.items.len();
        w.write_count(n_count, 32, "BuybackItemList.count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <VendorBuybackItem as Wire>::MIN_BITS, "BuybackItemList.count")?;
        let mut f_items = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_items.push(VendorBuybackItem::decode(r)?); }
        Ok(Self { items: f_items })
    }
}

impl Message for BuybackItemList {
    const OPCODE: u16 = 0x00BC;
    const NAME: &'static str = "BuybackItemList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00BD BuybackItemRemoved (S2C).
///
/// Spec: `spec/protocol/0x00BD-BuybackItemRemoved.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1403b88d0 (world dispatcher case 0x1403ed27a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuybackItemRemoved {
    /// the entry to remove (entry+0 of the list at world+0x6330)
    /// Wire: 32 bits.
    pub buyback_id: u32,
}

impl Wire for BuybackItemRemoved {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.buyback_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_buyback_id = r.read_bits(32)? as u32;
        Ok(Self { buyback_id: f_buyback_id })
    }
}

impl Message for BuybackItemRemoved {
    const OPCODE: u16 = 0x00BD;
    const NAME: &'static str = "BuybackItemRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00BE VendorBuy (C2S).
///
/// Spec: `spec/protocol/0x00BE-VendorBuy.md` (status verified).
///
/// Client functions: write `FUN_14007ec70`; size `FUN_14007d830`; sender `FUN_1403c2580 (Lua `BuyItemFromVendor(idUnique, nCount)` FUN_14050cd10)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorBuy {
    /// the stock entry's `index` (Lua `idUnique`) from 0x090B
    /// Wire: 32 bits.
    pub item_index: u32,
    /// how many purchase units (Lua second argument; the addon's amount spinner)
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for VendorBuy {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_index as u64, 32);
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_index = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { item_index: f_item_index, count: f_count })
    }
}

impl Message for VendorBuy {
    const OPCODE: u16 = 0x00BE;
    const NAME: &'static str = "VendorBuy";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00BF LogoutRequest (C2S).
///
/// Spec: `spec/protocol/0x00BF-LogoutRequest.md` (status verified).
///
/// Client functions: write `FUN_14007e610 (1 bit)`; size `FUN_14007e600`; sender `exit manager (vtable 0x140b6c620): FUN_14054f110 camp, FUN_14054f150 exit game, FUN_14054f190 cancel`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LogoutRequest {
    /// 1 = start the logout countdown, 0 = cancel a pending one
    pub start: bool,
}

impl Wire for LogoutRequest {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.start);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_start = r.read_bool()?;
        Ok(Self { start: f_start })
    }
}

impl Message for LogoutRequest {
    const OPCODE: u16 = 0x00BF;
    const NAME: &'static str = "LogoutRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00C0 LogoutConfirm (C2S).
///
/// Spec: `spec/protocol/0x00C0-LogoutConfirm.md` (status verified).
///
/// Client functions: write `FUN_140001ba0 (no fields)`; size `FUN_140001b70`; sender `FUN_14054f1d0 (exit manager vtable +0x30)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LogoutConfirm {
}

impl Wire for LogoutConfirm {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for LogoutConfirm {
    const OPCODE: u16 = 0x00C0;
    const NAME: &'static str = "LogoutConfirm";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00C1 DuelCancelWarning (S2C).
///
/// Spec: `spec/protocol/0x00C1-DuelCancelWarning.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed2f3)`; uses `FUN_1400ea3e0 (DuelCancelWarning)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelCancelWarning {
}

impl Wire for DuelCancelWarning {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for DuelCancelWarning {
    const OPCODE: u16 = 0x00C1;
    const NAME: &'static str = "DuelCancelWarning";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00C3 StunBreakoutInput (C2S).
///
/// Spec: `spec/protocol/0x00C3-StunBreakoutInput.md` (status verified).
///
/// Client functions: write `FUN_14008acd0 (u8 world+0x63A4, u8 world+0x63A5)`; sender `FUN_1403a84d0 @0x1403a86c2, a 250 ms timer tick (GameFormula 1108), only on ticks where the held mask changed or something was released, only while a 0x00C4 mask is active`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StunBreakoutInput {
    /// directions released since the last send: 1 Up (forward), 2 Down (backward), 4 Left, 8 Right
    /// Wire: 8 bits.
    pub released_mask: u8,
    /// directions held now, the same bits
    /// Wire: 8 bits.
    pub held_mask: u8,
}

impl Wire for StunBreakoutInput {
    const MIN_BITS: usize = 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.released_mask as u64, 8);
        w.put(self.held_mask as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_released_mask = r.read_bits(8)? as u8;
        let f_held_mask = r.read_bits(8)? as u8;
        Ok(Self { released_mask: f_released_mask, held_mask: f_held_mask })
    }
}

impl Message for StunBreakoutInput {
    const OPCODE: u16 = 0x00C3;
    const NAME: &'static str = "StunBreakoutInput";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00C4 StunBreakoutDirection (S2C).
///
/// Spec: `spec/protocol/0x00C4-StunBreakoutDirection.md` (status verified).
///
/// Client functions: read `FUN_14007b1d0 (u8)`; handler `world dispatcher case 0x1403f0fbf: zeroes world+0x6388..0x63AB (the counters), stores the mask at +0x6388`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StunBreakoutDirection {
    /// the directions the breakout needs: 1 Up, 2 Down, 4 Left, 8 Right; must be non-zero before the stun's CC state arrives (FUN_1403a81e0) or the client never starts its counter; 0 disables the sender; any 0x00C4 resets the client's counters
    /// Wire: 8 bits.
    pub required_mask: u8,
}

impl Wire for StunBreakoutDirection {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.required_mask as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_required_mask = r.read_bits(8)? as u8;
        Ok(Self { required_mask: f_required_mask })
    }
}

impl Message for StunBreakoutDirection {
    const OPCODE: u16 = 0x00C4;
    const NAME: &'static str = "StunBreakoutDirection";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00C5 ChallengeActionRequest (C2S).
///
/// Spec: `spec/protocol/0x00C5-ChallengeActionRequest.md` (status derived).
///
/// Client functions: write `FUN_14008a210`; size `FUN_14008a200`; sender `FUN_140710c10 (ActivateChallenge), FUN_140710d60 (AbandonChallenge), FUN_140711ea0 (AcceptSharedChallenge), FUN_140711f10 (RejectSharedChallenge)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeActionRequest {
    /// Challenge.tbl row ID (+0x00)
    /// Wire: 14 bits.
    pub challenge_id: u16,
    /// 1 ActivateChallenge, 2 AbandonChallenge, 14 AcceptSharedChallenge, 15 RejectSharedChallenge (+0x04)
    /// Wire: 5 bits.
    pub action: u8,
    /// zero across all four client senders (+0x08)
    /// Wire: 32 bits.
    pub aux_param: u32,
}

impl Wire for ChallengeActionRequest {
    const MIN_BITS: usize = 14 + 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.challenge_id as u64, 14, "ChallengeActionRequest.challenge_id")?;
        w.write_uint(self.action as u64, 5, "ChallengeActionRequest.action")?;
        w.put(self.aux_param as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_challenge_id = r.read_bits(14)? as u16;
        let f_action = r.read_bits(5)? as u8;
        let f_aux_param = r.read_bits(32)? as u32;
        Ok(Self { challenge_id: f_challenge_id, action: f_action, aux_param: f_aux_param })
    }
}

impl Message for ChallengeActionRequest {
    const OPCODE: u16 = 0x00C5;
    const NAME: &'static str = "ChallengeActionRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00C6 ChallengeEventNotify (S2C).
///
/// Spec: `spec/protocol/0x00C6-ChallengeEventNotify.md` (status derived).
///
/// Client functions: read `FUN_14008ecb0`; handler `FUN_14048e2b0 (world dispatcher case 0x1403ef25b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeEventNotify {
    /// Challenge.tbl row ID (+0x00; 0 allowed for event_type == 13 full reset)
    /// Wire: 14 bits.
    pub challenge_id: u16,
    /// 0 Unlocked, 1 Activate, 3 Abandon, 4 FailTime, 5 FailArea, 6 FailGeneric, 7 AreaRestriction, 8 Completed, 9 TierAchieved, 10 TypeAlreadyActive, 11 CooldownActive, 12 LeftArea, 13 ClearAll, 16 RemoveSingle, 17 RaidEnd (+0x04)
    /// Wire: 5 bits.
    pub event_type: u8,
    /// 0-based ChallengeTier (0..2) for event_type 8/9; optional LocalizedText override for 6; blocking active challenge_id for 10 (+0x08)
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for ChallengeEventNotify {
    const MIN_BITS: usize = 14 + 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.challenge_id as u64, 14, "ChallengeEventNotify.challenge_id")?;
        w.write_uint(self.event_type as u64, 5, "ChallengeEventNotify.event_type")?;
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_challenge_id = r.read_bits(14)? as u16;
        let f_event_type = r.read_bits(5)? as u8;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { challenge_id: f_challenge_id, event_type: f_event_type, value: f_value })
    }
}

impl Message for ChallengeEventNotify {
    const OPCODE: u16 = 0x00C6;
    const NAME: &'static str = "ChallengeEventNotify";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00C7 ChallengeStateList (S2C).
///
/// Spec: `spec/protocol/0x00C7-ChallengeStateList.md` (status derived).
///
/// Client functions: read `FUN_1400aacb0`; write `FUN_1400aabc0 (uncalled)`; size `FUN_1400aab80`; handler `FUN_14048ded0 (world dispatcher case 0x1403ef24c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeStateList {
    /// full challenge runtime records (598 bits each via FUN_1400aa930)
    pub entries: Vec<ChallengeEntry>,
}

impl Wire for ChallengeStateList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "ChallengeStateList.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <ChallengeEntry as Wire>::MIN_BITS, "ChallengeStateList.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(ChallengeEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for ChallengeStateList {
    const OPCODE: u16 = 0x00C7;
    const NAME: &'static str = "ChallengeStateList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00C9 SetResidencePrivacy (C2S).
///
/// Spec: `spec/protocol/0x00C9-SetResidencePrivacy.md` (status verified).
///
/// Client functions: write `FUN_14007d010`; senders `Residence:SetResidencePrivacyLevel FUN_1406ad0b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetResidencePrivacy {
    /// ResidencePrivacyLevel: 0 Public, 1 NeighborsOnly, 2 RoommatesOnly, 3 Private
    /// Wire: 32 bits.
    pub privacy_level: u32,
}

impl Wire for SetResidencePrivacy {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.privacy_level as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_privacy_level = r.read_bits(32)? as u32;
        Ok(Self { privacy_level: f_privacy_level })
    }
}

impl Message for SetResidencePrivacy {
    const OPCODE: u16 = 0x00C9;
    const NAME: &'static str = "SetResidencePrivacy";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00D2 CloseInstanceSettings (C2S).
///
/// Spec: `spec/protocol/0x00D2-CloseInstanceSettings.md` (status verified).
///
/// Client functions: write `FUN_14007d010`; senders `FUN_140701800 (OnClosedInstanceSettings)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CloseInstanceSettings {
    /// Wire: 32 bits.
    pub portal_unit_id: u32,
}

impl Wire for CloseInstanceSettings {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.portal_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_portal_unit_id = r.read_bits(32)? as u32;
        Ok(Self { portal_unit_id: f_portal_unit_id })
    }
}

impl Message for CloseInstanceSettings {
    const OPCODE: u16 = 0x00D2;
    const NAME: &'static str = "CloseInstanceSettings";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00D5 ClientOptionFlags (C2S).
///
/// Spec: `spec/protocol/0x00D5-ClientOptionFlags.md` (status derived).
///
/// Client functions: write `FUN_14008a450`; size `FUN_14008a440`; sender `FUN_1403b67e0 (the 0x00F1 handler)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientOptionFlags {
    /// world+0x7ba0: built by FUN_1403c2c10 from values 1 / 5 with bits 2 and 8 OR-ed in (callers not read)
    /// Wire: 4 bits.
    pub unknown_0: u8,
    /// world+0x7ba4: the console variable `cmbtlog.disableOtherPlayers` (loaded by FUN_1403c2ca0). The combat-log gate FUN_1403c2ee0 tests it: when on, the client drops [0x0247](0x0247-CombatLog.md) entries about other players
    pub unknown_4: bool,
    /// world+0x7ba8: the 14 `cmbtlog.disable*` category bits the same gate tests per entry kind: 0x1 Absorption, 0x2 CCState, 0x4 Damage, 0x8 Deflect, 0x10 DelayDeath, 0x20 Dispel, 0x40 FallingDamage, 0x80 Heal, 0x100 Immunity, 0x200 Interrupted, 0x400 ModifyInterruptArmor, 0x800 Transference, 0x1000 VitalModifier, 0x2000 Death. A server may skip log entries the client says it would drop
    /// Wire: 14 bits.
    pub unknown_8: u16,
}

impl Wire for ClientOptionFlags {
    const MIN_BITS: usize = 4 + 1 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 4, "ClientOptionFlags.unknown_0")?;
        w.write_bool(self.unknown_4);
        w.write_uint(self.unknown_8 as u64, 14, "ClientOptionFlags.unknown_8")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(4)? as u8;
        let f_unknown_4 = r.read_bool()?;
        let f_unknown_8 = r.read_bits(14)? as u16;
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_8: f_unknown_8 })
    }
}

impl Message for ClientOptionFlags {
    const OPCODE: u16 = 0x00D5;
    const NAME: &'static str = "ClientOptionFlags";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00D6 PublicEventEnd (S2C).
///
/// Spec: `spec/protocol/0x00D6-PublicEventEnd.md` (status derived).
///
/// Client functions: read `FUN_14007bb80`; handler `FUN_1405f3b60 + FUN_1405f30a0 -> FUN_14042d230 (fires PublicEventEnd(peEvent, eReason, tStats); the dungeon end screen)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventEnd {
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// PublicEventStatus: 2 Succeeded, 3 Failed
    /// Wire: 32 bits.
    pub result: u32,
    /// Wire: 32 bits.
    pub elapsed_time_ms: u32,
    pub self_stats: PublicEventStatSet,
    pub teams: Vec<PublicEventTeamStats>,
    pub participants: Vec<PublicEventParticipantStats>,
    pub objectives: Vec<PublicEventObjectiveOutcome>,
    /// PublicEventRewardTier: 0 None, 1 Bronze, 2 Silver, 3 Gold
    /// Wire: 32 bits.
    pub reward_tier: u32,
    /// Wire: 32 bits.
    pub reward_type: u32,
    pub reward_thresholds: [u32; 3],
}

impl Wire for PublicEventEnd {
    const MIN_BITS: usize = 14 + 32 + 32 + <PublicEventStatSet as Wire>::MIN_BITS + 32 + 32 + 32 + 32 + 32 + 3 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventEnd.public_event_id")?;
        w.put(self.result as u64, 32);
        w.put(self.elapsed_time_ms as u64, 32);
        self.self_stats.encode(w)?;
        let n_team_count = self.teams.len();
        w.write_count(n_team_count, 32, "PublicEventEnd.team_count")?;
        for e in self.teams.iter() {
            (*e).encode(w)?;
        }
        let n_participant_count = self.participants.len();
        w.write_count(n_participant_count, 32, "PublicEventEnd.participant_count")?;
        for e in self.participants.iter() {
            (*e).encode(w)?;
        }
        let n_objective_count = self.objectives.len();
        w.write_count(n_objective_count, 32, "PublicEventEnd.objective_count")?;
        for e in self.objectives.iter() {
            (*e).encode(w)?;
        }
        w.put(self.reward_tier as u64, 32);
        w.put(self.reward_type as u64, 32);
        for e in self.reward_thresholds.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_result = r.read_bits(32)? as u32;
        let f_elapsed_time_ms = r.read_bits(32)? as u32;
        let f_self_stats = PublicEventStatSet::decode(r)?;
        let n_team_count = r.read_count(32, <PublicEventTeamStats as Wire>::MIN_BITS, "PublicEventEnd.team_count")?;
        let mut f_teams = Vec::with_capacity(n_team_count);
        for _ in 0..n_team_count { f_teams.push(PublicEventTeamStats::decode(r)?); }
        let n_participant_count = r.read_count(32, <PublicEventParticipantStats as Wire>::MIN_BITS, "PublicEventEnd.participant_count")?;
        let mut f_participants = Vec::with_capacity(n_participant_count);
        for _ in 0..n_participant_count { f_participants.push(PublicEventParticipantStats::decode(r)?); }
        let n_objective_count = r.read_count(32, <PublicEventObjectiveOutcome as Wire>::MIN_BITS, "PublicEventEnd.objective_count")?;
        let mut f_objectives = Vec::with_capacity(n_objective_count);
        for _ in 0..n_objective_count { f_objectives.push(PublicEventObjectiveOutcome::decode(r)?); }
        let f_reward_tier = r.read_bits(32)? as u32;
        let f_reward_type = r.read_bits(32)? as u32;
        let f_reward_thresholds = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { public_event_id: f_public_event_id, result: f_result, elapsed_time_ms: f_elapsed_time_ms, self_stats: f_self_stats, teams: f_teams, participants: f_participants, objectives: f_objectives, reward_tier: f_reward_tier, reward_type: f_reward_type, reward_thresholds: f_reward_thresholds })
    }
}

impl Message for PublicEventEnd {
    const OPCODE: u16 = 0x00D6;
    const NAME: &'static str = "PublicEventEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00D7 ConvertResource (C2S).
///
/// Spec: `spec/protocol/0x00D7-ConvertResource.md` (status verified).
///
/// Client functions: write `FUN_1400890c0`; size `FUN_1400890b0`; sender `FUN_1404ab040 (item conversion: reached from FUN_1403c2630, i.e. `SellItemToVendor` at a conversion NPC), FUN_1404ab3b0 (Lua `ConvertResource`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConvertResource {
    /// id of one entry of the NPC's conversion group (creature row +0x70; the client's table was not identified)
    /// Wire: 14 bits.
    pub conversion_id: u16,
    /// how many
    /// Wire: 32 bits.
    pub count: u32,
    /// the item's instance id for the item form; 0 for `ConvertResource`
    /// Wire: 64 bits.
    pub item_guid: u64,
}

impl Wire for ConvertResource {
    const MIN_BITS: usize = 14 + 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.conversion_id as u64, 14, "ConvertResource.conversion_id")?;
        w.put(self.count as u64, 32);
        w.put(self.item_guid as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_conversion_id = r.read_bits(14)? as u16;
        let f_count = r.read_bits(32)? as u32;
        let f_item_guid = r.read_bits(64)? as u64;
        Ok(Self { conversion_id: f_conversion_id, count: f_count, item_guid: f_item_guid })
    }
}

impl Message for ConvertResource {
    const OPCODE: u16 = 0x00D7;
    const NAME: &'static str = "ConvertResource";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00D8 CostumeUpdate (S2C).
///
/// Spec: `spec/protocol/0x00D8-CostumeUpdate.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeUpdate {
    pub costume: CostumeRecord,
}

impl Wire for CostumeUpdate {
    const MIN_BITS: usize = <CostumeRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.costume.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_costume = CostumeRecord::decode(r)?;
        Ok(Self { costume: f_costume })
    }
}

impl Message for CostumeUpdate {
    const OPCODE: u16 = 0x00D8;
    const NAME: &'static str = "CostumeUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00D9 CostumeList (S2C).
///
/// Spec: `spec/protocol/0x00D9-CostumeList.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeList {
    pub costumes: Vec<CostumeRecord>,
}

impl Wire for CostumeList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.costumes.len();
        w.write_count(n_count, 32, "CostumeList.count")?;
        for e in self.costumes.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <CostumeRecord as Wire>::MIN_BITS, "CostumeList.count")?;
        let mut f_costumes = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_costumes.push(CostumeRecord::decode(r)?); }
        Ok(Self { costumes: f_costumes })
    }
}

impl Message for CostumeList {
    const OPCODE: u16 = 0x00D9;
    const NAME: &'static str = "CostumeList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00DC CharacterCreateResult (S2C).
///
/// Spec: `spec/protocol/0x00DC-CharacterCreateResult.md` (status derived).
///
/// Client functions: read `FUN_14007fd50`; handler `FUN_140021fb0 (state 1 -> 0; result 3 selects the new character through FUN_140023400, otherwise fires CharacterCreateFailed(result))`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterCreateResult {
    /// passed to FUN_140023400 (select) on success
    /// Wire: 64 bits.
    pub character_id: u64,
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// 3 = created; 6 maps to string 0x230A3, others to 0x230A5
    /// Wire: 6 bits.
    pub result: u8,
}

impl Wire for CharacterCreateResult {
    const MIN_BITS: usize = 64 + 32 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        w.write_uint(self.result as u64, 6, "CharacterCreateResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_result = r.read_bits(6)? as u8;
        Ok(Self { character_id: f_character_id, unknown_8: f_unknown_8, result: f_result })
    }
}

impl Message for CharacterCreateResult {
    const OPCODE: u16 = 0x00DC;
    const NAME: &'static str = "CharacterCreateResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00DD LootCurrencyNotice (S2C).
///
/// Spec: `spec/protocol/0x00DD-LootCurrencyNotice.md` (status verified).
///
/// Client functions: read `FUN_140090150`; handler `FUN_1403d2550 (world dispatcher case 0x1403f12b0)`; uses `FUN_140427fa0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootCurrencyNotice {
    /// `Money.CodeEnumCurrencyType`: 1 Credits, 2 Renown, 3 ElderGems, 4 CraftingVouchers, 5 Prestige, 6 ShadeSilver, 7 Glory, 9 ProtoCoins, 10 Triploons, 11..14 Red / Blue / Green / Purple Essence, 15 GroupCurrency. Used as the type of both Money values (the same numbering `Unit:GetLoot` gives a Cash drop)
    /// Wire: 4 bits.
    pub currency_type: u8,
    /// Lua `monNew`; nothing is shown when it is 0 or negative
    /// Wire: 64 bits.
    pub amount: u64,
    /// Lua `monSignatureBonus`; non-zero switches ChatLog to the 'with signature bonus' wording
    /// Wire: 64 bits.
    pub signature_bonus: u64,
}

impl Wire for LootCurrencyNotice {
    const MIN_BITS: usize = 4 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.currency_type as u64, 4, "LootCurrencyNotice.currency_type")?;
        w.put(self.amount as u64, 64);
        w.put(self.signature_bonus as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_currency_type = r.read_bits(4)? as u8;
        let f_amount = r.read_bits(64)? as u64;
        let f_signature_bonus = r.read_bits(64)? as u64;
        Ok(Self { currency_type: f_currency_type, amount: f_amount, signature_bonus: f_signature_bonus })
    }
}

impl Message for LootCurrencyNotice {
    const OPCODE: u16 = 0x00DD;
    const NAME: &'static str = "LootCurrencyNotice";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00DE Dash (C2S).
///
/// Spec: `spec/protocol/0x00DE-Dash.md` (status derived).
///
/// Client functions: write `FUN_14007edf0 (3 bits)`; size `FUN_14007ede0`; sender `FUN_14039eff0 (input actions FUN_1404d97a0, FUN_1404d9870, FUN_1404d9940, FUN_1404d9a10, FUN_1404d9ae0, FUN_1404d9bc0 and the double-tap handler FUN_1404d7a10)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dash {
    /// 1 Forward, 2 Backward, 3 Left, 4 Right (input actions 0xA2..0xA5 DashForward/Backward/Left/Right; spells 25295 / 25296 / 25293 / 25294 via GameFormula 421/422/419/420); the generic dash key derives it from the held movement keys, default 1; 0 is never sent. A knocked-down player sends 0x015C instead
    /// Wire: 3 bits.
    pub direction: u8,
}

impl Wire for Dash {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.direction as u64, 3, "Dash.direction")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_direction = r.read_bits(3)? as u8;
        Ok(Self { direction: f_direction })
    }
}

impl Message for Dash {
    const OPCODE: u16 = 0x00DE;
    const NAME: &'static str = "Dash";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00E0 ZoneCompletionSnapshot (S2C).
///
/// Spec: `spec/protocol/0x00E0-ZoneCompletionSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14008eb30`; handler `FUN_1404a75d0 (world dispatcher case 0x1403ee00f), then DatacubeUpdated()`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneCompletionSnapshot {
    /// Datacube.tbl rows: a Chronicle below its unlockCount goes to the partial tree (+0x410), every other row to the completed set (+0x3f0); a row of the other faction is skipped
    pub datacube_entries: Vec<ZoneCompletionEntry>,
    /// DatacubeVolume.tbl rows and their masks (+0x430)
    pub volume_entries: Vec<ZoneCompletionEntry>,
}

impl Wire for ZoneCompletionSnapshot {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_datacube_entry_count = self.datacube_entries.len();
        w.write_count(n_datacube_entry_count, 32, "ZoneCompletionSnapshot.datacube_entry_count")?;
        for e in self.datacube_entries.iter() {
            (*e).encode(w)?;
        }
        let n_volume_entry_count = self.volume_entries.len();
        w.write_count(n_volume_entry_count, 32, "ZoneCompletionSnapshot.volume_entry_count")?;
        for e in self.volume_entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_datacube_entry_count = r.read_count(32, <ZoneCompletionEntry as Wire>::MIN_BITS, "ZoneCompletionSnapshot.datacube_entry_count")?;
        let mut f_datacube_entries = Vec::with_capacity(n_datacube_entry_count);
        for _ in 0..n_datacube_entry_count { f_datacube_entries.push(ZoneCompletionEntry::decode(r)?); }
        let n_volume_entry_count = r.read_count(32, <ZoneCompletionEntry as Wire>::MIN_BITS, "ZoneCompletionSnapshot.volume_entry_count")?;
        let mut f_volume_entries = Vec::with_capacity(n_volume_entry_count);
        for _ in 0..n_volume_entry_count { f_volume_entries.push(ZoneCompletionEntry::decode(r)?); }
        Ok(Self { datacube_entries: f_datacube_entries, volume_entries: f_volume_entries })
    }
}

impl Message for ZoneCompletionSnapshot {
    const OPCODE: u16 = 0x00E0;
    const NAME: &'static str = "ZoneCompletionSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00E1 ZoneCompletionUpdate (S2C).
///
/// Spec: `spec/protocol/0x00E1-ZoneCompletionUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_1404a7b30 (world dispatcher case 0x1403ee027)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneCompletionUpdate {
    /// Datacube.tbl row (maxid 887): a Chronicle (type 1) below its unlockCount is kept as partial with this mask, any other row becomes completed; then the client itself raises the combat-log Datacube event (kind 0x21: the local player, eDatacubeType = the row's type, bHasPieces 0)
    /// Wire: 14 bits.
    pub datacube_id: u16,
    /// pieces collected, bit = the world unit's checklist index (unit+0x35f8)
    /// Wire: 32 bits.
    pub progress_bitmask: u32,
}

impl Wire for ZoneCompletionUpdate {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.datacube_id as u64, 14, "ZoneCompletionUpdate.datacube_id")?;
        w.put(self.progress_bitmask as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_datacube_id = r.read_bits(14)? as u16;
        let f_progress_bitmask = r.read_bits(32)? as u32;
        Ok(Self { datacube_id: f_datacube_id, progress_bitmask: f_progress_bitmask })
    }
}

impl Message for ZoneCompletionUpdate {
    const OPCODE: u16 = 0x00E1;
    const NAME: &'static str = "ZoneCompletionUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00E2 ZoneCompletionJournalUpdate (S2C).
///
/// Spec: `spec/protocol/0x00E2-ZoneCompletionJournalUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_1404a7d40 (world dispatcher case 0x1403ee082)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneCompletionJournalUpdate {
    /// DatacubeVolume.tbl row (maxid 446): the mask replaces the volume's; then the client itself raises the combat-log Datacube event (kind 0x21: the local player, eDatacubeType 2 Journal, bHasPieces = the volume holds more than one datacube)
    /// Wire: 14 bits.
    pub volume_id: u16,
    /// pieces collected, bit = the world unit's checklist index (unit+0x35f8)
    /// Wire: 32 bits.
    pub progress_bitmask: u32,
}

impl Wire for ZoneCompletionJournalUpdate {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.volume_id as u64, 14, "ZoneCompletionJournalUpdate.volume_id")?;
        w.put(self.progress_bitmask as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_volume_id = r.read_bits(14)? as u16;
        let f_progress_bitmask = r.read_bits(32)? as u32;
        Ok(Self { volume_id: f_volume_id, progress_bitmask: f_progress_bitmask })
    }
}

impl Message for ZoneCompletionJournalUpdate {
    const OPCODE: u16 = 0x00E2;
    const NAME: &'static str = "ZoneCompletionJournalUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00E3 HeldKeyReport (C2S).
///
/// Spec: `spec/protocol/0x00E3-DefaultAttackRequest.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; sender `FUN_140397850 (the Farmer branch of the node handler ends here); layout only`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeldKeyReport {
    /// the same held-key flag as 0x009A's
    pub held: bool,
}

impl Wire for HeldKeyReport {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.held);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_held = r.read_bool()?;
        Ok(Self { held: f_held })
    }
}

impl Message for HeldKeyReport {
    const OPCODE: u16 = 0x00E3;
    const NAME: &'static str = "HeldKeyReport";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00E4 TargetPlayerResurrectCast (C2S).
///
/// Spec: `spec/protocol/0x00E4-TargetPlayerResurrectCast.md` (status derived).
///
/// Client functions: size `FUN_140001b70`; write `FUN_140001ba0`; senders `FUN_140397ce0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TargetPlayerResurrectCast {
}

impl Wire for TargetPlayerResurrectCast {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for TargetPlayerResurrectCast {
    const OPCODE: u16 = 0x00E4;
    const NAME: &'static str = "TargetPlayerResurrectCast";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00E6 CharacterDeleteResult (S2C).
///
/// Spec: `spec/protocol/0x00E6-CharacterDeleteResult.md` (status verified).
///
/// Client functions: read `FUN_14007fcf0`; handler `FUN_140020ea0 (state 2): removes the entry when result == 0 and fires CharacterDelete(result, value)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterDeleteResult {
    /// 0 = deleted
    /// Wire: 6 bits.
    pub result: u8,
    /// second CharacterDelete argument
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for CharacterDeleteResult {
    const MIN_BITS: usize = 6 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 6, "CharacterDeleteResult.result")?;
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(6)? as u8;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { result: f_result, value: f_value })
    }
}

impl Message for CharacterDeleteResult {
    const OPCODE: u16 = 0x00E6;
    const NAME: &'static str = "CharacterDeleteResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00E7 CharacterDisabled (S2C).
///
/// Spec: `spec/protocol/0x00E7-CharacterDisabled.md` (status verified).
///
/// Client functions: read `FUN_14007fde0`; handler `FUN_140020ea0: finds the entry by character_id, stores the flag at entry+0x2c4, fires CharacterDisabled(index+1, flag)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterDisabled {
    /// Wire: 64 bits.
    pub character_id: u64,
    pub disabled: bool,
}

impl Wire for CharacterDisabled {
    const MIN_BITS: usize = 64 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id as u64, 64);
        w.write_bool(self.disabled);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)? as u64;
        let f_disabled = r.read_bool()?;
        Ok(Self { character_id: f_character_id, disabled: f_disabled })
    }
}

impl Message for CharacterDisabled {
    const OPCODE: u16 = 0x00E7;
    const NAME: &'static str = "CharacterDisabled";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00E8 DuelAccept (C2S).
///
/// Spec: `spec/protocol/0x00E8-DuelAccept.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_140701150 (GameLib.AcceptDuel)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelAccept {
}

impl Wire for DuelAccept {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for DuelAccept {
    const OPCODE: u16 = 0x00E8;
    const NAME: &'static str = "DuelAccept";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00E9 DuelDecline (C2S).
///
/// Spec: `spec/protocol/0x00E9-DuelDecline.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_140701180 (GameLib.DeclineDuel)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelDecline {
}

impl Wire for DuelDecline {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for DuelDecline {
    const OPCODE: u16 = 0x00E9;
    const NAME: &'static str = "DuelDecline";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00EA DuelForfeit (C2S).
///
/// Spec: `spec/protocol/0x00EA-DuelForfeit.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_1407011b0 (GameLib.ForfeitDuel), FUN_14063e610 (/forfeit, /surrender, /yield)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelForfeit {
}

impl Wire for DuelForfeit {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for DuelForfeit {
    const OPCODE: u16 = 0x00EA;
    const NAME: &'static str = "DuelForfeit";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00EB DuelErrorNotify (S2C).
///
/// Spec: `spec/protocol/0x00EB-DuelErrorNotify.md` (status derived).
///
/// Client functions: read `FUN_14007e950`; handler `FUN_1403cbb60 (world dispatcher case 0x1403ed2d1)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelErrorNotify {
    /// duel error code `1..18` (`0` ignored in `FUN_1403cbb60`, switch `case 1..=18`: `1` self pending `0x75e9`, `2` target pending `0x69876`, `3` self in combat `0x754a`, `4` target in combat `0x6987a`, `5` self dueling `0x754b`, `6` target dueling `0x6987e`, `7` cannot duel `0x754c`, `8` too far `0x754d`, `9` wrong faction `0x754e`, `10` other phase `0x754f`, `11` ignoring you `0x757c`, `12` invalid target `0x5b5cd`, `13` cannot duel here `0x6989e`, `14` target cannot duel there `0x6989f`, `15` target ignoring duels `0x69a2e`, `16` self dead `0x8ff83`, `17` target dead `0x8ff84`, `18` cross-faction group `0xbae48`)
    /// Wire: 5 bits.
    pub error_code: u8,
}

impl Wire for DuelErrorNotify {
    const MIN_BITS: usize = 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.error_code as u64, 5, "DuelErrorNotify.error_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_error_code = r.read_bits(5)? as u8;
        Ok(Self { error_code: f_error_code })
    }
}

impl Message for DuelErrorNotify {
    const OPCODE: u16 = 0x00EB;
    const NAME: &'static str = "DuelErrorNotify";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00EC DuelInitiate (C2S).
///
/// Spec: `spec/protocol/0x00EC-DuelInitiate.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_140701120 (GameLib.InitiateDuel), FUN_14063e5e0 (/duel)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelInitiate {
}

impl Wire for DuelInitiate {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for DuelInitiate {
    const OPCODE: u16 = 0x00EC;
    const NAME: &'static str = "DuelInitiate";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00F0 ScanBotDismiss (C2S).
///
/// Spec: `spec/protocol/0x00F0-PathMessage00F0.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_1405712a0 (ScientistToggleScanBot with the bot out)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanBotDismiss {
}

impl Wire for ScanBotDismiss {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for ScanBotDismiss {
    const OPCODE: u16 = 0x00F0;
    const NAME: &'static str = "ScanBotDismiss";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00F1 WorldSettings (S2C).
///
/// Spec: `spec/protocol/0x00F1-WorldSettings.md` (status verified).
///
/// Client functions: read `FUN_1400a37d0`; handler `FUN_1403b67e0 (world dispatcher case 0x1403ec80b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldSettings {
    /// stored at world+0x6424; `GameLib.GetWorldDifficulty` returns it. An in-world world change (0x00AD) resets it to 2 until the next 0x00F1
    /// Wire: 2 bits.
    pub difficulty: u8,
    /// stored at world+0x6428; `GameLib.GetWorldPrimeLevel` returns it
    /// Wire: 32 bits.
    pub prime_level: u32,
    /// bit 0 -> world+0x642c (read by `GameLib.GetInstanceSettings`); bit 2 -> world+0x6434 and bit 3 -> world+0x6430: when either is set, the 0x0061 handler starts a timer (callbacks FUN_1403c9a70 / FUN_1403c9970, not read). Other bits unused by the handler
    /// Wire: 8 bits.
    pub flags: u8,
    /// clamped to 25..1000 and stored in DAT_140c3a004: the period of the client's movement-command timer (FUN_14057a2c0, see 0x0637). The client stamps each batch `clock + 2 x interval`
    /// Wire: 32 bits.
    pub movement_send_interval_ms: u32,
}

impl Wire for WorldSettings {
    const MIN_BITS: usize = 2 + 32 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.difficulty as u64, 2, "WorldSettings.difficulty")?;
        w.put(self.prime_level as u64, 32);
        w.put(self.flags as u64, 8);
        w.put(self.movement_send_interval_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_difficulty = r.read_bits(2)? as u8;
        let f_prime_level = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(8)? as u8;
        let f_movement_send_interval_ms = r.read_bits(32)? as u32;
        Ok(Self { difficulty: f_difficulty, prime_level: f_prime_level, flags: f_flags, movement_send_interval_ms: f_movement_send_interval_ms })
    }
}

impl Message for WorldSettings {
    const OPCODE: u16 = 0x00F1;
    const NAME: &'static str = "WorldSettings";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00F2 WorldLoaded (C2S).
///
/// Spec: `spec/protocol/0x00F2-WorldLoaded.md` (status verified).
///
/// Client functions: write `FUN_14007eea0 (15 bits)`; size `FUN_14007c610`; sender `FUN_1403e8000 (load state machine, load bit 0x10)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldLoaded {
    /// world+0x7150: the zone the controlled unit stands in (copied from controlled_unit+0x17e8 after FUN_1405b4e90 evaluates the unit's position). The same field is the `old`/`new` value of 0x063A
    /// Wire: 15 bits.
    pub zone_id: u16,
}

impl Wire for WorldLoaded {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.zone_id as u64, 15, "WorldLoaded.zone_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_zone_id = r.read_bits(15)? as u16;
        Ok(Self { zone_id: f_zone_id })
    }
}

impl Message for WorldLoaded {
    const OPCODE: u16 = 0x00F2;
    const NAME: &'static str = "WorldLoaded";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00F3 PathNodeActivate (C2S).
///
/// Spec: `spec/protocol/0x00F3-PlacePathBeacon.md` (status derived).
///
/// Client functions: write `FUN_14007b050`; size `FUN_14007b040`; sender `FUN_14056fbe0 (Explorer path action), FUN_1405700f0 (Settler path action)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathNodeActivate {
    /// PathMission row id. An incomplete mission of the current episode of type 3 (Area), 15 (Vista) or 27 (Scout) whose nearest unfinished node the player stands in.
    /// Wire: 15 bits.
    pub mission_id: u16,
    /// Index of that node in the mission's node list. The server should answer 0x06BB for the mission with this bit set in progress (inferred: bit = node index).
    /// Wire: 32 bits.
    pub node_index: u32,
}

impl Wire for PathNodeActivate {
    const MIN_BITS: usize = 15 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.mission_id as u64, 15, "PathNodeActivate.mission_id")?;
        w.put(self.node_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mission_id = r.read_bits(15)? as u16;
        let f_node_index = r.read_bits(32)? as u32;
        Ok(Self { mission_id: f_mission_id, node_index: f_node_index })
    }
}

impl Message for PathNodeActivate {
    const OPCODE: u16 = 0x00F3;
    const NAME: &'static str = "PathNodeActivate";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00F4 PowerMapCollected (S2C).
///
/// Spec: `spec/protocol/0x00F4-PathMessage00F4.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_140572430`; dispatch_case `0x1403ed142 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerMapCollected {
    /// PathExplorerPowerMap row id (= the objectId of a PowerMap, type 18, mission). The mission must be active (current episode, incomplete), else the message does nothing. Effect: collected count + 1 (this client-side count is the mission's GetNumCompleted; 0x06BB progress is not used for type 18) and PlayerPathMissionAdvanced(mission).
    /// Wire: 14 bits.
    pub power_map_id: u16,
}

impl Wire for PowerMapCollected {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.power_map_id as u64, 14, "PowerMapCollected.power_map_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_power_map_id = r.read_bits(14)? as u16;
        Ok(Self { power_map_id: f_power_map_id })
    }
}

impl Message for PowerMapCollected {
    const OPCODE: u16 = 0x00F4;
    const NAME: &'static str = "PowerMapCollected";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00F5 PowerMapStarted (S2C).
///
/// Spec: `spec/protocol/0x00F5-PathMessage00F5.md` (status verified).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_140572360`; dispatch_case `0x1403ed11a (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerMapStarted {
    /// PathExplorerPowerMap row id (= the objectId of a PowerMap, type 18, mission). The mission must be active (current episode, incomplete), else the message does nothing.
    /// Wire: 14 bits.
    pub power_map_id: u16,
    /// The unit to track: tracked unit = unit_id, in-start-area = 0, PlayerPathExplorerPowerMapStarted(mission, unit). IsExplorerPowerMapActive = tracked unit != 0.
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for PowerMapStarted {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.power_map_id as u64, 14, "PowerMapStarted.power_map_id")?;
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_power_map_id = r.read_bits(14)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { power_map_id: f_power_map_id, unit_id: f_unit_id })
    }
}

impl Message for PowerMapStarted {
    const OPCODE: u16 = 0x00F5;
    const NAME: &'static str = "PowerMapStarted";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00F6 PowerMapEntered (S2C).
///
/// Spec: `spec/protocol/0x00F6-PathMessage00F6.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_1405725f0`; dispatch_case `0x1403ed1ba (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerMapEntered {
    /// PathExplorerPowerMap row id (= the objectId of a PowerMap, type 18, mission). The mission must be active (current episode, incomplete), else the message does nothing. Effect: in-start-area = 1 (IsExplorerPowerMapReady; it makes the path action send C2S 0x00F9) and PlayerPathExplorerPowerMapEntered(mission).
    /// Wire: 14 bits.
    pub power_map_id: u16,
}

impl Wire for PowerMapEntered {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.power_map_id as u64, 14, "PowerMapEntered.power_map_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_power_map_id = r.read_bits(14)? as u16;
        Ok(Self { power_map_id: f_power_map_id })
    }
}

impl Message for PowerMapEntered {
    const OPCODE: u16 = 0x00F6;
    const NAME: &'static str = "PowerMapEntered";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00F7 PowerMapExited (S2C).
///
/// Spec: `spec/protocol/0x00F7-PathMessage00F7.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_140572670`; dispatch_case `0x1403ed1e2 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerMapExited {
    /// PathExplorerPowerMap row id (= the objectId of a PowerMap, type 18, mission). The mission must be active (current episode, incomplete), else the message does nothing. Effect: in-start-area = 0 and PlayerPathExplorerPowerMapExited(mission).
    /// Wire: 14 bits.
    pub power_map_id: u16,
}

impl Wire for PowerMapExited {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.power_map_id as u64, 14, "PowerMapExited.power_map_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_power_map_id = r.read_bits(14)? as u16;
        Ok(Self { power_map_id: f_power_map_id })
    }
}

impl Message for PowerMapExited {
    const OPCODE: u16 = 0x00F7;
    const NAME: &'static str = "PowerMapExited";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00F8 PowerMapFailed (S2C).
///
/// Spec: `spec/protocol/0x00F8-PathMessage00F8.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_140572550`; dispatch_case `0x1403ed192 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerMapFailed {
    /// PathExplorerPowerMap row id (= the objectId of a PowerMap, type 18, mission). The mission must be active (current episode, incomplete), else the message does nothing. Effect: tracked unit, collected count and waiting are reset to 0 and PlayerPathExplorerPowerMapFailed(mission).
    /// Wire: 14 bits.
    pub power_map_id: u16,
}

impl Wire for PowerMapFailed {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.power_map_id as u64, 14, "PowerMapFailed.power_map_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_power_map_id = r.read_bits(14)? as u16;
        Ok(Self { power_map_id: f_power_map_id })
    }
}

impl Message for PowerMapFailed {
    const OPCODE: u16 = 0x00F8;
    const NAME: &'static str = "PowerMapFailed";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00F9 PowerMapStartRequest (C2S).
///
/// Spec: `spec/protocol/0x00F9-PathMessage00F9.md` (status verified).
///
/// Client functions: write `FUN_14007a610`; size `FUN_14007a600`; sender `FUN_14056fbe0 (Explorer path action)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerMapStartRequest {
    /// PathExplorerPowerMap row id (= the objectId of the PowerMap, type 18, mission). Sent by the Explorer path action when no node is in reach and the mission has in-start-area set (0x00F6).
    /// Wire: 14 bits.
    pub power_map_id: u16,
}

impl Wire for PowerMapStartRequest {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.power_map_id as u64, 14, "PowerMapStartRequest.power_map_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_power_map_id = r.read_bits(14)? as u16;
        Ok(Self { power_map_id: f_power_map_id })
    }
}

impl Message for PowerMapStartRequest {
    const OPCODE: u16 = 0x00F9;
    const NAME: &'static str = "PowerMapStartRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00FA PowerMapWaiting (S2C).
///
/// Spec: `spec/protocol/0x00FA-PathMessage00FA.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_1405724b0`; dispatch_case `0x1403ed16a (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PowerMapWaiting {
    /// PathExplorerPowerMap row id (= the objectId of a PowerMap, type 18, mission). The mission must be active (current episode, incomplete), else the message does nothing. Effect: waiting = 1 and PlayerPathExplorerPowerMapWaiting(mission, PathExplorerPowerMap.victoryPauseMS) (a GameFormula default when that is 0).
    /// Wire: 14 bits.
    pub power_map_id: u16,
}

impl Wire for PowerMapWaiting {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.power_map_id as u64, 14, "PowerMapWaiting.power_map_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_power_map_id = r.read_bits(14)? as u16;
        Ok(Self { power_map_id: f_power_map_id })
    }
}

impl Message for PowerMapWaiting {
    const OPCODE: u16 = 0x00FA;
    const NAME: &'static str = "PowerMapWaiting";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00FB FallReport (C2S).
///
/// Spec: `spec/protocol/0x00FB-FallReport.md` (status derived).
///
/// Client functions: write `FUN_1400896f0 (32 bits)`; size `FUN_14007d000`; sender `FUN_1403a25c0 (per-frame local movement update)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FallReport {
    /// a positive float from the movement step result (step+0x48); only sent when > 0 and the unit's kind (unit+0x80) is not 0x17. Candidate: fall distance; not confirmed
    pub value: f32,
}

impl Wire for FallReport {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_value = r.read_f32()?;
        Ok(Self { value: f_value })
    }
}

impl Message for FallReport {
    const OPCODE: u16 = 0x00FB;
    const NAME: &'static str = "FallReport";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00FC BelowWorldReport (C2S).
///
/// Spec: `spec/protocol/0x00FC-BelowWorldReport.md` (status derived).
///
/// Client functions: write `FUN_14008b880`; size `FUN_1400847a0`; sender `FUN_1403a25c0 (per-frame local movement update), FUN_140640f60`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BelowWorldReport {
    /// a flag from the caller (not derived)
    pub unknown_0: bool,
    /// taken from the object at world+0x71a0 (+0x40..+0x48), which the same code just set to the unit's position with the height replaced by the computed floor
    pub position: Vector3,
}

impl Wire for BelowWorldReport {
    const MIN_BITS: usize = 1 + <Vector3 as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.unknown_0);
        self.position.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bool()?;
        let f_position = Vector3::decode(r)?;
        Ok(Self { unknown_0: f_unknown_0, position: f_position })
    }
}

impl Message for BelowWorldReport {
    const OPCODE: u16 = 0x00FC;
    const NAME: &'static str = "BelowWorldReport";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00FE CharacterFlagsUpdate (S2C).
///
/// Spec: `spec/protocol/0x00FE-CharacterFlagsUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef871)`; uses `FUN_1400ea3e0 (CharacterFlagsUpdated), FUN_140701260 (GameLib.IsIgnoringDuelRequests)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterFlagsUpdate {
    /// character flags stored at `world + 0x6328` (`+0x00`; `(flags >> 3) & 1` = `GameLib.IsIgnoringDuelRequests()` `FUN_140701260`)
    /// Wire: 32 bits.
    pub character_flags: u32,
}

impl Wire for CharacterFlagsUpdate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_flags = r.read_bits(32)? as u32;
        Ok(Self { character_flags: f_character_flags })
    }
}

impl Message for CharacterFlagsUpdate {
    const OPCODE: u16 = 0x00FE;
    const NAME: &'static str = "CharacterFlagsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00FF TaxiTravel (C2S).
///
/// Spec: `spec/protocol/0x00FF-TaxiTravel.md` (status verified).
///
/// Client functions: write `FUN_140089490`; size `FUN_140089470`; sender `FUN_1404acfa0 (Lua `Unit:PurchaseFlightPath(idNode)` FUN_14065e6c0), FUN_1404ad250 (Lua `Unit:TakeShuttle()` FUN_14065e720)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaxiTravel {
    /// route ids in travel order (first dword of each route object the path search returns; candidate table `TaxiRoute.tbl`). A shuttle sends exactly one
    pub taxi_route_ids: Vec<u32>,
}

impl Wire for TaxiTravel {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.taxi_route_ids.len();
        w.write_count(n_count, 32, "TaxiTravel.count")?;
        for e in self.taxi_route_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, 32, "TaxiTravel.count")?;
        let mut f_taxi_route_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_taxi_route_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { taxi_route_ids: f_taxi_route_ids })
    }
}

impl Message for TaxiTravel {
    const OPCODE: u16 = 0x00FF;
    const NAME: &'static str = "TaxiTravel";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0106 GenericError (S2C).
///
/// Spec: `spec/protocol/0x0106-GenericError.md` (status verified).
///
/// Client functions: read `FUN_14008d560`; handler `FUN_1403cc530 (world dispatcher case 0x1403ef16f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenericError {
    /// `GameLib.CodeEnumGenericError`. Vendor and inventory: 11 Vendor_StackSize, 13 Vendor_SoldOut, 14 Vendor_UnknownItem, 15 Vendor_FailedPreReq, 16 Vendor_NotAVendor, 17 Vendor_TooFar, 18 Vendor_BadItemRec, 19 Vendor_NotEnoughToFillQuantity, 20 Vendor_NotEnoughCash, 21 Vendor_UniqueConstraint, 22 Vendor_ItemLocked, 23 Vendor_IWontBuyThat, 24 Vendor_NoQuantity, 25 Vendor_BagIsNotEmpty, 26 Item_OverFlowChestCreated, 27 Item_InventoryFull, 28 Item_UnknownItem, 29 Item_QuestViolation, 30 Item_Unique, 55 Vendor_CuratorOnlyBuysRelics, 56 Vendor_CannotBuyRelics, 58 Vendor_NoBuyer, 59 Vendor_NoVendor, 76 Faction_NotEnoughRep, 84 Item_NeedsRepair. Full list in the evidence notes
    /// Wire: 8 bits.
    pub error: u8,
}

impl Wire for GenericError {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.error as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_error = r.read_bits(8)? as u8;
        Ok(Self { error: f_error })
    }
}

impl Message for GenericError {
    const OPCODE: u16 = 0x0106;
    const NAME: &'static str = "GenericError";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0109 HazardNotify (S2C).
///
/// Spec: `spec/protocol/0x0109-HazardNotify.md` (status derived).
///
/// Client functions: read `FUN_14008ed20`; handler `FUN_1404a6560 (world dispatcher case 0x1403ef2c6)`; uses `FUN_1404a5f90`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HazardNotify {
    /// Hazard.tbl row ID (+0x00; unused when action == 3)
    /// Wire: 14 bits.
    pub hazard_id: u16,
    /// 0 = enable (requires prior 0x010A entry), 1 = remove single, 2 = schedule UI refresh, 3 = clear all active hazards (+0x04)
    /// Wire: 3 bits.
    pub action: u8,
}

impl Wire for HazardNotify {
    const MIN_BITS: usize = 14 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.hazard_id as u64, 14, "HazardNotify.hazard_id")?;
        w.write_uint(self.action as u64, 3, "HazardNotify.action")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_hazard_id = r.read_bits(14)? as u16;
        let f_action = r.read_bits(3)? as u8;
        Ok(Self { hazard_id: f_hazard_id, action: f_action })
    }
}

impl Message for HazardNotify {
    const OPCODE: u16 = 0x0109;
    const NAME: &'static str = "HazardNotify";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x010A HazardStateUpdate (S2C).
///
/// Spec: `spec/protocol/0x010A-HazardStateUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400ab260`; write `FUN_1400ab180 (uncalled)`; size `FUN_1400ab150`; handler `FUN_1404a63a0 (world dispatcher case 0x1403ef2b7)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HazardStateUpdate {
    /// active hazard meter records (200 bits each via FUN_1400aaff0)
    pub entries: Vec<HazardStateEntry>,
}

impl Wire for HazardStateUpdate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "HazardStateUpdate.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <HazardStateEntry as Wire>::MIN_BITS, "HazardStateUpdate.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(HazardStateEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for HazardStateUpdate {
    const OPCODE: u16 = 0x010A;
    const NAME: &'static str = "HazardStateUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x010B HazardRegionMarkersUpdate (S2C).
///
/// Spec: `spec/protocol/0x010B-HazardRegionMarkersUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400ab6a0`; write `FUN_1400ab4d0 (uncalled)`; size `FUN_1400ab470`; handler `FUN_1404a67a0 (world dispatcher case 0x1403ef2d5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HazardRegionMarkersUpdate {
    /// per-hazard scale/offset modifiers indexed by Hazard.tbl ID (65 bits each via FUN_1400ab410; client buffer capacity = max_id + 1 = 260)
    pub primary_points: Vec<HazardMarkerPoint>,
    /// per-hazardTypeEnum scale/offset modifiers indexed by hazard_type 0..5 (65 bits each via FUN_1400ab410; client buffer capacity = 5)
    pub secondary_points: Vec<HazardMarkerPoint>,
}

impl Wire for HazardRegionMarkersUpdate {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_primary_count = self.primary_points.len();
        w.write_count(n_primary_count, 32, "HazardRegionMarkersUpdate.primary_count")?;
        for e in self.primary_points.iter() {
            (*e).encode(w)?;
        }
        let n_secondary_count = self.secondary_points.len();
        w.write_count(n_secondary_count, 32, "HazardRegionMarkersUpdate.secondary_count")?;
        for e in self.secondary_points.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_primary_count = r.read_count(32, <HazardMarkerPoint as Wire>::MIN_BITS, "HazardRegionMarkersUpdate.primary_count")?;
        let mut f_primary_points = Vec::with_capacity(n_primary_count);
        for _ in 0..n_primary_count { f_primary_points.push(HazardMarkerPoint::decode(r)?); }
        let n_secondary_count = r.read_count(32, <HazardMarkerPoint as Wire>::MIN_BITS, "HazardRegionMarkersUpdate.secondary_count")?;
        let mut f_secondary_points = Vec::with_capacity(n_secondary_count);
        for _ in 0..n_secondary_count { f_secondary_points.push(HazardMarkerPoint::decode(r)?); }
        Ok(Self { primary_points: f_primary_points, secondary_points: f_secondary_points })
    }
}

impl Message for HazardRegionMarkersUpdate {
    const OPCODE: u16 = 0x010B;
    const NAME: &'static str = "HazardRegionMarkersUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x010E HousingIdentifiers (S2C).
///
/// Spec: `spec/protocol/0x010E-HousingIdentifiers.md` (status derived).
///
/// Client functions: read `FUN_14008e610`; handler `FUN_1403cd6d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingIdentifiers {
    /// world+0x7508: IsResidenceOwner = non-zero
    /// Wire: 64 bits.
    pub owned_residence_id: u64,
    /// world+0x7510, no reader found
    /// Wire: 64 bits.
    pub unknown_8: u64,
    /// world+0x7518 privacy: 0x2 NeighborsOnly, 0x4 RoommatesOnly, 0x1 Private, else Public
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for HousingIdentifiers {
    const MIN_BITS: usize = 64 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.owned_residence_id as u64, 64);
        w.put(self.unknown_8 as u64, 64);
        w.put(self.flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_owned_residence_id = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(64)? as u64;
        let f_flags = r.read_bits(32)? as u32;
        Ok(Self { owned_residence_id: f_owned_residence_id, unknown_8: f_unknown_8, flags: f_flags })
    }
}

impl Message for HousingIdentifiers {
    const OPCODE: u16 = 0x010E;
    const NAME: &'static str = "HousingIdentifiers";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0110 GenericErrorForUnit (S2C).
///
/// Spec: `spec/protocol/0x0110-GenericErrorForUnit.md` (status derived).
///
/// Client functions: read `FUN_14008de70`; handler `FUN_1403cc530, called from the world dispatcher case 0x1403ef0ab`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenericErrorForUnit {
    /// must equal the local player's unit id, otherwise the message is ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// not read by the handler (candidate from the width: an item id)
    /// Wire: 18 bits.
    pub unknown_4: u32,
    /// not read by the handler
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// `GameLib.CodeEnumGenericError`, as in 0x0106
    /// Wire: 8 bits.
    pub error: u8,
}

impl Wire for GenericErrorForUnit {
    const MIN_BITS: usize = 32 + 18 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.unknown_4 as u64, 18, "GenericErrorForUnit.unknown_4")?;
        w.put(self.unknown_8 as u64, 32);
        w.put(self.error as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(18)? as u32;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_error = r.read_bits(8)? as u8;
        Ok(Self { unit_id: f_unit_id, unknown_4: f_unknown_4, unknown_8: f_unknown_8, error: f_error })
    }
}

impl Message for GenericErrorForUnit {
    const OPCODE: u16 = 0x0110;
    const NAME: &'static str = "GenericErrorForUnit";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0111 ItemAdd (S2C).
///
/// Spec: `spec/protocol/0x0111-ItemAdd.md` (status derived).
///
/// Client functions: read `FUN_14008cda0 (nested FUN_14008c0d0)`; handler `FUN_1403b8380 (world dispatcher case 0x1403eeef2)`; uses `FUN_1403b77d0 (creates the item object), FUN_1403b8060 (events), FUN_1403b7d40 (replaces an occupant)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAdd {
    /// the item and where it goes
    pub item: ItemRecord,
    /// why. `Item.CodeEnumItemUpdateReason` (table 0x140c33530): 0 StackSplit, 1 ConsumeCharge, 2 SpellReagent, 3 Transform, 4 Cheat, 5 Salvage, 6 Extract, 7 Vendor, 8 Quest, 9 SpellEffect, 10 Script, 11 PathReward, 12 ResourceConversion, 13 Auction, 14 MaterialBagConversion, 15 Loot, 16 Buyback, 17 Crafting, 18 NewCharacter, 19 PublicEvent, 20 Mail, 21 PlayerRequested, 22 GuildBank, 23 Trade, 24 HousingCrate, 26 Expired, 27 Gadget, 28 AltSpell, 29 Challenge, 36 PathExplorerReward, 38 LootForge, 39 RewardTrack, 40 MatchingReward, 42 ItemDeprecation, 43 PublicEventObjective, 44 MTXChest, 47 GenericUnlock, 48 RewardRotation; 49 is the client's own 'no reason' default
    /// Wire: 6 bits.
    pub reason: u8,
}

impl Wire for ItemAdd {
    const MIN_BITS: usize = <ItemRecord as Wire>::MIN_BITS + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.item.encode(w)?;
        w.write_uint(self.reason as u64, 6, "ItemAdd.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item = ItemRecord::decode(r)?;
        let f_reason = r.read_bits(6)? as u8;
        Ok(Self { item: f_item, reason: f_reason })
    }
}

impl Message for ItemAdd {
    const OPCODE: u16 = 0x0111;
    const NAME: &'static str = "ItemAdd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0112 PublicEventJoin (S2C).
///
/// Spec: `spec/protocol/0x0112-PublicEventJoin.md` (status derived).
///
/// Client functions: read `FUN_14007b620`; handler `FUN_1405f2ae0 (activates the event, plays sound 0x6c, fires PublicEventStart)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventJoin {
    /// PublicEvent.tbl row
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// PublicEventTeam.tbl row (event+0xb8, GetJoinedTeam); 0 = none
    /// Wire: 14 bits.
    pub joined_team_id: u16,
    /// the event clock: event+0x20 = now - this (GetElapsedTime, DungeonMedals' mm:ss)
    /// Wire: 32 bits.
    pub elapsed_time_ms: u32,
    pub timer_paused: bool,
    /// the objectives' initial state (FUN_14007b490 each)
    pub objectives: Vec<PublicEventObjectiveEntry>,
    /// event-level WorldLocation2 rows (raw block, FUN_140337160)
    pub location_ids: Vec<u32>,
    /// PublicEventRewardType 0..5 (4 TieredMedals) at event+0x88 (GetRewardType)
    /// Wire: 32 bits.
    pub reward_type: u32,
    /// Bronze, Silver, Gold medal-point thresholds (event+0x8c..+0x97, GetRewardThreshold; raw block FUN_140337160)
    pub reward_thresholds: [u32; 3],
    /// WorldZone.tbl row at event+0x1f0 (hint arrows, GetLocations)
    /// Wire: 14 bits.
    pub world_zone_id: u16,
}

impl Wire for PublicEventJoin {
    const MIN_BITS: usize = 14 + 14 + 32 + 1 + 32 + 32 + 32 + 3 * (32) + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventJoin.public_event_id")?;
        w.write_uint(self.joined_team_id as u64, 14, "PublicEventJoin.joined_team_id")?;
        w.put(self.elapsed_time_ms as u64, 32);
        w.write_bool(self.timer_paused);
        let n_objective_count = self.objectives.len();
        w.write_count(n_objective_count, 32, "PublicEventJoin.objective_count")?;
        for e in self.objectives.iter() {
            (*e).encode(w)?;
        }
        let n_location_count = self.location_ids.len();
        w.write_count(n_location_count, 32, "PublicEventJoin.location_count")?;
        for e in self.location_ids.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.reward_type as u64, 32);
        for e in self.reward_thresholds.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.world_zone_id as u64, 14, "PublicEventJoin.world_zone_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_joined_team_id = r.read_bits(14)? as u16;
        let f_elapsed_time_ms = r.read_bits(32)? as u32;
        let f_timer_paused = r.read_bool()?;
        let n_objective_count = r.read_count(32, <PublicEventObjectiveEntry as Wire>::MIN_BITS, "PublicEventJoin.objective_count")?;
        let mut f_objectives = Vec::with_capacity(n_objective_count);
        for _ in 0..n_objective_count { f_objectives.push(PublicEventObjectiveEntry::decode(r)?); }
        let n_location_count = r.read_count(32, 32, "PublicEventJoin.location_count")?;
        let mut f_location_ids = Vec::with_capacity(n_location_count);
        for _ in 0..n_location_count { f_location_ids.push(r.read_bits(32)? as u32); }
        let f_reward_type = r.read_bits(32)? as u32;
        let f_reward_thresholds = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_world_zone_id = r.read_bits(14)? as u16;
        Ok(Self { public_event_id: f_public_event_id, joined_team_id: f_joined_team_id, elapsed_time_ms: f_elapsed_time_ms, timer_paused: f_timer_paused, objectives: f_objectives, location_ids: f_location_ids, reward_type: f_reward_type, reward_thresholds: f_reward_thresholds, world_zone_id: f_world_zone_id })
    }
}

impl Message for PublicEventJoin {
    const OPCODE: u16 = 0x0112;
    const NAME: &'static str = "PublicEventJoin";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0113 PublicEventLeave (S2C).
///
/// Spec: `spec/protocol/0x0113-PublicEventLeave.md` (status derived).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_1405f2e90 (fires PublicEventLeave(peEvent, eReason), resets the event)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventLeave {
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// PublicEventParticipantRemoveReason: 0 LeftArea, 1 Killed, 2 Kicked, 3 Complete
    /// Wire: 32 bits.
    pub reason: u32,
}

impl Wire for PublicEventLeave {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventLeave.public_event_id")?;
        w.put(self.reason as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_reason = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, reason: f_reason })
    }
}

impl Message for PublicEventLeave {
    const OPCODE: u16 = 0x0113;
    const NAME: &'static str = "PublicEventLeave";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0114 DuelLeftArea (S2C).
///
/// Spec: `spec/protocol/0x0114-DuelLeftArea.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_14042cfb0 (world dispatcher case 0x1403ed2e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelLeftArea {
}

impl Wire for DuelLeftArea {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for DuelLeftArea {
    const OPCODE: u16 = 0x0114;
    const NAME: &'static str = "DuelLeftArea";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0116 CreateOptionList (S2C).
///
/// Spec: `spec/protocol/0x0116-CreateOptionList.md` (status derived).
///
/// Client functions: read `FUN_14007fe30`; handler `FUN_140023230 copies the entries into the list at +0x118`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateOptionList {
    /// see CreateOption64
    pub entries: Vec<CreateOption64>,
}

impl Wire for CreateOptionList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "CreateOptionList.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <CreateOption64 as Wire>::MIN_BITS, "CreateOptionList.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(CreateOption64::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for CreateOptionList {
    const OPCODE: u16 = 0x0116;
    const NAME: &'static str = "CreateOptionList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0117 CharacterList (S2C).
///
/// Spec: `spec/protocol/0x0117-CharacterList.md` (status derived).
///
/// Client functions: read `FUN_14007fab0`; handler `FUN_140021540 fires CharacterList; CharacterScreenLib.HasReceivedCharacterList turns true`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterList {
    /// Wire: 64 bits.
    pub unknown_0: u64,
    /// see CharacterEntry
    pub characters: Vec<CharacterEntry>,
    /// raw u32 array; FUN_1400291a0 stores it at handler+0xe8
    pub list_b: Vec<u32>,
    /// raw u32 array; stored at handler+0xf8
    pub list_c: Vec<u32>,
    /// stored at handler+0x1e0; FUN_140023400 copies it to the current realm id (DAT_140c635f0+0x1680) when a character is selected
    /// Wire: 14 bits.
    pub realm_id: u16,
    /// nested FUN_1400852f0, first field; stored at +0x200
    /// Wire: 14 bits.
    pub unknown_40: u16,
    /// nested FUN_1400852f0, second field; stored at +0x208 and compared with each entry's character_id
    /// Wire: 64 bits.
    pub last_character_id: u64,
    /// if non-zero, added to the client clock DAT_140c636a8 (a relative time)
    /// Wire: 32 bits.
    pub unknown_50: u32,
    /// stored at +0x218
    /// Wire: 32 bits.
    pub unknown_54: u32,
    /// passed as the CharacterList event's first argument
    /// Wire: 32 bits.
    pub unknown_58: u32,
    /// stored at +0x238
    /// Wire: 32 bits.
    pub unknown_5c: u32,
    /// stored at +0x23c
    /// Wire: 14 bits.
    pub unknown_60: u16,
    pub unknown_64: bool,
}

impl Wire for CharacterList {
    const MIN_BITS: usize = 64 + 32 + 32 + 32 + 14 + 14 + 64 + 32 + 32 + 32 + 32 + 14 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 64);
        let n_character_count = self.characters.len();
        w.write_count(n_character_count, 32, "CharacterList.character_count")?;
        for e in self.characters.iter() {
            (*e).encode(w)?;
        }
        let n_count_b = self.list_b.len();
        w.write_count(n_count_b, 32, "CharacterList.count_b")?;
        for e in self.list_b.iter() {
            w.put(*e as u64, 32);
        }
        let n_count_c = self.list_c.len();
        w.write_count(n_count_c, 32, "CharacterList.count_c")?;
        for e in self.list_c.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.realm_id as u64, 14, "CharacterList.realm_id")?;
        w.write_uint(self.unknown_40 as u64, 14, "CharacterList.unknown_40")?;
        w.put(self.last_character_id as u64, 64);
        w.put(self.unknown_50 as u64, 32);
        w.put(self.unknown_54 as u64, 32);
        w.put(self.unknown_58 as u64, 32);
        w.put(self.unknown_5c as u64, 32);
        w.write_uint(self.unknown_60 as u64, 14, "CharacterList.unknown_60")?;
        w.write_bool(self.unknown_64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(64)? as u64;
        let n_character_count = r.read_count(32, <CharacterEntry as Wire>::MIN_BITS, "CharacterList.character_count")?;
        let mut f_characters = Vec::with_capacity(n_character_count);
        for _ in 0..n_character_count { f_characters.push(CharacterEntry::decode(r)?); }
        let n_count_b = r.read_count(32, 32, "CharacterList.count_b")?;
        let mut f_list_b = Vec::with_capacity(n_count_b);
        for _ in 0..n_count_b { f_list_b.push(r.read_bits(32)? as u32); }
        let n_count_c = r.read_count(32, 32, "CharacterList.count_c")?;
        let mut f_list_c = Vec::with_capacity(n_count_c);
        for _ in 0..n_count_c { f_list_c.push(r.read_bits(32)? as u32); }
        let f_realm_id = r.read_bits(14)? as u16;
        let f_unknown_40 = r.read_bits(14)? as u16;
        let f_last_character_id = r.read_bits(64)? as u64;
        let f_unknown_50 = r.read_bits(32)? as u32;
        let f_unknown_54 = r.read_bits(32)? as u32;
        let f_unknown_58 = r.read_bits(32)? as u32;
        let f_unknown_5c = r.read_bits(32)? as u32;
        let f_unknown_60 = r.read_bits(14)? as u16;
        let f_unknown_64 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0, characters: f_characters, list_b: f_list_b, list_c: f_list_c, realm_id: f_realm_id, unknown_40: f_unknown_40, last_character_id: f_last_character_id, unknown_50: f_unknown_50, unknown_54: f_unknown_54, unknown_58: f_unknown_58, unknown_5c: f_unknown_5c, unknown_60: f_unknown_60, unknown_64: f_unknown_64 })
    }
}

impl Message for CharacterList {
    const OPCODE: u16 = 0x0117;
    const NAME: &'static str = "CharacterList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x011C LootBindCheck (S2C).
///
/// Spec: `spec/protocol/0x011C-LootBindCheck.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_14039cee0 (world dispatcher case 0x1403ec90b)`; uses `FUN_140430e00 (fires `LootBindcheck`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootBindCheck {
    /// not read by the handler (candidate: the owner unit, as in 0x014F)
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// the drop; looked up in the loot manager
    /// Wire: 32 bits.
    pub loot_id: u32,
}

impl Wire for LootBindCheck {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.put(self.loot_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_loot_id = r.read_bits(32)? as u32;
        Ok(Self { unknown_0: f_unknown_0, loot_id: f_loot_id })
    }
}

impl Message for LootBindCheck {
    const OPCODE: u16 = 0x011C;
    const NAME: &'static str = "LootBindCheck";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x011E MailDelete (C2S).
///
/// Spec: `spec/protocol/0x011E-MailDeleteRequest.md` (status derived).
///
/// Client functions: write `FUN_14008a070`; sender `FUN_14062ad80 (mail:DeleteMessage, DeleteMultipleMessages); answered with 0x05A7 or 0x05A2`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailDelete {
    /// u64[count] written as raw bytes (FUN_1403360d0)
    pub mail_ids: Vec<u64>,
}

impl Wire for MailDelete {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_mail_count = self.mail_ids.len();
        w.write_count(n_mail_count, 32, "MailDelete.mail_count")?;
        for e in self.mail_ids.iter() {
            w.put(*e as u64, 64);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_mail_count = r.read_count(32, 64, "MailDelete.mail_count")?;
        let mut f_mail_ids = Vec::with_capacity(n_mail_count);
        for _ in 0..n_mail_count { f_mail_ids.push(r.read_bits(64)? as u64); }
        Ok(Self { mail_ids: f_mail_ids })
    }
}

impl Message for MailDelete {
    const OPCODE: u16 = 0x011E;
    const NAME: &'static str = "MailDelete";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0122 MailMarkRead (C2S).
///
/// Spec: `spec/protocol/0x0122-MailMarkReadRequest.md` (status derived).
///
/// Client functions: write `FUN_14008a070`; sender `FUN_14062b0b0 (mail:MarkAsRead, MarkMultipleMessagesAsRead); the client sets the read flag itself`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailMarkRead {
    /// u64[count] written as raw bytes (FUN_1403360d0)
    pub mail_ids: Vec<u64>,
}

impl Wire for MailMarkRead {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_mail_count = self.mail_ids.len();
        w.write_count(n_mail_count, 32, "MailMarkRead.mail_count")?;
        for e in self.mail_ids.iter() {
            w.put(*e as u64, 64);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_mail_count = r.read_count(32, 64, "MailMarkRead.mail_count")?;
        let mut f_mail_ids = Vec::with_capacity(n_mail_count);
        for _ in 0..n_mail_count { f_mail_ids.push(r.read_bits(64)? as u64); }
        Ok(Self { mail_ids: f_mail_ids })
    }
}

impl Message for MailMarkRead {
    const OPCODE: u16 = 0x0122;
    const NAME: &'static str = "MailMarkRead";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0123 MailPayCod (C2S).
///
/// Spec: `spec/protocol/0x0123-MailPayCoDRequest.md` (status derived).
///
/// Client functions: write `FUN_140082d90`; sender `FUN_14062b000 (mail:PayCoD): {mail, manager+0}`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailPayCod {
    /// Wire: 64 bits.
    pub mail_id: u64,
    /// the nearest mailbox (manager+0)
    /// Wire: 32 bits.
    pub mailbox_unit_id: u32,
}

impl Wire for MailPayCod {
    const MIN_BITS: usize = 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.mail_id as u64, 64);
        w.put(self.mailbox_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mail_id = r.read_bits(64)? as u64;
        let f_mailbox_unit_id = r.read_bits(32)? as u32;
        Ok(Self { mail_id: f_mail_id, mailbox_unit_id: f_mailbox_unit_id })
    }
}

impl Message for MailPayCod {
    const OPCODE: u16 = 0x0123;
    const NAME: &'static str = "MailPayCod";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0124 MailReturn (C2S).
///
/// Spec: `spec/protocol/0x0124-MailReturnRequest.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_14062acc0 (mail:ReturnToSender)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailReturn {
    /// Wire: 64 bits.
    pub mail_id: u64,
}

impl Wire for MailReturn {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.mail_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mail_id = r.read_bits(64)? as u64;
        Ok(Self { mail_id: f_mail_id })
    }
}

impl Message for MailReturn {
    const OPCODE: u16 = 0x0124;
    const NAME: &'static str = "MailReturn";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0125 MailTakeAll (C2S).
///
/// Spec: `spec/protocol/0x0125-MailTakeAllRequest.md` (status derived).
///
/// Client functions: write `FUN_140089ed0`; sender `FUN_14062aa70 (mail:TakeAllAttachments, TakeAllAttachmentsFromMultipleMessages)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailTakeAll {
    /// u64[count] written as raw bytes (FUN_1403360d0)
    pub mail_ids: Vec<u64>,
    /// the nearest mailbox (manager+0)
    /// Wire: 32 bits.
    pub mailbox_unit_id: u32,
}

impl Wire for MailTakeAll {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_mail_count = self.mail_ids.len();
        w.write_count(n_mail_count, 32, "MailTakeAll.mail_count")?;
        for e in self.mail_ids.iter() {
            w.put(*e as u64, 64);
        }
        w.put(self.mailbox_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_mail_count = r.read_count(32, 64, "MailTakeAll.mail_count")?;
        let mut f_mail_ids = Vec::with_capacity(n_mail_count);
        for _ in 0..n_mail_count { f_mail_ids.push(r.read_bits(64)? as u64); }
        let f_mailbox_unit_id = r.read_bits(32)? as u32;
        Ok(Self { mail_ids: f_mail_ids, mailbox_unit_id: f_mailbox_unit_id })
    }
}

impl Message for MailTakeAll {
    const OPCODE: u16 = 0x0125;
    const NAME: &'static str = "MailTakeAll";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0126 MailTakeAttachment (C2S).
///
/// Spec: `spec/protocol/0x0126-MailTakeAttachmentRequest.md` (status derived).
///
/// Client functions: write `FUN_140089cb0`; sender `FUN_14062a8c0 (mail:TakeAttachment(nServerIndex) via FUN_1406b4ad0: index - 1; level gate GameFormula 2361)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailTakeAttachment {
    /// Wire: 64 bits.
    pub mail_id: u64,
    /// 0-based position in the client's current attachment array
    /// Wire: 32 bits.
    pub attachment_index: u32,
    /// the nearest mailbox (manager+0)
    /// Wire: 32 bits.
    pub mailbox_unit_id: u32,
}

impl Wire for MailTakeAttachment {
    const MIN_BITS: usize = 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.mail_id as u64, 64);
        w.put(self.attachment_index as u64, 32);
        w.put(self.mailbox_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mail_id = r.read_bits(64)? as u64;
        let f_attachment_index = r.read_bits(32)? as u32;
        let f_mailbox_unit_id = r.read_bits(32)? as u32;
        Ok(Self { mail_id: f_mail_id, attachment_index: f_attachment_index, mailbox_unit_id: f_mailbox_unit_id })
    }
}

impl Message for MailTakeAttachment {
    const OPCODE: u16 = 0x0126;
    const NAME: &'static str = "MailTakeAttachment";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0127 MailTakeMoney (C2S).
///
/// Spec: `spec/protocol/0x0127-MailTakeMoneyRequest.md` (status derived).
///
/// Client functions: write `FUN_140082d90`; sender `FUN_14062af50 (mail:TakeMoney): {mail, manager+0}`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailTakeMoney {
    /// Wire: 64 bits.
    pub mail_id: u64,
    /// the nearest mailbox the client found (manager+0), 0 when none
    /// Wire: 32 bits.
    pub mailbox_unit_id: u32,
}

impl Wire for MailTakeMoney {
    const MIN_BITS: usize = 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.mail_id as u64, 64);
        w.put(self.mailbox_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mail_id = r.read_bits(64)? as u64;
        let f_mailbox_unit_id = r.read_bits(32)? as u32;
        Ok(Self { mail_id: f_mail_id, mailbox_unit_id: f_mailbox_unit_id })
    }
}

impl Message for MailTakeMoney {
    const OPCODE: u16 = 0x0127;
    const NAME: &'static str = "MailTakeMoney";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0129 MountUnlocked (S2C).
///
/// Spec: `spec/protocol/0x0129-MountUnlocked.md` (status verified).
///
/// Client functions: read `FUN_140080d30`; handler `FUN_1403a9340`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MountUnlocked {
    /// Spell4 id of the mount's summon (not its base). Only a notice: the chat line "You added ... to your Collectibles." and the Lua event MountUnlocked. What lists the mount is 0x017B with the summon's base. An id with no Spell4 row is dereferenced unchecked (FUN_1403a9340): never send one
    /// Wire: 18 bits.
    pub spell_id: u32,
}

impl Wire for MountUnlocked {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell_id as u64, 18, "MountUnlocked.spell_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell_id = r.read_bits(18)? as u32;
        Ok(Self { spell_id: f_spell_id })
    }
}

impl Message for MountUnlocked {
    const OPCODE: u16 = 0x0129;
    const NAME: &'static str = "MountUnlocked";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x012A ItemToSupplySatchel (C2S).
///
/// Spec: `spec/protocol/0x012A-ItemToSupplySatchel.md` (status verified).
///
/// Client functions: write `FUN_140082d90`; size `FUN_14007d0b0`; senders `FUN_140419ef0 (`Item:MoveToSupplySatchel`), FUN_1406d34c0 (bag window)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemToSupplySatchel {
    /// the stack
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// how many (the whole stack by default)
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for ItemToSupplySatchel {
    const MIN_BITS: usize = 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { item_guid: f_item_guid, count: f_count })
    }
}

impl Message for ItemToSupplySatchel {
    const OPCODE: u16 = 0x012A;
    const NAME: &'static str = "ItemToSupplySatchel";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x012E PetCustomizationSnapshot (S2C).
///
/// Spec: `spec/protocol/0x012E-PetCustomizationSnapshot.md` (status derived).
#[derive(Debug, Clone, PartialEq)]
pub struct PetCustomizationSnapshot {
    pub unlocked_flair_bitmap: [u8; 64],
    pub customizations: Vec<PetCustomizationRecord>,
}

impl Default for PetCustomizationSnapshot {
    fn default() -> Self {
        Self {
            unlocked_flair_bitmap: [0u8; 64],
            customizations: Default::default(),
        }
    }
}

impl Wire for PetCustomizationSnapshot {
    const MIN_BITS: usize = 512 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bytes(&self.unlocked_flair_bitmap);
        let n_customization_count = self.customizations.len();
        w.write_count(n_customization_count, 32, "PetCustomizationSnapshot.customization_count")?;
        for e in self.customizations.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let mut f_unlocked_flair_bitmap = [0u8; 64];
        r.read_bytes_into(&mut f_unlocked_flair_bitmap)?;
        let n_customization_count = r.read_count(32, <PetCustomizationRecord as Wire>::MIN_BITS, "PetCustomizationSnapshot.customization_count")?;
        let mut f_customizations = Vec::with_capacity(n_customization_count);
        for _ in 0..n_customization_count { f_customizations.push(PetCustomizationRecord::decode(r)?); }
        Ok(Self { unlocked_flair_bitmap: f_unlocked_flair_bitmap, customizations: f_customizations })
    }
}

impl Message for PetCustomizationSnapshot {
    const OPCODE: u16 = 0x012E;
    const NAME: &'static str = "PetCustomizationSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x012F PetCustomizationUpdate (S2C).
///
/// Spec: `spec/protocol/0x012F-PetCustomizationUpdate.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetCustomizationUpdate {
    pub customization: PetCustomizationRecord,
}

impl Wire for PetCustomizationUpdate {
    const MIN_BITS: usize = <PetCustomizationRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.customization.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_customization = PetCustomizationRecord::decode(r)?;
        Ok(Self { customization: f_customization })
    }
}

impl Message for PetCustomizationUpdate {
    const OPCODE: u16 = 0x012F;
    const NAME: &'static str = "PetCustomizationUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0132 PublicEventObjectiveSnapshot (S2C).
///
/// Spec: `spec/protocol/0x0132-PublicEventObjectiveSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14007b490`; handler `FUN_1405f3520 (an objective's full state; fires PublicEventObjectiveUpdate)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveSnapshot {
    pub objective: PublicEventObjectiveEntry,
}

impl Wire for PublicEventObjectiveSnapshot {
    const MIN_BITS: usize = <PublicEventObjectiveEntry as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.objective.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_objective = PublicEventObjectiveEntry::decode(r)?;
        Ok(Self { objective: f_objective })
    }
}

impl Message for PublicEventObjectiveSnapshot {
    const OPCODE: u16 = 0x0132;
    const NAME: &'static str = "PublicEventObjectiveSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0134 PublicEventObjectiveStateUpdate (S2C).
///
/// Spec: `spec/protocol/0x0134-PublicEventObjectiveStateUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007b3c0`; handler `FUN_1405f3680 (count / status update; fires PublicEventObjectiveUpdate)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveStateUpdate {
    /// Wire: 15 bits.
    pub objective_id: u16,
    pub state: PublicEventObjectiveState,
}

impl Wire for PublicEventObjectiveStateUpdate {
    const MIN_BITS: usize = 15 + <PublicEventObjectiveState as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.objective_id as u64, 15, "PublicEventObjectiveStateUpdate.objective_id")?;
        self.state.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_objective_id = r.read_bits(15)? as u16;
        let f_state = PublicEventObjectiveState::decode(r)?;
        Ok(Self { objective_id: f_objective_id, state: f_state })
    }
}

impl Message for PublicEventObjectiveStateUpdate {
    const OPCODE: u16 = 0x0134;
    const NAME: &'static str = "PublicEventObjectiveStateUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0135 PublicEventAuxValueUpdate (S2C).
///
/// Spec: `spec/protocol/0x0135-PublicEventAuxValueUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_1405f3740 (event+0xe8: the Turnstile multiplier)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventAuxValueUpdate {
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// Wire: 32 bits.
    pub joined_team_participant_count: u32,
}

impl Wire for PublicEventAuxValueUpdate {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventAuxValueUpdate.public_event_id")?;
        w.put(self.joined_team_participant_count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_joined_team_participant_count = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, joined_team_participant_count: f_joined_team_participant_count })
    }
}

impl Message for PublicEventAuxValueUpdate {
    const OPCODE: u16 = 0x0135;
    const NAME: &'static str = "PublicEventAuxValueUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0136 PublicEventTimerUpdate (S2C).
///
/// Spec: `spec/protocol/0x0136-PublicEventTimerUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007b7e0`; handler `FUN_1405f3750 (event clock; fires PublicEventUpdate)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventTimerUpdate {
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// 1 = the clock stops (event+0x1c; the pause time is now)
    pub timer_paused: bool,
    /// Wire: 32 bits.
    pub elapsed_time_ms: u32,
}

impl Wire for PublicEventTimerUpdate {
    const MIN_BITS: usize = 14 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventTimerUpdate.public_event_id")?;
        w.write_bool(self.timer_paused);
        w.put(self.elapsed_time_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_timer_paused = r.read_bool()?;
        let f_elapsed_time_ms = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, timer_paused: f_timer_paused, elapsed_time_ms: f_elapsed_time_ms })
    }
}

impl Message for PublicEventTimerUpdate {
    const OPCODE: u16 = 0x0136;
    const NAME: &'static str = "PublicEventTimerUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0137 PublicEventSelfStatsUpdate (S2C).
///
/// Spec: `spec/protocol/0x0137-PublicEventSelfStatsUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007b9e0`; handler `FUN_1405f3b60 (replaces the player's own stats; fires PublicEventStatsUpdate)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventSelfStatsUpdate {
    /// Wire: 14 bits.
    pub public_event_id: u16,
    pub stats: PublicEventStatSet,
}

impl Wire for PublicEventSelfStatsUpdate {
    const MIN_BITS: usize = 14 + <PublicEventStatSet as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventSelfStatsUpdate.public_event_id")?;
        self.stats.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_stats = PublicEventStatSet::decode(r)?;
        Ok(Self { public_event_id: f_public_event_id, stats: f_stats })
    }
}

impl Message for PublicEventSelfStatsUpdate {
    const OPCODE: u16 = 0x0137;
    const NAME: &'static str = "PublicEventSelfStatsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x013B PublicEventSingleStatUpdate (S2C).
///
/// Spec: `spec/protocol/0x013B-PublicEventSingleStatUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007bb10`; handler `FUN_1405f3bd0 (one own stat slot via FUN_1405f8a80; fires PublicEventStatsUpdate: DungeonMedals' points)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventSingleStatUpdate {
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// PublicEventStatType: 0..13 (13 MedalPoints), 100..103, 200..205
    /// Wire: 32 bits.
    pub stat_enum: u32,
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for PublicEventSingleStatUpdate {
    const MIN_BITS: usize = 14 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventSingleStatUpdate.public_event_id")?;
        w.put(self.stat_enum as u64, 32);
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_stat_enum = r.read_bits(32)? as u32;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, stat_enum: f_stat_enum, value: f_value })
    }
}

impl Message for PublicEventSingleStatUpdate {
    const OPCODE: u16 = 0x013B;
    const NAME: &'static str = "PublicEventSingleStatUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0142 RealmTransfer (C2S).
///
/// Spec: `spec/protocol/0x0142-RealmTransfer.md` (status derived).
///
/// Client functions: write `FUN_14007e6d0`; sender `FUN_140027d80 (CharacterScreenLib.RealmTransfer), inside 0x0244`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmTransfer {
    /// Wire: 64 bits.
    pub character_id: u64,
    /// destination realm
    /// Wire: 14 bits.
    pub realm_id: u16,
    /// *(int*)(msg+0xc) != 0; candidate: use the free transfer (bFreeRealmTransfer in GetRealmInfo)
    pub flag: bool,
}

impl Wire for RealmTransfer {
    const MIN_BITS: usize = 64 + 14 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id as u64, 64);
        w.write_uint(self.realm_id as u64, 14, "RealmTransfer.realm_id")?;
        w.write_bool(self.flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)? as u64;
        let f_realm_id = r.read_bits(14)? as u16;
        let f_flag = r.read_bool()?;
        Ok(Self { character_id: f_character_id, realm_id: f_realm_id, flag: f_flag })
    }
}

impl Message for RealmTransfer {
    const OPCODE: u16 = 0x0142;
    const NAME: &'static str = "RealmTransfer";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0148 ItemRemove (S2C).
///
/// Spec: `spec/protocol/0x0148-ItemRemove.md` (status derived).
///
/// Client functions: read `FUN_14008d9c0`; handler `FUN_1403b7d40 (world dispatcher case 0x1403eefc9)`; uses `FUN_1403b8250 (events)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemRemove {
    /// the item (ItemRecord `item_guid`); unknown ids are ignored
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// why. `Item.CodeEnumItemUpdateReason` (table 0x140c33530): 0 StackSplit, 1 ConsumeCharge, 2 SpellReagent, 3 Transform, 4 Cheat, 5 Salvage, 6 Extract, 7 Vendor, 8 Quest, 9 SpellEffect, 10 Script, 11 PathReward, 12 ResourceConversion, 13 Auction, 14 MaterialBagConversion, 15 Loot, 16 Buyback, 17 Crafting, 18 NewCharacter, 19 PublicEvent, 20 Mail, 21 PlayerRequested, 22 GuildBank, 23 Trade, 24 HousingCrate, 26 Expired, 27 Gadget, 28 AltSpell, 29 Challenge, 36 PathExplorerReward, 38 LootForge, 39 RewardTrack, 40 MatchingReward, 42 ItemDeprecation, 43 PublicEventObjective, 44 MTXChest, 47 GenericUnlock, 48 RewardRotation; 49 is the client's own 'no reason' default
    /// Wire: 6 bits.
    pub reason: u8,
}

impl Wire for ItemRemove {
    const MIN_BITS: usize = 64 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.write_uint(self.reason as u64, 6, "ItemRemove.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_reason = r.read_bits(6)? as u8;
        Ok(Self { item_guid: f_item_guid, reason: f_reason })
    }
}

impl Message for ItemRemove {
    const OPCODE: u16 = 0x0148;
    const NAME: &'static str = "ItemRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0149 ItemDeleteRequest (C2S).
///
/// Spec: `spec/protocol/0x0149-ItemDeleteRequest.md` (status verified).
///
/// Client functions: write `FUN_140088d70 (thunk of the ItemLocation writer FUN_1400a8c80)`; size `FUN_140088d60`; sender `FUN_1403c1360`; caller `FUN_140516160 (confirm button, Lua event `DeleteItemRequested`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemDeleteRequest {
    /// container: 0 equipped (slot = `GameLib.CodeEnumEquippedItems`), 1 inventory bag space, 2 / 5 / 8 / 9 / 10 other containers (see ItemLocation), 4 ability list, 300 none
    /// Wire: 9 bits.
    pub location: u16,
    /// index inside the container
    /// Wire: 32 bits.
    pub slot: u32,
}

impl Wire for ItemDeleteRequest {
    const MIN_BITS: usize = 9 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.location as u64, 9, "ItemDeleteRequest.location")?;
        w.put(self.slot as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_location = r.read_bits(9)? as u16;
        let f_slot = r.read_bits(32)? as u32;
        Ok(Self { location: f_location, slot: f_slot })
    }
}

impl Message for ItemDeleteRequest {
    const OPCODE: u16 = 0x0149;
    const NAME: &'static str = "ItemDeleteRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x014A AbilityItemRemove (S2C).
///
/// Spec: `spec/protocol/0x014A-AbilityItemRemove.md` (status verified).
///
/// Client functions: read `FUN_14008da10 (the ItemLocation reader itself)`; handler `FUN_1403b7e80 (world dispatcher case 0x1403ef00e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityItemRemove {
    /// read but not checked; 4 by construction
    /// Wire: 9 bits.
    pub location: u16,
    /// index in the ability list (world+0xA90)
    /// Wire: 32 bits.
    pub slot: u32,
}

impl Wire for AbilityItemRemove {
    const MIN_BITS: usize = 9 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.location as u64, 9, "AbilityItemRemove.location")?;
        w.put(self.slot as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_location = r.read_bits(9)? as u16;
        let f_slot = r.read_bits(32)? as u32;
        Ok(Self { location: f_location, slot: f_slot })
    }
}

impl Message for AbilityItemRemove {
    const OPCODE: u16 = 0x014A;
    const NAME: &'static str = "AbilityItemRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x014B CharacterRenameResult (S2C).
///
/// Spec: `spec/protocol/0x014B-CharacterRenameResult.md` (status verified).
///
/// Client functions: read `FUN_140080460`; handler `FUN_140022190 (state 3): result 0x12 writes new_name into the entry with character_id; fires CharacterRename(result, new_name)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterRenameResult {
    /// 0x12 = renamed
    /// Wire: 6 bits.
    pub result: u8,
    /// Wire: 64 bits.
    pub character_id: u64,
    pub new_name: WString,
}

impl Wire for CharacterRenameResult {
    const MIN_BITS: usize = 6 + 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 6, "CharacterRenameResult.result")?;
        w.put(self.character_id as u64, 64);
        w.write_wstring(&self.new_name, "CharacterRenameResult.new_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(6)? as u8;
        let f_character_id = r.read_bits(64)? as u64;
        let f_new_name = r.read_wstring("CharacterRenameResult.new_name")?;
        Ok(Self { result: f_result, character_id: f_character_id, new_name: f_new_name })
    }
}

impl Message for CharacterRenameResult {
    const OPCODE: u16 = 0x014B;
    const NAME: &'static str = "CharacterRenameResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x014C VendorRepair (C2S).
///
/// Spec: `spec/protocol/0x014C-VendorRepair.md` (status derived).
///
/// Client functions: write `FUN_140088e60`; size `FUN_14007cf70`; sender `FUN_14050cf00 (Lua `RepairItemVendor(idLocation)`), FUN_1403c2a20 (Lua `RepairAllItemsVendor()` FUN_14050d070 and the guild object's `RepairAllItemsVendor`), FUN_1403c28f0 (guild object's `RepairItemVendor`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorRepair {
    /// the item's 64-bit instance id (item object vtable +0x30); 0 = repair all
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// 0 = pay with the player's money; otherwise the guild whose funds pay (first qword of the guild object)
    /// Wire: 64 bits.
    pub guild_id: u64,
    /// repair-all only: what the client believes can be spent: the player's money (world+0x15F8) or the guild's remaining allowance. 0 for single-item repairs. How the server uses it was not derivable
    /// Wire: 64 bits.
    pub available_funds: u64,
}

impl Wire for VendorRepair {
    const MIN_BITS: usize = 64 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.guild_id as u64, 64);
        w.put(self.available_funds as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_guild_id = r.read_bits(64)? as u64;
        let f_available_funds = r.read_bits(64)? as u64;
        Ok(Self { item_guid: f_item_guid, guild_id: f_guild_id, available_funds: f_available_funds })
    }
}

impl Message for VendorRepair {
    const OPCODE: u16 = 0x014C;
    const NAME: &'static str = "VendorRepair";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x014E CorpseLootInteractRequest (C2S).
///
/// Spec: `spec/protocol/0x014E-CorpseLootInteractRequest.md` (status derived).
///
/// Client functions: write `FUN_14007aea0`; size `FUN_14007ae90`; sender `FUN_1403a0f80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CorpseLootInteractRequest {
    /// The clicked corpse unit.
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Always false in the stock client sender.
    pub flag: bool,
}

impl Wire for CorpseLootInteractRequest {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_flag = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, flag: f_flag })
    }
}

impl Message for CorpseLootInteractRequest {
    const OPCODE: u16 = 0x014E;
    const NAME: &'static str = "CorpseLootInteractRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x014F LootRequest (C2S).
///
/// Spec: `spec/protocol/0x014F-LootRequest.md` (status verified).
///
/// Client functions: write `FUN_1400887e0`; size `FUN_140082c00`; senders `FUN_14039cff0, FUN_14039d0f0 (click on a loot unit or a lootable unit), FUN_140516ae0 (confirm button, Lua event `LootItemRequested`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootRequest {
    /// for a loot unit (type 18) the drop's owner from the loot manager; for a click on any other unit that unit's own id
    /// Wire: 32 bits.
    pub owner_unit_id: u32,
    /// the unit clicked: a `loot_id`, or the corpse / container itself
    /// Wire: 32 bits.
    pub loot_unit_id: u32,
    /// 1 only from the bind-on-pickup confirm button (LootConfirm addon, after 0x011C)
    pub confirmed: bool,
}

impl Wire for LootRequest {
    const MIN_BITS: usize = 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.owner_unit_id as u64, 32);
        w.put(self.loot_unit_id as u64, 32);
        w.write_bool(self.confirmed);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_owner_unit_id = r.read_bits(32)? as u32;
        let f_loot_unit_id = r.read_bits(32)? as u32;
        let f_confirmed = r.read_bool()?;
        Ok(Self { owner_unit_id: f_owner_unit_id, loot_unit_id: f_loot_unit_id, confirmed: f_confirmed })
    }
}

impl Message for LootRequest {
    const OPCODE: u16 = 0x014F;
    const NAME: &'static str = "LootRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0151 RespecAmps (C2S).
///
/// Spec: `spec/protocol/0x0151-RespecAmps.md` (status derived).
///
/// Client functions: write `FUN_140088380 (3, 3, 32 bits)`; sender `FUN_1403d1610, only from Lua RespecEldanAugmentations (FUN_140749330), and only when the client-computed cost FUN_1403d16c0 is non-zero`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RespecAmps {
    /// the current spec (world+0x6DEC)
    /// Wire: 3 bits.
    pub spec_index: u8,
    /// AbilityBook.CodeEnumAMPRespecType: 0 Full, 1 Section (id = category), 2 Single (id = AMP); the client refuses over 2
    /// Wire: 3 bits.
    pub respec_type: u8,
    /// the `EldanAugmentationCategory` id (Section), the `EldanAugmentation` id (Single), 0 (Full)
    /// Wire: 32 bits.
    pub id: u32,
}

impl Wire for RespecAmps {
    const MIN_BITS: usize = 3 + 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spec_index as u64, 3, "RespecAmps.spec_index")?;
        w.write_uint(self.respec_type as u64, 3, "RespecAmps.respec_type")?;
        w.put(self.id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spec_index = r.read_bits(3)? as u8;
        let f_respec_type = r.read_bits(3)? as u8;
        let f_id = r.read_bits(32)? as u32;
        Ok(Self { spec_index: f_spec_index, respec_type: f_respec_type, id: f_id })
    }
}

impl Message for RespecAmps {
    const OPCODE: u16 = 0x0151;
    const NAME: &'static str = "RespecAmps";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0152 AmpRespecResult (S2C).
///
/// Spec: `spec/protocol/0x0152-AmpRespecResult.md` (status derived).
///
/// Client functions: read `FUN_14008e340 (7-bit count, count x 8, count x 8)`; handler `FUN_1403d1ce0: each listed spec < 4 has its committed AMP list emptied; pending cleared; CharacterEldanAugmentationsReset; GetEldanAugmentationResetData (FUN_1403ce010) returns the pairs`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AmpRespecResult {
    /// the specs whose committed AMP list is emptied (a Section or Single respec must be followed by 0x01A3 with what remains)
    pub spec_indexes: Vec<u8>,
    /// per spec, an ActionSetLib.CodeEnumLimitedActionSetResult (1 Ok)
    pub results: Vec<u8>,
}

impl Wire for AmpRespecResult {
    const MIN_BITS: usize = 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.spec_indexes.len();
        if self.results.len() != n_count { return Err(EncodeError::CountMismatch { field: "AmpRespecResult.count", a: n_count, b: self.results.len() }); }
        w.write_count(n_count, 7, "AmpRespecResult.count")?;
        for e in self.spec_indexes.iter() {
            w.put(*e as u64, 8);
        }
        for e in self.results.iter() {
            w.put(*e as u64, 8);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(7, (8) + (8), "AmpRespecResult.count")?;
        let mut f_spec_indexes = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_spec_indexes.push(r.read_bits(8)? as u8); }
        let mut f_results = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_results.push(r.read_bits(8)? as u8); }
        Ok(Self { spec_indexes: f_spec_indexes, results: f_results })
    }
}

impl Message for AmpRespecResult {
    const OPCODE: u16 = 0x0152;
    const NAME: &'static str = "AmpRespecResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0154 InstanceResetError (S2C).
///
/// Spec: `spec/protocol/0x0154-InstanceResetError.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef802)`; uses `FUN_1400ea3e0 (OnInstanceResetResult)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstanceResetError {
    /// 32-bit value (`+0x00`, unread by `0x1403ef802`; `[inferred]` error code or portal/world ID)
    /// Wire: 32 bits.
    pub error_or_portal_id: u32,
}

impl Wire for InstanceResetError {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.error_or_portal_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_error_or_portal_id = r.read_bits(32)? as u32;
        Ok(Self { error_or_portal_id: f_error_or_portal_id })
    }
}

impl Message for InstanceResetError {
    const OPCODE: u16 = 0x0154;
    const NAME: &'static str = "InstanceResetError";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0155 InstanceResetSingleResult (S2C).
///
/// Spec: `spec/protocol/0x0155-InstanceResetSingleResult.md` (status derived).
///
/// Client functions: read `FUN_14007c0c0`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef826 -> 0x1403ef805)`; uses `FUN_1400ea3e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstanceResetSingleResult {
    /// 15-bit instance/world ID (`+0x00`; unread by the shared event jump at `0x1403ef826`)
    /// Wire: 15 bits.
    pub instance_or_world_id: u16,
    /// `1` if reset succeeded, `0` if failed (`+0x04`, passed as format `"b"` to `OnInstanceResetResult`)
    pub succeeded: bool,
}

impl Wire for InstanceResetSingleResult {
    const MIN_BITS: usize = 15 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.instance_or_world_id as u64, 15, "InstanceResetSingleResult.instance_or_world_id")?;
        w.write_bool(self.succeeded);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_instance_or_world_id = r.read_bits(15)? as u16;
        let f_succeeded = r.read_bool()?;
        Ok(Self { instance_or_world_id: f_instance_or_world_id, succeeded: f_succeeded })
    }
}

impl Message for InstanceResetSingleResult {
    const OPCODE: u16 = 0x0155;
    const NAME: &'static str = "InstanceResetSingleResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x015A ResurrectRequest (C2S).
///
/// Spec: `spec/protocol/0x015A-ResurrectRequest.md` (status verified).
///
/// Client functions: write `FUN_1400885c0`; senders `Unit:Resurrect FUN_140659070`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResurrectRequest {
    /// the unit (Unit:Resurrect: unit+8)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// GameLib.RezType: WakeHere 1, Holocrypt 2, SpellCasterLocation 4, ExitInstance 32, WakeHereServiceToken 64
    /// Wire: 7 bits.
    pub rez_type: u8,
    /// Lua argument 3 (death.lua sends 0)
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for ResurrectRequest {
    const MIN_BITS: usize = 32 + 7 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.rez_type as u64, 7, "ResurrectRequest.rez_type")?;
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_rez_type = r.read_bits(7)? as u8;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, rez_type: f_rez_type, value: f_value })
    }
}

impl Message for ResurrectRequest {
    const OPCODE: u16 = 0x015A;
    const NAME: &'static str = "ResurrectRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x015B CasterResurrectedPlayer (S2C).
///
/// Spec: `spec/protocol/0x015B-CasterResurrectedPlayer.md` (status derived).
///
/// Client functions: read `FUN_14008e090`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef871)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CasterResurrectedPlayer {
    /// unit ID of the resurrecting caster (+0x00; resolved via FUN_1403d90d0 for CasterResurrectedPlayer Apollo event)
    /// Wire: 32 bits.
    pub caster_unit_id: u32,
    /// 18-bit ID (+0x04; unread by inline client handler)
    /// Wire: 18 bits.
    pub world_or_spell_id: u32,
    /// 32-bit unsigned integer (+0x08; unread by client handler, candidate destination zone/world)
    /// Wire: 32 bits.
    pub unknown_08: u32,
    /// 32-bit float (+0x0c, FUN_14006c1c0; candidate revive X)
    pub unknown_0c: f32,
    /// 32-bit float (+0x10, FUN_14006c1c0; candidate revive Y)
    pub unknown_10: f32,
    /// 32-bit float (+0x14, FUN_14006c1c0; candidate revive Z)
    pub unknown_14: f32,
    /// 32-bit float (+0x18, FUN_14006c1c0; candidate revive yaw)
    pub unknown_18: f32,
    /// 32-bit float (+0x1c, FUN_14006c1c0; unread by client handler)
    pub unknown_1c: f32,
    /// 1-bit flag (+0x20; unread by client handler)
    pub unknown_20: bool,
}

impl Wire for CasterResurrectedPlayer {
    const MIN_BITS: usize = 32 + 18 + 32 + 32 + 32 + 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.caster_unit_id as u64, 32);
        w.write_uint(self.world_or_spell_id as u64, 18, "CasterResurrectedPlayer.world_or_spell_id")?;
        w.put(self.unknown_08 as u64, 32);
        w.write_f32(self.unknown_0c);
        w.write_f32(self.unknown_10);
        w.write_f32(self.unknown_14);
        w.write_f32(self.unknown_18);
        w.write_f32(self.unknown_1c);
        w.write_bool(self.unknown_20);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_caster_unit_id = r.read_bits(32)? as u32;
        let f_world_or_spell_id = r.read_bits(18)? as u32;
        let f_unknown_08 = r.read_bits(32)? as u32;
        let f_unknown_0c = r.read_f32()?;
        let f_unknown_10 = r.read_f32()?;
        let f_unknown_14 = r.read_f32()?;
        let f_unknown_18 = r.read_f32()?;
        let f_unknown_1c = r.read_f32()?;
        let f_unknown_20 = r.read_bool()?;
        Ok(Self { caster_unit_id: f_caster_unit_id, world_or_spell_id: f_world_or_spell_id, unknown_08: f_unknown_08, unknown_0c: f_unknown_0c, unknown_10: f_unknown_10, unknown_14: f_unknown_14, unknown_18: f_unknown_18, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20 })
    }
}

impl Message for CasterResurrectedPlayer {
    const OPCODE: u16 = 0x015B;
    const NAME: &'static str = "CasterResurrectedPlayer";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x015C KnockdownBreak (C2S).
///
/// Spec: `spec/protocol/0x015C-KnockdownBreak.md` (status verified).
///
/// Client functions: write `FUN_14007edf0 (3 bits, the dash writer)`; sender `FUN_14039f600 @0x14039f8dd, chosen by the dash sender FUN_14039eff0 when the controlled unit is knocked down (FUN_14045e630)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KnockdownBreak {
    /// 1 Forward, 2 Backward, 3 Left, 4 Right (input actions 0xA2..0xA5; spells 28772 / 28773 / 28770 / 28771 'Dash ... (Knockdown)', GameFormula 479/480/477/478); 0 is never sent
    /// Wire: 3 bits.
    pub direction: u8,
}

impl Wire for KnockdownBreak {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.direction as u64, 3, "KnockdownBreak.direction")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_direction = r.read_bits(3)? as u8;
        Ok(Self { direction: f_direction })
    }
}

impl Message for KnockdownBreak {
    const OPCODE: u16 = 0x015C;
    const NAME: &'static str = "KnockdownBreak";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x015D LootRollChoice (C2S).
///
/// Spec: `spec/protocol/0x015D-LootRollChoice.md` (status verified).
///
/// Client functions: write `FUN_1400889f0`; senders `RollOnLoot FUN_1406ff680, PassOnLoot FUN_1406ff820`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootRollChoice {
    /// Wire: 32 bits.
    pub owner_unit_id: u32,
    /// Wire: 32 bits.
    pub loot_id: u32,
    /// 0 need, 1 greed, 2 pass
    /// Wire: 2 bits.
    pub choice: u8,
}

impl Wire for LootRollChoice {
    const MIN_BITS: usize = 32 + 32 + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.owner_unit_id as u64, 32);
        w.put(self.loot_id as u64, 32);
        w.write_uint(self.choice as u64, 2, "LootRollChoice.choice")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_owner_unit_id = r.read_bits(32)? as u32;
        let f_loot_id = r.read_bits(32)? as u32;
        let f_choice = r.read_bits(2)? as u8;
        Ok(Self { owner_unit_id: f_owner_unit_id, loot_id: f_loot_id, choice: f_choice })
    }
}

impl Message for LootRollChoice {
    const OPCODE: u16 = 0x015D;
    const NAME: &'static str = "LootRollChoice";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x015E ItemSalvageRequest (C2S).
///
/// Spec: `spec/protocol/0x015E-ItemSalvageRequest.md` (status verified).
///
/// Client functions: write `FUN_140088fe0`; size `FUN_140088fd0`; sender `FUN_1403c1460`; callers `FUN_1405156d0 (confirm button, Lua event `SalvageItemRequested`), FUN_1403998e0 (use on an item that cannot be used but can be salvaged)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemSalvageRequest {
    /// where the item is
    pub location: ItemLocation,
    /// the same item's guid, as a cross-check
    /// Wire: 64 bits.
    pub item_guid: u64,
}

impl Wire for ItemSalvageRequest {
    const MIN_BITS: usize = <ItemLocation as Wire>::MIN_BITS + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.location.encode(w)?;
        w.put(self.item_guid as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_location = ItemLocation::decode(r)?;
        let f_item_guid = r.read_bits(64)? as u64;
        Ok(Self { location: f_location, item_guid: f_item_guid })
    }
}

impl Message for ItemSalvageRequest {
    const OPCODE: u16 = 0x015E;
    const NAME: &'static str = "ItemSalvageRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x015F ScanBotAction (C2S).
///
/// Spec: `spec/protocol/0x015F-PathMessage015F.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_140571200 (Scientist path action with the bot out)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanBotAction {
}

impl Wire for ScanBotAction {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for ScanBotAction {
    const OPCODE: u16 = 0x015F;
    const NAME: &'static str = "ScanBotAction";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0162 CharacterSelectFail (S2C).
///
/// Spec: `spec/protocol/0x0162-CharacterSelectFail.md` (status verified).
///
/// Client functions: read `FUN_14007fdc0`; handler `FUN_140020ea0 (state 4 -> 0) fires CharacterSelectFail(result)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterSelectFail {
    /// Wire: 3 bits.
    pub result: u8,
}

impl Wire for CharacterSelectFail {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 3, "CharacterSelectFail.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(3)? as u8;
        Ok(Self { result: f_result })
    }
}

impl Message for CharacterSelectFail {
    const OPCODE: u16 = 0x0162;
    const NAME: &'static str = "CharacterSelectFail";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0163 SelectInstanceSettings (C2S).
///
/// Spec: `spec/protocol/0x0163-SelectInstanceSettings.md` (status verified).
///
/// Client functions: write `FUN_14008ae50`; senders `GameLib.SetInstanceSettings FUN_140701650`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectInstanceSettings {
    /// world+0x7D84: the 0x0164 unit
    /// Wire: 32 bits.
    pub portal_unit_id: u32,
    /// 0 Normal, 1 Veteran; the client sends nothing unless < 2
    /// Wire: 2 bits.
    pub difficulty: u8,
    /// Wire: 8 bits.
    pub prime_level: u8,
    /// (Lua arg 2 != 0)
    /// Wire: 11 bits.
    pub rally: u16,
}

impl Wire for SelectInstanceSettings {
    const MIN_BITS: usize = 32 + 2 + 8 + 11;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.portal_unit_id as u64, 32);
        w.write_uint(self.difficulty as u64, 2, "SelectInstanceSettings.difficulty")?;
        w.put(self.prime_level as u64, 8);
        w.write_uint(self.rally as u64, 11, "SelectInstanceSettings.rally")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_portal_unit_id = r.read_bits(32)? as u32;
        let f_difficulty = r.read_bits(2)? as u8;
        let f_prime_level = r.read_bits(8)? as u8;
        let f_rally = r.read_bits(11)? as u16;
        Ok(Self { portal_unit_id: f_portal_unit_id, difficulty: f_difficulty, prime_level: f_prime_level, rally: f_rally })
    }
}

impl Message for SelectInstanceSettings {
    const OPCODE: u16 = 0x0163;
    const NAME: &'static str = "SelectInstanceSettings";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0164 InstanceSettingsDialog (S2C).
///
/// Spec: `spec/protocol/0x0164-InstanceSettingsDialog.md` (status verified).
///
/// Client functions: read `FUN_14008efd0`; handler `FUN_1403b9720 (world dispatcher case 0x1403ef7f0)`; uses `FUN_1404259d0 (builds the Lua table and fires `ShowInstanceGameModeDialog`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstanceSettingsDialog {
    /// the portal unit (stored at world+0x7D84). When its creature row's type-table entry has value 1 at +0x14 the client also opens interaction type 0x24 (InstancePortal) with it
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// bit 0 Lua `bDifficultyNormal`, bit 1 `bDifficultyVeteran`
    /// Wire: 2 bits.
    pub difficulty_flags: u8,
    /// bit 0 Lua `bFlagsScaling`, bit 9 `bHasPrimeLevels`; other bits not read by the dialog builder
    /// Wire: 11 bits.
    pub instance_flags: u16,
    /// numeric field of the dialog table; key not read
    /// Wire: 2 bits.
    pub unknown_c: u8,
    /// numeric field of the dialog table; key not read
    /// Wire: 8 bits.
    pub unknown_10: u8,
    /// numeric field of the dialog table; key not read
    /// Wire: 8 bits.
    pub unknown_11: u8,
    /// numeric field of the dialog table; key not read
    /// Wire: 8 bits.
    pub unknown_12: u8,
    /// Lua `bExistingScaling`
    pub existing_scaling: bool,
    /// numeric field of the dialog table; key not read
    /// Wire: 8 bits.
    pub unknown_18: u8,
    /// Lua `bIsRaid`
    pub is_raid: bool,
    /// Lua `bPrimeAllowed`
    pub prime_allowed: bool,
}

impl Wire for InstanceSettingsDialog {
    const MIN_BITS: usize = 32 + 2 + 11 + 2 + 8 + 8 + 8 + 1 + 8 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.difficulty_flags as u64, 2, "InstanceSettingsDialog.difficulty_flags")?;
        w.write_uint(self.instance_flags as u64, 11, "InstanceSettingsDialog.instance_flags")?;
        w.write_uint(self.unknown_c as u64, 2, "InstanceSettingsDialog.unknown_c")?;
        w.put(self.unknown_10 as u64, 8);
        w.put(self.unknown_11 as u64, 8);
        w.put(self.unknown_12 as u64, 8);
        w.write_bool(self.existing_scaling);
        w.put(self.unknown_18 as u64, 8);
        w.write_bool(self.is_raid);
        w.write_bool(self.prime_allowed);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_difficulty_flags = r.read_bits(2)? as u8;
        let f_instance_flags = r.read_bits(11)? as u16;
        let f_unknown_c = r.read_bits(2)? as u8;
        let f_unknown_10 = r.read_bits(8)? as u8;
        let f_unknown_11 = r.read_bits(8)? as u8;
        let f_unknown_12 = r.read_bits(8)? as u8;
        let f_existing_scaling = r.read_bool()?;
        let f_unknown_18 = r.read_bits(8)? as u8;
        let f_is_raid = r.read_bool()?;
        let f_prime_allowed = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, difficulty_flags: f_difficulty_flags, instance_flags: f_instance_flags, unknown_c: f_unknown_c, unknown_10: f_unknown_10, unknown_11: f_unknown_11, unknown_12: f_unknown_12, existing_scaling: f_existing_scaling, unknown_18: f_unknown_18, is_raid: f_is_raid, prime_allowed: f_prime_allowed })
    }
}

impl Message for InstanceSettingsDialog {
    const OPCODE: u16 = 0x0164;
    const NAME: &'static str = "InstanceSettingsDialog";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0166 VendorSell (C2S).
///
/// Spec: `spec/protocol/0x0166-VendorSell.md` (status verified).
///
/// Client functions: write `FUN_140088d90 (location FUN_1400a8c80)`; size `FUN_140088d80`; sender `FUN_1403c2630 (Lua `SellItemToVendor(nSlot, nCount)` FUN_14050cd50, `SellItemToVendorById(idLocation, nCount)` FUN_14050cdb0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorSell {
    /// where the item is: container and slot. `SellItemToVendor` uses container 1 with the given slot; `SellItemToVendorById` splits its id into container = bits 8..15 and slot = bits 0..7
    pub item_location: ItemLocation,
    /// how many of the stack to sell
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for VendorSell {
    const MIN_BITS: usize = <ItemLocation as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.item_location.encode(w)?;
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_location = ItemLocation::decode(r)?;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { item_location: f_item_location, count: f_count })
    }
}

impl Message for VendorSell {
    const OPCODE: u16 = 0x0166;
    const NAME: &'static str = "VendorSell";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0167 VendorSellJunk (C2S).
///
/// Spec: `spec/protocol/0x0167-VendorSellJunk.md` (status verified).
///
/// Client functions: write `FUN_140001ba0 (writes nothing)`; size `FUN_140001b70`; sender `FUN_14050ce40 (Lua `SellJunkToVendor()`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorSellJunk {
}

impl Wire for VendorSellJunk {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for VendorSellJunk {
    const OPCODE: u16 = 0x0167;
    const NAME: &'static str = "VendorSellJunk";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0168 MailSend (C2S).
///
/// Spec: `spec/protocol/0x0168-MailSendRequest.md` (status derived).
///
/// Client functions: write `FUN_140089b50 (0x88-byte struct)`; sender `FUN_14062a4c0 (no attachments: CoD and mailbox 0) and FUN_14062a5f0 (attachments, AtMailbox checked), from the SendMail confirm button FUN_140517890 / FUN_1406cc110 (action data FUN_140517eb0: +0xa8 monGift, +0xb0 monCoD)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailSend {
    /// must pass the client's name check FUN_1403e1170(name, 0), else MailResult(53) locally
    pub recipient_name: WString,
    /// empty = the sender's realm
    pub recipient_realm: WString,
    pub subject: WString,
    pub body: WString,
    /// credits sent (action +0xa8 monGift)
    /// Wire: 64 bits.
    pub gift_amount: u64,
    /// cash on delivery asked (action +0xb0 monCoD); 0 without attachments
    /// Wire: 64 bits.
    pub cod_amount: u64,
    /// MailSystemLib.MailDeliverySpeed_*: 0 Instant, 1 Hour, 2 Day
    /// Wire: 2 bits.
    pub delivery_speed: u8,
    /// manager+0; 0 from the no-attachment sender
    /// Wire: 32 bits.
    pub mailbox_unit_id: u32,
    /// 80 raw bytes: the attached items' 64-bit ids (item vtable+0x30 [candidate: the ItemRecord guid]), unused slots 0
    pub attachment_item_ids: [u64; 10],
}

impl Wire for MailSend {
    const MIN_BITS: usize = 8 + 8 + 8 + 8 + 64 + 64 + 2 + 32 + 10 * (64);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.recipient_name, "MailSend.recipient_name")?;
        w.write_wstring(&self.recipient_realm, "MailSend.recipient_realm")?;
        w.write_wstring(&self.subject, "MailSend.subject")?;
        w.write_wstring(&self.body, "MailSend.body")?;
        w.put(self.gift_amount as u64, 64);
        w.put(self.cod_amount as u64, 64);
        w.write_uint(self.delivery_speed as u64, 2, "MailSend.delivery_speed")?;
        w.put(self.mailbox_unit_id as u64, 32);
        for e in self.attachment_item_ids.iter() {
            w.put(*e as u64, 64);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_recipient_name = r.read_wstring("MailSend.recipient_name")?;
        let f_recipient_realm = r.read_wstring("MailSend.recipient_realm")?;
        let f_subject = r.read_wstring("MailSend.subject")?;
        let f_body = r.read_wstring("MailSend.body")?;
        let f_gift_amount = r.read_bits(64)? as u64;
        let f_cod_amount = r.read_bits(64)? as u64;
        let f_delivery_speed = r.read_bits(2)? as u8;
        let f_mailbox_unit_id = r.read_bits(32)? as u32;
        let f_attachment_item_ids = [r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64];
        Ok(Self { recipient_name: f_recipient_name, recipient_realm: f_recipient_realm, subject: f_subject, body: f_body, gift_amount: f_gift_amount, cod_amount: f_cod_amount, delivery_speed: f_delivery_speed, mailbox_unit_id: f_mailbox_unit_id, attachment_item_ids: f_attachment_item_ids })
    }
}

impl Message for MailSend {
    const OPCODE: u16 = 0x0168;
    const NAME: &'static str = "MailSend";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0169 AbilityPoints (S2C).
///
/// Spec: `spec/protocol/0x0169-AbilityPoints.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1403b95c0 (world dispatcher case 0x1403ef738)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityPoints {
    /// world+0x6dd8
    /// Wire: 32 bits.
    pub available_points: u32,
    /// world+0x6de0; the cached spent count is clamped to it
    /// Wire: 32 bits.
    pub total_points: u32,
}

impl Wire for AbilityPoints {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.available_points as u64, 32);
        w.put(self.total_points as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_available_points = r.read_bits(32)? as u32;
        let f_total_points = r.read_bits(32)? as u32;
        Ok(Self { available_points: f_available_points, total_points: f_total_points })
    }
}

impl Message for AbilityPoints {
    const OPCODE: u16 = 0x0169;
    const NAME: &'static str = "AbilityPoints";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x016A ActionBarShortcutSet (C2S).
///
/// Spec: `spec/protocol/0x016A-ActionBarShortcutSet.md` (status verified).
///
/// Client functions: write `FUN_140087ee0`; size `FUN_140087ed0`; sender `FUN_1403c2020`; callers `FUN_1406c9280, FUN_1406c83a0, FUN_1406c8fb0 (action bar drag and drop)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionBarShortcutSet {
    /// bar slot 0..47
    /// Wire: 6 bits.
    pub slot: u8,
    /// the shortcut class (0 clears; 4 = an ability from the ability list, only allowed on slots 0..11; other values not named)
    /// Wire: 4 bits.
    pub shortcut_type: u8,
    /// what the shortcut points at
    /// Wire: 32 bits.
    pub object_id: u32,
    /// the action set (world+0x6DEC)
    /// Wire: 3 bits.
    pub action_set_index: u8,
}

impl Wire for ActionBarShortcutSet {
    const MIN_BITS: usize = 6 + 4 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.slot as u64, 6, "ActionBarShortcutSet.slot")?;
        w.write_uint(self.shortcut_type as u64, 4, "ActionBarShortcutSet.shortcut_type")?;
        w.put(self.object_id as u64, 32);
        w.write_uint(self.action_set_index as u64, 3, "ActionBarShortcutSet.action_set_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_slot = r.read_bits(6)? as u8;
        let f_shortcut_type = r.read_bits(4)? as u8;
        let f_object_id = r.read_bits(32)? as u32;
        let f_action_set_index = r.read_bits(3)? as u8;
        Ok(Self { slot: f_slot, shortcut_type: f_shortcut_type, object_id: f_object_id, action_set_index: f_action_set_index })
    }
}

impl Message for ActionBarShortcutSet {
    const OPCODE: u16 = 0x016A;
    const NAME: &'static str = "ActionBarShortcutSet";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x016B ActionBarShortcutDynamic (S2C).
///
/// Spec: `spec/protocol/0x016B-ActionBarShortcutDynamic.md` (status verified).
///
/// Client functions: read `FUN_14008dc30`; handler `FUN_1403b9c60 (world dispatcher case 0x1403ef03f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionBarShortcutDynamic {
    /// `ActionSetLib.CodeEnumShortcutSet` index **`0..8`** (`0` `VehicleBar`, `1` `PrimaryPetBar`, `2..6` `PetMiniBar0..4`, `7` `FloatingSpellBar`, `8` `FloatingDynamicSpellBar`; **values `>= 9` are out-of-bounds**)
    /// Wire: 4 bits.
    pub bar_index: u8,
    /// unit associated with the bar (`0` for player floating bars; pet or vehicle unit ID for `shortcut_type` `10` / `11`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// raw `u32` array (`FUN_140337160`, `count * 4` bytes): per-slot object ID passed to `FUN_1403c1bf0` (**every element must be nonzero** when `count > 0`)
    pub object_ids: Vec<u32>,
    /// raw `u32` array (`FUN_140337160`, `count * 4` bytes): per-slot shortcut class (`1..13`, see [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#45-complete-shortcut-class-table-fun_1403c1bf0--fun_1405c9b90-codetable))
    pub shortcut_types: Vec<u32>,
}

impl Wire for ActionBarShortcutDynamic {
    const MIN_BITS: usize = 4 + 32 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.bar_index as u64, 4, "ActionBarShortcutDynamic.bar_index")?;
        w.put(self.unit_id as u64, 32);
        let n_count = self.object_ids.len();
        if self.shortcut_types.len() != n_count { return Err(EncodeError::CountMismatch { field: "ActionBarShortcutDynamic.count", a: n_count, b: self.shortcut_types.len() }); }
        w.write_count(n_count, 4, "ActionBarShortcutDynamic.count")?;
        for e in self.object_ids.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.shortcut_types.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_bar_index = r.read_bits(4)? as u8;
        let f_unit_id = r.read_bits(32)? as u32;
        let n_count = r.read_count(4, (32) + (32), "ActionBarShortcutDynamic.count")?;
        let mut f_object_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_object_ids.push(r.read_bits(32)? as u32); }
        let mut f_shortcut_types = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_shortcut_types.push(r.read_bits(32)? as u32); }
        Ok(Self { bar_index: f_bar_index, unit_id: f_unit_id, object_ids: f_object_ids, shortcut_types: f_shortcut_types })
    }
}

impl Message for ActionBarShortcutDynamic {
    const OPCODE: u16 = 0x016B;
    const NAME: &'static str = "ActionBarShortcutDynamic";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x016C ActionBarShortcutBar (S2C).
///
/// Spec: `spec/protocol/0x016C-ActionBarShortcutBar.md` (status verified).
///
/// Client functions: read `FUN_14008dbc0`; handler `FUN_1403b9920 (world dispatcher case 0x1403ef02d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionBarShortcutBar {
    /// `ActionSetLib.CodeEnumShortcutSet` index **`0..8`** (`0` `VehicleBar`, `1` `PrimaryPetBar`, `2..6` `PetMiniBar0..4`, `7` `FloatingSpellBar`, `8` `FloatingDynamicSpellBar`; **values `>= 9` are out-of-bounds** in `FUN_1403b9920`)
    /// Wire: 4 bits.
    pub bar_index: u8,
    /// `ActionBarShortcutSet.tbl` row ID (`1..16383`), or **`0`** to clear and hide the bar
    /// Wire: 14 bits.
    pub shortcut_set_id: u16,
    /// unit associated with the bar (`0` for player floating bars; vehicle or pet unit ID for unit-scoped shortcuts)
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for ActionBarShortcutBar {
    const MIN_BITS: usize = 4 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.bar_index as u64, 4, "ActionBarShortcutBar.bar_index")?;
        w.write_uint(self.shortcut_set_id as u64, 14, "ActionBarShortcutBar.shortcut_set_id")?;
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_bar_index = r.read_bits(4)? as u8;
        let f_shortcut_set_id = r.read_bits(14)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { bar_index: f_bar_index, shortcut_set_id: f_shortcut_set_id, unit_id: f_unit_id })
    }
}

impl Message for ActionBarShortcutBar {
    const OPCODE: u16 = 0x016C;
    const NAME: &'static str = "ActionBarShortcutBar";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x016D BindPointSet (S2C).
///
/// Spec: `spec/protocol/0x016D-BindPointSet.md` (status verified).
///
/// Client functions: read `FUN_14008ed80`; handler `FUN_1403cbb10 (world dispatcher case 0x1403ef396)`; uses `Lua `GameLib.HasBindPoint` FUN_1406fbe80, `GameLib.GetBindPoint` FUN_1406fbcf0, `Unit:IsCurrentBindPoint` FUN_140654200`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BindPointSet {
    /// `BindPoint.tbl` id, stored at world+0x1694. 0 or an unknown id = no bind point (`HasBindPoint` false)
    /// Wire: 16 bits.
    pub bind_point_id: u16,
}

impl Wire for BindPointSet {
    const MIN_BITS: usize = 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.bind_point_id as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_bind_point_id = r.read_bits(16)? as u16;
        Ok(Self { bind_point_id: f_bind_point_id })
    }
}

impl Message for BindPointSet {
    const OPCODE: u16 = 0x016D;
    const NAME: &'static str = "BindPointSet";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0170 SetIgnoreDuelRequests (C2S).
///
/// Spec: `spec/protocol/0x0170-SetIgnoreDuelRequests.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; size `FUN_14007e600`; sender `FUN_140701290 (GameLib.SetIgnoreDuelRequests)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetIgnoreDuelRequests {
    /// `1` to ignore incoming duel requests, `0` to allow them (`+0x00`)
    pub ignore_duels: bool,
}

impl Wire for SetIgnoreDuelRequests {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.ignore_duels);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_ignore_duels = r.read_bool()?;
        Ok(Self { ignore_duels: f_ignore_duels })
    }
}

impl Message for SetIgnoreDuelRequests {
    const OPCODE: u16 = 0x0170;
    const NAME: &'static str = "SetIgnoreDuelRequests";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0174 SetSpec (C2S).
///
/// Spec: `spec/protocol/0x0174-SetSpec.md` (status verified).
///
/// Client functions: write `FUN_1400881c0 (3 bits)`; sender `FUN_1403cd800 (Lua SetCurrentSpec, NextSpec, PrevSpec; FUN_14063e510)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetSpec {
    /// the spec (action set) to switch to, 0-based. The client refuses locally (SpecChanged with an error, nothing sent) an index over 3, the current spec, in combat, a set without the unlocked bit, a restricted zone; it changes spec only on 0x0175 result 0
    /// Wire: 3 bits.
    pub spec_index: u8,
}

impl Wire for SetSpec {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spec_index as u64, 3, "SetSpec.spec_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spec_index = r.read_bits(3)? as u8;
        Ok(Self { spec_index: f_spec_index })
    }
}

impl Message for SetSpec {
    const OPCODE: u16 = 0x0174;
    const NAME: &'static str = "SetSpec";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0175 SpecChanged (S2C).
///
/// Spec: `spec/protocol/0x0175-SpecChanged.md` (status derived).
///
/// Client functions: read `FUN_14008e190`; handler `world dispatcher case 0x1403f0eea -> FUN_1403cd930 on result 0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpecChanged {
    /// the spec the answer is about
    /// Wire: 3 bits.
    pub spec_index: u8,
    /// AbilityBook.CodeEnumSpecError: 0 Ok (the client switches: world+0x6DEC = spec, staged tiers and pending AMPs cleared, bars rebuilt), 1 InvalidIndex, 2 NoChange, 3 InCombat, 4 InvalidPlayer, 5 IndexLocked, 6 PvPRestricted, 7 InVoid; Lua SpecChanged(spec + 1, result) either way
    /// Wire: 32 bits.
    pub result: u32,
}

impl Wire for SpecChanged {
    const MIN_BITS: usize = 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spec_index as u64, 3, "SpecChanged.spec_index")?;
        w.put(self.result as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spec_index = r.read_bits(3)? as u8;
        let f_result = r.read_bits(32)? as u32;
        Ok(Self { spec_index: f_spec_index, result: f_result })
    }
}

impl Message for SpecChanged {
    const OPCODE: u16 = 0x0175;
    const NAME: &'static str = "SpecChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0176 ContextSpellShortcut (S2C).
///
/// Spec: `spec/protocol/0x0176-ContextSpellShortcut.md` (status verified).
///
/// Client functions: read `FUN_14008dd40`; handler `FUN_1403b9fb0 (world dispatcher case 0x1403ef051)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ContextSpellShortcut {
    /// the spell of the button (`Spell4.tbl`); looked up among the player's spells, else through FUN_1407a0fd0
    /// Wire: 18 bits.
    pub spell4_id: u32,
    /// 0 path mission, 1 quest (Quest2 id), 2 quest objective (QuestObjective row id); a quest with flag 0x80000 is a contract and fires ContractStateChanged / ContractObjectiveUpdated instead; 3..7 stored without refresh, not determined
    /// Wire: 3 bits.
    pub owner_type: u8,
    /// path mission id, `Quest2.tbl` id or `QuestObjective.tbl` id, by `owner_type`
    /// Wire: 32 bits.
    pub owner_id: u32,
    /// 1 = add the shortcut (ignored when the same (spell, type, id) exists), 0 = remove it
    pub add: bool,
}

impl Wire for ContextSpellShortcut {
    const MIN_BITS: usize = 18 + 3 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_id as u64, 18, "ContextSpellShortcut.spell4_id")?;
        w.write_uint(self.owner_type as u64, 3, "ContextSpellShortcut.owner_type")?;
        w.put(self.owner_id as u64, 32);
        w.write_bool(self.add);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_id = r.read_bits(18)? as u32;
        let f_owner_type = r.read_bits(3)? as u8;
        let f_owner_id = r.read_bits(32)? as u32;
        let f_add = r.read_bool()?;
        Ok(Self { spell4_id: f_spell4_id, owner_type: f_owner_type, owner_id: f_owner_id, add: f_add })
    }
}

impl Message for ContextSpellShortcut {
    const OPCODE: u16 = 0x0176;
    const NAME: &'static str = "ContextSpellShortcut";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0177 SetWeaponSheathed (C2S).
///
/// Spec: `spec/protocol/0x0177-SetWeaponSheathed.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; size `FUN_14007e600`; sender `FUN_1404da9d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetWeaponSheathed {
    /// `1` to sheath weapons, `0` to draw weapons (`*(player_unit + 0x1428) != 0x3f`)
    pub sheathed: bool,
}

impl Wire for SetWeaponSheathed {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.sheathed);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_sheathed = r.read_bool()?;
        Ok(Self { sheathed: f_sheathed })
    }
}

impl Message for SetWeaponSheathed {
    const OPCODE: u16 = 0x0177;
    const NAME: &'static str = "SetWeaponSheathed";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0179 TutorialPopup (S2C).
///
/// Spec: `spec/protocol/0x0179-TutorialPopup.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_140434c00 -> FUN_140437a10 (ShowTutorial)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TutorialPopup {
    /// TutorialPage.tbl row id
    /// Wire: 32 bits.
    pub tutorial_page_id: u32,
}

impl Wire for TutorialPopup {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.tutorial_page_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tutorial_page_id = r.read_bits(32)? as u32;
        Ok(Self { tutorial_page_id: f_tutorial_page_id })
    }
}

impl Message for TutorialPopup {
    const OPCODE: u16 = 0x0179;
    const NAME: &'static str = "TutorialPopup";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x017B AbilityUpdate (S2C).
///
/// Spec: `spec/protocol/0x017B-AbilityUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008ee90`; handler `FUN_1403b9410 (world dispatcher case 0x1403ef714)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityUpdate {
    /// the ability
    /// Wire: 18 bits.
    pub spell4_base_id: u32,
    /// new tier, clamped by the client to the ability's max tiers; 0 leaves the tier as it is
    /// Wire: 4 bits.
    pub tier: u8,
    /// the spec the change applies to; 4 = every spec for learn and unlearn (FUN_1403badb0 / FUN_1403baea0)
    /// Wire: 3 bits.
    pub spec_index: u8,
    /// 1 = learn / update (FUN_1403badb0 sets tier 1 when not active in the current spec, FUN_1403bb200 the tier), 0 = deactivate in that spec (tier byte 0; the ability stays in the map)
    pub known: bool,
}

impl Wire for AbilityUpdate {
    const MIN_BITS: usize = 18 + 4 + 3 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_base_id as u64, 18, "AbilityUpdate.spell4_base_id")?;
        w.write_uint(self.tier as u64, 4, "AbilityUpdate.tier")?;
        w.write_uint(self.spec_index as u64, 3, "AbilityUpdate.spec_index")?;
        w.write_bool(self.known);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_base_id = r.read_bits(18)? as u32;
        let f_tier = r.read_bits(4)? as u8;
        let f_spec_index = r.read_bits(3)? as u8;
        let f_known = r.read_bool()?;
        Ok(Self { spell4_base_id: f_spell4_base_id, tier: f_tier, spec_index: f_spec_index, known: f_known })
    }
}

impl Message for AbilityUpdate {
    const OPCODE: u16 = 0x017B;
    const NAME: &'static str = "AbilityUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x017D ItemSplitRequest (C2S).
///
/// Spec: `spec/protocol/0x017D-ItemSplitRequest.md` (status verified).
///
/// Client functions: write `FUN_140087d50`; size `FUN_140087d40`; sender `FUN_1406d50f0 (bag window drop `DDItemSplitStack`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemSplitRequest {
    /// the stack to take from
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// the slot dropped on
    pub destination: ItemLocation,
    /// how many to move
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for ItemSplitRequest {
    const MIN_BITS: usize = 64 + <ItemLocation as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        self.destination.encode(w)?;
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_destination = ItemLocation::decode(r)?;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { item_guid: f_item_guid, destination: f_destination, count: f_count })
    }
}

impl Message for ItemSplitRequest {
    const OPCODE: u16 = 0x017D;
    const NAME: &'static str = "ItemSplitRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x017F ItemStackCount (S2C).
///
/// Spec: `spec/protocol/0x017F-ItemStackCount.md` (status verified).
///
/// Client functions: read `FUN_14007fd50`; handler `FUN_1403c0b20 (world dispatcher case 0x1403ef075)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemStackCount {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// the new count (item+0x78)
    /// Wire: 32 bits.
    pub stack_count: u32,
    /// why. `Item.CodeEnumItemUpdateReason` (table 0x140c33530): 0 StackSplit, 1 ConsumeCharge, 2 SpellReagent, 3 Transform, 4 Cheat, 5 Salvage, 6 Extract, 7 Vendor, 8 Quest, 9 SpellEffect, 10 Script, 11 PathReward, 12 ResourceConversion, 13 Auction, 14 MaterialBagConversion, 15 Loot, 16 Buyback, 17 Crafting, 18 NewCharacter, 19 PublicEvent, 20 Mail, 21 PlayerRequested, 22 GuildBank, 23 Trade, 24 HousingCrate, 26 Expired, 27 Gadget, 28 AltSpell, 29 Challenge, 36 PathExplorerReward, 38 LootForge, 39 RewardTrack, 40 MatchingReward, 42 ItemDeprecation, 43 PublicEventObjective, 44 MTXChest, 47 GenericUnlock, 48 RewardRotation; 49 is the client's own 'no reason' default
    /// Wire: 6 bits.
    pub reason: u8,
}

impl Wire for ItemStackCount {
    const MIN_BITS: usize = 64 + 32 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.stack_count as u64, 32);
        w.write_uint(self.reason as u64, 6, "ItemStackCount.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_stack_count = r.read_bits(32)? as u32;
        let f_reason = r.read_bits(6)? as u8;
        Ok(Self { item_guid: f_item_guid, stack_count: f_stack_count, reason: f_reason })
    }
}

impl Message for ItemStackCount {
    const OPCODE: u16 = 0x017F;
    const NAME: &'static str = "ItemStackCount";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0180 ScanBotSummon (C2S).
///
/// Spec: `spec/protocol/0x0180-PathMessage0180.md` (status verified).
///
/// Client functions: write `FUN_14007aea0`; size `FUN_14007ae90`; sender `FUN_1405712a0 (ScientistToggleScanBot, flag 0), FUN_140571200 (path action, flag 1)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanBotSummon {
    /// PathScientistScanBotProfile row id (the client option at 0x140c4d470).
    /// Wire: 32 bits.
    pub profile_id: u32,
    /// 0 from ScientistToggleScanBot and the Lua path action (sent only when the client-side cooldown has passed and prerequisite 35491 holds); 1 from the native path action with the bot not out, read as 'act as well as summon' (inferred from the two callers). One key press can send both.
    pub flag: bool,
}

impl Wire for ScanBotSummon {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.profile_id as u64, 32);
        w.write_bool(self.flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_profile_id = r.read_bits(32)? as u32;
        let f_flag = r.read_bool()?;
        Ok(Self { profile_id: f_profile_id, flag: f_flag })
    }
}

impl Message for ScanBotSummon {
    const OPCODE: u16 = 0x0180;
    const NAME: &'static str = "ScanBotSummon";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0182 ItemMoveRequest (C2S).
///
/// Spec: `spec/protocol/0x0182-ItemMoveRequest.md` (status verified).
///
/// Client functions: write `FUN_140087b80`; size `FUN_140084d40`; sender `FUN_1403c17d0`; callers `FUN_1406d50f0 (bag window drop `DDBagItem`), FUN_140399de0 (equip / unequip to a slot the client picks), FUN_140705e30 (`GameLib.SwapBagItems`), FUN_140516320 (confirm button `EquipItemRequested`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemMoveRequest {
    /// where the item is now
    pub source: ItemLocation,
    /// where it should go. For a right-click equip the client picks the slot from the item's slot mask (first free, else first allowed); for an unequip the first free inventory slot
    pub destination: ItemLocation,
}

impl Wire for ItemMoveRequest {
    const MIN_BITS: usize = <ItemLocation as Wire>::MIN_BITS + <ItemLocation as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.source.encode(w)?;
        self.destination.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_source = ItemLocation::decode(r)?;
        let f_destination = ItemLocation::decode(r)?;
        Ok(Self { source: f_source, destination: f_destination })
    }
}

impl Message for ItemMoveRequest {
    const OPCODE: u16 = 0x0182;
    const NAME: &'static str = "ItemMoveRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0184 ItemFromSupplySatchel (C2S).
///
/// Spec: `spec/protocol/0x0184-ItemFromSupplySatchel.md` (status verified).
///
/// Client functions: write `FUN_140087bc0`; size `FUN_140087bb0`; senders `FUN_14041a050 (`Item:TakeFromSupplySatchel`), FUN_1406d50f0 (drop `DDSupplySatchelItem`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemFromSupplySatchel {
    /// `TradeskillMaterial.tbl` row (the satchel is indexed by it; `Item2`+0x1C8 gives an item's row)
    /// Wire: 14 bits.
    pub material_id: u16,
    /// how many (the stored count by default)
    /// Wire: 32 bits.
    pub count: u32,
    /// the slot dropped on, or location 300 / slot 0xFFFFFFFF for 'anywhere'
    pub destination: ItemLocation,
}

impl Wire for ItemFromSupplySatchel {
    const MIN_BITS: usize = 14 + 32 + <ItemLocation as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.material_id as u64, 14, "ItemFromSupplySatchel.material_id")?;
        w.put(self.count as u64, 32);
        self.destination.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_material_id = r.read_bits(14)? as u16;
        let f_count = r.read_bits(32)? as u32;
        let f_destination = ItemLocation::decode(r)?;
        Ok(Self { material_id: f_material_id, count: f_count, destination: f_destination })
    }
}

impl Message for ItemFromSupplySatchel {
    const OPCODE: u16 = 0x0184;
    const NAME: &'static str = "ItemFromSupplySatchel";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0185 TargetUnitChanged (C2S).
///
/// Spec: `spec/protocol/0x0185-TargetUnitChanged.md` (status verified).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_14055b0e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TargetUnitChanged {
    /// New target unit lookup key
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for TargetUnitChanged {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { target_unit_id: f_target_unit_id })
    }
}

impl Message for TargetUnitChanged {
    const OPCODE: u16 = 0x0185;
    const NAME: &'static str = "TargetUnitChanged";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0186 TaxiNodeUnlocked (S2C).
///
/// Spec: `spec/protocol/0x0186-TaxiNodeUnlocked.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_1404aceb0 (world dispatcher case 0x1403edfba)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaxiNodeUnlocked {
    /// `TaxiNode.tbl` id
    /// Wire: 14 bits.
    pub taxi_node_id: u16,
}

impl Wire for TaxiNodeUnlocked {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.taxi_node_id as u64, 14, "TaxiNodeUnlocked.taxi_node_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_taxi_node_id = r.read_bits(14)? as u16;
        Ok(Self { taxi_node_id: f_taxi_node_id })
    }
}

impl Message for TaxiNodeUnlocked {
    const OPCODE: u16 = 0x0186;
    const NAME: &'static str = "TaxiNodeUnlocked";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0187 TaxiNodesCleared (S2C).
///
/// Spec: `spec/protocol/0x0187-TaxiNodesCleared.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0 (reads nothing)`; handler `inline in the world dispatcher case 0x1403edffa`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaxiNodesCleared {
}

impl Wire for TaxiNodesCleared {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for TaxiNodesCleared {
    const OPCODE: u16 = 0x0187;
    const NAME: &'static str = "TaxiNodesCleared";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0188 TaxiNodeList (S2C).
///
/// Spec: `spec/protocol/0x0188-TaxiNodeList.md` (status verified).
///
/// Client functions: read `FUN_14008eaa0`; handler `FUN_1404accf0 (world dispatcher case 0x1403edf9f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaxiNodeList {
    /// `TaxiNode.tbl` ids. Ids of the other faction's nodes are dropped (node row +0x14: 0 both, 1 needs player faction 0xA7, 2 needs 0xA6)
    pub taxi_node_ids: Vec<u32>,
}

impl Wire for TaxiNodeList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.taxi_node_ids.len();
        w.write_count(n_count, 32, "TaxiNodeList.count")?;
        for e in self.taxi_node_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, 32, "TaxiNodeList.count")?;
        let mut f_taxi_node_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_taxi_node_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { taxi_node_ids: f_taxi_node_ids })
    }
}

impl Message for TaxiNodeList {
    const OPCODE: u16 = 0x0188;
    const NAME: &'static str = "TaxiNodeList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0189 UnitTitleUpdate (S2C).
///
/// Spec: `spec/protocol/0x0189-UnitTitleUpdate.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitTitleUpdate {
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Wire: 14 bits.
    pub title_id: u16,
}

impl Wire for UnitTitleUpdate {
    const MIN_BITS: usize = 32 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.title_id as u64, 14, "UnitTitleUpdate.title_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_title_id = r.read_bits(14)? as u16;
        Ok(Self { unit_id: f_unit_id, title_id: f_title_id })
    }
}

impl Message for UnitTitleUpdate {
    const OPCODE: u16 = 0x0189;
    const NAME: &'static str = "UnitTitleUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x018A CharacterTitleChange (S2C).
///
/// Spec: `spec/protocol/0x018A-CharacterTitleChange.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterTitleChange {
    /// Wire: 14 bits.
    pub title_id: u16,
    pub alt_alert_text: bool,
    pub revoked: bool,
}

impl Wire for CharacterTitleChange {
    const MIN_BITS: usize = 14 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.title_id as u64, 14, "CharacterTitleChange.title_id")?;
        w.write_bool(self.alt_alert_text);
        w.write_bool(self.revoked);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_title_id = r.read_bits(14)? as u16;
        let f_alt_alert_text = r.read_bool()?;
        let f_revoked = r.read_bool()?;
        Ok(Self { title_id: f_title_id, alt_alert_text: f_alt_alert_text, revoked: f_revoked })
    }
}

impl Message for CharacterTitleChange {
    const OPCODE: u16 = 0x018A;
    const NAME: &'static str = "CharacterTitleChange";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x018B CharacterTitleList (S2C).
///
/// Spec: `spec/protocol/0x018B-CharacterTitleList.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterTitleList {
    pub titles: Vec<CharacterTitleEntry>,
}

impl Wire for CharacterTitleList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.titles.len();
        w.write_count(n_count, 32, "CharacterTitleList.count")?;
        for e in self.titles.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <CharacterTitleEntry as Wire>::MIN_BITS, "CharacterTitleList.count")?;
        let mut f_titles = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_titles.push(CharacterTitleEntry::decode(r)?); }
        Ok(Self { titles: f_titles })
    }
}

impl Message for CharacterTitleList {
    const OPCODE: u16 = 0x018B;
    const NAME: &'static str = "CharacterTitleList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x018C P2PTradeAcceptInvite (C2S).
///
/// Spec: `spec/protocol/0x018C-P2PTradeAcceptInvite.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_14074ae30 (P2PTrading.AcceptInvite)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeAcceptInvite {
}

impl Wire for P2PTradeAcceptInvite {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for P2PTradeAcceptInvite {
    const OPCODE: u16 = 0x018C;
    const NAME: &'static str = "P2PTradeAcceptInvite";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x018D P2PTradeAddItem (C2S).
///
/// Spec: `spec/protocol/0x018D-P2PTradeAddItem.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; size `FUN_14007d830`; sender `FUN_14074af70 (P2PTrading.AddItem) -> FUN_1403a6b50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeAddItem {
    /// 64-bit unique item instance ID (`+0x00`, returned by item vtable `+0x30` in `FUN_1403a6b50`)
    /// Wire: 64 bits.
    pub item_unique_id: u64,
}

impl Wire for P2PTradeAddItem {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_unique_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_unique_id = r.read_bits(64)? as u64;
        Ok(Self { item_unique_id: f_item_unique_id })
    }
}

impl Message for P2PTradeAddItem {
    const OPCODE: u16 = 0x018D;
    const NAME: &'static str = "P2PTradeAddItem";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x018E P2PTradeItemAdded (S2C).
///
/// Spec: `spec/protocol/0x018E-P2PTradeItemAdded.md` (status derived).
///
/// Client functions: read `FUN_1400aa3d0`; write `FUN_1400aa3c0`; size `FUN_1400aa3b0`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403eca70)`; uses `FUN_1400aa2b0, FUN_140718bd0, FUN_14074b1d0 (P2PTrading.GetTradeItems)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeItemAdded {
    /// session-scoped item offer ID (`+0x00`, Lua `nId` passed to `P2PTrading.RemoveItem(tItem.nId)`)
    /// Wire: 32 bits.
    pub trade_slot_id: u32,
    /// offering player's world unit ID (`+0x04`; `owner_unit_id == playerUnit->id` sets Lua `bIsMine`)
    /// Wire: 32 bits.
    pub owner_unit_id: u32,
    /// `Item2.tbl` row ID (`+0x08`, Lua `nItemId`)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// 64-bit unique item instance ID (`+0x10`, echoed in [0x0194 P2PTradeRemoveItem](0x0194-P2PTradeRemoveItem.md) and matched by [0x0195 P2PTradeItemRemoved](0x0195-P2PTradeItemRemoved.md))
    /// Wire: 64 bits.
    pub item_unique_id: u64,
    /// offered stack count (`+0x18`, Lua `nQuantity`)
    /// Wire: 32 bits.
    pub quantity: u32,
    /// low 56 bits + high 8-bit mode passed at `puStack_750` to item builder `FUN_14040c310` (`+0x20`; `0` uses item defaults)
    /// Wire: 64 bits.
    pub packed_dye_or_charges: u64,
    /// ten 3-bit rune slot element types + high bits unpacked into `local_7c0`/`local_7c8` for `itemTrading` (`+0x28`)
    /// Wire: 32 bits.
    pub packed_rune_slots: u32,
    /// low 4 bits + three 10-bit property IDs (`& 0x03ff03ff03ff000f`) passed at `local_770` to `FUN_14040c310` (`+0x30`)
    /// Wire: 64 bits.
    pub packed_random_props: u64,
    /// 18-bit `Item2`/imbuement ID passed at `local_768` (`local_760 = 5`) to `FUN_14040c310` (`+0x38`)
    /// Wire: 18 bits.
    pub special_or_imbue_id: u32,
    /// five 32-bit socketed rune `Item2.tbl` IDs (`+0x3c..+0x4f`, read via `FUN_140337160` 20 bytes and passed at `local_758` to `FUN_14040c310`)
    pub rune_item_ids: [u32; 5],
}

impl Wire for P2PTradeItemAdded {
    const MIN_BITS: usize = 32 + 32 + 18 + 64 + 32 + 64 + 32 + 64 + 18 + 5 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.trade_slot_id as u64, 32);
        w.put(self.owner_unit_id as u64, 32);
        w.write_uint(self.item_id as u64, 18, "P2PTradeItemAdded.item_id")?;
        w.put(self.item_unique_id as u64, 64);
        w.put(self.quantity as u64, 32);
        w.put(self.packed_dye_or_charges as u64, 64);
        w.put(self.packed_rune_slots as u64, 32);
        w.put(self.packed_random_props as u64, 64);
        w.write_uint(self.special_or_imbue_id as u64, 18, "P2PTradeItemAdded.special_or_imbue_id")?;
        for e in self.rune_item_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_trade_slot_id = r.read_bits(32)? as u32;
        let f_owner_unit_id = r.read_bits(32)? as u32;
        let f_item_id = r.read_bits(18)? as u32;
        let f_item_unique_id = r.read_bits(64)? as u64;
        let f_quantity = r.read_bits(32)? as u32;
        let f_packed_dye_or_charges = r.read_bits(64)? as u64;
        let f_packed_rune_slots = r.read_bits(32)? as u32;
        let f_packed_random_props = r.read_bits(64)? as u64;
        let f_special_or_imbue_id = r.read_bits(18)? as u32;
        let f_rune_item_ids = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { trade_slot_id: f_trade_slot_id, owner_unit_id: f_owner_unit_id, item_id: f_item_id, item_unique_id: f_item_unique_id, quantity: f_quantity, packed_dye_or_charges: f_packed_dye_or_charges, packed_rune_slots: f_packed_rune_slots, packed_random_props: f_packed_random_props, special_or_imbue_id: f_special_or_imbue_id, rune_item_ids: f_rune_item_ids })
    }
}

impl Message for P2PTradeItemAdded {
    const OPCODE: u16 = 0x018E;
    const NAME: &'static str = "P2PTradeItemAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x018F P2PTradeCancel (C2S).
///
/// Spec: `spec/protocol/0x018F-P2PTradeCancel.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_14074bb60 (P2PTrading.CancelTrade), FUN_1403988d0, FUN_1403a6590, FUN_1404d8a90`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeCancel {
}

impl Wire for P2PTradeCancel {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for P2PTradeCancel {
    const OPCODE: u16 = 0x018F;
    const NAME: &'static str = "P2PTradeCancel";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0190 P2PTradeCommitToggle (C2S).
///
/// Spec: `spec/protocol/0x0190-P2PTradeCommitToggle.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_1403a6e00 (ConfirmButton CommitTrade), FUN_14074b160 (P2PTrading.UnCommit)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeCommitToggle {
}

impl Wire for P2PTradeCommitToggle {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for P2PTradeCommitToggle {
    const OPCODE: u16 = 0x0190;
    const NAME: &'static str = "P2PTradeCommitToggle";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0191 P2PTradeDeclineInvite (C2S).
///
/// Spec: `spec/protocol/0x0191-P2PTradeDeclineInvite.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_14074aed0 (P2PTrading.DeclineInvite)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeDeclineInvite {
}

impl Wire for P2PTradeDeclineInvite {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for P2PTradeDeclineInvite {
    const OPCODE: u16 = 0x0191;
    const NAME: &'static str = "P2PTradeDeclineInvite";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0192 P2PTradeInitiate (C2S).
///
/// Spec: `spec/protocol/0x0192-P2PTradeInitiate.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; size `FUN_14007d000`; sender `FUN_14074ad70 (P2PTrading.InitiateTrade) -> FUN_1403a6a40`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeInitiate {
    /// target player's world unit ID (`+0x00`; verified `unit->kind == 0x14` Player in `FUN_1403a6a40`)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for P2PTradeInitiate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { target_unit_id: f_target_unit_id })
    }
}

impl Message for P2PTradeInitiate {
    const OPCODE: u16 = 0x0192;
    const NAME: &'static str = "P2PTradeInitiate";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0193 P2PTradeInvite (S2C).
///
/// Spec: `spec/protocol/0x0193-P2PTradeInvite.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1403a6e60 (world dispatcher case 0x1403eca5e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeInvite {
    /// inviting player's world unit ID (`+0x00`, resolved via `FUN_1403d90d0` and passed as `unitInviter` to `P2PTradeInvite`)
    /// Wire: 32 bits.
    pub initiator_unit_id: u32,
}

impl Wire for P2PTradeInvite {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.initiator_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_initiator_unit_id = r.read_bits(32)? as u32;
        Ok(Self { initiator_unit_id: f_initiator_unit_id })
    }
}

impl Message for P2PTradeInvite {
    const OPCODE: u16 = 0x0193;
    const NAME: &'static str = "P2PTradeInvite";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0194 P2PTradeRemoveItem (C2S).
///
/// Spec: `spec/protocol/0x0194-P2PTradeRemoveItem.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; size `FUN_14007d830`; sender `FUN_14074b020 (P2PTrading.RemoveItem) -> FUN_1403a6c50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeRemoveItem {
    /// 64-bit unique item instance ID (`+0x00`, looked up from `entry + 0x10` of the matching `trade_slot_id` in `trade + 0x18`)
    /// Wire: 64 bits.
    pub item_unique_id: u64,
}

impl Wire for P2PTradeRemoveItem {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_unique_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_unique_id = r.read_bits(64)? as u64;
        Ok(Self { item_unique_id: f_item_unique_id })
    }
}

impl Message for P2PTradeRemoveItem {
    const OPCODE: u16 = 0x0194;
    const NAME: &'static str = "P2PTradeRemoveItem";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0195 P2PTradeItemRemoved (S2C).
///
/// Spec: `spec/protocol/0x0195-P2PTradeItemRemoved.md` (status derived).
///
/// Client functions: read `FUN_1400806f0`; handler `FUN_1403a6f10 (world dispatcher case 0x1403ecac2)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeItemRemoved {
    /// 64-bit unique item instance ID to remove from `trade + 0x18` (`+0x00`, `FUN_14006c120`)
    /// Wire: 64 bits.
    pub item_unique_id: u64,
}

impl Wire for P2PTradeItemRemoved {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_unique_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_unique_id = r.read_bits(64)? as u64;
        Ok(Self { item_unique_id: f_item_unique_id })
    }
}

impl Message for P2PTradeItemRemoved {
    const OPCODE: u16 = 0x0195;
    const NAME: &'static str = "P2PTradeItemRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0196 P2PTradeResult (S2C).
///
/// Spec: `spec/protocol/0x0196-P2PTradeResult.md` (status derived).
///
/// Client functions: read `FUN_14008e730`; handler `FUN_1403a6fa0 (world dispatcher case 0x1403ecb16)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeResult {
    /// `P2PTrading.P2PTradeResultCode_*` (`+0x00`: `0` ErrorInitiating, `1` PlayerLogOut, `2` PlayerCanceled, `3` PlayerAcceptedInvite, `4` PlayerDeclinedInvite, `5` MissingPlayer, `6` InitiatorCommitted, `7` InitiatorUnCommitted, `8` TargetCommitted, `9` TargetUnCommitted, `10` NothingToTrade, `11` FinishedSuccess, `12` DbFailedToInit, `13` DbFailed, `14` ErrorAddingItem, `15` ErrorRemovingItem, `16` TargetBusy, `17` TargetNotAllowedToTrade, `18` InviteFailedNoTrading)
    /// Wire: 5 bits.
    pub result_code: u8,
    /// when `1`, fires `P2PCancelTrade(eResult)` and destroys `world + 0x6718` (`+0x04`)
    pub cancel_trade: bool,
}

impl Wire for P2PTradeResult {
    const MIN_BITS: usize = 5 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result_code as u64, 5, "P2PTradeResult.result_code")?;
        w.write_bool(self.cancel_trade);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result_code = r.read_bits(5)? as u8;
        let f_cancel_trade = r.read_bool()?;
        Ok(Self { result_code: f_result_code, cancel_trade: f_cancel_trade })
    }
}

impl Message for P2PTradeResult {
    const OPCODE: u16 = 0x0196;
    const NAME: &'static str = "P2PTradeResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0197 P2PTradeSetMoney (C2S).
///
/// Spec: `spec/protocol/0x0197-P2PTradeSetMoney.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; size `FUN_14007d830`; sender `FUN_14074b0c0 (P2PTrading.SetMoney) -> FUN_1403a6ce0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeSetMoney {
    /// offered cash amount in copper (`+0x00`; `FUN_1403a6ce0` masks to `32`-bit unsigned and checks player balance `world + 0x15f8` and trade limit `world + 0x1670`)
    /// Wire: 64 bits.
    pub amount_copper: u64,
}

impl Wire for P2PTradeSetMoney {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.amount_copper as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_amount_copper = r.read_bits(64)? as u64;
        Ok(Self { amount_copper: f_amount_copper })
    }
}

impl Message for P2PTradeSetMoney {
    const OPCODE: u16 = 0x0197;
    const NAME: &'static str = "P2PTradeSetMoney";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0198 P2PTradeMoneyChange (S2C).
///
/// Spec: `spec/protocol/0x0198-P2PTradeMoneyChange.md` (status derived).
///
/// Client functions: read `FUN_140098280`; write `FUN_1400aa3e0`; size `FUN_14007d0b0`; handler `inline in world dispatcher FUN_1403ec6a0 (case 0x1403ecad4 -> 0x1403ecaa3)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct P2PTradeMoneyChange {
    /// world unit ID whose offered trade cash changed (`+0x00`; compared against local player `*(world + 0x7058)` and partner `*trade`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// offered cash amount in copper/credits (`+0x08`, stored at `trade + 0x28` for local player or `trade + 0x30` for partner)
    /// Wire: 64 bits.
    pub amount: u64,
}

impl Wire for P2PTradeMoneyChange {
    const MIN_BITS: usize = 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.amount as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_amount = r.read_bits(64)? as u64;
        Ok(Self { unit_id: f_unit_id, amount: f_amount })
    }
}

impl Message for P2PTradeMoneyChange {
    const OPCODE: u16 = 0x0198;
    const NAME: &'static str = "P2PTradeMoneyChange";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0199 SupplySatchelCount (S2C).
///
/// Spec: `spec/protocol/0x0199-SupplySatchelCount.md` (status verified).
///
/// Client functions: read `FUN_14008ddc0`; handler `FUN_1403c0d70 (world dispatcher case 0x1403ef087)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SupplySatchelCount {
    /// `TradeskillMaterial.tbl` row; ids of 512 and above are ignored
    /// Wire: 14 bits.
    pub material_id: u16,
    /// the new count (world+0x148 + 2 * id)
    /// Wire: 16 bits.
    pub count: u16,
}

impl Wire for SupplySatchelCount {
    const MIN_BITS: usize = 14 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.material_id as u64, 14, "SupplySatchelCount.material_id")?;
        w.put(self.count as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_material_id = r.read_bits(14)? as u16;
        let f_count = r.read_bits(16)? as u16;
        Ok(Self { material_id: f_material_id, count: f_count })
    }
}

impl Message for SupplySatchelCount {
    const OPCODE: u16 = 0x0199;
    const NAME: &'static str = "SupplySatchelCount";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x019B AssignLocalPlayer (S2C).
///
/// Spec: `spec/protocol/0x019B-AssignLocalPlayer.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1403b5ad0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AssignLocalPlayer {
    /// Key passed to the world unit lookup
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Read from the wire; unused by this handler
    /// Wire: 32 bits.
    pub unknown_4: u32,
}

impl Wire for AssignLocalPlayer {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.unknown_4 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, unknown_4: f_unknown_4 })
    }
}

impl Message for AssignLocalPlayer {
    const OPCODE: u16 = 0x019B;
    const NAME: &'static str = "AssignLocalPlayer";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x019D ActionSet (S2C).
///
/// Spec: `spec/protocol/0x019D-ActionSet.md` (status verified).
///
/// Client functions: read `FUN_14008da70`; handler `FUN_1403b97a0 (world dispatcher case 0x1403ef01b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionSet {
    /// 0..3; larger values make the handler fail
    /// Wire: 3 bits.
    pub action_set_index: u8,
    /// world+0x1448[action_set_index]: bit 0 = this set is unlocked (read by GetNumUnlockedSpecs, SetCurrentSpec / NextSpec / PrevSpec and the 0x0174 guard); bit 1 is never read. Send one 0x019D with bit 0 for every unlocked set or the client cannot switch to it
    /// Wire: 2 bits.
    pub set_flags: u8,
    /// 1 = success; any other value also fires `ActionSetError(result)`, after the listed entries were applied anyway. Only listed slots change (type 0 empties one); the message clears the client's staged tier edits and does not fire AbilityBookChange
    /// Wire: 6 bits.
    pub result: u8,
    /// see [ActionSetEntry](_STRUCTS.md#actionsetentry)
    pub entries: Vec<ActionSetEntry>,
}

impl Wire for ActionSet {
    const MIN_BITS: usize = 3 + 2 + 6 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.action_set_index as u64, 3, "ActionSet.action_set_index")?;
        w.write_uint(self.set_flags as u64, 2, "ActionSet.set_flags")?;
        w.write_uint(self.result as u64, 6, "ActionSet.result")?;
        let n_entry_count = self.entries.len();
        w.write_count(n_entry_count, 6, "ActionSet.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_action_set_index = r.read_bits(3)? as u8;
        let f_set_flags = r.read_bits(2)? as u8;
        let f_result = r.read_bits(6)? as u8;
        let n_entry_count = r.read_count(6, <ActionSetEntry as Wire>::MIN_BITS, "ActionSet.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(ActionSetEntry::decode(r)?); }
        Ok(Self { action_set_index: f_action_set_index, set_flags: f_set_flags, result: f_result, entries: f_entries })
    }
}

impl Message for ActionSet {
    const OPCODE: u16 = 0x019D;
    const NAME: &'static str = "ActionSet";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x019F StanceChanged (S2C).
///
/// Spec: `spec/protocol/0x019F-StanceChanged.md` (status derived).
///
/// Client functions: read `FUN_14008e170 (one 2-bit read into a byte)`; handler `FUN_1403b9530 (world dispatcher case 0x1403ef726)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StanceChanged {
    /// index into the stance list (must be below its length, FUN_1405e73e0, and name a non-empty entry)
    /// Wire: 2 bits.
    pub stance_index: u8,
}

impl Wire for StanceChanged {
    const MIN_BITS: usize = 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.stance_index as u64, 2, "StanceChanged.stance_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_stance_index = r.read_bits(2)? as u8;
        Ok(Self { stance_index: f_stance_index })
    }
}

impl Message for StanceChanged {
    const OPCODE: u16 = 0x019F;
    const NAME: &'static str = "StanceChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01A0 AbilityBook (S2C).
///
/// Spec: `spec/protocol/0x01A0-AbilityBook.md` (status derived).
///
/// Client functions: read `FUN_14008eda0`; handler `FUN_1403b92a0 (world dispatcher case 0x1403ef702)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityBook {
    /// see [AbilityBookEntry](_STRUCTS.md#abilitybookentry)
    pub entries: Vec<AbilityBookEntry>,
}

impl Wire for AbilityBook {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_entry_count = self.entries.len();
        w.write_count(n_entry_count, 32, "AbilityBook.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_entry_count = r.read_count(32, <AbilityBookEntry as Wire>::MIN_BITS, "AbilityBook.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(AbilityBookEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for AbilityBook {
    const OPCODE: u16 = 0x01A0;
    const NAME: &'static str = "AbilityBook";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01A1 AmpPowerUpdate (S2C).
///
/// Spec: `spec/protocol/0x01A1-AmpPowerUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008e270 (16 bits, sign-extended by the case MOVSX @0x1403f0f5a)`; handler `world+0x6E64, then FUN_1403cdbf0 recomputes the total and fires CharacterEldanAugmentationsUpdated`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AmpPowerUpdate {
    /// a signed bonus added to the client's own total AMP power (GameFormula 942: 0 below level 10, else (level - 10) x 1.0 + 7 + world+0x6E68 + this); it does not set the total
    /// Wire: 16 bits (signed).
    pub power_bonus: i16,
}

impl Wire for AmpPowerUpdate {
    const MIN_BITS: usize = 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_int(self.power_bonus as i64, 16, "AmpPowerUpdate.power_bonus")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_power_bonus = r.read_int(16)? as i16;
        Ok(Self { power_bonus: f_power_bonus })
    }
}

impl Message for AmpPowerUpdate {
    const OPCODE: u16 = 0x01A1;
    const NAME: &'static str = "AmpPowerUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01A2 CommitAmpSpec (C2S).
///
/// Spec: `spec/protocol/0x01A2-CommitAmpSpec.md` (status verified).
///
/// Client functions: write `FUN_140088290 (7-bit count, count x 16)`; sender `FUN_1403d19a0, only from Lua CommitEldanAugmentationSpec (FUN_1407492b0): a unit, out of combat, no LAS change in progress, pending additions exist`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommitAmpSpec {
    /// the current spec's committed AMPs followed by the pending ones: the whole desired list (no spec index: the current spec)
    pub amp_ids: Vec<u16>,
}

impl Wire for CommitAmpSpec {
    const MIN_BITS: usize = 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_amp_count = self.amp_ids.len();
        w.write_count(n_amp_count, 7, "CommitAmpSpec.amp_count")?;
        for e in self.amp_ids.iter() {
            w.put(*e as u64, 16);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_amp_count = r.read_count(7, 16, "CommitAmpSpec.amp_count")?;
        let mut f_amp_ids = Vec::with_capacity(n_amp_count);
        for _ in 0..n_amp_count { f_amp_ids.push(r.read_bits(16)? as u16); }
        Ok(Self { amp_ids: f_amp_ids })
    }
}

impl Message for CommitAmpSpec {
    const OPCODE: u16 = 0x01A2;
    const NAME: &'static str = "CommitAmpSpec";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01A3 AmpList (S2C).
///
/// Spec: `spec/protocol/0x01A3-AmpList.md` (status verified).
///
/// Client functions: read `FUN_14008e290`; handler `FUN_1403d1c60: spec > 3 is a handler error; replaces that spec's committed list, clears pending, fires CharacterEldanAugmentationsUpdated`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AmpList {
    /// the spec (0..3)
    /// Wire: 3 bits.
    pub spec_index: u8,
    /// the spec's committed AMPs (`EldanAugmentation` ids), the whole list
    pub amp_ids: Vec<u16>,
}

impl Wire for AmpList {
    const MIN_BITS: usize = 3 + 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spec_index as u64, 3, "AmpList.spec_index")?;
        let n_amp_count = self.amp_ids.len();
        w.write_count(n_amp_count, 7, "AmpList.amp_count")?;
        for e in self.amp_ids.iter() {
            w.put(*e as u64, 16);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spec_index = r.read_bits(3)? as u8;
        let n_amp_count = r.read_count(7, 16, "AmpList.amp_count")?;
        let mut f_amp_ids = Vec::with_capacity(n_amp_count);
        for _ in 0..n_amp_count { f_amp_ids.push(r.read_bits(16)? as u16); }
        Ok(Self { spec_index: f_spec_index, amp_ids: f_amp_ids })
    }
}

impl Message for AmpList {
    const OPCODE: u16 = 0x01A3;
    const NAME: &'static str = "AmpList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01A5 ReputationChange (S2C).
///
/// Spec: `spec/protocol/0x01A5-ReputationChange.md` (status verified).
///
/// Client functions: read `FUN_14008d430`; handler `FUN_1403cae70 (world dispatcher case 0x1403ecc0e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReputationChange {
    /// `Faction2.tbl` row id (FUN_1401ff120)
    /// Wire: 14 bits.
    pub faction_id: u16,
    /// amount added to the stored reputation value (new = old + delta); 0.0 takes a separate branch that only creates the entry
    pub delta: f32,
}

impl Wire for ReputationChange {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.faction_id as u64, 14, "ReputationChange.faction_id")?;
        w.write_f32(self.delta);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_faction_id = r.read_bits(14)? as u16;
        let f_delta = r.read_f32()?;
        Ok(Self { faction_id: f_faction_id, delta: f_delta })
    }
}

impl Message for ReputationChange {
    const OPCODE: u16 = 0x01A5;
    const NAME: &'static str = "ReputationChange";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01A7 ItemDurability (S2C).
///
/// Spec: `spec/protocol/0x01A7-ItemDurability.md` (status verified).
///
/// Client functions: read `FUN_14008ef80`; handler `FUN_1403b9690 (world dispatcher case 0x1403ef77a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemDurability {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// item+0x84: fraction of the item's maximum (see ItemRecord `durability`)
    pub durability: f32,
}

impl Wire for ItemDurability {
    const MIN_BITS: usize = 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.write_f32(self.durability);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_durability = r.read_f32()?;
        Ok(Self { item_guid: f_item_guid, durability: f_durability })
    }
}

impl Message for ItemDurability {
    const OPCODE: u16 = 0x01A7;
    const NAME: &'static str = "ItemDurability";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01AA PathXp (S2C).
///
/// Spec: `spec/protocol/0x01AA-PathExperience.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_14056e610`; dispatch_case `0x1403eca20 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathXp {
    /// The NEW TOTAL path XP of the current path (not a delta). The client stores it, recomputes the level from the PathLevel table (levels are never on the wire) and fires UpdatePathXp(delta, text) and, when the level rose, PathLevelUp(level, text).
    /// Wire: 32 bits.
    pub xp: u32,
}

impl Wire for PathXp {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.xp as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_xp = r.read_bits(32)? as u32;
        Ok(Self { xp: f_xp })
    }
}

impl Message for PathXp {
    const OPCODE: u16 = 0x01AA;
    const NAME: &'static str = "PathXp";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01AB ResurrectOptions (S2C).
///
/// Spec: `spec/protocol/0x01AB-ResurrectOptions.md` (status derived).
///
/// Client functions: read `FUN_14008dfd0`; handler `world dispatcher case 0x1403ee11c (inline) -> FUN_140425910`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResurrectOptions {
    /// stored at world+0x1b6c; a bit set of the resurrection choices on offer (the table `GameLib.GetPlayerDeathState` / FUN_14050e830 builds from it; bit meanings not read)
    /// Wire: 8 bits.
    pub option_flags: u8,
    /// stored at world+0x1b88; not derived
    pub unknown_4: bool,
}

impl Wire for ResurrectOptions {
    const MIN_BITS: usize = 8 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.option_flags as u64, 8);
        w.write_bool(self.unknown_4);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_option_flags = r.read_bits(8)? as u8;
        let f_unknown_4 = r.read_bool()?;
        Ok(Self { option_flags: f_option_flags, unknown_4: f_unknown_4 })
    }
}

impl Message for ResurrectOptions {
    const OPCODE: u16 = 0x01AB;
    const NAME: &'static str = "ResurrectOptions";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01AC ExperienceGained (S2C).
///
/// Spec: `spec/protocol/0x01AC-ExperienceGained.md` (status verified).
///
/// Client functions: read `FUN_1400819b0`; handler `FUN_1403c8760 (world dispatcher case 0x1403eca0e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperienceGained {
    /// all experience gained by this event; added to world+0x1678. With `total_xp` and `rested_xp` both 0 the message is ignored
    /// Wire: 32 bits.
    pub total_xp: u32,
    /// the part that came from the rested bonus; subtracted from the rested pool and shown as its own line
    /// Wire: 32 bits.
    pub rested_xp: u32,
    /// a second bonus part, shown through a type-6 floater (FUN_1404283d0); kind of bonus not derived
    /// Wire: 32 bits.
    pub bonus_xp: u32,
    /// why: selects the text (2..16 have their own strings, e.g. 2 = text 0x9345) and is the event's `eReason`
    /// Wire: 32 bits.
    pub reason: u32,
    /// the event's `unitTarget` (the unit the floater attaches to, e.g. the creature killed)
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for ExperienceGained {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.total_xp as u64, 32);
        w.put(self.rested_xp as u64, 32);
        w.put(self.bonus_xp as u64, 32);
        w.put(self.reason as u64, 32);
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_total_xp = r.read_bits(32)? as u32;
        let f_rested_xp = r.read_bits(32)? as u32;
        let f_bonus_xp = r.read_bits(32)? as u32;
        let f_reason = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { total_xp: f_total_xp, rested_xp: f_rested_xp, bonus_xp: f_bonus_xp, reason: f_reason, unit_id: f_unit_id })
    }
}

impl Message for ExperienceGained {
    const OPCODE: u16 = 0x01AC;
    const NAME: &'static str = "ExperienceGained";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01AD LootVacuumRequest (C2S).
///
/// Spec: `spec/protocol/0x01AD-LootVacuumRequest.md` (status verified).
///
/// Client functions: write `FUN_140001ba0 (writes nothing)`; size `FUN_140001b70`; sender `FUN_140398400`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootVacuumRequest {
}

impl Wire for LootVacuumRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for LootVacuumRequest {
    const OPCODE: u16 = 0x01AD;
    const NAME: &'static str = "LootVacuumRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01AF DismountRequest (C2S).
///
/// Spec: `spec/protocol/0x01AF-VehicleDisembarkRequest.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_14039e400 (at most one per 3000 ms): the mount ability pressed again, a cast / item use / interact refused only for being mounted (retried after the dismount), no room for the mount, a zone that forbids mounts, Lua GameLib.Disembark`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DismountRequest {
}

impl Wire for DismountRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for DismountRequest {
    const OPCODE: u16 = 0x01AF;
    const NAME: &'static str = "DismountRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01B0 VehicleBoardRequest (C2S).
///
/// Spec: `spec/protocol/0x01B0-VehicleBoardRequest.md` (status verified).
///
/// Client functions: write `FUN_140089250`; size `FUN_140089240`; sender `FUN_14039e260 (via ActivationType 0x1B "Vehicle" handler FUN_14039d600)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VehicleBoardRequest {
    /// world unit ID of the target vehicle (`*(u32 *)(target_unit + 0x08)`) (`[code]`)
    /// Wire: 32 bits.
    pub vehicle_unit_id: u32,
    /// requested seat category (`0` = pilot, `1` = passenger, `2` = gunner, `3` = auto/any available seat); client sender `FUN_14039e260` always writes `3` (`[code]`)
    /// Wire: 2 bits.
    pub seat_type: u8,
    /// 0-based seat index within `seat_type` (`0..7`); client sender `FUN_14039e260` always writes `0` (`[code]`)
    /// Wire: 3 bits.
    pub seat_index: u8,
}

impl Wire for VehicleBoardRequest {
    const MIN_BITS: usize = 32 + 2 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.vehicle_unit_id as u64, 32);
        w.write_uint(self.seat_type as u64, 2, "VehicleBoardRequest.seat_type")?;
        w.write_uint(self.seat_index as u64, 3, "VehicleBoardRequest.seat_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_vehicle_unit_id = r.read_bits(32)? as u32;
        let f_seat_type = r.read_bits(2)? as u8;
        let f_seat_index = r.read_bits(3)? as u8;
        Ok(Self { vehicle_unit_id: f_vehicle_unit_id, seat_type: f_seat_type, seat_index: f_seat_index })
    }
}

impl Message for VehicleBoardRequest {
    const OPCODE: u16 = 0x01B0;
    const NAME: &'static str = "VehicleBoardRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01B3 PlayerControlState (S2C).
///
/// Spec: `spec/protocol/0x01B3-PlayerControlState.md` (status derived).
///
/// Client functions: read `FUN_14008def0`; handler `FUN_1403c1080`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerControlState {
    /// Lookup key when the control flag is set
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Stored at world offset `+0x1b70`
    /// Wire: 32 bits.
    pub unknown_4: u32,
    /// Added to local wall time after conversion to 100 ns units
    /// Wire: 32 bits.
    pub delay_8_ms: u32,
    /// Set selects the referenced unit; clear restores local control
    /// Wire: 1 bits.
    pub control_flag: u8,
    /// Stored at world offset `+0x1b6c`
    /// Wire: 8 bits.
    pub unknown_10: u8,
    /// Stored at world offset `+0x1b88`
    /// Wire: 1 bits.
    pub unknown_14: u8,
    /// Added to local wall time after conversion to 100 ns units
    /// Wire: 32 bits.
    pub delay_18_ms: u32,
    /// Added to local wall time after conversion to 100 ns units
    /// Wire: 32 bits.
    pub delay_1c_ms: u32,
}

impl Wire for PlayerControlState {
    const MIN_BITS: usize = 32 + 32 + 32 + 1 + 8 + 1 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.unknown_4 as u64, 32);
        w.put(self.delay_8_ms as u64, 32);
        w.write_uint(self.control_flag as u64, 1, "PlayerControlState.control_flag")?;
        w.put(self.unknown_10 as u64, 8);
        w.write_uint(self.unknown_14 as u64, 1, "PlayerControlState.unknown_14")?;
        w.put(self.delay_18_ms as u64, 32);
        w.put(self.delay_1c_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(32)? as u32;
        let f_delay_8_ms = r.read_bits(32)? as u32;
        let f_control_flag = r.read_bits(1)? as u8;
        let f_unknown_10 = r.read_bits(8)? as u8;
        let f_unknown_14 = r.read_bits(1)? as u8;
        let f_delay_18_ms = r.read_bits(32)? as u32;
        let f_delay_1c_ms = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, unknown_4: f_unknown_4, delay_8_ms: f_delay_8_ms, control_flag: f_control_flag, unknown_10: f_unknown_10, unknown_14: f_unknown_14, delay_18_ms: f_delay_18_ms, delay_1c_ms: f_delay_1c_ms })
    }
}

impl Message for PlayerControlState {
    const OPCODE: u16 = 0x01B3;
    const NAME: &'static str = "PlayerControlState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01B4 MapZoneExploreBitmap (S2C).
///
/// Spec: `spec/protocol/0x01B4-MapZoneExploreBitmap.md` (status derived).
///
/// Client functions: read `FUN_14007d790`; handler `FUN_1407131b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapZoneExploreBitmap {
    /// Wire: 32 bits.
    pub map_zone_id: u32,
    pub explored_hex_bitmap: Vec<u8>,
}

impl Wire for MapZoneExploreBitmap {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.map_zone_id as u64, 32);
        let n_byte_count = self.explored_hex_bitmap.len();
        w.write_count(n_byte_count, 32, "MapZoneExploreBitmap.byte_count")?;
        w.write_bytes(&self.explored_hex_bitmap);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_map_zone_id = r.read_bits(32)? as u32;
        let n_byte_count = r.read_count(32, 8, "MapZoneExploreBitmap.byte_count")?;
        let f_explored_hex_bitmap = r.read_bytes(n_byte_count)?;
        Ok(Self { map_zone_id: f_map_zone_id, explored_hex_bitmap: f_explored_hex_bitmap })
    }
}

impl Message for MapZoneExploreBitmap {
    const OPCODE: u16 = 0x01B4;
    const NAME: &'static str = "MapZoneExploreBitmap";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01B5 ChatChannelAction (S2C).
///
/// Spec: `spec/protocol/0x01B5-ChatChannelAction.md` (status verified).
///
/// Client functions: read `FUN_1400871c0`; handler `FUN_140403e00 (world dispatcher case 0x1403efdcd)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelAction {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// Lua `strActor`
    pub actor_name: WString,
    /// Lua `strActedOn`
    pub target_name: WString,
    /// `ChatSystemLib.ChatChannelAction_*`: 1 PassOwner, 2 AddModerator, 3 RemoveModerator, 4 Muted, 5 Unmuted, 6 Kicked, 8 AddPassword, 9 RemovePassword
    /// Wire: 4 bits.
    pub action: u8,
}

impl Wire for ChatChannelAction {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 8 + 8 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_wstring(&self.actor_name, "ChatChannelAction.actor_name")?;
        w.write_wstring(&self.target_name, "ChatChannelAction.target_name")?;
        w.write_uint(self.action as u64, 4, "ChatChannelAction.action")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_actor_name = r.read_wstring("ChatChannelAction.actor_name")?;
        let f_target_name = r.read_wstring("ChatChannelAction.target_name")?;
        let f_action = r.read_bits(4)? as u8;
        Ok(Self { channel: f_channel, actor_name: f_actor_name, target_name: f_target_name, action: f_action })
    }
}

impl Message for ChatChannelAction {
    const OPCODE: u16 = 0x01B5;
    const NAME: &'static str = "ChatChannelAction";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01B7 ChatChannelMemberFlags (S2C).
///
/// Spec: `spec/protocol/0x01B7-ChatChannelMemberFlags.md` (status verified).
///
/// Client functions: read `FUN_140086e70`; handler `FUN_1404037d0 (world dispatcher case 0x1403efd59)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelMemberFlags {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// bit 0 owner, bit 1 moderator, bit 2 muted (Lua `Channel:IsOwner()`, `IsModerator()`, `IsMuted()` read channel+0)
    /// Wire: 32 bits.
    pub member_flags: u32,
}

impl Wire for ChatChannelMemberFlags {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.put(self.member_flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_member_flags = r.read_bits(32)? as u32;
        Ok(Self { channel: f_channel, member_flags: f_member_flags })
    }
}

impl Message for ChatChannelMemberFlags {
    const OPCODE: u16 = 0x01B7;
    const NAME: &'static str = "ChatChannelMemberFlags";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01BB ChatChannelJoinResult (S2C).
///
/// Spec: `spec/protocol/0x01BB-ChatChannelJoinResult.md` (status derived).
///
/// Client functions: read `FUN_140086fa0`; handler `inline in the world dispatcher (case 0x1403efd95)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelJoinResult {
    /// `ChatChannel.tbl` id of the kind of channel; not passed to Lua
    /// Wire: 14 bits.
    pub channel_type: u16,
    /// the channel name asked for (Lua `strChanName`)
    pub name: WString,
    /// `ChatSystemLib.ChatChannelResult_*` (same values as 0x01D3)
    /// Wire: 5 bits.
    pub result: u8,
}

impl Wire for ChatChannelJoinResult {
    const MIN_BITS: usize = 14 + 8 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.channel_type as u64, 14, "ChatChannelJoinResult.channel_type")?;
        w.write_wstring(&self.name, "ChatChannelJoinResult.name")?;
        w.write_uint(self.result as u64, 5, "ChatChannelJoinResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_type = r.read_bits(14)? as u16;
        let f_name = r.read_wstring("ChatChannelJoinResult.name")?;
        let f_result = r.read_bits(5)? as u8;
        Ok(Self { channel_type: f_channel_type, name: f_name, result: f_result })
    }
}

impl Message for ChatChannelJoinResult {
    const OPCODE: u16 = 0x01BB;
    const NAME: &'static str = "ChatChannelJoinResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01BC ChatChannelJoined (S2C).
///
/// Spec: `spec/protocol/0x01BC-ChatChannelJoined.md` (status derived).
///
/// Client functions: read `FUN_140086ee0`; handler `FUN_1404039f0 (world dispatcher case 0x1403efd86)`; uses `FUN_140401690 (channel object constructor)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelJoined {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// channel name; used only for type 18 (Custom). Channels whose row has flag 0x400 are named after the current zone instead (see 0x01DA)
    pub name: WString,
    /// not read by the handler
    /// Wire: 32 bits.
    pub unknown_18: u32,
    /// for type 18: the player's flags in the channel (bit 0 owner, bit 1 moderator, bit 2 muted: Lua `IsOwner`, `IsModerator`, `IsMuted`)
    /// Wire: 32 bits.
    pub member_flags: u32,
    /// not read by the handler
    /// Wire: 32 bits.
    pub unknown_20: u32,
}

impl Wire for ChatChannelJoined {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 8 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_wstring(&self.name, "ChatChannelJoined.name")?;
        w.put(self.unknown_18 as u64, 32);
        w.put(self.member_flags as u64, 32);
        w.put(self.unknown_20 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_name = r.read_wstring("ChatChannelJoined.name")?;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_member_flags = r.read_bits(32)? as u32;
        let f_unknown_20 = r.read_bits(32)? as u32;
        Ok(Self { channel: f_channel, name: f_name, unknown_18: f_unknown_18, member_flags: f_member_flags, unknown_20: f_unknown_20 })
    }
}

impl Message for ChatChannelJoined {
    const OPCODE: u16 = 0x01BC;
    const NAME: &'static str = "ChatChannelJoined";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01BF ChatChannelLeft (S2C).
///
/// Spec: `spec/protocol/0x01BF-ChatChannelLeft.md` (status verified).
///
/// Client functions: read `FUN_140087020`; handler `FUN_140403c80 (world dispatcher case 0x1403efdaf)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelLeft {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// 0 left, 1 kicked (Lua `bKicked`), 2 banned (Lua `bBanned`)
    /// Wire: 2 bits.
    pub reason: u8,
}

impl Wire for ChatChannelLeft {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_uint(self.reason as u64, 2, "ChatChannelLeft.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_reason = r.read_bits(2)? as u8;
        Ok(Self { channel: f_channel, reason: f_reason })
    }
}

impl Message for ChatChannelLeft {
    const OPCODE: u16 = 0x01BF;
    const NAME: &'static str = "ChatChannelLeft";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01C0 ChatChannelMemberList (S2C).
///
/// Spec: `spec/protocol/0x01C0-ChatChannelMemberList.md` (status derived).
///
/// Client functions: read `FUN_140087090`; handler `FUN_140403d70 (world dispatcher case 0x1403efdbe)`; uses `FUN_140401b70 (replaces the channel's member list)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelMemberList {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// names (the client keeps 32 characters)
    pub member_names: Vec<WString>,
    /// per member: bit 0 owner, bit 1 moderator, bit 2 muted (Lua `bIsChannelOwner`, `bIsModerator`, `bIsMuted`)
    pub member_flags: Vec<u32>,
    /// not read by the handler
    pub unknown_28: bool,
}

impl Wire for ChatChannelMemberList {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        let n_member_count = self.member_names.len();
        if self.member_flags.len() != n_member_count { return Err(EncodeError::CountMismatch { field: "ChatChannelMemberList.member_count", a: n_member_count, b: self.member_flags.len() }); }
        w.write_count(n_member_count, 32, "ChatChannelMemberList.member_count")?;
        for e in self.member_names.iter() {
            w.write_wstring(&(*e), "ChatChannelMemberList.member_names")?;
        }
        for e in self.member_flags.iter() {
            w.put(*e as u64, 32);
        }
        w.write_bool(self.unknown_28);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let n_member_count = r.read_count(32, (8) + (32), "ChatChannelMemberList.member_count")?;
        let mut f_member_names = Vec::with_capacity(n_member_count);
        for _ in 0..n_member_count { f_member_names.push(r.read_wstring("ChatChannelMemberList.member_names")?); }
        let mut f_member_flags = Vec::with_capacity(n_member_count);
        for _ in 0..n_member_count { f_member_flags.push(r.read_bits(32)? as u32); }
        let f_unknown_28 = r.read_bool()?;
        Ok(Self { channel: f_channel, member_names: f_member_names, member_flags: f_member_flags, unknown_28: f_unknown_28 })
    }
}

impl Message for ChatChannelMemberList {
    const OPCODE: u16 = 0x01C0;
    const NAME: &'static str = "ChatChannelMemberList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01C2 ChatMessageAccepted (S2C).
///
/// Spec: `spec/protocol/0x01C2-ChatMessageAccepted.md` (status derived).
///
/// Client functions: read `FUN_140086d20 (nested FUN_140085790)`; handler `FUN_140403400 (world dispatcher case 0x1403efd3b)`; uses `FUN_140402f20 (the 0x01C8 handler, called with a message built from the client's own pending copy), FUN_140405e00 (frees the pending message)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatMessageAccepted {
    /// the `message_id` of the client's ChatTextOut. 0 or an id with no pending message: nothing is shown
    /// Wire: 16 bits.
    pub message_id: u16,
    /// becomes `is_gm` of the echoed line (Lua `bGM`)
    pub is_gm: bool,
    /// the full record for every item the player linked from its own inventory: each format record of type 9 (item by guid) in the pending text whose guid equals a record's `item_guid` is turned into type 8 with this record
    pub items: Vec<ChatFormatItem>,
    /// the player's name as others see it (Lua `strSender` of the echo)
    pub sender_name: WString,
    /// Lua `strRealmName` of the echo
    pub sender_realm: WString,
    /// the player's unit id (chat bubble, `unitSource`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `nPremiumTier`
    /// Wire: 8 bits.
    pub premium_tier: u8,
}

impl Wire for ChatMessageAccepted {
    const MIN_BITS: usize = 16 + 1 + 5 + 8 + 8 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.message_id as u64, 16);
        w.write_bool(self.is_gm);
        let n_item_count = self.items.len();
        w.write_count(n_item_count, 5, "ChatMessageAccepted.item_count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        w.write_wstring(&self.sender_name, "ChatMessageAccepted.sender_name")?;
        w.write_wstring(&self.sender_realm, "ChatMessageAccepted.sender_realm")?;
        w.put(self.unit_id as u64, 32);
        w.put(self.premium_tier as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_message_id = r.read_bits(16)? as u16;
        let f_is_gm = r.read_bool()?;
        let n_item_count = r.read_count(5, <ChatFormatItem as Wire>::MIN_BITS, "ChatMessageAccepted.item_count")?;
        let mut f_items = Vec::with_capacity(n_item_count);
        for _ in 0..n_item_count { f_items.push(ChatFormatItem::decode(r)?); }
        let f_sender_name = r.read_wstring("ChatMessageAccepted.sender_name")?;
        let f_sender_realm = r.read_wstring("ChatMessageAccepted.sender_realm")?;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_premium_tier = r.read_bits(8)? as u8;
        Ok(Self { message_id: f_message_id, is_gm: f_is_gm, items: f_items, sender_name: f_sender_name, sender_realm: f_sender_realm, unit_id: f_unit_id, premium_tier: f_premium_tier })
    }
}

impl Message for ChatMessageAccepted {
    const OPCODE: u16 = 0x01C2;
    const NAME: &'static str = "ChatMessageAccepted";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01C3 ChatSend (C2S).
///
/// Spec: `spec/protocol/0x01C3-ChatSend.md` (status derived).
///
/// Client functions: write `FUN_140086520 (nested FUN_140085170, FUN_140085e30)`; size `FUN_140086510`; sender `FUN_140401e40 (Lua `Channel:Send(strText)`, Game.ChatChannel method table 0x140c5ceb0)`; uses `FUN_140401510 / FUN_140402720 (build the text and its format records), FUN_140405cb0 (assign `message_id`, keep the pending copy 30 s)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatSend {
    /// the channel object's type and id (0 for the static channels)
    pub channel: ChatChannelId,
    /// the text, the format records and the client's `message_id`
    pub text: ChatTextOut,
}

impl Wire for ChatSend {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + <ChatTextOut as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        self.text.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_text = ChatTextOut::decode(r)?;
        Ok(Self { channel: f_channel, text: f_text })
    }
}

impl Message for ChatSend {
    const OPCODE: u16 = 0x01C3;
    const NAME: &'static str = "ChatSend";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01C6 ChatSystemTextId (S2C).
///
/// Spec: `spec/protocol/0x01C6-ChatSystemTextId.md` (status verified).
///
/// Client functions: read `FUN_140086c10`; handler `FUN_140403330 (world dispatcher case 0x1403efd1d)`; uses `FUN_140003890, FUN_14034bdd0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatSystemTextId {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// `LocalizedText` id shown as the sender name; 0 gives an empty name
    /// Wire: 21 bits.
    pub sender_text_id: u32,
    /// `LocalizedText` id of the line. 0: nothing is shown
    /// Wire: 21 bits.
    pub text_id: u32,
}

impl Wire for ChatSystemTextId {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 21 + 21;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_uint(self.sender_text_id as u64, 21, "ChatSystemTextId.sender_text_id")?;
        w.write_uint(self.text_id as u64, 21, "ChatSystemTextId.text_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_sender_text_id = r.read_bits(21)? as u32;
        let f_text_id = r.read_bits(21)? as u32;
        Ok(Self { channel: f_channel, sender_text_id: f_sender_text_id, text_id: f_text_id })
    }
}

impl Message for ChatSystemTextId {
    const OPCODE: u16 = 0x01C6;
    const NAME: &'static str = "ChatSystemTextId";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01C8 ChatMessage (S2C).
///
/// Spec: `spec/protocol/0x01C8-ChatMessage.md` (status derived).
///
/// Client functions: read `FUN_140086ac0 (nested FUN_1400852f0, FUN_140086410)`; handler `FUN_140402f20 (world dispatcher case 0x1403efd07)`; uses `FUN_1404045c0 (builds the Lua message table and fires `ChatMessage`), FUN_140408850 (splits the text into segments), FUN_140405ac0 (keeps the message for a later report)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatMessage {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// Lua `bGM` (key at 0x140af8898): the sender is a game master; the ChatLog addon marks the name
    pub is_gm: bool,
    /// Lua `bSelf`: the line is the player's own. When 0 the client keeps (sender, name, text) in a ring for the report-player function and puts its number in Lua `nReportId`
    pub is_self: bool,
    /// Lua `bAutoResponse` (an away / do-not-disturb reply). Also suppresses the chat bubble
    pub is_auto_response: bool,
    /// identity of the sender. Looked up in the client's social list (world+0x68e0): a sender whose entry has state 1 (ignored) is dropped without any event. On channel 34 (AccountWhisper) a line that is not `is_self` is dropped unless the sender is in the account-friend list (FUN_1405e2090). All zero for a system line
    pub sender: ChatCharacterIdentity,
    /// Lua `strSender`
    pub sender_name: WString,
    /// Lua `strRealmName`; ChatLog appends `@realm` to the name when it is not empty
    pub sender_realm: WString,
    /// Lua `nPresenceState` (`FriendshipLib.AccountPresenceState_*`; ChatLog marks Away and Busy)
    /// Wire: 3 bits.
    pub presence_state: u8,
    /// the text, its format records and the cross-faction flag (Lua `arMessageSegments`, `bCrossFaction`)
    pub text: ChatText,
    /// unit id of the speaker, 0 for none. When the client knows the unit the table gets `unitSource`, and when the channel's `ChatChannel.flags` has 0x10 (Say, Yell, Party, Instance, NPCSay, NPCYell, NPCWhisper) and `is_auto_response` is 0, `bShowChatBubble` is true and ChatLog draws a bubble over the unit
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Lua `nPremiumTier`
    /// Wire: 8 bits.
    pub premium_tier: u8,
}

impl Wire for ChatMessage {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 1 + 1 + 1 + <ChatCharacterIdentity as Wire>::MIN_BITS + 8 + 8 + 3 + <ChatText as Wire>::MIN_BITS + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_bool(self.is_gm);
        w.write_bool(self.is_self);
        w.write_bool(self.is_auto_response);
        self.sender.encode(w)?;
        w.write_wstring(&self.sender_name, "ChatMessage.sender_name")?;
        w.write_wstring(&self.sender_realm, "ChatMessage.sender_realm")?;
        w.write_uint(self.presence_state as u64, 3, "ChatMessage.presence_state")?;
        self.text.encode(w)?;
        w.put(self.unit_id as u64, 32);
        w.put(self.premium_tier as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_is_gm = r.read_bool()?;
        let f_is_self = r.read_bool()?;
        let f_is_auto_response = r.read_bool()?;
        let f_sender = ChatCharacterIdentity::decode(r)?;
        let f_sender_name = r.read_wstring("ChatMessage.sender_name")?;
        let f_sender_realm = r.read_wstring("ChatMessage.sender_realm")?;
        let f_presence_state = r.read_bits(3)? as u8;
        let f_text = ChatText::decode(r)?;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_premium_tier = r.read_bits(8)? as u8;
        Ok(Self { channel: f_channel, is_gm: f_is_gm, is_self: f_is_self, is_auto_response: f_is_auto_response, sender: f_sender, sender_name: f_sender_name, sender_realm: f_sender_realm, presence_state: f_presence_state, text: f_text, unit_id: f_unit_id, premium_tier: f_premium_tier })
    }
}

impl Message for ChatMessage {
    const OPCODE: u16 = 0x01C8;
    const NAME: &'static str = "ChatMessage";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01CA ChatSystemText (S2C).
///
/// Spec: `spec/protocol/0x01CA-ChatSystemText.md` (status verified).
///
/// Client functions: read `FUN_140086c90`; handler `FUN_1404033a0 (world dispatcher case 0x1403efd2c)`; uses `FUN_140003890 (adds a chat line with a given sender name), FUN_14034bdd0 (LocalizedText lookup)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatSystemText {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// `LocalizedText` id shown as the sender name (Lua `strSender`); 0 gives an empty name
    /// Wire: 21 bits.
    pub sender_text_id: u32,
    /// the line. Empty or missing: nothing is shown
    pub text: WString,
}

impl Wire for ChatSystemText {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 21 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_uint(self.sender_text_id as u64, 21, "ChatSystemText.sender_text_id")?;
        w.write_wstring(&self.text, "ChatSystemText.text")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_sender_text_id = r.read_bits(21)? as u32;
        let f_text = r.read_wstring("ChatSystemText.text")?;
        Ok(Self { channel: f_channel, sender_text_id: f_sender_text_id, text: f_text })
    }
}

impl Message for ChatSystemText {
    const OPCODE: u16 = 0x01CA;
    const NAME: &'static str = "ChatSystemText";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01D3 ChatResult (S2C).
///
/// Spec: `spec/protocol/0x01D3-ChatResult.md` (status verified).
///
/// Client functions: read `FUN_1400869d0`; handler `FUN_140403850 (world dispatcher case 0x1403efd68)`; uses `FUN_140405e00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatResult {
    /// the channel the message belongs to; the client finds its channel object by (type, id) and ignores the message when it has none
    pub channel: ChatChannelId,
    /// `ChatSystemLib.ChatChannelResult_*`: 1 DoesntExist, 2 BadPassword, 3 NoPermissions, 4 NoSpeaking, 5 Muted, 6 Throttled, 8 NotInGroup, 9 NotInGuild, 10 NotInSociety, 11 NotGuildOfficer, 12 AlreadyMember, 13 BadName, 14 NotMember, 15 NotInWarParty, 16 NotWarPartyOfficer, 17 InvalidMessageText, 18 InvalidPasswordText, 19 TruncatedText, 20 InvalidCharacterName, 21 GMMuted, 23 TooManyCustomChannels, 24 MissingEntitlement
    /// Wire: 5 bits.
    pub result: u8,
    /// the pending message to drop (0 for none)
    /// Wire: 16 bits.
    pub message_id: u16,
}

impl Wire for ChatResult {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 5 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_uint(self.result as u64, 5, "ChatResult.result")?;
        w.put(self.message_id as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_result = r.read_bits(5)? as u8;
        let f_message_id = r.read_bits(16)? as u16;
        Ok(Self { channel: f_channel, result: f_result, message_id: f_message_id })
    }
}

impl Message for ChatResult {
    const OPCODE: u16 = 0x01D3;
    const NAME: &'static str = "ChatResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01D4 ChatWhisperSend (C2S).
///
/// Spec: `spec/protocol/0x01D4-ChatWhisperSend.md` (status derived).
///
/// Client functions: write `FUN_140086600 (nested FUN_140085e30)`; size `FUN_140086550`; sender `FUN_140401e40 (Lua `Channel:Send(strText)` on the Whisper and AccountWhisper channels)`; uses `FUN_14040b680 (splits `name[@realm] text`), FUN_1404015d0, FUN_140405cb0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatWhisperSend {
    /// character name of the receiver
    pub target_name: WString,
    /// realm name of the receiver; empty for the player's own realm
    pub target_realm: WString,
    /// the text after the name, the format records and the client's `message_id`
    pub text: ChatTextOut,
    /// 1 when sent on channel 34 (AccountWhisper): the client resolved an account friend's display name to that friend's character name and realm before sending
    pub is_account_whisper: bool,
}

impl Wire for ChatWhisperSend {
    const MIN_BITS: usize = 8 + 8 + <ChatTextOut as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.target_name, "ChatWhisperSend.target_name")?;
        w.write_wstring(&self.target_realm, "ChatWhisperSend.target_realm")?;
        self.text.encode(w)?;
        w.write_bool(self.is_account_whisper);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target_name = r.read_wstring("ChatWhisperSend.target_name")?;
        let f_target_realm = r.read_wstring("ChatWhisperSend.target_realm")?;
        let f_text = ChatTextOut::decode(r)?;
        let f_is_account_whisper = r.read_bool()?;
        Ok(Self { target_name: f_target_name, target_realm: f_target_realm, text: f_text, is_account_whisper: f_is_account_whisper })
    }
}

impl Message for ChatWhisperSend {
    const OPCODE: u16 = 0x01D4;
    const NAME: &'static str = "ChatWhisperSend";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01D9 ChatWhisperFailed (S2C).
///
/// Spec: `spec/protocol/0x01D9-ChatWhisperFailed.md` (status verified).
///
/// Client functions: read `FUN_140086a50`; handler `FUN_140403970 (world dispatcher case 0x1403efd77)`; uses `FUN_140405e00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatWhisperFailed {
    /// the name the whisper was addressed to (Lua `strCharacterTo`)
    pub target_name: WString,
    /// 0: reported on channel 6 (Whisper); 1: on channel 34 (AccountWhisper)
    pub is_account_whisper: bool,
    /// the pending whisper to drop
    /// Wire: 16 bits.
    pub message_id: u16,
}

impl Wire for ChatWhisperFailed {
    const MIN_BITS: usize = 8 + 1 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.target_name, "ChatWhisperFailed.target_name")?;
        w.write_bool(self.is_account_whisper);
        w.put(self.message_id as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target_name = r.read_wstring("ChatWhisperFailed.target_name")?;
        let f_is_account_whisper = r.read_bool()?;
        let f_message_id = r.read_bits(16)? as u16;
        Ok(Self { target_name: f_target_name, is_account_whisper: f_is_account_whisper, message_id: f_message_id })
    }
}

impl Message for ChatWhisperFailed {
    const OPCODE: u16 = 0x01D9;
    const NAME: &'static str = "ChatWhisperFailed";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01DA ChatZoneChanged (S2C).
///
/// Spec: `spec/protocol/0x01DA-ChatZoneChanged.md` (status verified).
///
/// Client functions: read `FUN_14007c3a0`; handler `FUN_140403670 (world dispatcher case 0x1403efd4a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatZoneChanged {
    /// id of the zone row whose name the zone channels take (looked up with FUN_14024db80; candidate: `WorldZone.tbl`)
    /// Wire: 15 bits.
    pub zone_id: u16,
}

impl Wire for ChatZoneChanged {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.zone_id as u64, 15, "ChatZoneChanged.zone_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_zone_id = r.read_bits(15)? as u16;
        Ok(Self { zone_id: f_zone_id })
    }
}

impl Message for ChatZoneChanged {
    const OPCODE: u16 = 0x01DA;
    const NAME: &'static str = "ChatZoneChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0210 CinematicStart (S2C).
///
/// Spec: `spec/protocol/0x0210-CinematicTimelineReady.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0 (reads nothing)`; handler `world dispatcher case 0x1403ee816 -> FUN_1405cca00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicStart {
}

impl Wire for CinematicStart {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for CinematicStart {
    const OPCODE: u16 = 0x0210;
    const NAME: &'static str = "CinematicStart";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0211 CinematicActorAttach (S2C).
///
/// Spec: `spec/protocol/0x0211-CinematicMessage0211.md` (status derived).
///
/// Client functions: read `FUN_14007fef0`; handler `FUN_1405ccd80 -> FUN_1405cd200 (cmd 0x0a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicActorAttach {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// client cinematic actor unit id (0x40000000 | slot)
    /// Wire: 32 bits.
    pub actor_unit_id: u32,
    /// parent world or cinematic unit id (0 detaches)
    /// Wire: 32 bits.
    pub parent_unit_id: u32,
    /// m3 attachment / bone point id on parent model
    /// Wire: 32 bits.
    pub attachment_id: u32,
}

impl Wire for CinematicActorAttach {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.actor_unit_id as u64, 32);
        w.put(self.parent_unit_id as u64, 32);
        w.put(self.attachment_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_actor_unit_id = r.read_bits(32)? as u32;
        let f_parent_unit_id = r.read_bits(32)? as u32;
        let f_attachment_id = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, actor_unit_id: f_actor_unit_id, parent_unit_id: f_parent_unit_id, attachment_id: f_attachment_id })
    }
}

impl Message for CinematicActorAttach {
    const OPCODE: u16 = 0x0211;
    const NAME: &'static str = "CinematicActorAttach";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0212 CinematicAudioListener (S2C).
///
/// Spec: `spec/protocol/0x0212-CinematicMessage0212.md` (status derived).
///
/// Client functions: read `FUN_140081d10`; handler `FUN_1405cdb60 -> FUN_1405cd200 (cmd 0x0f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicAudioListener {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// pinned camera interest / audio listener world X
    pub x: f32,
    /// world Y
    pub y: f32,
    /// world Z
    pub z: f32,
}

impl Wire for CinematicAudioListener {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        Ok(Self { delay_ms: f_delay_ms, x: f_x, y: f_y, z: f_z })
    }
}

impl Message for CinematicAudioListener {
    const OPCODE: u16 = 0x0212;
    const NAME: &'static str = "CinematicAudioListener";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0213 CinematicCameraAttach (S2C).
///
/// Spec: `spec/protocol/0x0213-CinematicAttach.md` (status derived).
///
/// Client functions: read `FUN_140081840`; handler `FUN_1405cde30 (kinds 6 / 9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCameraAttach {
    /// 0 embedded m3 camera, non-zero m3 attachment/bone
    /// Wire: 32 bits.
    pub attach_mode: u32,
    /// embedded m3 camera id or attachment/bone id
    /// Wire: 32 bits.
    pub attachment_id: u32,
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// target world or cinematic actor unit id
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 1 drive camera orientation from attached matrix, 0 aim at subject track
    pub use_orientation: bool,
}

impl Wire for CinematicCameraAttach {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.attach_mode as u64, 32);
        w.put(self.attachment_id as u64, 32);
        w.put(self.delay_ms as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.use_orientation);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_attach_mode = r.read_bits(32)? as u32;
        let f_attachment_id = r.read_bits(32)? as u32;
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_use_orientation = r.read_bool()?;
        Ok(Self { attach_mode: f_attach_mode, attachment_id: f_attachment_id, delay_ms: f_delay_ms, unit_id: f_unit_id, use_orientation: f_use_orientation })
    }
}

impl Message for CinematicCameraAttach {
    const OPCODE: u16 = 0x0213;
    const NAME: &'static str = "CinematicCameraAttach";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0214 CinematicCameraVector (S2C).
///
/// Spec: `spec/protocol/0x0214-CinematicMessage0214.md` (status derived).
///
/// Client functions: read `FUN_1400816d0`; handler `FUN_1405cdd70 (kinds 5 / 8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCameraVector {
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// world position of the track (staged; a 0x0216 makes it live)
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// world units per second from the transition (0 = a fixed point; spec 0x0214, the per-frame evaluation in FUN_1405d49d0)
    pub velocity_x: f32,
    pub velocity_y: f32,
    pub velocity_z: f32,
    /// 0 the eye track (kind 5), 1 the subject (look-at) track (kind 8)
    pub subject_track: bool,
}

impl Wire for CinematicCameraVector {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        w.write_f32(self.velocity_x);
        w.write_f32(self.velocity_y);
        w.write_f32(self.velocity_z);
        w.write_bool(self.subject_track);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        let f_velocity_x = r.read_f32()?;
        let f_velocity_y = r.read_f32()?;
        let f_velocity_z = r.read_f32()?;
        let f_subject_track = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, x: f_x, y: f_y, z: f_z, velocity_x: f_velocity_x, velocity_y: f_velocity_y, velocity_z: f_velocity_z, subject_track: f_subject_track })
    }
}

impl Message for CinematicCameraVector {
    const OPCODE: u16 = 0x0214;
    const NAME: &'static str = "CinematicCameraVector";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0215 CinematicCameraSpline (S2C).
///
/// Spec: `spec/protocol/0x0215-CinematicCameraSpline.md` (status derived).
///
/// Client functions: read `FUN_140081790`; handler `FUN_1405cde80 (kinds 7 / 10)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCameraSpline {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// Spline2.tbl row id
    /// Wire: 32 bits.
    pub spline2_id: u32,
    /// Spline2 traversal / wrap mode (0..10)
    /// Wire: 32 bits.
    pub spline_mode: u32,
    /// speed multiplier (1.0 = authored duration)
    pub speed_scale: f32,
    /// 0 camera eye track (kind 7), 1 look-at subject track (kind 10)
    pub subject_track: bool,
    /// 1 drive camera rotation from spline node quaternions (eye track only)
    pub use_spline_orientation: bool,
}

impl Wire for CinematicCameraSpline {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.spline2_id as u64, 32);
        w.put(self.spline_mode as u64, 32);
        w.write_f32(self.speed_scale);
        w.write_bool(self.subject_track);
        w.write_bool(self.use_spline_orientation);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_spline2_id = r.read_bits(32)? as u32;
        let f_spline_mode = r.read_bits(32)? as u32;
        let f_speed_scale = r.read_f32()?;
        let f_subject_track = r.read_bool()?;
        let f_use_spline_orientation = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, spline2_id: f_spline2_id, spline_mode: f_spline_mode, speed_scale: f_speed_scale, subject_track: f_subject_track, use_spline_orientation: f_use_spline_orientation })
    }
}

impl Message for CinematicCameraSpline {
    const OPCODE: u16 = 0x0215;
    const NAME: &'static str = "CinematicCameraSpline";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0216 CinematicCameraTransition (S2C).
///
/// Spec: `spec/protocol/0x0216-CinematicMessage0216.md` (status derived).
///
/// Client functions: read `FUN_140081630`; handler `kind 0xB -> FUN_1405d3700 (reports the subject: 0x071D / 0x071F / 0x071E) -> FUN_1405d3870`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCameraTransition {
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// 0 cut to the staged tracks now, 1 blend over duration_ms, 2 / 3 through a black / white fade; other values do nothing
    /// Wire: 32 bits.
    pub transition_type: u32,
    /// Wire: 16 bits.
    pub duration_ms: u16,
    /// Wire: 16 bits.
    pub pre_end_ms: u16,
    /// Wire: 16 bits.
    pub fade_ms: u16,
}

impl Wire for CinematicCameraTransition {
    const MIN_BITS: usize = 32 + 32 + 16 + 16 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.transition_type as u64, 32);
        w.put(self.duration_ms as u64, 16);
        w.put(self.pre_end_ms as u64, 16);
        w.put(self.fade_ms as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_transition_type = r.read_bits(32)? as u32;
        let f_duration_ms = r.read_bits(16)? as u16;
        let f_pre_end_ms = r.read_bits(16)? as u16;
        let f_fade_ms = r.read_bits(16)? as u16;
        Ok(Self { delay_ms: f_delay_ms, transition_type: f_transition_type, duration_ms: f_duration_ms, pre_end_ms: f_pre_end_ms, fade_ms: f_fade_ms })
    }
}

impl Message for CinematicCameraTransition {
    const OPCODE: u16 = 0x0216;
    const NAME: &'static str = "CinematicCameraTransition";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0217 CinematicCameraUnit (S2C).
///
/// Spec: `spec/protocol/0x0217-CinematicMessage0217.md` (status derived).
///
/// Client functions: read `FUN_14007ea30`; handler `kinds 6 / 9 (track mode 1, the unit's position each frame)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCameraUnit {
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// a world unit or a cinematic actor the client knows
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 0 the eye track, 1 the subject track
    pub subject_track: bool,
}

impl Wire for CinematicCameraUnit {
    const MIN_BITS: usize = 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.subject_track);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_subject_track = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, unit_id: f_unit_id, subject_track: f_subject_track })
    }
}

impl Message for CinematicCameraUnit {
    const OPCODE: u16 = 0x0217;
    const NAME: &'static str = "CinematicCameraUnit";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0218 CinematicCamera (S2C).
///
/// Spec: `spec/protocol/0x0218-CinematicTransition.md` (status derived).
///
/// Client functions: read `FUN_140081580`; handler `world dispatcher case 0x1403ee8b0 (kind 3 create FUN_14062cd90 / kind 4 destroy FUN_14062cf20)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCamera {
    /// timeline time of the record
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// bit 0 create (kind 3; the client sends 0x0720 {2, bit 3}), clear destroy (kind 4); bit 2: after the exit transition send 0x0720 {4} and wait for 0x021F; bit 3 echoed in 0x0720 {2}
    /// Wire: 32 bits.
    pub flags: u32,
    /// stored on create (camera+0x2D4), used by the destroy: 0 fade in and free at once (0x0720 {3}), 1 blend back to the game camera, 2 / 3 through a black / white fade
    /// Wire: 32 bits.
    pub exit_type: u32,
    /// Wire: 16 bits.
    pub exit_duration_ms: u16,
    /// Wire: 16 bits.
    pub exit_pre_end_ms: u16,
    /// the letterbox fades out over it at the end of the exit
    /// Wire: 16 bits.
    pub exit_fade_ms: u16,
}

impl Wire for CinematicCamera {
    const MIN_BITS: usize = 32 + 32 + 32 + 16 + 16 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.flags as u64, 32);
        w.put(self.exit_type as u64, 32);
        w.put(self.exit_duration_ms as u64, 16);
        w.put(self.exit_pre_end_ms as u64, 16);
        w.put(self.exit_fade_ms as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(32)? as u32;
        let f_exit_type = r.read_bits(32)? as u32;
        let f_exit_duration_ms = r.read_bits(16)? as u16;
        let f_exit_pre_end_ms = r.read_bits(16)? as u16;
        let f_exit_fade_ms = r.read_bits(16)? as u16;
        Ok(Self { delay_ms: f_delay_ms, flags: f_flags, exit_type: f_exit_type, exit_duration_ms: f_exit_duration_ms, exit_pre_end_ms: f_exit_pre_end_ms, exit_fade_ms: f_exit_fade_ms })
    }
}

impl Message for CinematicCamera {
    const OPCODE: u16 = 0x0218;
    const NAME: &'static str = "CinematicCamera";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0219 CinematicWorldInput (S2C).
///
/// Spec: `spec/protocol/0x0219-CinematicMessage0219.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `FUN_1405cdc10 -> FUN_1405cd200 (cmd 0x13)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicWorldInput {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// 1 interactive world input allowed during scripted camera, 0 standard cinematic lock
    pub allow_input: bool,
}

impl Wire for CinematicWorldInput {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.write_bool(self.allow_input);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_allow_input = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, allow_input: f_allow_input })
    }
}

impl Message for CinematicWorldInput {
    const OPCODE: u16 = 0x0219;
    const NAME: &'static str = "CinematicWorldInput";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x021A CinematicFullScreenEffect (S2C).
///
/// Spec: `spec/protocol/0x021A-CinematicMessage021A.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1405cdd00 -> FUN_1405cd200 (cmd 0x0d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicFullScreenEffect {
    /// FullScreenEffect.tbl row id (precedes delay_ms on the wire)
    /// Wire: 32 bits.
    pub full_screen_effect_id: u32,
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
}

impl Wire for CinematicFullScreenEffect {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.full_screen_effect_id as u64, 32);
        w.put(self.delay_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_full_screen_effect_id = r.read_bits(32)? as u32;
        let f_delay_ms = r.read_bits(32)? as u32;
        Ok(Self { full_screen_effect_id: f_full_screen_effect_id, delay_ms: f_delay_ms })
    }
}

impl Message for CinematicFullScreenEffect {
    const OPCODE: u16 = 0x021A;
    const NAME: &'static str = "CinematicFullScreenEffect";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x021B CinematicClientMissile (S2C).
///
/// Spec: `spec/protocol/0x021B-CinematicMessage021B.md` (status derived).
///
/// Client functions: read `FUN_1400819b0`; handler `FUN_1405cdca0 -> FUN_1405cd200 (cmd 0x10)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicClientMissile {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// client missile instance handle
    /// Wire: 32 bits.
    pub instance_id: u32,
    /// source world or cinematic actor unit id
    /// Wire: 32 bits.
    pub source_unit_id: u32,
    /// target world or cinematic actor unit id
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// Spell4ClientMissile.tbl row id
    /// Wire: 32 bits.
    pub spell4_client_missile_id: u32,
}

impl Wire for CinematicClientMissile {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.instance_id as u64, 32);
        w.put(self.source_unit_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        w.put(self.spell4_client_missile_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_instance_id = r.read_bits(32)? as u32;
        let f_source_unit_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_spell4_client_missile_id = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, instance_id: f_instance_id, source_unit_id: f_source_unit_id, target_unit_id: f_target_unit_id, spell4_client_missile_id: f_spell4_client_missile_id })
    }
}

impl Message for CinematicClientMissile {
    const OPCODE: u16 = 0x021B;
    const NAME: &'static str = "CinematicClientMissile";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x021C CinematicVisualEffect (S2C).
///
/// Spec: `spec/protocol/0x021C-CinematicVisualEffect.md` (status derived).
///
/// Client functions: read `FUN_1400818e0`; handler `FUN_1405cdc40 -> FUN_1405cd200 (cmd 0x0b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicVisualEffect {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// client visual-effect instance handle (stopped by 0x0225)
    /// Wire: 32 bits.
    pub instance_id: u32,
    /// VisualEffect.tbl row id
    /// Wire: 17 bits.
    pub visual_effect_id: u32,
    /// target world or cinematic actor unit id; 0 spawns at (x, y, z)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// world X when unit_id == 0
    pub x: f32,
    /// world Y when unit_id == 0
    pub y: f32,
    /// world Z when unit_id == 0
    pub z: f32,
    /// 1 destroy when scripted camera ends even if timeline continues
    pub remove_on_camera_end: bool,
}

impl Wire for CinematicVisualEffect {
    const MIN_BITS: usize = 32 + 32 + 17 + 32 + 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.instance_id as u64, 32);
        w.write_uint(self.visual_effect_id as u64, 17, "CinematicVisualEffect.visual_effect_id")?;
        w.put(self.unit_id as u64, 32);
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        w.write_bool(self.remove_on_camera_end);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_instance_id = r.read_bits(32)? as u32;
        let f_visual_effect_id = r.read_bits(17)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        let f_remove_on_camera_end = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, instance_id: f_instance_id, visual_effect_id: f_visual_effect_id, unit_id: f_unit_id, x: f_x, y: f_y, z: f_z, remove_on_camera_end: f_remove_on_camera_end })
    }
}

impl Message for CinematicVisualEffect {
    const OPCODE: u16 = 0x021C;
    const NAME: &'static str = "CinematicVisualEffect";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x021D CinematicActorDestroy (S2C).
///
/// Spec: `spec/protocol/0x021D-CinematicMessage021D.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1405ccd20 -> FUN_1405cd200 (cmd 0x09)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicActorDestroy {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// client cinematic actor unit id (0x40000000 | slot)
    /// Wire: 32 bits.
    pub actor_unit_id: u32,
}

impl Wire for CinematicActorDestroy {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.actor_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_actor_unit_id = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, actor_unit_id: f_actor_unit_id })
    }
}

impl Message for CinematicActorDestroy {
    const OPCODE: u16 = 0x021D;
    const NAME: &'static str = "CinematicActorDestroy";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x021E CinematicActorDetach (S2C).
///
/// Spec: `spec/protocol/0x021E-CinematicMessage021E.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1405ccdd0 -> FUN_1405cd200 (cmd 0x16)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicActorDetach {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// client cinematic actor unit id (0x40000000 | slot)
    /// Wire: 32 bits.
    pub actor_unit_id: u32,
}

impl Wire for CinematicActorDetach {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.actor_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_actor_unit_id = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, actor_unit_id: f_actor_unit_id })
    }
}

impl Message for CinematicActorDetach {
    const OPCODE: u16 = 0x021E;
    const NAME: &'static str = "CinematicActorDetach";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x021F CinematicExitRelease (S2C).
///
/// Spec: `spec/protocol/0x021F-CinematicMessage021F.md` (status derived).
///
/// Client functions: read `FUN_14007b1d0`; handler `world dispatcher case 0x1403eeb07 -> FUN_1405ce360`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicExitRelease {
    /// unread byte
    /// Wire: 8 bits.
    pub reserved: u8,
}

impl Wire for CinematicExitRelease {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.reserved as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reserved = r.read_bits(8)? as u8;
        Ok(Self { reserved: f_reserved })
    }
}

impl Message for CinematicExitRelease {
    const OPCODE: u16 = 0x021F;
    const NAME: &'static str = "CinematicExitRelease";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0220 CinematicActorVisibility (S2C).
///
/// Spec: `spec/protocol/0x0220-CinematicActorVisibility.md` (status derived).
///
/// Client functions: read `FUN_140081c90`; handler `FUN_1405cdbd0 -> FUN_1405cd200 (cmd 0x15)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicActorVisibility {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// target world or cinematic actor unit id; 0 toggles global player/creature visibility
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 1 hide (opacity 0.0), 0 show (opacity 1.0)
    pub hide: bool,
    /// when unit_id == 0: 1 player units, 0 non-player world units
    pub players_only: bool,
}

impl Wire for CinematicActorVisibility {
    const MIN_BITS: usize = 32 + 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.hide);
        w.write_bool(self.players_only);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_hide = r.read_bool()?;
        let f_players_only = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, unit_id: f_unit_id, hide: f_hide, players_only: f_players_only })
    }
}

impl Message for CinematicActorVisibility {
    const OPCODE: u16 = 0x0220;
    const NAME: &'static str = "CinematicActorVisibility";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0221 CinematicGameCameraAngles (S2C).
///
/// Spec: `spec/protocol/0x0221-CinematicMessage0221.md` (status derived).
///
/// Client functions: read `FUN_140081df0`; handler `FUN_1405cdb90 -> FUN_1405cd200 (cmd 0x14)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicGameCameraAngles {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// gameplay camera yaw in radians (wire yaw)
    pub yaw_rad: f32,
    /// gameplay camera pitch in radians
    pub pitch_rad: f32,
}

impl Wire for CinematicGameCameraAngles {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.write_f32(self.yaw_rad);
        w.write_f32(self.pitch_rad);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_yaw_rad = r.read_f32()?;
        let f_pitch_rad = r.read_f32()?;
        Ok(Self { delay_ms: f_delay_ms, yaw_rad: f_yaw_rad, pitch_rad: f_pitch_rad })
    }
}

impl Message for CinematicGameCameraAngles {
    const OPCODE: u16 = 0x0221;
    const NAME: &'static str = "CinematicGameCameraAngles";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0222 CinematicHold (S2C).
///
/// Spec: `spec/protocol/0x0222-CinematicMessage0222.md` (status derived).
///
/// Client functions: read `FUN_140081490`; handler `FUN_1405cdaf0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicHold {
    /// pre-start cover style: 2 black fade, 3 white fade, other = hold without colour cover
    /// Wire: 32 bits.
    pub fade_type: u32,
    /// ms to fade screen into cover
    /// Wire: 16 bits.
    pub fade_out_ms: u16,
    /// additional hold ms after reaching full cover before 0x0210 starts
    /// Wire: 16 bits.
    pub hold_ms: u16,
    /// ms to fade screen cover out once playback begins
    /// Wire: 16 bits.
    pub fade_in_ms: u16,
}

impl Wire for CinematicHold {
    const MIN_BITS: usize = 32 + 16 + 16 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.fade_type as u64, 32);
        w.put(self.fade_out_ms as u64, 16);
        w.put(self.hold_ms as u64, 16);
        w.put(self.fade_in_ms as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_fade_type = r.read_bits(32)? as u32;
        let f_fade_out_ms = r.read_bits(16)? as u16;
        let f_hold_ms = r.read_bits(16)? as u16;
        let f_fade_in_ms = r.read_bits(16)? as u16;
        Ok(Self { fade_type: f_fade_type, fade_out_ms: f_fade_out_ms, hold_ms: f_hold_ms, fade_in_ms: f_fade_in_ms })
    }
}

impl Message for CinematicHold {
    const OPCODE: u16 = 0x0222;
    const NAME: &'static str = "CinematicHold";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0223 CinematicFullScreenEffectEnd (S2C).
///
/// Spec: `spec/protocol/0x0223-CinematicMessage0223.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1405cdd30 -> FUN_1405cd200 (cmd 0x0e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicFullScreenEffectEnd {
    /// FullScreenEffect.tbl row id to stop (precedes delay_ms on the wire)
    /// Wire: 32 bits.
    pub full_screen_effect_id: u32,
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
}

impl Wire for CinematicFullScreenEffectEnd {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.full_screen_effect_id as u64, 32);
        w.put(self.delay_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_full_screen_effect_id = r.read_bits(32)? as u32;
        let f_delay_ms = r.read_bits(32)? as u32;
        Ok(Self { full_screen_effect_id: f_full_screen_effect_id, delay_ms: f_delay_ms })
    }
}

impl Message for CinematicFullScreenEffectEnd {
    const OPCODE: u16 = 0x0223;
    const NAME: &'static str = "CinematicFullScreenEffectEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0224 CinematicClientMissileEnd (S2C).
///
/// Spec: `spec/protocol/0x0224-CinematicMessage0224.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1405cdce0 -> FUN_1405cd200 (cmd 0x12)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicClientMissileEnd {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// client missile instance handle from 0x021B
    /// Wire: 32 bits.
    pub instance_id: u32,
}

impl Wire for CinematicClientMissileEnd {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.instance_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_instance_id = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, instance_id: f_instance_id })
    }
}

impl Message for CinematicClientMissileEnd {
    const OPCODE: u16 = 0x0224;
    const NAME: &'static str = "CinematicClientMissileEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0225 CinematicVisualEffectEnd (S2C).
///
/// Spec: `spec/protocol/0x0225-CinematicVisualEffectEnd.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1405cdc80 -> FUN_1405cd200 (cmd 0x11)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicVisualEffectEnd {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// client visual-effect instance handle from 0x021C
    /// Wire: 32 bits.
    pub instance_id: u32,
}

impl Wire for CinematicVisualEffectEnd {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.instance_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_instance_id = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, instance_id: f_instance_id })
    }
}

impl Message for CinematicVisualEffectEnd {
    const OPCODE: u16 = 0x0225;
    const NAME: &'static str = "CinematicVisualEffectEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0226 CinematicTimelineOffset (S2C).
///
/// Spec: `spec/protocol/0x0226-CinematicMessage0226.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1405cdb40 -> FUN_1405cd200 (cmd 0x17)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicTimelineOffset {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
}

impl Wire for CinematicTimelineOffset {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms })
    }
}

impl Message for CinematicTimelineOffset {
    const OPCODE: u16 = 0x0226;
    const NAME: &'static str = "CinematicTimelineOffset";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0227 CinematicScene (S2C).
///
/// Spec: `spec/protocol/0x0227-CinematicScene.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1405cdba0 -> FUN_1405cd200 (cmd 0x18)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicScene {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// low 18 bits enable (1) or disable (0) render passes during scripted camera
    /// Wire: 32 bits.
    pub render_enable_mask: u32,
}

impl Wire for CinematicScene {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.render_enable_mask as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_render_enable_mask = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, render_enable_mask: f_render_enable_mask })
    }
}

impl Message for CinematicScene {
    const OPCODE: u16 = 0x0227;
    const NAME: &'static str = "CinematicScene";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0228 CinematicActor (S2C).
///
/// Spec: `spec/protocol/0x0228-CinematicActor.md` (status derived).
///
/// Client functions: read `FUN_140081a50`; handler `FUN_1405ccc70 -> FUN_1405cd200 (cmd 0x08) -> FUN_1405caaa0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicActor {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// bit 0 clone local player (1) vs Creature2 (0), bit 1/2 model flags, bit 3 unsheathe weapons
    /// Wire: 16 bits.
    pub actor_flags: u16,
    /// signed offset negated into unit+0xcd8 vertical offset
    /// Wire: 16 bits (signed).
    pub height_offset: i16,
    /// client cinematic actor unit id (0x40000000 | slot)
    /// Wire: 32 bits.
    pub actor_unit_id: u32,
    /// Creature2.tbl row id when (actor_flags & 1) == 0
    /// Wire: 32 bits.
    pub creature2_id: u32,
    /// SetMode value: 0 ground, 1 swim, 2 hover, 3 airborne (skips terrain snap)
    /// Wire: 32 bits.
    pub actor_mode: u32,
    /// world X spawn position
    pub x: f32,
    /// world Y spawn position
    pub y: f32,
    /// world Z spawn position
    pub z: f32,
    /// optional 64-bit world static-prop guid
    /// Wire: 64 bits.
    pub world_prop_guid: u64,
    /// optional 32-bit world static-prop id
    /// Wire: 32 bits.
    pub world_prop_id: u32,
}

impl Wire for CinematicActor {
    const MIN_BITS: usize = 32 + 16 + 16 + 32 + 32 + 32 + 32 + 32 + 32 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.actor_flags as u64, 16);
        w.write_int(self.height_offset as i64, 16, "CinematicActor.height_offset")?;
        w.put(self.actor_unit_id as u64, 32);
        w.put(self.creature2_id as u64, 32);
        w.put(self.actor_mode as u64, 32);
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        w.put(self.world_prop_guid as u64, 64);
        w.put(self.world_prop_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_actor_flags = r.read_bits(16)? as u16;
        let f_height_offset = r.read_int(16)? as i16;
        let f_actor_unit_id = r.read_bits(32)? as u32;
        let f_creature2_id = r.read_bits(32)? as u32;
        let f_actor_mode = r.read_bits(32)? as u32;
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        let f_world_prop_guid = r.read_bits(64)? as u64;
        let f_world_prop_id = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, actor_flags: f_actor_flags, height_offset: f_height_offset, actor_unit_id: f_actor_unit_id, creature2_id: f_creature2_id, actor_mode: f_actor_mode, x: f_x, y: f_y, z: f_z, world_prop_guid: f_world_prop_guid, world_prop_id: f_world_prop_id })
    }
}

impl Message for CinematicActor {
    const OPCODE: u16 = 0x0228;
    const NAME: &'static str = "CinematicActor";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0229 CinematicStoryPanelHide (S2C).
///
/// Spec: `spec/protocol/0x0229-CinematicMessage0229.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1405cdb20 -> FUN_1405cd200 (cmd 0x02)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicStoryPanelHide {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
}

impl Wire for CinematicStoryPanelHide {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms })
    }
}

impl Message for CinematicStoryPanelHide {
    const OPCODE: u16 = 0x0229;
    const NAME: &'static str = "CinematicStoryPanelHide";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x022A CinematicText (S2C).
///
/// Spec: `spec/protocol/0x022A-CinematicText.md` (status derived).
///
/// Client functions: read `FUN_140081d80`; handler `FUN_1405ce0e0 (kind 0x1E, and a kind-0x22 sound record 1000 ms earlier when the row has a voice)`; executor `FUN_1405cecb0 (the Subtitle form; the row's voice through D+0x70)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicText {
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// LocalizedText row shown as the subtitle (and its soundEventId played); 0 removes the subtitle
    /// Wire: 21 bits.
    pub text_id: u32,
    /// stored at world+0x7498: spec 0x022A reads it as drawing the subtitle even with the subtitle option off (wire-verified: effect not read)
    pub force: bool,
}

impl Wire for CinematicText {
    const MIN_BITS: usize = 32 + 21 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.write_uint(self.text_id as u64, 21, "CinematicText.text_id")?;
        w.write_bool(self.force);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_text_id = r.read_bits(21)? as u32;
        let f_force = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, text_id: f_text_id, force: f_force })
    }
}

impl Message for CinematicText {
    const OPCODE: u16 = 0x022A;
    const NAME: &'static str = "CinematicText";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x022B CinematicAmbientEffects (S2C).
///
/// Spec: `spec/protocol/0x022B-CinematicMessage022B.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `FUN_1405cdbf0 -> FUN_1405cd200 (cmd 0x19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicAmbientEffects {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// 1 allow unit m3 ambient sound/attachment callbacks, 0 suppress
    pub allow_ambient_effects: bool,
}

impl Wire for CinematicAmbientEffects {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.write_bool(self.allow_ambient_effects);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_allow_ambient_effects = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, allow_ambient_effects: f_allow_ambient_effects })
    }
}

impl Message for CinematicAmbientEffects {
    const OPCODE: u16 = 0x022B;
    const NAME: &'static str = "CinematicAmbientEffects";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x022C CinematicImmediateAngles (S2C).
///
/// Spec: `spec/protocol/0x022C-CinematicMessage022C.md` (status derived).
///
/// Client functions: read `FUN_140081e50`; handler `world dispatcher case 0x1403eebdc -> FUN_14062d0f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicImmediateAngles {
    /// 1 apply yaw_rad and pitch_rad immediately to gameplay camera
    pub apply_angles: bool,
    /// gameplay camera yaw in radians
    pub yaw_rad: f32,
    /// gameplay camera pitch in radians
    pub pitch_rad: f32,
}

impl Wire for CinematicImmediateAngles {
    const MIN_BITS: usize = 1 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.apply_angles);
        w.write_f32(self.yaw_rad);
        w.write_f32(self.pitch_rad);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_apply_angles = r.read_bool()?;
        let f_yaw_rad = r.read_f32()?;
        let f_pitch_rad = r.read_f32()?;
        Ok(Self { apply_angles: f_apply_angles, yaw_rad: f_yaw_rad, pitch_rad: f_pitch_rad })
    }
}

impl Message for CinematicImmediateAngles {
    const OPCODE: u16 = 0x022C;
    const NAME: &'static str = "CinematicImmediateAngles";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x022D CinematicEndNow (S2C).
///
/// Spec: `spec/protocol/0x022D-CinematicMessage022D.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `world dispatcher case 0x1403eec00 -> FUN_1405ce1b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicEndNow {
}

impl Wire for CinematicEndNow {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for CinematicEndNow {
    const OPCODE: u16 = 0x022D;
    const NAME: &'static str = "CinematicEndNow";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x022E CinematicLetterbox (S2C).
///
/// Spec: `spec/protocol/0x022E-CinematicMessage022E.md` (status derived).
///
/// Client functions: read `FUN_140081510`; handler `kind 1 FUN_1405ce730 (the same state as GameLib.UIStartCinematics / UIExitCinematics)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicLetterbox {
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// 1 the bars in (world+0x7450), 0 out
    pub on: bool,
    /// 1 slide over world+0x747C ms, 0 snap
    pub animate: bool,
}

impl Wire for CinematicLetterbox {
    const MIN_BITS: usize = 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.write_bool(self.on);
        w.write_bool(self.animate);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_on = r.read_bool()?;
        let f_animate = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, on: f_on, animate: f_animate })
    }
}

impl Message for CinematicLetterbox {
    const OPCODE: u16 = 0x022E;
    const NAME: &'static str = "CinematicLetterbox";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x022F CinematicActorSpline (S2C).
///
/// Spec: `spec/protocol/0x022F-CinematicMessage022F.md` (status derived).
///
/// Client functions: read `FUN_140081bd0`; handler `FUN_1405cce00 -> FUN_1405cd200 (cmd 0x0c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicActorSpline {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// target world or cinematic actor unit id
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Spline2.tbl row id
    /// Wire: 32 bits.
    pub spline2_id: u32,
    /// -1.0 uses authored Spline2Node.frameTime timing; > 0.0 overrides speed in m/s
    pub speed: f32,
    /// Spline2 playback mode (0 one-shot, 1 ping-pong, 2 loop)
    /// Wire: 32 bits.
    pub spline_mode: u32,
    /// 1 SetRotationSpline along tangent, 0 SetRotationDefaults
    pub align_to_tangent: bool,
    /// SetStateDefault flag
    pub state_default_flag: bool,
}

impl Wire for CinematicActorSpline {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.put(self.spline2_id as u64, 32);
        w.write_f32(self.speed);
        w.put(self.spline_mode as u64, 32);
        w.write_bool(self.align_to_tangent);
        w.write_bool(self.state_default_flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_spline2_id = r.read_bits(32)? as u32;
        let f_speed = r.read_f32()?;
        let f_spline_mode = r.read_bits(32)? as u32;
        let f_align_to_tangent = r.read_bool()?;
        let f_state_default_flag = r.read_bool()?;
        Ok(Self { delay_ms: f_delay_ms, unit_id: f_unit_id, spline2_id: f_spline2_id, speed: f_speed, spline_mode: f_spline_mode, align_to_tangent: f_align_to_tangent, state_default_flag: f_state_default_flag })
    }
}

impl Message for CinematicActorSpline {
    const OPCODE: u16 = 0x022F;
    const NAME: &'static str = "CinematicActorSpline";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0230 CinematicActorAngle (S2C).
///
/// Spec: `spec/protocol/0x0230-CinematicMessage0230.md` (status derived).
///
/// Client functions: read `FUN_140081b60`; handler `FUN_1405cce60 -> FUN_1405cd200 (cmd 0x03)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicActorAngle {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// target world or cinematic actor unit id
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// target unit wire yaw in radians
    pub yaw_rad: f32,
}

impl Wire for CinematicActorAngle {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.write_f32(self.yaw_rad);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_yaw_rad = r.read_f32()?;
        Ok(Self { delay_ms: f_delay_ms, unit_id: f_unit_id, yaw_rad: f_yaw_rad })
    }
}

impl Message for CinematicActorAngle {
    const OPCODE: u16 = 0x0230;
    const NAME: &'static str = "CinematicActorAngle";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0231 CinematicActorMode (S2C).
///
/// Spec: `spec/protocol/0x0231-CinematicMessage0231.md` (status derived).
///
/// Client functions: read `FUN_140080bf0`; handler `FUN_1405ccea0 -> FUN_1405cd200 (cmd 0x1a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicActorMode {
    /// timeline timestamp in ms
    /// Wire: 32 bits.
    pub delay_ms: u32,
    /// target world or cinematic actor unit id
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// SetMode value: 0 ground, 1 swim, 2 hover, 3 airborne
    /// Wire: 32 bits.
    pub unit_mode: u32,
}

impl Wire for CinematicActorMode {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.delay_ms as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.put(self.unit_mode as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_delay_ms = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unit_mode = r.read_bits(32)? as u32;
        Ok(Self { delay_ms: f_delay_ms, unit_id: f_unit_id, unit_mode: f_unit_mode })
    }
}

impl Message for CinematicActorMode {
    const OPCODE: u16 = 0x0231;
    const NAME: &'static str = "CinematicActorMode";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0232 CinematicBegin (S2C).
///
/// Spec: `spec/protocol/0x0232-CinematicNotify.md` (status derived).
///
/// Client functions: read `FUN_140081410`; handler `FUN_1405cd990`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicBegin {
    /// bit 0: begin (store the fields, empty the timeline, reset the scripted camera); clear: queue the end sequence at duration_ms. Bit 2 (with bit 0): accept at once (the client sends 0x0720 {0, 0}); clear: the Cinematics addon's Play / Cancel prompt. Other bits not read by the handler
    /// Wire: 16 bits.
    pub flags: u16,
    /// D+0x0C, read by the Escape handler FUN_1404d8a90 while the timeline runs: 0 Escape does nothing, 1 Escape destroys the scripted camera, 2 Escape runs the end sequence (0x0720 {1, 0})
    /// Wire: 16 bits.
    pub skip_mode: u16,
    /// begin: the end sequence runs this long after the timeline starts (0 = no automatic end); flags bit 0 clear: the end record's delay
    /// Wire: 32 bits.
    pub duration_ms: u32,
    /// Cinematic.tbl row (D+0x14): only picks the player double's model from CinematicRace (FUN_140466ec0); 0 = none
    /// Wire: 14 bits.
    pub cinematic_id: u16,
}

impl Wire for CinematicBegin {
    const MIN_BITS: usize = 16 + 16 + 32 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.flags as u64, 16);
        w.put(self.skip_mode as u64, 16);
        w.put(self.duration_ms as u64, 32);
        w.write_uint(self.cinematic_id as u64, 14, "CinematicBegin.cinematic_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_flags = r.read_bits(16)? as u16;
        let f_skip_mode = r.read_bits(16)? as u16;
        let f_duration_ms = r.read_bits(32)? as u32;
        let f_cinematic_id = r.read_bits(14)? as u16;
        Ok(Self { flags: f_flags, skip_mode: f_skip_mode, duration_ms: f_duration_ms, cinematic_id: f_cinematic_id })
    }
}

impl Message for CinematicBegin {
    const OPCODE: u16 = 0x0232;
    const NAME: &'static str = "CinematicBegin";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0233 ClaimPendingItemGroup (C2S).
///
/// Spec: `spec/protocol/0x0233-ClaimPendingItemGroup.md` (status derived).
///
/// Client functions: write `FUN_14007ae80 (one wstring)`; sender `FUN_1400161d0 (selector 19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClaimPendingItemGroup {
    pub group_id: WString,
}

impl Wire for ClaimPendingItemGroup {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.group_id, "ClaimPendingItemGroup.group_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_wstring("ClaimPendingItemGroup.group_id")?;
        Ok(Self { group_id: f_group_id })
    }
}

impl Message for ClaimPendingItemGroup {
    const OPCODE: u16 = 0x0233;
    const NAME: &'static str = "ClaimPendingItemGroup";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0237 InteractionClose (S2C).
///
/// Spec: `spec/protocol/0x0237-InteractionClose.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `inline in the world dispatcher case 0x1403ed77d, calls FUN_1403a71f0(world, 0, 0x65, 0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InteractionClose {
    /// must equal the unit of the open interaction (world+0x6640); any other value is ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for InteractionClose {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id })
    }
}

impl Message for InteractionClose {
    const OPCODE: u16 = 0x0237;
    const NAME: &'static str = "InteractionClose";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0241 PregameKeepAlive (C2S).
///
/// Spec: `spec/protocol/0x0241-PregameKeepAlive.md` (status derived).
///
/// Client functions: write `FUN_140001ba0 (writes nothing)`; size `FUN_140001b70`; sender `FUN_140047e50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PregameKeepAlive {
}

impl Wire for PregameKeepAlive {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for PregameKeepAlive {
    const OPCODE: u16 = 0x0241;
    const NAME: &'static str = "PregameKeepAlive";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0244 EncryptedEnvelope (C2S).
///
/// Spec: `spec/protocol/0x0244-EncryptedEnvelope.md` (status verified).
///
/// Client functions: write `FUN_140079f30`; size `FUN_140079ef0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EncryptedEnvelope {
    /// the inner message's complete frame (u32 size, u16 id, payload), copied with the aligned raw writer FUN_1403365e0; n = the inner frame's own size field. Before wrapping, the sender encrypts bytes 4..n-1 in place with the connection cipher (connection+0x10, vtable +0x10)
    pub frame: InnerFrame,
}

impl Wire for EncryptedEnvelope {
    const MIN_BITS: usize = 48;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.align();
        self.frame.encode(w, "EncryptedEnvelope.frame")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        r.align();
        let f_frame = InnerFrame::decode(r)?;
        Ok(Self { frame: f_frame })
    }
}

impl Message for EncryptedEnvelope {
    const OPCODE: u16 = 0x0244;
    const NAME: &'static str = "EncryptedEnvelope";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0247 CombatLog (S2C).
///
/// Spec: `spec/protocol/0x0247-CombatLog.md` (status derived).
///
/// Client functions: read `FUN_14009fac0 (tag, then body reader from the table at 0x140c1e870, 36 entries)`; dispatch_case `0x1403ee510`; handler `FUN_1403c3190 (switch on the tag; one emitter per tag, FUN_14060b510 .. FUN_140610e70)`; filters `FUN_1403c2ee0 (client option gate), FUN_14060b170 (is a player involved)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatLog {
    /// the body struct selected by `type` in the table below: the reader calls `table[type]` (0x140c1e870) with the destination message+8
    pub body: CombatLogBody,
}

impl Wire for CombatLog {
    const MIN_BITS: usize = 6 + CombatLogBody::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.body.tag() as u64, 6);
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_type = r.read_bits(6)?;
        let f_body = CombatLogBody::decode_body(t_type, r, "CombatLog.body")?;
        Ok(Self { body: f_body })
    }
}

impl Message for CombatLog {
    const OPCODE: u16 = 0x0247;
    const NAME: &'static str = "CombatLog";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0255 CostumeSaveRequest (C2S).
///
/// Spec: `spec/protocol/0x0255-CostumeSaveRequest.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeSaveRequest {
    /// Wire: 32 bits (signed).
    pub costume_index: i32,
    /// Wire: 2 bits.
    pub costume_scope: u8,
    /// Wire: 64 bits.
    pub costume_guid_or_owner: u64,
    pub slots: [CostumeSlotEntry; 7],
    /// Wire: 32 bits.
    pub slot_visibility_mask: u32,
    pub use_service_tokens: bool,
}

impl Wire for CostumeSaveRequest {
    const MIN_BITS: usize = 32 + 2 + 64 + 7 * (<CostumeSlotEntry as Wire>::MIN_BITS) + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_int(self.costume_index as i64, 32, "CostumeSaveRequest.costume_index")?;
        w.write_uint(self.costume_scope as u64, 2, "CostumeSaveRequest.costume_scope")?;
        w.put(self.costume_guid_or_owner as u64, 64);
        for e in self.slots.iter() {
            (*e).encode(w)?;
        }
        w.put(self.slot_visibility_mask as u64, 32);
        w.write_bool(self.use_service_tokens);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_costume_index = r.read_int(32)? as i32;
        let f_costume_scope = r.read_bits(2)? as u8;
        let f_costume_guid_or_owner = r.read_bits(64)? as u64;
        let f_slots = [CostumeSlotEntry::decode(r)?, CostumeSlotEntry::decode(r)?, CostumeSlotEntry::decode(r)?, CostumeSlotEntry::decode(r)?, CostumeSlotEntry::decode(r)?, CostumeSlotEntry::decode(r)?, CostumeSlotEntry::decode(r)?];
        let f_slot_visibility_mask = r.read_bits(32)? as u32;
        let f_use_service_tokens = r.read_bool()?;
        Ok(Self { costume_index: f_costume_index, costume_scope: f_costume_scope, costume_guid_or_owner: f_costume_guid_or_owner, slots: f_slots, slot_visibility_mask: f_slot_visibility_mask, use_service_tokens: f_use_service_tokens })
    }
}

impl Message for CostumeSaveRequest {
    const OPCODE: u16 = 0x0255;
    const NAME: &'static str = "CostumeSaveRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0256 SetActiveCostumeIndex (C2S).
///
/// Spec: `spec/protocol/0x0256-SetActiveCostumeIndex.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetActiveCostumeIndex {
    /// Wire: 32 bits (signed).
    pub costume_index: i32,
}

impl Wire for SetActiveCostumeIndex {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_int(self.costume_index as i64, 32, "SetActiveCostumeIndex.costume_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_costume_index = r.read_int(32)? as i32;
        Ok(Self { costume_index: f_costume_index })
    }
}

impl Message for SetActiveCostumeIndex {
    const OPCODE: u16 = 0x0256;
    const NAME: &'static str = "SetActiveCostumeIndex";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0257 CostumeSaveResult (S2C).
///
/// Spec: `spec/protocol/0x0257-CostumeSaveResult.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeSaveResult {
    /// Wire: 32 bits (signed).
    pub costume_index: i32,
    /// Wire: 2 bits.
    pub costume_scope: u8,
    /// Wire: 4 bits.
    pub result: u8,
}

impl Wire for CostumeSaveResult {
    const MIN_BITS: usize = 32 + 2 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_int(self.costume_index as i64, 32, "CostumeSaveResult.costume_index")?;
        w.write_uint(self.costume_scope as u64, 2, "CostumeSaveResult.costume_scope")?;
        w.write_uint(self.result as u64, 4, "CostumeSaveResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_costume_index = r.read_int(32)? as i32;
        let f_costume_scope = r.read_bits(2)? as u8;
        let f_result = r.read_bits(4)? as u8;
        Ok(Self { costume_index: f_costume_index, costume_scope: f_costume_scope, result: f_result })
    }
}

impl Message for CostumeSaveResult {
    const OPCODE: u16 = 0x0257;
    const NAME: &'static str = "CostumeSaveResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0259 CostumeItemUnlockSingleResult (S2C).
///
/// Spec: `spec/protocol/0x0259-CostumeItemUnlockSingleResult.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeItemUnlockSingleResult {
    /// Wire: 18 bits.
    pub item_id: u32,
    /// Wire: 32 bits.
    pub result: u32,
}

impl Wire for CostumeItemUnlockSingleResult {
    const MIN_BITS: usize = 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "CostumeItemUnlockSingleResult.item_id")?;
        w.put(self.result as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        let f_result = r.read_bits(32)? as u32;
        Ok(Self { item_id: f_item_id, result: f_result })
    }
}

impl Message for CostumeItemUnlockSingleResult {
    const OPCODE: u16 = 0x0259;
    const NAME: &'static str = "CostumeItemUnlockSingleResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x025A CostumeUnlockedItemsSnapshot (S2C).
///
/// Spec: `spec/protocol/0x025A-CostumeUnlockedItemsSnapshot.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeUnlockedItemsSnapshot {
    pub item_ids: Vec<u32>,
}

impl Wire for CostumeUnlockedItemsSnapshot {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.item_ids.len();
        w.write_count(n_count, 32, "CostumeUnlockedItemsSnapshot.count")?;
        for e in self.item_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, 32, "CostumeUnlockedItemsSnapshot.count")?;
        let mut f_item_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_item_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { item_ids: f_item_ids })
    }
}

impl Message for CostumeUnlockedItemsSnapshot {
    const OPCODE: u16 = 0x025A;
    const NAME: &'static str = "CostumeUnlockedItemsSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x025B CharacterCreate (C2S).
///
/// Spec: `spec/protocol/0x025B-CharacterCreate.md` (status derived).
///
/// Client functions: write `FUN_14007eb30`; sender `FUN_140023e90 (CharacterScreenLib.CreateCharacter), inside 0x0244{0x025C{...}}`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterCreate {
    /// DAT_140c66da8+0xe0; the CharacterCreation row chosen in the UI (CharacterScreenLib.GetCharacterCreationIdsByValues) is the candidate; not confirmed
    /// Wire: 32 bits.
    pub creation_id: u32,
    /// DAT_140c66da8+0xc8
    pub name: WString,
    /// Lua argument 4 of CreateCharacter (PreGameLib.CodeEnumPlayerPathType)
    /// Wire: 3 bits.
    pub path: u8,
    /// raw u32 array; the pairs (node+0x20, node+0x24) of the customization list
    pub custom_labels: Vec<u32>,
    /// raw u32 array
    pub custom_values: Vec<u32>,
    /// raw 32-bit array (bone sliders)
    pub bones: Vec<u32>,
}

impl Wire for CharacterCreate {
    const MIN_BITS: usize = 32 + 8 + 3 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.creation_id as u64, 32);
        w.write_wstring(&self.name, "CharacterCreate.name")?;
        w.write_uint(self.path as u64, 3, "CharacterCreate.path")?;
        let n_custom_count = self.custom_labels.len();
        if self.custom_values.len() != n_custom_count { return Err(EncodeError::CountMismatch { field: "CharacterCreate.custom_count", a: n_custom_count, b: self.custom_values.len() }); }
        w.write_count(n_custom_count, 32, "CharacterCreate.custom_count")?;
        for e in self.custom_labels.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.custom_values.iter() {
            w.put(*e as u64, 32);
        }
        let n_bone_count = self.bones.len();
        w.write_count(n_bone_count, 32, "CharacterCreate.bone_count")?;
        for e in self.bones.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creation_id = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("CharacterCreate.name")?;
        let f_path = r.read_bits(3)? as u8;
        let n_custom_count = r.read_count(32, (32) + (32), "CharacterCreate.custom_count")?;
        let mut f_custom_labels = Vec::with_capacity(n_custom_count);
        for _ in 0..n_custom_count { f_custom_labels.push(r.read_bits(32)? as u32); }
        let mut f_custom_values = Vec::with_capacity(n_custom_count);
        for _ in 0..n_custom_count { f_custom_values.push(r.read_bits(32)? as u32); }
        let n_bone_count = r.read_count(32, 32, "CharacterCreate.bone_count")?;
        let mut f_bones = Vec::with_capacity(n_bone_count);
        for _ in 0..n_bone_count { f_bones.push(r.read_bits(32)? as u32); }
        Ok(Self { creation_id: f_creation_id, name: f_name, path: f_path, custom_labels: f_custom_labels, custom_values: f_custom_values, bones: f_bones })
    }
}

impl Message for CharacterCreate {
    const OPCODE: u16 = 0x025B;
    const NAME: &'static str = "CharacterCreate";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x025C PlainEnvelope (C2S).
///
/// Spec: `spec/protocol/0x025C-PlainEnvelope.md` (status derived).
///
/// Client functions: write `FUN_140079f30 (same writer as 0x0244)`; sender `FUN_140023e90 (CreateCharacter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlainEnvelope {
    /// inner frame verbatim (0x025B in the only use found)
    pub frame: InnerFrame,
}

impl Wire for PlainEnvelope {
    const MIN_BITS: usize = 48;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.align();
        self.frame.encode(w, "PlainEnvelope.frame")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        r.align();
        let f_frame = InnerFrame::decode(r)?;
        Ok(Self { frame: f_frame })
    }
}

impl Message for PlainEnvelope {
    const OPCODE: u16 = 0x025C;
    const NAME: &'static str = "PlainEnvelope";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x025E CharacterInitialize (S2C).
///
/// Spec: `spec/protocol/0x025E-CharacterInitialize.md` (status derived).
///
/// Client functions: read `FUN_14008cee0`; handler `FUN_1403b5f80 (world dispatch case 0x1403ec91d); emits CharacterCreated at 0x1403b6738`.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterInitialize {
    /// the item list (spec): ItemRecord + the 6-bit reason, as 0x0111; FUN_1403b77d0 runs per record (location 4 entries are abilities: AbilityBookChange)
    pub items: Vec<CharacterInitializeItem>,
    /// 15 currency totals, ids 1..15 (spec; 960 bits, read as raw bytes by FUN_140337160, unaligned)
    pub currency_totals: [u64; 15],
    /// Wire: 64 bits.
    pub unknown_88: u64,
    /// five independent 32-bit values
    pub unknown_90_to_a0: [u32; 5],
    /// Wire: 3 bits.
    pub unknown_a4: u8,
    /// interpreted as signed by the handler
    /// Wire: 16 bits (signed).
    pub unknown_a6: i16,
    /// Wire: 32 bits.
    pub unknown_a8: u32,
    pub record_b0: IdPairList,
    pub records_c8: Vec<InitRecordC8>,
    /// Wire: 32 bits.
    pub unknown_d0: u32,
    /// Wire: 16 bits.
    pub unknown_d4: u16,
    /// three independent 32-bit values
    pub unknown_d8_to_e0: [u32; 3],
    /// raw little-endian 16-bit words
    pub words_e8: Vec<u16>,
    /// the supply satchel: 512 little-endian u16 counts by TradeskillMaterial id (spec), kept as 1024 raw bytes (the generated fixed arrays hold at most 32)
    pub supply_satchel: [u8; 1024],
    /// Wire: 32 bits.
    pub unknown_4f0: u32,
    pub unknown_4f4: bool,
    /// Wire: 32 bits.
    pub unknown_4f8: u32,
    pub records_500: Vec<IdValue32>,
}

impl Default for CharacterInitialize {
    fn default() -> Self {
        Self {
            items: Default::default(),
            currency_totals: Default::default(),
            unknown_88: Default::default(),
            unknown_90_to_a0: Default::default(),
            unknown_a4: Default::default(),
            unknown_a6: Default::default(),
            unknown_a8: Default::default(),
            record_b0: Default::default(),
            records_c8: Default::default(),
            unknown_d0: Default::default(),
            unknown_d4: Default::default(),
            unknown_d8_to_e0: Default::default(),
            words_e8: Default::default(),
            supply_satchel: [0u8; 1024],
            unknown_4f0: Default::default(),
            unknown_4f4: Default::default(),
            unknown_4f8: Default::default(),
            records_500: Default::default(),
        }
    }
}

impl Wire for CharacterInitialize {
    const MIN_BITS: usize = 32 + 15 * (64) + 64 + 5 * (32) + 3 + 16 + 32 + <IdPairList as Wire>::MIN_BITS + 32 + 32 + 16 + 3 * (32) + 6 + 8192 + 32 + 1 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_item_count = self.items.len();
        w.write_count(n_item_count, 32, "CharacterInitialize.item_count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        for e in self.currency_totals.iter() {
            w.put(*e as u64, 64);
        }
        w.put(self.unknown_88 as u64, 64);
        for e in self.unknown_90_to_a0.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.unknown_a4 as u64, 3, "CharacterInitialize.unknown_a4")?;
        w.write_int(self.unknown_a6 as i64, 16, "CharacterInitialize.unknown_a6")?;
        w.put(self.unknown_a8 as u64, 32);
        self.record_b0.encode(w)?;
        let n_record_count_c0 = self.records_c8.len();
        w.write_count(n_record_count_c0, 32, "CharacterInitialize.record_count_c0")?;
        for e in self.records_c8.iter() {
            (*e).encode(w)?;
        }
        w.put(self.unknown_d0 as u64, 32);
        w.put(self.unknown_d4 as u64, 16);
        for e in self.unknown_d8_to_e0.iter() {
            w.put(*e as u64, 32);
        }
        let n_word_count_e4 = self.words_e8.len();
        w.write_count(n_word_count_e4, 6, "CharacterInitialize.word_count_e4")?;
        for e in self.words_e8.iter() {
            w.put(*e as u64, 16);
        }
        w.write_bytes(&self.supply_satchel);
        w.put(self.unknown_4f0 as u64, 32);
        w.write_bool(self.unknown_4f4);
        w.put(self.unknown_4f8 as u64, 32);
        let n_record_count_4fc = self.records_500.len();
        w.write_count(n_record_count_4fc, 32, "CharacterInitialize.record_count_4fc")?;
        for e in self.records_500.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_item_count = r.read_count(32, <CharacterInitializeItem as Wire>::MIN_BITS, "CharacterInitialize.item_count")?;
        let mut f_items = Vec::with_capacity(n_item_count);
        for _ in 0..n_item_count { f_items.push(CharacterInitializeItem::decode(r)?); }
        let f_currency_totals = [r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64, r.read_bits(64)? as u64];
        let f_unknown_88 = r.read_bits(64)? as u64;
        let f_unknown_90_to_a0 = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_unknown_a4 = r.read_bits(3)? as u8;
        let f_unknown_a6 = r.read_int(16)? as i16;
        let f_unknown_a8 = r.read_bits(32)? as u32;
        let f_record_b0 = IdPairList::decode(r)?;
        let n_record_count_c0 = r.read_count(32, <InitRecordC8 as Wire>::MIN_BITS, "CharacterInitialize.record_count_c0")?;
        let mut f_records_c8 = Vec::with_capacity(n_record_count_c0);
        for _ in 0..n_record_count_c0 { f_records_c8.push(InitRecordC8::decode(r)?); }
        let f_unknown_d0 = r.read_bits(32)? as u32;
        let f_unknown_d4 = r.read_bits(16)? as u16;
        let f_unknown_d8_to_e0 = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let n_word_count_e4 = r.read_count(6, 16, "CharacterInitialize.word_count_e4")?;
        let mut f_words_e8 = Vec::with_capacity(n_word_count_e4);
        for _ in 0..n_word_count_e4 { f_words_e8.push(r.read_bits(16)? as u16); }
        let mut f_supply_satchel = [0u8; 1024];
        r.read_bytes_into(&mut f_supply_satchel)?;
        let f_unknown_4f0 = r.read_bits(32)? as u32;
        let f_unknown_4f4 = r.read_bool()?;
        let f_unknown_4f8 = r.read_bits(32)? as u32;
        let n_record_count_4fc = r.read_count(32, <IdValue32 as Wire>::MIN_BITS, "CharacterInitialize.record_count_4fc")?;
        let mut f_records_500 = Vec::with_capacity(n_record_count_4fc);
        for _ in 0..n_record_count_4fc { f_records_500.push(IdValue32::decode(r)?); }
        Ok(Self { items: f_items, currency_totals: f_currency_totals, unknown_88: f_unknown_88, unknown_90_to_a0: f_unknown_90_to_a0, unknown_a4: f_unknown_a4, unknown_a6: f_unknown_a6, unknown_a8: f_unknown_a8, record_b0: f_record_b0, records_c8: f_records_c8, unknown_d0: f_unknown_d0, unknown_d4: f_unknown_d4, unknown_d8_to_e0: f_unknown_d8_to_e0, words_e8: f_words_e8, supply_satchel: f_supply_satchel, unknown_4f0: f_unknown_4f0, unknown_4f4: f_unknown_4f4, unknown_4f8: f_unknown_4f8, records_500: f_records_500 })
    }
}

impl Message for CharacterInitialize {
    const OPCODE: u16 = 0x025E;
    const NAME: &'static str = "CharacterInitialize";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0262 RegisterWorldUnit (S2C).
///
/// Spec: `spec/protocol/0x0262-RegisterWorldUnit.md` (status partial).
///
/// Client functions: read `FUN_140096fa0`; handler `FUN_1403d9760`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegisterWorldUnit {
    /// World index key
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Kind-specific reader output. Only the kinds the spec gives a body for; any other kind is a decode error
    pub kind_body_08: RegisterUnitKindBody,
    /// Bit 2 (mask 0x04) enables vendor interaction
    /// Wire: 8 bits.
    pub unit_flags_80: u8,
    pub entries_88: Vec<RegisterUnitEntries88>,
    /// Wire: 32 bits.
    pub unknown_90: u32,
    pub entries_98: Vec<EntityCommand>,
    pub entries_a8: Vec<RegisterUnitEntriesA8>,
    pub entries_b8: Vec<RegisterUnitEntriesB8>,
    pub entries_c8: Vec<RegisterUnitEntriesC8>,
    /// Wire: 32 bits.
    pub field_d0: u32,
    /// Wire: 14 bits.
    pub field_d4: u16,
    /// Wire: 14 bits.
    pub field_d8: u16,
    /// Wire: 32 bits.
    pub field_dc: u32,
    /// Wire: 64 bits.
    pub field_e0: u64,
    /// Tag 0 or 1, codec table at `0x140c1eb78`
    pub variant_e8: RegisterUnitVariantE8,
    /// Tag 0 or 1, codec table at `0x140c1eb68`
    pub variant_f0: RegisterUnitVariantF0,
    /// Tag 0 or 1, codec table at `0x140c1eb58`
    pub variant_108: RegisterUnitVariant108,
    /// Wire: 14 bits.
    pub field_114: u16,
    /// Wire: 17 bits.
    pub field_118: u32,
    /// Wire: 15 bits.
    pub field_11c: u16,
}

impl Wire for RegisterWorldUnit {
    const MIN_BITS: usize = 32 + 6 + RegisterUnitKindBody::MIN_BITS + 8 + 5 + 32 + 5 + 8 + 7 + 9 + 32 + 14 + 14 + 32 + 64 + 2 + RegisterUnitVariantE8::MIN_BITS + 2 + RegisterUnitVariantF0::MIN_BITS + 2 + RegisterUnitVariant108::MIN_BITS + 14 + 17 + 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.kind_body_08.tag() as u64, 6);
        self.kind_body_08.encode_body(w)?;
        w.put(self.unit_flags_80 as u64, 8);
        let n_count_81 = self.entries_88.len();
        w.write_count(n_count_81, 5, "RegisterWorldUnit.count_81")?;
        for e in self.entries_88.iter() {
            (*e).encode(w)?;
        }
        w.put(self.unknown_90 as u64, 32);
        let n_count_94 = self.entries_98.len();
        w.write_count(n_count_94, 5, "RegisterWorldUnit.count_94")?;
        for e in self.entries_98.iter() {
            (*e).encode(w)?;
        }
        let n_count_a0 = self.entries_a8.len();
        w.write_count(n_count_a0, 8, "RegisterWorldUnit.count_a0")?;
        for e in self.entries_a8.iter() {
            (*e).encode(w)?;
        }
        let n_count_b0 = self.entries_b8.len();
        w.write_count(n_count_b0, 7, "RegisterWorldUnit.count_b0")?;
        for e in self.entries_b8.iter() {
            (*e).encode(w)?;
        }
        let n_count_c0 = self.entries_c8.len();
        w.write_count(n_count_c0, 9, "RegisterWorldUnit.count_c0")?;
        for e in self.entries_c8.iter() {
            (*e).encode(w)?;
        }
        w.put(self.field_d0 as u64, 32);
        w.write_uint(self.field_d4 as u64, 14, "RegisterWorldUnit.field_d4")?;
        w.write_uint(self.field_d8 as u64, 14, "RegisterWorldUnit.field_d8")?;
        w.put(self.field_dc as u64, 32);
        w.put(self.field_e0 as u64, 64);
        w.put(self.variant_e8.tag() as u64, 2);
        self.variant_e8.encode_body(w)?;
        w.put(self.variant_f0.tag() as u64, 2);
        self.variant_f0.encode_body(w)?;
        w.put(self.variant_108.tag() as u64, 2);
        self.variant_108.encode_body(w)?;
        w.write_uint(self.field_114 as u64, 14, "RegisterWorldUnit.field_114")?;
        w.write_uint(self.field_118 as u64, 17, "RegisterWorldUnit.field_118")?;
        w.write_uint(self.field_11c as u64, 15, "RegisterWorldUnit.field_11c")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let t_unit_kind = r.read_bits(6)?;
        let f_kind_body_08 = RegisterUnitKindBody::decode_body(t_unit_kind, r, "RegisterWorldUnit.kind_body_08")?;
        let f_unit_flags_80 = r.read_bits(8)? as u8;
        let n_count_81 = r.read_count(5, <RegisterUnitEntries88 as Wire>::MIN_BITS, "RegisterWorldUnit.count_81")?;
        let mut f_entries_88 = Vec::with_capacity(n_count_81);
        for _ in 0..n_count_81 { f_entries_88.push(RegisterUnitEntries88::decode(r)?); }
        let f_unknown_90 = r.read_bits(32)? as u32;
        let n_count_94 = r.read_count(5, <EntityCommand as Wire>::MIN_BITS, "RegisterWorldUnit.count_94")?;
        let mut f_entries_98 = Vec::with_capacity(n_count_94);
        for _ in 0..n_count_94 { f_entries_98.push(EntityCommand::decode(r)?); }
        let n_count_a0 = r.read_count(8, <RegisterUnitEntriesA8 as Wire>::MIN_BITS, "RegisterWorldUnit.count_a0")?;
        let mut f_entries_a8 = Vec::with_capacity(n_count_a0);
        for _ in 0..n_count_a0 { f_entries_a8.push(RegisterUnitEntriesA8::decode(r)?); }
        let n_count_b0 = r.read_count(7, <RegisterUnitEntriesB8 as Wire>::MIN_BITS, "RegisterWorldUnit.count_b0")?;
        let mut f_entries_b8 = Vec::with_capacity(n_count_b0);
        for _ in 0..n_count_b0 { f_entries_b8.push(RegisterUnitEntriesB8::decode(r)?); }
        let n_count_c0 = r.read_count(9, <RegisterUnitEntriesC8 as Wire>::MIN_BITS, "RegisterWorldUnit.count_c0")?;
        let mut f_entries_c8 = Vec::with_capacity(n_count_c0);
        for _ in 0..n_count_c0 { f_entries_c8.push(RegisterUnitEntriesC8::decode(r)?); }
        let f_field_d0 = r.read_bits(32)? as u32;
        let f_field_d4 = r.read_bits(14)? as u16;
        let f_field_d8 = r.read_bits(14)? as u16;
        let f_field_dc = r.read_bits(32)? as u32;
        let f_field_e0 = r.read_bits(64)? as u64;
        let t_variant_e8_tag = r.read_bits(2)?;
        let f_variant_e8 = RegisterUnitVariantE8::decode_body(t_variant_e8_tag, r, "RegisterWorldUnit.variant_e8")?;
        let t_variant_f0_tag = r.read_bits(2)?;
        let f_variant_f0 = RegisterUnitVariantF0::decode_body(t_variant_f0_tag, r, "RegisterWorldUnit.variant_f0")?;
        let t_variant_108_tag = r.read_bits(2)?;
        let f_variant_108 = RegisterUnitVariant108::decode_body(t_variant_108_tag, r, "RegisterWorldUnit.variant_108")?;
        let f_field_114 = r.read_bits(14)? as u16;
        let f_field_118 = r.read_bits(17)? as u32;
        let f_field_11c = r.read_bits(15)? as u16;
        Ok(Self { unit_id: f_unit_id, kind_body_08: f_kind_body_08, unit_flags_80: f_unit_flags_80, entries_88: f_entries_88, unknown_90: f_unknown_90, entries_98: f_entries_98, entries_a8: f_entries_a8, entries_b8: f_entries_b8, entries_c8: f_entries_c8, field_d0: f_field_d0, field_d4: f_field_d4, field_d8: f_field_d8, field_dc: f_field_dc, field_e0: f_field_e0, variant_e8: f_variant_e8, variant_f0: f_variant_f0, variant_108: f_variant_108, field_114: f_field_114, field_118: f_field_118, field_11c: f_field_11c })
    }
}

impl Message for RegisterWorldUnit {
    const OPCODE: u16 = 0x0262;
    const NAME: &'static str = "RegisterWorldUnit";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x033D AccountStatus (S2C).
///
/// Spec: `spec/protocol/0x033D-AccountStatus.md` (status verified).
///
/// Client functions: read `FUN_14007e970`; handler `FUN_1400225e0 fires RealmTransferFlags, SubscriptionExpired (if set) and GameTimeHoursRemaining`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountStatus {
    /// stored at +0x214; CharacterScreenLib.GetRealmInfo exposes it
    /// Wire: 32 bits.
    pub realm_transfer_flags: u32,
    /// stored at +0x21c; blocks SelectCharacter while set (FUN_140024d60)
    pub subscription_expired: bool,
    /// converted to a FILETIME deadline at +0x220
    pub game_time_hours_remaining: f32,
}

impl Wire for AccountStatus {
    const MIN_BITS: usize = 32 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.realm_transfer_flags as u64, 32);
        w.write_bool(self.subscription_expired);
        w.write_f32(self.game_time_hours_remaining);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_transfer_flags = r.read_bits(32)? as u32;
        let f_subscription_expired = r.read_bool()?;
        let f_game_time_hours_remaining = r.read_f32()?;
        Ok(Self { realm_transfer_flags: f_realm_transfer_flags, subscription_expired: f_subscription_expired, game_time_hours_remaining: f_game_time_hours_remaining })
    }
}

impl Message for AccountStatus {
    const OPCODE: u16 = 0x033D;
    const NAME: &'static str = "AccountStatus";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0352 CharacterDelete (C2S).
///
/// Spec: `spec/protocol/0x0352-CharacterDelete.md` (status verified).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_140024c10 (CharacterScreenLib.DeleteCharacter), inside 0x0244`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterDelete {
    /// Wire: 64 bits.
    pub character_id: u64,
}

impl Wire for CharacterDelete {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)? as u64;
        Ok(Self { character_id: f_character_id })
    }
}

impl Message for CharacterDelete {
    const OPCODE: u16 = 0x0352;
    const NAME: &'static str = "CharacterDelete";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0355 UnitDestroy (S2C).
///
/// Spec: `spec/protocol/0x0355-UnitDestroy.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `FUN_1403d98f0 (world dispatcher case 0x1403ed400)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitDestroy {
    /// the unit to remove; for an unknown id the handler returns without effect
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// only read when the unit's kind (unit+0x80) is 1: sets unit+0x1350 = 1 before the removal (not derived what that changes; candidate: how the removal is shown)
    pub unknown_4: bool,
}

impl Wire for UnitDestroy {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.unknown_4);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, unknown_4: f_unknown_4 })
    }
}

impl Message for UnitDestroy {
    const OPCODE: u16 = 0x0355;
    const NAME: &'static str = "UnitDestroy";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0356 DialogOpened (C2S).
///
/// Spec: `spec/protocol/0x0356-DialogOpened.md` (status verified).
///
/// Client functions: write `FUN_140001ba0 (writes nothing)`; size `FUN_140001b70`; sender `FUN_1405546b0 (from FUN_140554510, the 0x0357 handler)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogOpened {
}

impl Wire for DialogOpened {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for DialogOpened {
    const OPCODE: u16 = 0x0356;
    const NAME: &'static str = "DialogOpened";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0357 DialogStart (S2C).
///
/// Spec: `spec/protocol/0x0357-DialogStart.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `FUN_140554510 (world dispatcher case 0x1403eecc3)`; uses `FUN_140554470 (can talk), FUN_1405546b0 (build responses, open), FUN_140555040 / FUN_140555350 (response lists)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogStart {
    /// the unit to talk to
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// read by the shared codec but not used by this handler (the dispatcher passes only the first field)
    pub unknown_4: bool,
}

impl Wire for DialogStart {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.unknown_4);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, unknown_4: f_unknown_4 })
    }
}

impl Message for DialogStart {
    const OPCODE: u16 = 0x0357;
    const NAME: &'static str = "DialogStart";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0358 DialogEnd (S2C).
///
/// Spec: `spec/protocol/0x0358-DialogEnd.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_14050f770 (world dispatcher case 0x1403eecd1; also the Lua function `DialogSys.End`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogEnd {
    /// not read by the handler (the dispatcher passes no argument). Candidate: the unit id of the dialog
    /// Wire: 32 bits.
    pub unknown_0: u32,
}

impl Wire for DialogEnd {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        Ok(Self { unknown_0: f_unknown_0 })
    }
}

impl Message for DialogEnd {
    const OPCODE: u16 = 0x0358;
    const NAME: &'static str = "DialogEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0359 ServerLuaEvent (S2C).
///
/// Spec: `spec/protocol/0x0359-ServerLuaEvent.md` (status derived).
///
/// Client functions: read `FUN_14008f530 (parameter readers from the table at 0x140c1eb98)`; handler `FUN_1406128b0 (world dispatcher case 0x1403eee1a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerLuaEvent {
    /// `LuaEvent.tbl` row id (`eventName`, `parameters`); unknown id fails with 0x80004005
    /// Wire: 14 bits.
    pub lua_event_id: u16,
    /// typed arguments. The handler builds a format string from the types and requires it to equal the row's `parameters` string
    pub params: Vec<LuaEventParam>,
}

impl Wire for ServerLuaEvent {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.lua_event_id as u64, 14, "ServerLuaEvent.lua_event_id")?;
        let n_param_count = self.params.len();
        w.write_count(n_param_count, 32, "ServerLuaEvent.param_count")?;
        for e in self.params.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_lua_event_id = r.read_bits(14)? as u16;
        let n_param_count = r.read_count(32, <LuaEventParam as Wire>::MIN_BITS, "ServerLuaEvent.param_count")?;
        let mut f_params = Vec::with_capacity(n_param_count);
        for _ in 0..n_param_count { f_params.push(LuaEventParam::decode(r)?); }
        Ok(Self { lua_event_id: f_lua_event_id, params: f_params })
    }
}

impl Message for ServerLuaEvent {
    const OPCODE: u16 = 0x0359;
    const NAME: &'static str = "ServerLuaEvent";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x035A QuestAbandon (C2S).
///
/// Spec: `spec/protocol/0x035A-QuestAbandon.md` (status verified).
///
/// Client functions: write `FUN_14007eea0`; size `FUN_14007c610`; sender `FUN_140665210 (`Quest:Abandon`), FUN_1405fd320 (`QuestLib.AbandonAllPvPQuests`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestAbandon {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
}

impl Wire for QuestAbandon {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestAbandon.quest_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        Ok(Self { quest_id: f_quest_id })
    }
}

impl Message for QuestAbandon {
    const OPCODE: u16 = 0x035A;
    const NAME: &'static str = "QuestAbandon";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x035B QuestAccept (C2S).
///
/// Spec: `spec/protocol/0x035B-QuestAccept.md` (status verified).
///
/// Client functions: write `FUN_14008b200 (ItemLocation writer FUN_1400a8c80)`; size `FUN_14008b1f0`; sender `FUN_140556b20 (dialog response `QuestAccept`), FUN_14039c8a0 (using a quest-starting item), FUN_1406a3760 (`Contract:Accept`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestAccept {
    /// the bag position of the item that gives the quest; (`location` 300, `slot` 0xFFFFFFFF) when the quest does not come from an item. **The NPC or communicator contact is not named**: the server has to know the dialog it opened with 0x0357, or check that the quest can be given by communicator
    pub giver_item: ItemLocation,
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
}

impl Wire for QuestAccept {
    const MIN_BITS: usize = <ItemLocation as Wire>::MIN_BITS + 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.giver_item.encode(w)?;
        w.write_uint(self.quest_id as u64, 15, "QuestAccept.quest_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_giver_item = ItemLocation::decode(r)?;
        let f_quest_id = r.read_bits(15)? as u16;
        Ok(Self { giver_item: f_giver_item, quest_id: f_quest_id })
    }
}

impl Message for QuestAccept {
    const OPCODE: u16 = 0x035B;
    const NAME: &'static str = "QuestAccept";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x035C QuestState (S2C).
///
/// Spec: `spec/protocol/0x035C-QuestState.md` (status derived).
///
/// Client functions: read `FUN_14008f100 (shared with 0x0361)`; handler `FUN_1405fb670 (world dispatcher case 0x1403eecdd)`; uses `FUN_1405fbdc0 (state setter), FUN_140551170 (floater), FUN_140554970 (open dialog reacts), FUN_1404261e0 (fires `QuestStateChanged`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestState {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// `Quest.QuestState_*` (registered by FUN_1406625d0): 0 Unknown, 1 Accepted, 2 Achieved, 3 Completed, 4 Botched, 5 Mentioned, 6 Abandoned, 7 Ignored. 1 and 2 put the quest in the log (an existing entry keeps its counters); 3 moves it to the completed set; 0 removes every trace of it; 4..7 are stored in the inactive map (manager+0x20)
    /// Wire: 32 bits.
    pub state: u32,
    /// 0, or a `QuestObjective.tbl` row id that becomes the quest's variable objective (slot index quest+0x98); ignored when the quest has no such slot (quest+0x98 < 0)
    /// Wire: 32 bits.
    pub dynamic_objective_id: u32,
}

impl Wire for QuestState {
    const MIN_BITS: usize = 15 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestState.quest_id")?;
        w.put(self.state as u64, 32);
        w.put(self.dynamic_objective_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_state = r.read_bits(32)? as u32;
        let f_dynamic_objective_id = r.read_bits(32)? as u32;
        Ok(Self { quest_id: f_quest_id, state: f_state, dynamic_objective_id: f_dynamic_objective_id })
    }
}

impl Message for QuestState {
    const OPCODE: u16 = 0x035C;
    const NAME: &'static str = "QuestState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x035D QuestComplete (C2S).
///
/// Spec: `spec/protocol/0x035D-QuestComplete.md` (status verified).
///
/// Client functions: write `FUN_14008b2f0`; size `FUN_14008b2e0`; sender `FUN_140557000 (dialog response `QuestComplete`), FUN_1406a3ba0 (`Contract:Complete`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestComplete {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// `Quest2Reward.tbl` row id of the chosen reward (`DialogResponse:GetRewardId()`); 0 when the quest offers no choice
    /// Wire: 15 bits.
    pub reward_id: u16,
    /// 1 when the dialog is a communicator call (dialog+8 != 0), 0 at an NPC. `Contract:Complete` sends 0
    pub by_communicator: bool,
}

impl Wire for QuestComplete {
    const MIN_BITS: usize = 15 + 15 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestComplete.quest_id")?;
        w.write_uint(self.reward_id as u64, 15, "QuestComplete.reward_id")?;
        w.write_bool(self.by_communicator);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_reward_id = r.read_bits(15)? as u16;
        let f_by_communicator = r.read_bool()?;
        Ok(Self { quest_id: f_quest_id, reward_id: f_reward_id, by_communicator: f_by_communicator })
    }
}

impl Message for QuestComplete {
    const OPCODE: u16 = 0x035D;
    const NAME: &'static str = "QuestComplete";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x035E QuestIgnore (C2S).
///
/// Spec: `spec/protocol/0x035E-QuestIgnore.md` (status verified).
///
/// Client functions: write `FUN_140084bb0`; size `FUN_140084ba0`; sender `FUN_1405fcad0 (`Quest:ToggleIgnored`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestIgnore {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// 1 = ignore, 0 = stop ignoring. The client sends only a change (current = inactive state is 7)
    pub ignore: bool,
}

impl Wire for QuestIgnore {
    const MIN_BITS: usize = 15 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestIgnore.quest_id")?;
        w.write_bool(self.ignore);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_ignore = r.read_bool()?;
        Ok(Self { quest_id: f_quest_id, ignore: f_ignore })
    }
}

impl Message for QuestIgnore {
    const OPCODE: u16 = 0x035E;
    const NAME: &'static str = "QuestIgnore";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x035F QuestInit (S2C).
///
/// Spec: `spec/protocol/0x035F-QuestInit.md` (status derived).
///
/// Client functions: read `FUN_14008f2d0 (active record FUN_14008f170)`; handler `FUN_1405fb350 (world dispatcher case 0x1403eed21)`; uses `FUN_1405fbdc0 (set a quest's state), FUN_1406118a0 (timers), FUN_1405fccb0, fires `QuestInit``.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestInit {
    /// quests in state Completed (3)
    pub completed: Vec<QuestInitCompleted>,
    /// quests that are not in the log but have a remembered state
    pub inactive: Vec<QuestInitInactive>,
    /// the quest log: accepted and achieved quests
    pub active: Vec<QuestInitActive>,
    /// stored at DAT_140c65938: the stamp of the current periodic (daily / weekly) quest period. 0x0362 later compares against it; the unit of the value is not used by the client beyond equality
    /// Wire: 64 bits.
    pub periodic_reset_time: u64,
}

impl Wire for QuestInit {
    const MIN_BITS: usize = 32 + 32 + 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_completed_count = self.completed.len();
        w.write_count(n_completed_count, 32, "QuestInit.completed_count")?;
        for e in self.completed.iter() {
            (*e).encode(w)?;
        }
        let n_inactive_count = self.inactive.len();
        w.write_count(n_inactive_count, 32, "QuestInit.inactive_count")?;
        for e in self.inactive.iter() {
            (*e).encode(w)?;
        }
        let n_active_count = self.active.len();
        w.write_count(n_active_count, 32, "QuestInit.active_count")?;
        for e in self.active.iter() {
            (*e).encode(w)?;
        }
        w.put(self.periodic_reset_time as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_completed_count = r.read_count(32, <QuestInitCompleted as Wire>::MIN_BITS, "QuestInit.completed_count")?;
        let mut f_completed = Vec::with_capacity(n_completed_count);
        for _ in 0..n_completed_count { f_completed.push(QuestInitCompleted::decode(r)?); }
        let n_inactive_count = r.read_count(32, <QuestInitInactive as Wire>::MIN_BITS, "QuestInit.inactive_count")?;
        let mut f_inactive = Vec::with_capacity(n_inactive_count);
        for _ in 0..n_inactive_count { f_inactive.push(QuestInitInactive::decode(r)?); }
        let n_active_count = r.read_count(32, <QuestInitActive as Wire>::MIN_BITS, "QuestInit.active_count")?;
        let mut f_active = Vec::with_capacity(n_active_count);
        for _ in 0..n_active_count { f_active.push(QuestInitActive::decode(r)?); }
        let f_periodic_reset_time = r.read_bits(64)? as u64;
        Ok(Self { completed: f_completed, inactive: f_inactive, active: f_active, periodic_reset_time: f_periodic_reset_time })
    }
}

impl Message for QuestInit {
    const OPCODE: u16 = 0x035F;
    const NAME: &'static str = "QuestInit";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0360 QuestMentioned (C2S).
///
/// Spec: `spec/protocol/0x0360-QuestMentioned.md` (status verified).
///
/// Client functions: write `FUN_140084bb0`; size `FUN_140084ba0`; sender `FUN_1405fca00 (from FUN_14043c1a0 and FUN_1405fccb0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestMentioned {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// the caller's flag (FUN_14043c1a0 passes 1)
    pub mentioned: bool,
}

impl Wire for QuestMentioned {
    const MIN_BITS: usize = 15 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestMentioned.quest_id")?;
        w.write_bool(self.mentioned);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_mentioned = r.read_bool()?;
        Ok(Self { quest_id: f_quest_id, mentioned: f_mentioned })
    }
}

impl Message for QuestMentioned {
    const OPCODE: u16 = 0x0360;
    const NAME: &'static str = "QuestMentioned";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0361 QuestObjectiveProgress (S2C).
///
/// Spec: `spec/protocol/0x0361-QuestObjectiveProgress.md` (status derived).
///
/// Client functions: read `FUN_14008f100 (shared with 0x035C)`; handler `FUN_1405fb830 (world dispatcher case 0x1403eecff)`; uses `FUN_1406115a0 (set the counter, recompute the completion bit), FUN_1405512f0 (progress floater), FUN_140426240 (fires `QuestObjectiveUpdated`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestObjectiveProgress {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40). Must be in the log (an active entry), else 0xA00B0001
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// index of the objective inside the quest, 0 to 5 (`Quest.kQuestMaxObjective` objectives per quest)
    /// Wire: 32 bits.
    pub objective_index: u32,
    /// the objective's new absolute counter value (not a delta): passed to the counter object's setter FUN_14079d700(tracker, 1, count, 0, 0)
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for QuestObjectiveProgress {
    const MIN_BITS: usize = 15 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestObjectiveProgress.quest_id")?;
        w.put(self.objective_index as u64, 32);
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_objective_index = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { quest_id: f_quest_id, objective_index: f_objective_index, count: f_count })
    }
}

impl Message for QuestObjectiveProgress {
    const OPCODE: u16 = 0x0361;
    const NAME: &'static str = "QuestObjectiveProgress";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0362 QuestPeriodicReset (S2C).
///
/// Spec: `spec/protocol/0x0362-QuestPeriodicReset.md` (status derived).
///
/// Client functions: read `FUN_140084570`; handler `FUN_140611e30 (world dispatcher case 0x1403eed43)`; uses `FUN_140489aa0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestPeriodicReset {
    /// the new period stamp; ignored when equal to the stored one (DAT_140c65938, first set by 0x035F)
    /// Wire: 64 bits.
    pub periodic_reset_time: u64,
    /// bit mask of the periods that reset; passed to FUN_140489aa0 and to Lua as four booleans (bits 1, 2, 4, 8). Which bit is which `Quest.QuestRepeatPeriod` value was not traced
    /// Wire: 4 bits.
    pub periods: u8,
}

impl Wire for QuestPeriodicReset {
    const MIN_BITS: usize = 64 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.periodic_reset_time as u64, 64);
        w.write_uint(self.periods as u64, 4, "QuestPeriodicReset.periods")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_periodic_reset_time = r.read_bits(64)? as u64;
        let f_periods = r.read_bits(4)? as u8;
        Ok(Self { periodic_reset_time: f_periodic_reset_time, periods: f_periods })
    }
}

impl Message for QuestPeriodicReset {
    const OPCODE: u16 = 0x0362;
    const NAME: &'static str = "QuestPeriodicReset";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0363 QuestShareOffer (S2C).
///
/// Spec: `spec/protocol/0x0363-QuestShareOffer.md` (status verified).
///
/// Client functions: read `FUN_14008f4c0`; handler `inline in the world dispatcher case 0x1403eeddc (FUN_1405a8a40, FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestShareOffer {
    /// the sharing player's unit id (second event argument, format "QU")
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40); an unknown id drops the message
    /// Wire: 15 bits.
    pub quest_id: u16,
}

impl Wire for QuestShareOffer {
    const MIN_BITS: usize = 32 + 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.quest_id as u64, 15, "QuestShareOffer.quest_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_quest_id = r.read_bits(15)? as u16;
        Ok(Self { unit_id: f_unit_id, quest_id: f_quest_id })
    }
}

impl Message for QuestShareOffer {
    const OPCODE: u16 = 0x0363;
    const NAME: &'static str = "QuestShareOffer";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0364 QuestTrack (C2S).
///
/// Spec: `spec/protocol/0x0364-QuestTrack.md` (status verified).
///
/// Client functions: write `FUN_140084bb0`; size `FUN_140084ba0`; sender `FUN_1405fcb80 (`Quest:SetTracked`, `Quest:ToggleTracked`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestTrack {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40); must be an active quest
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// 1 = tracked. Mirrors bit 1 of the active entry's flag word
    pub tracked: bool,
}

impl Wire for QuestTrack {
    const MIN_BITS: usize = 15 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestTrack.quest_id")?;
        w.write_bool(self.tracked);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_tracked = r.read_bool()?;
        Ok(Self { quest_id: f_quest_id, tracked: f_tracked })
    }
}

impl Message for QuestTrack {
    const OPCODE: u16 = 0x0364;
    const NAME: &'static str = "QuestTrack";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0365 QuestRetry (C2S).
///
/// Spec: `spec/protocol/0x0365-QuestRetry.md` (status verified).
///
/// Client functions: write `FUN_14007eea0`; size `FUN_14007c610`; sender `FUN_140556b20, FUN_14039c8a0, FUN_1406a3760 (the accept paths)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestRetry {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
}

impl Wire for QuestRetry {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestRetry.quest_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        Ok(Self { quest_id: f_quest_id })
    }
}

impl Message for QuestRetry {
    const OPCODE: u16 = 0x0365;
    const NAME: &'static str = "QuestRetry";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x036A EnterWorldHandoff (S2C).
///
/// Spec: `spec/protocol/0x036A-EnterWorldHandoff.md` (status derived).
///
/// Client functions: read `FUN_14007e950`; handlers `FUN_140020ea0 (character screen, state -> 6), FUN_1400465c0 (realm select, state -> 5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnterWorldHandoff {
    /// Selects the message shown by the client
    /// Wire: 5 bits.
    pub reason_code: u8,
}

impl Wire for EnterWorldHandoff {
    const MIN_BITS: usize = 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.reason_code as u64, 5, "EnterWorldHandoff.reason_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reason_code = r.read_bits(5)? as u8;
        Ok(Self { reason_code: f_reason_code })
    }
}

impl Message for EnterWorldHandoff {
    const OPCODE: u16 = 0x036A;
    const NAME: &'static str = "EnterWorldHandoff";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x037E Emote (C2S).
///
/// Spec: `spec/protocol/0x037E-Emote.md` (status derived).
///
/// Client functions: write `FUN_140087270`; size `FUN_140087260`; sender `FUN_1403a2550 (stand up before an action), FUN_140405e90 (chat emotes), FUN_1404db6d0 (sit / stand toggle), FUN_14047fc40`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Emote {
    /// the emote to play; 0 = none (stand up). FUN_1404db6d0 sends 0x10 or 0xF depending on the player's current state (unit+0x1b8)
    /// Wire: 14 bits.
    pub emote_id: u16,
    /// a random value (FUN_1401ae6a0(0, 0xffff) or a clock-derived value) passed to the local emote player too, so both sides pick the same animation variant; 0 for emote 0
    /// Wire: 32 bits.
    pub seed: u32,
    /// the emote's target unit, 0 for none
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// set when the emote is aimed at the current target
    pub has_target: bool,
    /// always 0 in the senders read
    pub unknown_10: bool,
}

impl Wire for Emote {
    const MIN_BITS: usize = 14 + 32 + 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.emote_id as u64, 14, "Emote.emote_id")?;
        w.put(self.seed as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        w.write_bool(self.has_target);
        w.write_bool(self.unknown_10);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_emote_id = r.read_bits(14)? as u16;
        let f_seed = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_has_target = r.read_bool()?;
        let f_unknown_10 = r.read_bool()?;
        Ok(Self { emote_id: f_emote_id, seed: f_seed, target_unit_id: f_target_unit_id, has_target: f_has_target, unknown_10: f_unknown_10 })
    }
}

impl Message for Emote {
    const OPCODE: u16 = 0x037E;
    const NAME: &'static str = "Emote";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x037F UnitEmote (S2C).
///
/// Spec: `spec/protocol/0x037F-UnitEmote.md` (status verified).
///
/// Client functions: read `FUN_1400874a0`; handler `FUN_1404739b0, called from the world dispatcher case 0x1403efddc after the unit lookup FUN_1403d90d0`; uses `FUN_1401fdbe0 (`Emotes.tbl` row), FUN_1404045c0 (emote text on channel 27)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitEmote {
    /// `Emotes.tbl` id. 0 = end the unit's emote stand state
    /// Wire: 14 bits.
    pub emote_id: u16,
    /// passed to the model's animation call with the chosen sequence (the client's own 0x037E carries the same kind of value); meaning not traced
    /// Wire: 32 bits.
    pub seed: u32,
    /// the emoting unit; unknown: ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// the emote's target, 0 for none
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// 0: the row's `NoArgAnim` and no-argument texts (or the `NotFound` set); 1: `SelfAnim` when the target is the unit itself, else `ArgAnim`
    pub has_target: bool,
    /// 1: no chat text. The client also suppresses the text when the unit's player is ignored
    pub silent: bool,
}

impl Wire for UnitEmote {
    const MIN_BITS: usize = 14 + 32 + 32 + 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.emote_id as u64, 14, "UnitEmote.emote_id")?;
        w.put(self.seed as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        w.write_bool(self.has_target);
        w.write_bool(self.silent);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_emote_id = r.read_bits(14)? as u16;
        let f_seed = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_has_target = r.read_bool()?;
        let f_silent = r.read_bool()?;
        Ok(Self { emote_id: f_emote_id, seed: f_seed, unit_id: f_unit_id, target_unit_id: f_target_unit_id, has_target: f_has_target, silent: f_silent })
    }
}

impl Message for UnitEmote {
    const OPCODE: u16 = 0x037F;
    const NAME: &'static str = "UnitEmote";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x038B CostumeForgetUnlockedItem (C2S).
///
/// Spec: `spec/protocol/0x038B-CostumeForgetUnlockedItem.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeForgetUnlockedItem {
    /// Wire: 18 bits.
    pub item_id: u32,
}

impl Wire for CostumeForgetUnlockedItem {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "CostumeForgetUnlockedItem.item_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        Ok(Self { item_id: f_item_id })
    }
}

impl Message for CostumeForgetUnlockedItem {
    const OPCODE: u16 = 0x038B;
    const NAME: &'static str = "CostumeForgetUnlockedItem";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x038C WorldEnvelope (C2S).
///
/// Spec: `spec/protocol/0x038C-WorldEnvelope.md` (status derived).
///
/// Client functions: write `FUN_14007e1c0`; size `FUN_14007e180`; sender `FUN_1403f4740 (world connection send helper)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldEnvelope {
    /// Sender selector: 11 in FUN_1403f4740 and 3 in FUN_1403f4900. Semantic names are unresolved.
    /// Wire: 5 bits.
    pub unknown_0: u8,
    /// inner frame verbatim
    pub frame: InnerFrame,
}

impl Wire for WorldEnvelope {
    const MIN_BITS: usize = 5 + 48;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 5, "WorldEnvelope.unknown_0")?;
        w.align();
        self.frame.encode(w, "WorldEnvelope.frame")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(5)? as u8;
        r.align();
        let f_frame = InnerFrame::decode(r)?;
        Ok(Self { unknown_0: f_unknown_0, frame: f_frame })
    }
}

impl Message for WorldEnvelope {
    const OPCODE: u16 = 0x038C;
    const NAME: &'static str = "WorldEnvelope";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03B3 FriendshipAddByIdentity (C2S).
///
/// Spec: `spec/protocol/0x03B3-FriendshipAddByIdentity.md` (status derived).
///
/// Client functions: write `FUN_14009b390`; size `FUN_14009b340`; sender `FUN_1405de590 <- AddByUnit / AddByGroupIndex / AddBySuggested / SetType / target slash (/friend, /ignore, /rival, /friendAccount)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAddByIdentity {
    /// target character `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub target: ItemCharacterIdentity,
    /// requested `CharacterFriendshipType` (`+0x10`: `0` = Friend, `1` = Ignore, `2` = AccountInvite, `3` = Rival, `4` = Friend+Rival)
    /// Wire: 4 bits.
    pub friendship_type: u8,
    /// optional note (`+0x18`)
    pub note: WString,
}

impl Wire for FriendshipAddByIdentity {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 4 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.target.encode(w)?;
        w.write_uint(self.friendship_type as u64, 4, "FriendshipAddByIdentity.friendship_type")?;
        w.write_wstring(&self.note, "FriendshipAddByIdentity.note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target = ItemCharacterIdentity::decode(r)?;
        let f_friendship_type = r.read_bits(4)? as u8;
        let f_note = r.read_wstring("FriendshipAddByIdentity.note")?;
        Ok(Self { target: f_target, friendship_type: f_friendship_type, note: f_note })
    }
}

impl Message for FriendshipAddByIdentity {
    const OPCODE: u16 = 0x03B3;
    const NAME: &'static str = "FriendshipAddByIdentity";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03B4 FriendshipAddByName (C2S).
///
/// Spec: `spec/protocol/0x03B4-FriendshipAddByName.md` (status derived).
///
/// Client functions: write `FUN_14009b2e0`; size `FUN_14009b210`; sender `FUN_1405de4d0 <- FriendshipLib.AddByName, FUN_1405e3030 (/friend, /ignore, /rival, /friendAccount)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAddByName {
    /// target character name (`+0x00`)
    pub character_name: WString,
    /// target realm name, or empty string for local realm (`+0x08`)
    pub realm_name: WString,
    /// requested `CharacterFriendshipType` (`+0x10`: `0` = Friend, `1` = Ignore, `2` = AccountInvite, `3` = Rival)
    /// Wire: 4 bits.
    pub friendship_type: u8,
    /// optional note (`+0x18`)
    pub note: WString,
}

impl Wire for FriendshipAddByName {
    const MIN_BITS: usize = 8 + 8 + 4 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.character_name, "FriendshipAddByName.character_name")?;
        w.write_wstring(&self.realm_name, "FriendshipAddByName.realm_name")?;
        w.write_uint(self.friendship_type as u64, 4, "FriendshipAddByName.friendship_type")?;
        w.write_wstring(&self.note, "FriendshipAddByName.note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_name = r.read_wstring("FriendshipAddByName.character_name")?;
        let f_realm_name = r.read_wstring("FriendshipAddByName.realm_name")?;
        let f_friendship_type = r.read_bits(4)? as u8;
        let f_note = r.read_wstring("FriendshipAddByName.note")?;
        Ok(Self { character_name: f_character_name, realm_name: f_realm_name, friendship_type: f_friendship_type, note: f_note })
    }
}

impl Message for FriendshipAddByName {
    const OPCODE: u16 = 0x03B4;
    const NAME: &'static str = "FriendshipAddByName";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03B5 FriendshipAdded (S2C).
///
/// Spec: `spec/protocol/0x03B5-FriendshipAdded.md` (status derived).
///
/// Client functions: read `FUN_14009bf00`; handler `FUN_1405dfe00 (world dispatcher case 0x1403f08df)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAdded {
    /// added character social entry (`+0x00..+0x27`, `FUN_14009bf00 -> FUN_14009bd70`)
    pub entry: CharacterFriendEntry,
}

impl Wire for FriendshipAdded {
    const MIN_BITS: usize = <CharacterFriendEntry as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.entry.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_entry = CharacterFriendEntry::decode(r)?;
        Ok(Self { entry: f_entry })
    }
}

impl Message for FriendshipAdded {
    const OPCODE: u16 = 0x03B5;
    const NAME: &'static str = "FriendshipAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03BA FriendshipInvitesSnapshot (S2C).
///
/// Spec: `spec/protocol/0x03BA-FriendshipInvitesSnapshot.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipInvitesSnapshot {
    pub invites: Vec<CharacterFriendInvite>,
}

impl Wire for FriendshipInvitesSnapshot {
    const MIN_BITS: usize = 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.invites.len();
        w.write_count(n_count, 16, "FriendshipInvitesSnapshot.count")?;
        for e in self.invites.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(16, <CharacterFriendInvite as Wire>::MIN_BITS, "FriendshipInvitesSnapshot.count")?;
        let mut f_invites = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_invites.push(CharacterFriendInvite::decode(r)?); }
        Ok(Self { invites: f_invites })
    }
}

impl Message for FriendshipInvitesSnapshot {
    const OPCODE: u16 = 0x03BA;
    const NAME: &'static str = "FriendshipInvitesSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03BB FriendshipInviteRemoved (S2C).
///
/// Spec: `spec/protocol/0x03BB-FriendshipInviteRemoved.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipInviteRemoved {
    /// Wire: 64 bits.
    pub invite_uuid: u64,
}

impl Wire for FriendshipInviteRemoved {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.invite_uuid as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_invite_uuid = r.read_bits(64)? as u64;
        Ok(Self { invite_uuid: f_invite_uuid })
    }
}

impl Message for FriendshipInviteRemoved {
    const OPCODE: u16 = 0x03BB;
    const NAME: &'static str = "FriendshipInviteRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03BC FriendshipInviteRespond (C2S).
///
/// Spec: `spec/protocol/0x03BC-FriendshipInviteRespond.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipInviteRespond {
    /// Wire: 64 bits.
    pub invite_uuid: u64,
    /// Wire: 3 bits.
    pub response: u8,
}

impl Wire for FriendshipInviteRespond {
    const MIN_BITS: usize = 64 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.invite_uuid as u64, 64);
        w.write_uint(self.response as u64, 3, "FriendshipInviteRespond.response")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_invite_uuid = r.read_bits(64)? as u64;
        let f_response = r.read_bits(3)? as u8;
        Ok(Self { invite_uuid: f_invite_uuid, response: f_response })
    }
}

impl Message for FriendshipInviteRespond {
    const OPCODE: u16 = 0x03BC;
    const NAME: &'static str = "FriendshipInviteRespond";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03BD FriendshipInvitesMarkSeen (C2S).
///
/// Spec: `spec/protocol/0x03BD-FriendshipInvitesMarkSeen.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipInvitesMarkSeen {
    pub invite_uuids: Vec<u64>,
}

impl Wire for FriendshipInvitesMarkSeen {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.invite_uuids.len();
        w.write_count(n_count, 8, "FriendshipInvitesMarkSeen.count")?;
        for e in self.invite_uuids.iter() {
            w.put(*e as u64, 64);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(8, 64, "FriendshipInvitesMarkSeen.count")?;
        let mut f_invite_uuids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_invite_uuids.push(r.read_bits(64)? as u64); }
        Ok(Self { invite_uuids: f_invite_uuids })
    }
}

impl Message for FriendshipInvitesMarkSeen {
    const OPCODE: u16 = 0x03BD;
    const NAME: &'static str = "FriendshipInvitesMarkSeen";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03BE FriendshipSnapshot (S2C).
///
/// Spec: `spec/protocol/0x03BE-FriendshipSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14009be30`; handler `FUN_1405dfab0 (world dispatcher case 0x1403f08c9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSnapshot {
    /// character social list entries (`*(+0x08)`, `FUN_14009bd70`)
    pub entries: Vec<CharacterFriendEntry>,
}

impl Wire for FriendshipSnapshot {
    const MIN_BITS: usize = 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 16, "FriendshipSnapshot.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(16, <CharacterFriendEntry as Wire>::MIN_BITS, "FriendshipSnapshot.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(CharacterFriendEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for FriendshipSnapshot {
    const OPCODE: u16 = 0x03BE;
    const NAME: &'static str = "FriendshipSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03C1 FriendshipRemoveByIdentity (C2S).
///
/// Spec: `spec/protocol/0x03C1-FriendshipRemoveByIdentity.md` (status derived).
///
/// Client functions: write `FUN_14009b550`; size `FUN_140084d40`; sender `FUN_14070da00 (FriendshipLib.Remove), FUN_1405e3190 (/unfriend, /unignore, /unrival on target unit)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipRemoveByIdentity {
    /// target character `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub target: ItemCharacterIdentity,
    /// `CharacterFriendshipType` to remove (`+0x10`: `0` = Friend, `1` = Ignore, `3` = Rival)
    /// Wire: 4 bits.
    pub friendship_type: u8,
}

impl Wire for FriendshipRemoveByIdentity {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.target.encode(w)?;
        w.write_uint(self.friendship_type as u64, 4, "FriendshipRemoveByIdentity.friendship_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target = ItemCharacterIdentity::decode(r)?;
        let f_friendship_type = r.read_bits(4)? as u8;
        Ok(Self { target: f_target, friendship_type: f_friendship_type })
    }
}

impl Message for FriendshipRemoveByIdentity {
    const OPCODE: u16 = 0x03C1;
    const NAME: &'static str = "FriendshipRemoveByIdentity";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03C2 FriendshipRemoveByName (C2S).
///
/// Spec: `spec/protocol/0x03C2-FriendshipRemoveByName.md` (status derived).
///
/// Client functions: write `FUN_14009b500`; size `FUN_14009b470`; sender `FUN_1405e3190 (/unfriend, /unignore, /unrival <name>)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipRemoveByName {
    /// target character name (`+0x00`)
    pub character_name: WString,
    /// target realm name, or empty string for local realm (`+0x08`)
    pub realm_name: WString,
    /// `CharacterFriendshipType` to remove (`+0x10`: `0` = Friend, `1` = Ignore, `3` = Rival)
    /// Wire: 4 bits.
    pub friendship_type: u8,
}

impl Wire for FriendshipRemoveByName {
    const MIN_BITS: usize = 8 + 8 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.character_name, "FriendshipRemoveByName.character_name")?;
        w.write_wstring(&self.realm_name, "FriendshipRemoveByName.realm_name")?;
        w.write_uint(self.friendship_type as u64, 4, "FriendshipRemoveByName.friendship_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_name = r.read_wstring("FriendshipRemoveByName.character_name")?;
        let f_realm_name = r.read_wstring("FriendshipRemoveByName.realm_name")?;
        let f_friendship_type = r.read_bits(4)? as u8;
        Ok(Self { character_name: f_character_name, realm_name: f_realm_name, friendship_type: f_friendship_type })
    }
}

impl Message for FriendshipRemoveByName {
    const OPCODE: u16 = 0x03C2;
    const NAME: &'static str = "FriendshipRemoveByName";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03C3 FriendshipRemoved (S2C).
///
/// Spec: `spec/protocol/0x03C3-FriendshipRemoved.md` (status derived).
///
/// Client functions: read `FUN_1400806f0`; handler `FUN_1405e04b0 (world dispatcher case 0x1403f08f5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipRemoved {
    /// 64-bit character social entry ID removed (`+0x00`)
    /// Wire: 64 bits.
    pub friendship_uuid: u64,
}

impl Wire for FriendshipRemoved {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friendship_uuid as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friendship_uuid = r.read_bits(64)? as u64;
        Ok(Self { friendship_uuid: f_friendship_uuid })
    }
}

impl Message for FriendshipRemoved {
    const OPCODE: u16 = 0x03C3;
    const NAME: &'static str = "FriendshipRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03C4 FriendshipResult (S2C).
///
/// Spec: `spec/protocol/0x03C4-FriendshipResult.md` (status derived).
///
/// Client functions: read `FUN_14009c290`; handler `inline in world dispatcher FUN_1403ec6a0 (case 0x1403f098f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipResult {
    /// associated player, email, or display name (`+0x00`, Lua `strName`)
    pub player_name: WString,
    /// `FriendshipLib.FriendshipResult_*` enum (`+0x08`, `0..40`, Lua `eResult`)
    /// Wire: 6 bits.
    pub result: u8,
}

impl Wire for FriendshipResult {
    const MIN_BITS: usize = 8 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.player_name, "FriendshipResult.player_name")?;
        w.write_uint(self.result as u64, 6, "FriendshipResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_player_name = r.read_wstring("FriendshipResult.player_name")?;
        let f_result = r.read_bits(6)? as u8;
        Ok(Self { player_name: f_player_name, result: f_result })
    }
}

impl Message for FriendshipResult {
    const OPCODE: u16 = 0x03C4;
    const NAME: &'static str = "FriendshipResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03CA FriendshipOnlineStatusUpdate (S2C).
///
/// Spec: `spec/protocol/0x03CA-FriendshipOnlineStatusUpdate.md` (status derived).
///
/// Client functions: read `FUN_14009bf10`; handler `FUN_1405e01d0 (world dispatcher case 0x1403f0937)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipOnlineStatusUpdate {
    /// friend `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_1400852f0`)
    pub character: ItemCharacterIdentity,
    /// `0.0` when currently online (`fLastOnline = 0`), else elapsed days offline (`+0x10`, `FUN_14006c1c0`)
    pub last_online_days: f32,
}

impl Wire for FriendshipOnlineStatusUpdate {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.character.encode(w)?;
        w.write_f32(self.last_online_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character = ItemCharacterIdentity::decode(r)?;
        let f_last_online_days = r.read_f32()?;
        Ok(Self { character: f_character, last_online_days: f_last_online_days })
    }
}

impl Message for FriendshipOnlineStatusUpdate {
    const OPCODE: u16 = 0x03CA;
    const NAME: &'static str = "FriendshipOnlineStatusUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03CD FortunesFlipCardRequest (C2S).
///
/// Spec: `spec/protocol/0x03CD-FortunesFlipCardRequest.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; size `FUN_14007d000`; sender `FUN_140729e50 (via FUN_1400161d0 selector 19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FortunesFlipCardRequest {
    /// 0-based fortune card index (0..2, +0x00)
    /// Wire: 32 bits.
    pub card_index: u32,
}

impl Wire for FortunesFlipCardRequest {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.card_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_card_index = r.read_bits(32)? as u32;
        Ok(Self { card_index: f_card_index })
    }
}

impl Message for FortunesFlipCardRequest {
    const OPCODE: u16 = 0x03CD;
    const NAME: &'static str = "FortunesFlipCardRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03CF FortunesCardFlipUpdate (S2C).
///
/// Spec: `spec/protocol/0x03CF-FortunesCardFlipUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400a0bf0 (7 bits)`; handler `FUN_1404d60f0 -> FUN_1407290a0 (status 3 flips newly revealed card, status 0 sets flipped count to 3 and flips remaining cards)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FortunesCardFlipUpdate {
    /// must be true for FUN_1407290a0 to apply the update (+0x00)
    pub valid: bool,
    /// 3 = draw still active, 0 = final flip completing the draw (sets client flipped counter to 3; +0x04)
    /// Wire: 3 bits.
    pub status: u8,
    /// true if card 0 is revealed (+0x08)
    pub card0_flipped: bool,
    /// true if card 1 is revealed (+0x0c)
    pub card1_flipped: bool,
    /// true if card 2 is revealed (+0x10)
    pub card2_flipped: bool,
}

impl Wire for FortunesCardFlipUpdate {
    const MIN_BITS: usize = 1 + 3 + 1 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.valid);
        w.write_uint(self.status as u64, 3, "FortunesCardFlipUpdate.status")?;
        w.write_bool(self.card0_flipped);
        w.write_bool(self.card1_flipped);
        w.write_bool(self.card2_flipped);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_valid = r.read_bool()?;
        let f_status = r.read_bits(3)? as u8;
        let f_card0_flipped = r.read_bool()?;
        let f_card1_flipped = r.read_bool()?;
        let f_card2_flipped = r.read_bool()?;
        Ok(Self { valid: f_valid, status: f_status, card0_flipped: f_card0_flipped, card1_flipped: f_card1_flipped, card2_flipped: f_card2_flipped })
    }
}

impl Message for FortunesCardFlipUpdate {
    const OPCODE: u16 = 0x03CF;
    const NAME: &'static str = "FortunesCardFlipUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03D0 FortunesErrorOrStatus (S2C).
///
/// Spec: `spec/protocol/0x03D0-FortunesErrorOrStatus.md` (status derived).
///
/// Client functions: read `FUN_14007fdc0 (3 bits)`; handler `FUN_1404d60f0 -> FUN_1407291f0 (state 1 -> 11 close; state 5 with status 3 -> state 4 ready)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FortunesErrorOrStatus {
    /// 3-bit status/reset code (+0x00; 0 aborts open in state 1, 3 reverts coin spend in state 5 back to state 4)
    /// Wire: 3 bits.
    pub status: u8,
}

impl Wire for FortunesErrorOrStatus {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.status as u64, 3, "FortunesErrorOrStatus.status")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_status = r.read_bits(3)? as u8;
        Ok(Self { status: f_status })
    }
}

impl Message for FortunesErrorOrStatus {
    const OPCODE: u16 = 0x03D0;
    const NAME: &'static str = "FortunesErrorOrStatus";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03D1 FortunesSessionAndDrawResult (S2C).
///
/// Spec: `spec/protocol/0x03D1-FortunesSessionAndDrawResult.md` (status derived).
///
/// Client functions: read `FUN_1400a0b10 (108 bits)`; handler `FUN_1404d60f0 -> FUN_140728dc0 (state 1: 0 idle or 3 resume; state 5: 3 starts card reveal)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FortunesSessionAndDrawResult {
    /// 3-bit session/draw status (+0x00: 0 idle ready, 3 active 3-card draw)
    /// Wire: 3 bits.
    pub status: u8,
    /// 2-bit visual tier of card 0 (0..2; 2 triggers jackpot FX; +0x04)
    /// Wire: 2 bits.
    pub card0_tier: u8,
    /// 2-bit visual tier of card 1 (0..2; +0x08)
    /// Wire: 2 bits.
    pub card1_tier: u8,
    /// 2-bit visual tier of card 2 (0..2; +0x0c)
    /// Wire: 2 bits.
    pub card2_tier: u8,
    /// raw 12-byte block (FUN_140337160, +0x10..+0x1b): three AccountItem.tbl IDs (must have item2Id != 0 for FUN_14078a1a0)
    pub card_account_item_ids: [u32; 3],
    /// true if card 0 is already revealed (+0x1c)
    pub card0_flipped: bool,
    /// true if card 1 is already revealed (+0x20)
    pub card1_flipped: bool,
    /// true if card 2 is already revealed (+0x24)
    pub card2_flipped: bool,
}

impl Wire for FortunesSessionAndDrawResult {
    const MIN_BITS: usize = 3 + 2 + 2 + 2 + 3 * (32) + 1 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.status as u64, 3, "FortunesSessionAndDrawResult.status")?;
        w.write_uint(self.card0_tier as u64, 2, "FortunesSessionAndDrawResult.card0_tier")?;
        w.write_uint(self.card1_tier as u64, 2, "FortunesSessionAndDrawResult.card1_tier")?;
        w.write_uint(self.card2_tier as u64, 2, "FortunesSessionAndDrawResult.card2_tier")?;
        for e in self.card_account_item_ids.iter() {
            w.put(*e as u64, 32);
        }
        w.write_bool(self.card0_flipped);
        w.write_bool(self.card1_flipped);
        w.write_bool(self.card2_flipped);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_status = r.read_bits(3)? as u8;
        let f_card0_tier = r.read_bits(2)? as u8;
        let f_card1_tier = r.read_bits(2)? as u8;
        let f_card2_tier = r.read_bits(2)? as u8;
        let f_card_account_item_ids = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_card0_flipped = r.read_bool()?;
        let f_card1_flipped = r.read_bool()?;
        let f_card2_flipped = r.read_bool()?;
        Ok(Self { status: f_status, card0_tier: f_card0_tier, card1_tier: f_card1_tier, card2_tier: f_card2_tier, card_account_item_ids: f_card_account_item_ids, card0_flipped: f_card0_flipped, card1_flipped: f_card1_flipped, card2_flipped: f_card2_flipped })
    }
}

impl Message for FortunesSessionAndDrawResult {
    const OPCODE: u16 = 0x03D1;
    const NAME: &'static str = "FortunesSessionAndDrawResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03D2 FortunesLootPoolSnapshot (S2C).
///
/// Spec: `spec/protocol/0x03D2-FortunesLootPoolSnapshot.md` (status derived).
///
/// Client functions: read `FUN_140081f60`; handler `FUN_1404d60f0 -> FUN_1407292a0 (exposed via AccountItemLib.GetFortunesLootList FUN_140766370, which multiplies probabilities by 100.0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FortunesLootPoolSnapshot {
    /// Item2.tbl IDs (FUN_140337160, +0x08)
    pub item_ids: Vec<u32>,
    /// account currency rewards (37 bits each via FUN_140081f00, +0x18)
    pub currencies: Vec<FortunesCurrencyReward>,
    /// 0.0..1.0 probabilities parallel to item_ids (FUN_140337160, +0x28; client multiplies by 100.0 for Lua)
    pub item_probabilities: Vec<f32>,
    /// 0.0..1.0 probabilities parallel to currencies (FUN_140337160, +0x38; client multiplies by 100.0 for Lua)
    pub currency_probabilities: Vec<f32>,
}

impl Wire for FortunesLootPoolSnapshot {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_item_count = self.item_ids.len();
        w.write_count(n_item_count, 32, "FortunesLootPoolSnapshot.item_count")?;
        for e in self.item_ids.iter() {
            w.put(*e as u64, 32);
        }
        let n_currency_count = self.currencies.len();
        w.write_count(n_currency_count, 32, "FortunesLootPoolSnapshot.currency_count")?;
        for e in self.currencies.iter() {
            (*e).encode(w)?;
        }
        let n_item_prob_count = self.item_probabilities.len();
        w.write_count(n_item_prob_count, 32, "FortunesLootPoolSnapshot.item_prob_count")?;
        for e in self.item_probabilities.iter() {
            w.write_f32(*e);
        }
        let n_currency_prob_count = self.currency_probabilities.len();
        w.write_count(n_currency_prob_count, 32, "FortunesLootPoolSnapshot.currency_prob_count")?;
        for e in self.currency_probabilities.iter() {
            w.write_f32(*e);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_item_count = r.read_count(32, 32, "FortunesLootPoolSnapshot.item_count")?;
        let mut f_item_ids = Vec::with_capacity(n_item_count);
        for _ in 0..n_item_count { f_item_ids.push(r.read_bits(32)? as u32); }
        let n_currency_count = r.read_count(32, <FortunesCurrencyReward as Wire>::MIN_BITS, "FortunesLootPoolSnapshot.currency_count")?;
        let mut f_currencies = Vec::with_capacity(n_currency_count);
        for _ in 0..n_currency_count { f_currencies.push(FortunesCurrencyReward::decode(r)?); }
        let n_item_prob_count = r.read_count(32, 32, "FortunesLootPoolSnapshot.item_prob_count")?;
        let mut f_item_probabilities = Vec::with_capacity(n_item_prob_count);
        for _ in 0..n_item_prob_count { f_item_probabilities.push(r.read_f32()?); }
        let n_currency_prob_count = r.read_count(32, 32, "FortunesLootPoolSnapshot.currency_prob_count")?;
        let mut f_currency_probabilities = Vec::with_capacity(n_currency_prob_count);
        for _ in 0..n_currency_prob_count { f_currency_probabilities.push(r.read_f32()?); }
        Ok(Self { item_ids: f_item_ids, currencies: f_currencies, item_probabilities: f_item_probabilities, currency_probabilities: f_currency_probabilities })
    }
}

impl Message for FortunesLootPoolSnapshot {
    const OPCODE: u16 = 0x03D2;
    const NAME: &'static str = "FortunesLootPoolSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03D3 FortunesOpenSessionRequest (C2S).
///
/// Spec: `spec/protocol/0x03D3-FortunesOpenSessionRequest.md` (status derived).
///
/// Client functions: write `FUN_140001ba0 (0 bits)`; size `FUN_140001b70`; sender `FUN_1404d6290 (OpenFortunes, via FUN_1400161d0 selector 19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FortunesOpenSessionRequest {
}

impl Wire for FortunesOpenSessionRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for FortunesOpenSessionRequest {
    const OPCODE: u16 = 0x03D3;
    const NAME: &'static str = "FortunesOpenSessionRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03D4 FortunesSpendCoinRequest (C2S).
///
/// Spec: `spec/protocol/0x03D4-FortunesSpendCoinRequest.md` (status derived).
///
/// Client functions: write `FUN_140001ba0 (0 bits)`; size `FUN_140001b70`; sender `FUN_14072a600 (via FUN_1400161d0 selector 19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FortunesSpendCoinRequest {
}

impl Wire for FortunesSpendCoinRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for FortunesSpendCoinRequest {
    const OPCODE: u16 = 0x03D4;
    const NAME: &'static str = "FortunesSpendCoinRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03DB RealmRedirect (S2C).
///
/// Spec: `spec/protocol/0x03DB-RealmRedirect.md` (status derived).
///
/// Client functions: read `FUN_14007d6a0`; handler `FUN_140037f30 (login handler state 9 -> 10)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmRedirect {
    /// realm server address; FUN_140334bb0(ip, port) builds the connect target
    /// Wire: 32 bits.
    pub ip: u32,
    /// Wire: 16 bits.
    pub port: u16,
    /// 16 bytes stored at DAT_140c635f0+0x1638..0x1647; hashed in FUN_140038120 to derive the connection cipher key and echoed in 0x058F
    pub session: Guid16,
    /// stored at +0x1668; echoed in 0x058F
    /// Wire: 32 bits.
    pub realm_token: u32,
    /// passed to FUN_140011800 and shown in the NetworkStatus event 0x7E105
    pub realm_name: WString,
    /// stored at +0x1684
    /// Wire: 32 bits.
    pub unknown_28: u32,
    /// stored at +0x1688
    /// Wire: 2 bits.
    pub unknown_2c: u8,
    /// stored at +0x168c
    /// Wire: 21 bits.
    pub unknown_30: u32,
}

impl Wire for RealmRedirect {
    const MIN_BITS: usize = 32 + 16 + <Guid16 as Wire>::MIN_BITS + 32 + 8 + 32 + 2 + 21;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.ip as u64, 32);
        w.put(self.port as u64, 16);
        self.session.encode(w)?;
        w.put(self.realm_token as u64, 32);
        w.write_wstring(&self.realm_name, "RealmRedirect.realm_name")?;
        w.put(self.unknown_28 as u64, 32);
        w.write_uint(self.unknown_2c as u64, 2, "RealmRedirect.unknown_2c")?;
        w.write_uint(self.unknown_30 as u64, 21, "RealmRedirect.unknown_30")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_ip = r.read_bits(32)? as u32;
        let f_port = r.read_bits(16)? as u16;
        let f_session = Guid16::decode(r)?;
        let f_realm_token = r.read_bits(32)? as u32;
        let f_realm_name = r.read_wstring("RealmRedirect.realm_name")?;
        let f_unknown_28 = r.read_bits(32)? as u32;
        let f_unknown_2c = r.read_bits(2)? as u8;
        let f_unknown_30 = r.read_bits(21)? as u32;
        Ok(Self { ip: f_ip, port: f_port, session: f_session, realm_token: f_realm_token, realm_name: f_realm_name, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c, unknown_30: f_unknown_30 })
    }
}

impl Message for RealmRedirect {
    const OPCODE: u16 = 0x03DB;
    const NAME: &'static str = "RealmRedirect";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03DC InboundWorldEnvelope (S2C).
///
/// Spec: `spec/protocol/0x03DC-InboundWorldEnvelope.md` (status verified).
///
/// Client functions: read `FUN_140079f70`; receive `FUN_140014f10`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InboundWorldEnvelope {
    /// complete inner frame: u32 inner_size (LE, includes itself), then inner_size - 4 bytes (u16 id + payload). With a cipher, bytes 4.. are transformed in place before decode (FUN_140014f10). inner_size 0 is rejected: the receive handler dereferences the frame pointer.
    pub frame: InnerFrame,
}

impl Wire for InboundWorldEnvelope {
    const MIN_BITS: usize = 48;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.align();
        self.frame.encode(w, "InboundWorldEnvelope.frame")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        r.align();
        let f_frame = InnerFrame::decode(r)?;
        Ok(Self { frame: f_frame })
    }
}

impl Message for InboundWorldEnvelope {
    const OPCODE: u16 = 0x03DC;
    const NAME: &'static str = "InboundWorldEnvelope";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03E1 RealmBroadcast (S2C).
///
/// Spec: `spec/protocol/0x03E1-RealmBroadcast.md` (status verified).
///
/// Client functions: read `FUN_1400a3760`; handlers `FUN_140020ea0, FUN_140045a70 (pregame: fire `RealmBroadcast(text, tier)`); in world inline in the dispatcher (case 0x1403ec722)`; uses `FUN_140003890 (Realm channel line)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmBroadcast {
    /// in world: 0 = high (event `RealmBroadcastTierHigh`), 1 = medium (event `RealmBroadcastTierMedium`), 2 and 3 = no event, chat line only
    /// Wire: 2 bits.
    pub tier: u8,
    /// the text, shown as it is
    pub text: WString,
}

impl Wire for RealmBroadcast {
    const MIN_BITS: usize = 2 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.tier as u64, 2, "RealmBroadcast.tier")?;
        w.write_wstring(&self.text, "RealmBroadcast.text")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tier = r.read_bits(2)? as u8;
        let f_text = r.read_wstring("RealmBroadcast.text")?;
        Ok(Self { tier: f_tier, text: f_text })
    }
}

impl Message for RealmBroadcast {
    const OPCODE: u16 = 0x03E1;
    const NAME: &'static str = "RealmBroadcast";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03EF LoginBlob (S2C).
///
/// Spec: `spec/protocol/0x03EF-LoginBlob.md` (status derived).
///
/// Client functions: read `FUN_14007d790`; handler `FUN_1400370d0 returns 0 without using it`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoginBlob {
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// raw bytes (FUN_140337160)
    pub data: Vec<u8>,
}

impl Wire for LoginBlob {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        let n_length = self.data.len();
        w.write_count(n_length, 32, "LoginBlob.length")?;
        w.write_bytes(&self.data);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let n_length = r.read_count(32, 8, "LoginBlob.length")?;
        let f_data = r.read_bytes(n_length)?;
        Ok(Self { unknown_0: f_unknown_0, data: f_data })
    }
}

impl Message for LoginBlob {
    const OPCODE: u16 = 0x03EF;
    const NAME: &'static str = "LoginBlob";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0405 GroupMemberAdded (S2C).
///
/// Spec: `spec/protocol/0x0405-GroupMemberAdded.md` (status derived).
///
/// Client functions: read `FUN_140083710`; handler `FUN_1406026e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberAdded {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// not read
    /// Wire: 32 bits.
    pub unknown_8: u32,
    pub member: GroupMember,
}

impl Wire for GroupMemberAdded {
    const MIN_BITS: usize = 64 + 32 + <GroupMember as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        self.member.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_member = GroupMember::decode(r)?;
        Ok(Self { group_id: f_group_id, unknown_8: f_unknown_8, member: f_member })
    }
}

impl Message for GroupMemberAdded {
    const OPCODE: u16 = 0x0405;
    const NAME: &'static str = "GroupMemberAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0406 GroupSetFlags (C2S).
///
/// Spec: `spec/protocol/0x0406-GroupSetFlags.md` (status derived).
///
/// Client functions: write `FUN_140082d90`; senders `FUN_140601c10, FUN_140601c90, FUN_140743d70`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupSetFlags {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// complete target group flag word (0x0010/0x0020 join method, 0x0040/0x0080 referral method, 0x0002 raid)
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for GroupSetFlags {
    const MIN_BITS: usize = 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_flags = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, flags: f_flags })
    }
}

impl Message for GroupSetFlags {
    const OPCODE: u16 = 0x0406;
    const NAME: &'static str = "GroupSetFlags";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0408 GroupSetMemberFlags (C2S).
///
/// Spec: `spec/protocol/0x0408-GroupSetMemberFlags.md` (status derived).
///
/// Client functions: write `FUN_140082f10`; senders `FUN_140601d20, FUN_1407432c0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupSetMemberFlags {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// member whose flags change (self for SetReady)
    pub target: CharacterIdentity,
    /// candidate complete new member flag word
    /// Wire: 32 bits.
    pub flags: u32,
    /// bitmask old ^ new
    /// Wire: 32 bits.
    pub changed: u32,
}

impl Wire for GroupSetMemberFlags {
    const MIN_BITS: usize = 64 + <CharacterIdentity as Wire>::MIN_BITS + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        self.target.encode(w)?;
        w.put(self.flags as u64, 32);
        w.put(self.changed as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_target = CharacterIdentity::decode(r)?;
        let f_flags = r.read_bits(32)? as u32;
        let f_changed = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, target: f_target, flags: f_flags, changed: f_changed })
    }
}

impl Message for GroupSetMemberFlags {
    const OPCODE: u16 = 0x0408;
    const NAME: &'static str = "GroupSetMemberFlags";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0410 GroupFlagsChanged (S2C).
///
/// Spec: `spec/protocol/0x0410-GroupFlagsChanged.md` (status derived).
///
/// Client functions: read `FUN_140083850`; handler `FUN_140602ca0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupFlagsChanged {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// not read
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for GroupFlagsChanged {
    const MIN_BITS: usize = 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        w.put(self.flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, unknown_8: f_unknown_8, flags: f_flags })
    }
}

impl Message for GroupFlagsChanged {
    const OPCODE: u16 = 0x0410;
    const NAME: &'static str = "GroupFlagsChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0412 GroupSetInstanceDifficulty (C2S).
///
/// Spec: `spec/protocol/0x0412-GroupSetInstanceDifficulty.md` (status verified).
///
/// Client functions: write `FUN_1400833f0`; senders `GroupLib.SetInstanceDifficulty FUN_140743f30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupSetInstanceDifficulty {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// GroupLib.Difficulty: Normal 0, Veteran 1
    /// Wire: 2 bits.
    pub difficulty: u8,
}

impl Wire for GroupSetInstanceDifficulty {
    const MIN_BITS: usize = 64 + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.write_uint(self.difficulty as u64, 2, "GroupSetInstanceDifficulty.difficulty")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_difficulty = r.read_bits(2)? as u8;
        Ok(Self { group_id: f_group_id, difficulty: f_difficulty })
    }
}

impl Message for GroupSetInstanceDifficulty {
    const OPCODE: u16 = 0x0412;
    const NAME: &'static str = "GroupSetInstanceDifficulty";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0416 GroupInvite (C2S).
///
/// Spec: `spec/protocol/0x0416-GroupInvite.md` (status verified).
///
/// Client functions: write `FUN_14007e4b0`; senders `GroupLib.Invite FUN_140742950, Unit:InviteToGroup FUN_140660130`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupInvite {
    /// character name; nothing is sent when empty
    pub name: WString,
    /// empty for the own realm
    pub realm: WString,
}

impl Wire for GroupInvite {
    const MIN_BITS: usize = 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.name, "GroupInvite.name")?;
        w.write_wstring(&self.realm, "GroupInvite.realm")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_name = r.read_wstring("GroupInvite.name")?;
        let f_realm = r.read_wstring("GroupInvite.realm")?;
        Ok(Self { name: f_name, realm: f_realm })
    }
}

impl Message for GroupInvite {
    const OPCODE: u16 = 0x0416;
    const NAME: &'static str = "GroupInvite";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x041A GroupInviteResponse (C2S).
///
/// Spec: `spec/protocol/0x041A-GroupInviteResponse.md` (status verified).
///
/// Client functions: write `FUN_1400847b0`; senders `AcceptInvite FUN_1406019a0, DeclineInvite FUN_140601a50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupInviteResponse {
    /// the pending invite's group id (from 0x041F)
    /// Wire: 64 bits.
    pub group_id: u64,
    pub accept: bool,
    /// 1 << role for each role < 3 (0 on decline)
    /// Wire: 32 bits.
    pub roles: u32,
}

impl Wire for GroupInviteResponse {
    const MIN_BITS: usize = 64 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.write_bool(self.accept);
        w.put(self.roles as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_accept = r.read_bool()?;
        let f_roles = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, accept: f_accept, roles: f_roles })
    }
}

impl Message for GroupInviteResponse {
    const OPCODE: u16 = 0x041A;
    const NAME: &'static str = "GroupInviteResponse";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x041D GroupInviteResult (S2C).
///
/// Spec: `spec/protocol/0x041D-GroupInviteResult.md` (status derived).
///
/// Client functions: read `FUN_1400845c0`; handler `FUN_140602180`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupInviteResult {
    /// not read by handler
    /// Wire: 64 bits.
    pub group_id: u64,
    pub name: WString,
    /// GroupLib.Result (FUN_140744d60); 10 ExpiredInvitee clears pending invite
    /// Wire: 5 bits.
    pub result: u8,
}

impl Wire for GroupInviteResult {
    const MIN_BITS: usize = 64 + 8 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.write_wstring(&self.name, "GroupInviteResult.name")?;
        w.write_uint(self.result as u64, 5, "GroupInviteResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_name = r.read_wstring("GroupInviteResult.name")?;
        let f_result = r.read_bits(5)? as u8;
        Ok(Self { group_id: f_group_id, name: f_name, result: f_result })
    }
}

impl Message for GroupInviteResult {
    const OPCODE: u16 = 0x041D;
    const NAME: &'static str = "GroupInviteResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x041F GroupInvited (S2C).
///
/// Spec: `spec/protocol/0x041F-GroupInvited.md` (status derived).
///
/// Client functions: read `FUN_140084390`; handler `FUN_1406021e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupInvited {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// index into members
    /// Wire: 32 bits.
    pub leader_index: u32,
    /// index into members: Group_Invited(members[inviter].name)
    /// Wire: 32 bits.
    pub inviter_index: u32,
    pub members: Vec<GroupMemberInfo>,
}

impl Wire for GroupInvited {
    const MIN_BITS: usize = 64 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.leader_index as u64, 32);
        w.put(self.inviter_index as u64, 32);
        let n_member_count = self.members.len();
        w.write_count(n_member_count, 32, "GroupInvited.member_count")?;
        for e in self.members.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_leader_index = r.read_bits(32)? as u32;
        let f_inviter_index = r.read_bits(32)? as u32;
        let n_member_count = r.read_count(32, <GroupMemberInfo as Wire>::MIN_BITS, "GroupInvited.member_count")?;
        let mut f_members = Vec::with_capacity(n_member_count);
        for _ in 0..n_member_count { f_members.push(GroupMemberInfo::decode(r)?); }
        Ok(Self { group_id: f_group_id, leader_index: f_leader_index, inviter_index: f_inviter_index, members: f_members })
    }
}

impl Message for GroupInvited {
    const OPCODE: u16 = 0x041F;
    const NAME: &'static str = "GroupInvited";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0427 GroupJoined (S2C).
///
/// Spec: `spec/protocol/0x0427-GroupJoined.md` (status derived).
///
/// Client functions: read `FUN_1400844f0`; handler `FUN_140602320: flags & 1 clear (or no group): becomes the primary; never re-send a group the client has without 0x042D first`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupJoined {
    /// the receiving character
    pub self_identity: CharacterIdentity,
    pub group: GroupInfo,
}

impl Wire for GroupJoined {
    const MIN_BITS: usize = <CharacterIdentity as Wire>::MIN_BITS + <GroupInfo as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.self_identity.encode(w)?;
        self.group.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_self_identity = CharacterIdentity::decode(r)?;
        let f_group = GroupInfo::decode(r)?;
        Ok(Self { self_identity: f_self_identity, group: f_group })
    }
}

impl Message for GroupJoined {
    const OPCODE: u16 = 0x0427;
    const NAME: &'static str = "GroupJoined";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0428 GroupKick (C2S).
///
/// Spec: `spec/protocol/0x0428-GroupKick.md` (status derived).
///
/// Client functions: write `FUN_140083320`; senders `GroupLib.Kick FUN_140601ad0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupKick {
    /// Wire: 64 bits.
    pub group_id: u64,
    pub target: CharacterIdentity,
}

impl Wire for GroupKick {
    const MIN_BITS: usize = 64 + <CharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        self.target.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_target = CharacterIdentity::decode(r)?;
        Ok(Self { group_id: f_group_id, target: f_target })
    }
}

impl Message for GroupKick {
    const OPCODE: u16 = 0x0428;
    const NAME: &'static str = "GroupKick";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x042B GroupLeave (C2S).
///
/// Spec: `spec/protocol/0x042B-GroupLeave.md` (status derived).
///
/// Client functions: write `FUN_140082c10`; senders `LeaveGroup FUN_140743070, DisbandGroup FUN_140742af0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupLeave {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// 0 leave, 1 disband
    pub disband: bool,
}

impl Wire for GroupLeave {
    const MIN_BITS: usize = 64 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.write_bool(self.disband);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_disband = r.read_bool()?;
        Ok(Self { group_id: f_group_id, disband: f_disband })
    }
}

impl Message for GroupLeave {
    const OPCODE: u16 = 0x042B;
    const NAME: &'static str = "GroupLeave";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x042D GroupLeft (S2C).
///
/// Spec: `spec/protocol/0x042D-GroupLeft.md` (status verified).
///
/// Client functions: read `FUN_140084570`; handler `FUN_140602ae0: Group_Left(reason)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupLeft {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// GroupLib.RemoveReason; NEVER 2 (GroupDisplay raises a Lua error)
    /// Wire: 4 bits.
    pub reason: u8,
}

impl Wire for GroupLeft {
    const MIN_BITS: usize = 64 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.write_uint(self.reason as u64, 4, "GroupLeft.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_reason = r.read_bits(4)? as u8;
        Ok(Self { group_id: f_group_id, reason: f_reason })
    }
}

impl Message for GroupLeft {
    const OPCODE: u16 = 0x042D;
    const NAME: &'static str = "GroupLeft";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x042E GroupSetLootRules (C2S).
///
/// Spec: `spec/protocol/0x042E-GroupSetLootRules.md` (status derived).
///
/// Client functions: write `FUN_140083580`; senders `GroupLib.SetLootRules FUN_140743ff0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupSetLootRules {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// Wire: 3 bits.
    pub loot_rule: u8,
    /// Wire: 3 bits.
    pub threshold_rule: u8,
    /// Wire: 4 bits.
    pub threshold_quality: u8,
    /// Wire: 2 bits.
    pub harvest_rule: u8,
}

impl Wire for GroupSetLootRules {
    const MIN_BITS: usize = 64 + 3 + 3 + 4 + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.write_uint(self.loot_rule as u64, 3, "GroupSetLootRules.loot_rule")?;
        w.write_uint(self.threshold_rule as u64, 3, "GroupSetLootRules.threshold_rule")?;
        w.write_uint(self.threshold_quality as u64, 4, "GroupSetLootRules.threshold_quality")?;
        w.write_uint(self.harvest_rule as u64, 2, "GroupSetLootRules.harvest_rule")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_loot_rule = r.read_bits(3)? as u8;
        let f_threshold_rule = r.read_bits(3)? as u8;
        let f_threshold_quality = r.read_bits(4)? as u8;
        let f_harvest_rule = r.read_bits(2)? as u8;
        Ok(Self { group_id: f_group_id, loot_rule: f_loot_rule, threshold_rule: f_threshold_rule, threshold_quality: f_threshold_quality, harvest_rule: f_harvest_rule })
    }
}

impl Message for GroupSetLootRules {
    const OPCODE: u16 = 0x042E;
    const NAME: &'static str = "GroupSetLootRules";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x042F GroupLootRulesChanged (S2C).
///
/// Spec: `spec/protocol/0x042F-GroupLootRulesChanged.md` (status derived).
///
/// Client functions: read `FUN_140083bb0`; handler `FUN_140603560`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupLootRulesChanged {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// not read
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// Wire: 3 bits.
    pub loot_rule: u8,
    /// Wire: 3 bits.
    pub threshold_rule: u8,
    /// Wire: 4 bits.
    pub threshold_quality: u8,
    /// Wire: 2 bits.
    pub harvest_rule: u8,
}

impl Wire for GroupLootRulesChanged {
    const MIN_BITS: usize = 64 + 32 + 3 + 3 + 4 + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        w.write_uint(self.loot_rule as u64, 3, "GroupLootRulesChanged.loot_rule")?;
        w.write_uint(self.threshold_rule as u64, 3, "GroupLootRulesChanged.threshold_rule")?;
        w.write_uint(self.threshold_quality as u64, 4, "GroupLootRulesChanged.threshold_quality")?;
        w.write_uint(self.harvest_rule as u64, 2, "GroupLootRulesChanged.harvest_rule")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_loot_rule = r.read_bits(3)? as u8;
        let f_threshold_rule = r.read_bits(3)? as u8;
        let f_threshold_quality = r.read_bits(4)? as u8;
        let f_harvest_rule = r.read_bits(2)? as u8;
        Ok(Self { group_id: f_group_id, unknown_8: f_unknown_8, loot_rule: f_loot_rule, threshold_rule: f_threshold_rule, threshold_quality: f_threshold_quality, harvest_rule: f_harvest_rule })
    }
}

impl Message for GroupLootRulesChanged {
    const OPCODE: u16 = 0x042F;
    const NAME: &'static str = "GroupLootRulesChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0432 GroupSetTargetMarker (C2S).
///
/// Spec: `spec/protocol/0x0432-GroupSetTargetMarker.md` (status derived).
///
/// Client functions: write `FUN_14007ec70`; senders `FUN_1406020b0, FUN_140661770`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupSetTargetMarker {
    /// TargetMarker.tbl id (1..=8)
    /// Wire: 32 bits.
    pub marker_id: u32,
    /// 0 clears marker_id
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for GroupSetTargetMarker {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.marker_id as u64, 32);
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_marker_id = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { marker_id: f_marker_id, unit_id: f_unit_id })
    }
}

impl Message for GroupSetTargetMarker {
    const OPCODE: u16 = 0x0432;
    const NAME: &'static str = "GroupSetTargetMarker";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0437 GroupMemberFlagsChanged (S2C).
///
/// Spec: `spec/protocol/0x0437-GroupMemberFlagsChanged.md` (status derived).
///
/// Client functions: read `FUN_1400838c0`; handler `FUN_140602d20`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberFlagsChanged {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// not read
    /// Wire: 32 bits.
    pub unknown_8: u32,
    pub member: CharacterIdentity,
    /// the member's whole flag word (0x8 disconnected, 0x800 ready, 0x4000 has set ready, ...)
    /// Wire: 32 bits.
    pub flags: u32,
    pub from_promotion: bool,
}

impl Wire for GroupMemberFlagsChanged {
    const MIN_BITS: usize = 64 + 32 + <CharacterIdentity as Wire>::MIN_BITS + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        self.member.encode(w)?;
        w.put(self.flags as u64, 32);
        w.write_bool(self.from_promotion);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_member = CharacterIdentity::decode(r)?;
        let f_flags = r.read_bits(32)? as u32;
        let f_from_promotion = r.read_bool()?;
        Ok(Self { group_id: f_group_id, unknown_8: f_unknown_8, member: f_member, flags: f_flags, from_promotion: f_from_promotion })
    }
}

impl Message for GroupMemberFlagsChanged {
    const OPCODE: u16 = 0x0437;
    const NAME: &'static str = "GroupMemberFlagsChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0443 GroupActionResult (S2C).
///
/// Spec: `spec/protocol/0x0443-GroupActionResult.md` (status verified).
///
/// Client functions: read `FUN_1400850c0`; handler `FUN_140604e20`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupActionResult {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// must be a current member, else nothing fires
    pub member: CharacterIdentity,
    /// GroupLib.ActionResult
    /// Wire: 6 bits.
    pub result: u8,
}

impl Wire for GroupActionResult {
    const MIN_BITS: usize = 64 + <CharacterIdentity as Wire>::MIN_BITS + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        self.member.encode(w)?;
        w.write_uint(self.result as u64, 6, "GroupActionResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_member = CharacterIdentity::decode(r)?;
        let f_result = r.read_bits(6)? as u8;
        Ok(Self { group_id: f_group_id, member: f_member, result: f_result })
    }
}

impl Message for GroupActionResult {
    const OPCODE: u16 = 0x0443;
    const NAME: &'static str = "GroupActionResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0446 GroupPromote (C2S).
///
/// Spec: `spec/protocol/0x0446-GroupPromote.md` (status derived).
///
/// Client functions: write `FUN_140083320`; senders `GroupLib.Promote FUN_140601b80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupPromote {
    /// Wire: 64 bits.
    pub group_id: u64,
    pub target: CharacterIdentity,
}

impl Wire for GroupPromote {
    const MIN_BITS: usize = 64 + <CharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        self.target.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_target = CharacterIdentity::decode(r)?;
        Ok(Self { group_id: f_group_id, target: f_target })
    }
}

impl Message for GroupPromote {
    const OPCODE: u16 = 0x0446;
    const NAME: &'static str = "GroupPromote";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0447 GroupLeaderChanged (S2C).
///
/// Spec: `spec/protocol/0x0447-GroupLeaderChanged.md` (status derived).
///
/// Client functions: read `FUN_140083ac0`; handler `FUN_1406031d0: Group_MemberPromoted`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupLeaderChanged {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// not read
    /// Wire: 32 bits.
    pub unknown_8: u32,
    pub leader: CharacterIdentity,
}

impl Wire for GroupLeaderChanged {
    const MIN_BITS: usize = 64 + 32 + <CharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        self.leader.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_leader = CharacterIdentity::decode(r)?;
        Ok(Self { group_id: f_group_id, unknown_8: f_unknown_8, leader: f_leader })
    }
}

impl Message for GroupLeaderChanged {
    const OPCODE: u16 = 0x0447;
    const NAME: &'static str = "GroupLeaderChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x044A GroupReadyCheckStart (C2S).
///
/// Spec: `spec/protocol/0x044A-GroupReadyCheckStart.md` (status derived).
///
/// Client functions: write `FUN_14007e540`; senders `GroupLib.ReadyCheck FUN_140743c20 -> FUN_140602020`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupReadyCheckStart {
    /// Wire: 64 bits.
    pub group_id: u64,
    pub message: WString,
}

impl Wire for GroupReadyCheckStart {
    const MIN_BITS: usize = 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.write_wstring(&self.message, "GroupReadyCheckStart.message")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_message = r.read_wstring("GroupReadyCheckStart.message")?;
        Ok(Self { group_id: f_group_id, message: f_message })
    }
}

impl Message for GroupReadyCheckStart {
    const OPCODE: u16 = 0x044A;
    const NAME: &'static str = "GroupReadyCheckStart";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x044C GroupReadyCheckStarted (S2C).
///
/// Spec: `spec/protocol/0x044C-GroupReadyCheckStarted.md` (status verified).
///
/// Client functions: read `FUN_140084450`; handler `FUN_140603970: GameFormula 1128 timer (15000 ms)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupReadyCheckStarted {
    /// Wire: 64 bits.
    pub group_id: u64,
    pub initiator: CharacterIdentity,
    pub message: WString,
}

impl Wire for GroupReadyCheckStarted {
    const MIN_BITS: usize = 64 + <CharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        self.initiator.encode(w)?;
        w.write_wstring(&self.message, "GroupReadyCheckStarted.message")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_initiator = CharacterIdentity::decode(r)?;
        let f_message = r.read_wstring("GroupReadyCheckStarted.message")?;
        Ok(Self { group_id: f_group_id, initiator: f_initiator, message: f_message })
    }
}

impl Message for GroupReadyCheckStarted {
    const OPCODE: u16 = 0x044C;
    const NAME: &'static str = "GroupReadyCheckStarted";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0450 GroupMemberRemoved (S2C).
///
/// Spec: `spec/protocol/0x0450-GroupMemberRemoved.md` (status derived).
///
/// Client functions: read `FUN_140083790`; handler `FUN_1406027e0: Group_Remove(name, reason)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberRemoved {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// not read
    /// Wire: 32 bits.
    pub unknown_8: u32,
    pub member: CharacterIdentity,
    /// GroupLib.RemoveReason: 1 Kicked, 2 Disconnected, 3 Left, 4 Disband, 5 RemovedByServer, 6 VoteKicked, 9 RemovedByServerForPvPFlag
    /// Wire: 4 bits.
    pub reason: u8,
}

impl Wire for GroupMemberRemoved {
    const MIN_BITS: usize = 64 + 32 + <CharacterIdentity as Wire>::MIN_BITS + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        self.member.encode(w)?;
        w.write_uint(self.reason as u64, 4, "GroupMemberRemoved.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_member = CharacterIdentity::decode(r)?;
        let f_reason = r.read_bits(4)? as u8;
        Ok(Self { group_id: f_group_id, unknown_8: f_unknown_8, member: f_member, reason: f_reason })
    }
}

impl Message for GroupMemberRemoved {
    const OPCODE: u16 = 0x0450;
    const NAME: &'static str = "GroupMemberRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x045B GroupTargetMarkerSet (S2C).
///
/// Spec: `spec/protocol/0x045B-GroupTargetMarkerSet.md` (status derived).
///
/// Client functions: read `FUN_1400846d0`; handler `FUN_1406014b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupTargetMarkerSet {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// TargetMarker.tbl id (1..=8)
    /// Wire: 32 bits.
    pub marker_id: u32,
    /// 0 clears marker_id
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for GroupTargetMarkerSet {
    const MIN_BITS: usize = 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.put(self.marker_id as u64, 32);
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_marker_id = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, marker_id: f_marker_id, unit_id: f_unit_id })
    }
}

impl Message for GroupTargetMarkerSet {
    const OPCODE: u16 = 0x045B;
    const NAME: &'static str = "GroupTargetMarkerSet";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x045E QuestShareResponse (C2S).
///
/// Spec: `spec/protocol/0x045E-QuestShareResponse.md` (status verified).
///
/// Client functions: write `FUN_140084bb0`; size `FUN_140084ba0`; sender `FUN_1406683d0 (`Quest:AcceptShare`), FUN_140668420 (`Quest:RejectShare`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestShareResponse {
    /// always 0: both senders leave it zero, so the server must remember the pending offer
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// 1 = accept, 0 = decline
    pub accept: bool,
}

impl Wire for QuestShareResponse {
    const MIN_BITS: usize = 15 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestShareResponse.quest_id")?;
        w.write_bool(self.accept);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_accept = r.read_bool()?;
        Ok(Self { quest_id: f_quest_id, accept: f_accept })
    }
}

impl Message for QuestShareResponse {
    const OPCODE: u16 = 0x045E;
    const NAME: &'static str = "QuestShareResponse";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x045F QuestShare (C2S).
///
/// Spec: `spec/protocol/0x045F-QuestShare.md` (status verified).
///
/// Client functions: write `FUN_14007eea0`; size `FUN_14007c610`; sender `FUN_140668520 (`Quest:Share`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestShare {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40)
    /// Wire: 15 bits.
    pub quest_id: u16,
}

impl Wire for QuestShare {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestShare.quest_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        Ok(Self { quest_id: f_quest_id })
    }
}

impl Message for QuestShare {
    const OPCODE: u16 = 0x045F;
    const NAME: &'static str = "QuestShare";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0461 QuestShareResult (S2C).
///
/// Spec: `spec/protocol/0x0461-QuestShareResult.md` (status verified).
///
/// Client functions: read `FUN_140084fe0`; handler `FUN_140603610 (world dispatcher case 0x1403f077e)`; uses `FUN_14079fc20 (text id by kind and code), FUN_140003890 (chat line)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestShareResult {
    /// `Quest2.tbl` row id (quest lookup FUN_1405a8a40); printed as a quest link (`quest` argument)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// 1, 2 or 3: selects one of three code-to-text maps (DAT_140c7f758, DAT_140c7f778, DAT_140c7f798); other values print nothing. The maps' contents were not read
    /// Wire: 3 bits.
    pub kind: u8,
    /// key into the chosen map; the value is a localized text id
    /// Wire: 32 bits.
    pub code: u32,
    /// the player the line is about; when the unit is not known the local player is used
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for QuestShareResult {
    const MIN_BITS: usize = 15 + 3 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestShareResult.quest_id")?;
        w.write_uint(self.kind as u64, 3, "QuestShareResult.kind")?;
        w.put(self.code as u64, 32);
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_kind = r.read_bits(3)? as u8;
        let f_code = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { quest_id: f_quest_id, kind: f_kind, code: f_code, unit_id: f_unit_id })
    }
}

impl Message for QuestShareResult {
    const OPCODE: u16 = 0x0461;
    const NAME: &'static str = "QuestShareResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0466 GroupMemberStats (S2C).
///
/// Spec: `spec/protocol/0x0466-GroupMemberStats.md` (status derived).
///
/// Client functions: read `FUN_140083d30`; handler `FUN_140603380 (world dispatcher case 0x1403f067b) -> FUN_140607490`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberStats {
    /// matched against the primary group (+0x48), then the secondary; no match: ignored
    /// Wire: 64 bits.
    pub group_id: u64,
    /// MUST be a member the client has: FUN_140603380 applies to the looked-up member without a null check
    pub member: CharacterIdentity,
    /// member+0x78 (Lua nLevel)
    /// Wire: 7 bits.
    pub level: u8,
    /// member+0x7C (Lua nEffectiveLevel)
    /// Wire: 7 bits.
    pub effective_level: u8,
    /// member+0x98 (the slot GroupMemberInfo.unknown_20 fills on add); not traced
    /// Wire: 17 bits.
    pub unknown_1c: u32,
    /// member+0x9C as float (GroupMemberInfo.unknown_24's slot); not traced
    pub unknown_20: F16,
    /// member+0x84, raw copy; not traced
    pub unknown_22: [GroupMemberShortStat; 5],
    pub health: F16,
    pub health_max: F16,
    pub shield: F16,
    pub shield_max: F16,
    pub interrupt_armor: F16,
    pub interrupt_armor_max: F16,
    pub absorption: F16,
    pub absorption_max: F16,
    pub mana: F16,
    pub mana_max: F16,
    pub healing_absorb: F16,
    pub healing_absorb_max: F16,
    /// member+0xEC: the member's occupied phases. GetMemberVisibility.bCanISee = this & world+0x6750 (the local player's visible mask) != 0 (FUN_140744860). Spec name phases_i_see
    /// Wire: 32 bits.
    pub phases_occupied: u32,
    /// member+0xF0: the member's visible phases. bCanSeeMe = this & world+0x674C (the local player's occupied mask) != 0. Spec name phases_see_me
    /// Wire: 32 bits.
    pub phases_visible: u32,
    /// member+0x70 (Lua ePathType)
    /// Wire: 3 bits.
    pub path: u8,
}

impl Wire for GroupMemberStats {
    const MIN_BITS: usize = 64 + <CharacterIdentity as Wire>::MIN_BITS + 7 + 7 + 17 + 16 + 5 * (<GroupMemberShortStat as Wire>::MIN_BITS) + 16 + 16 + 16 + 16 + 16 + 16 + 16 + 16 + 16 + 16 + 16 + 16 + 32 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        self.member.encode(w)?;
        w.write_uint(self.level as u64, 7, "GroupMemberStats.level")?;
        w.write_uint(self.effective_level as u64, 7, "GroupMemberStats.effective_level")?;
        w.write_uint(self.unknown_1c as u64, 17, "GroupMemberStats.unknown_1c")?;
        w.put(self.unknown_20.0 as u64, 16);
        for e in self.unknown_22.iter() {
            (*e).encode(w)?;
        }
        w.put(self.health.0 as u64, 16);
        w.put(self.health_max.0 as u64, 16);
        w.put(self.shield.0 as u64, 16);
        w.put(self.shield_max.0 as u64, 16);
        w.put(self.interrupt_armor.0 as u64, 16);
        w.put(self.interrupt_armor_max.0 as u64, 16);
        w.put(self.absorption.0 as u64, 16);
        w.put(self.absorption_max.0 as u64, 16);
        w.put(self.mana.0 as u64, 16);
        w.put(self.mana_max.0 as u64, 16);
        w.put(self.healing_absorb.0 as u64, 16);
        w.put(self.healing_absorb_max.0 as u64, 16);
        w.put(self.phases_occupied as u64, 32);
        w.put(self.phases_visible as u64, 32);
        w.write_uint(self.path as u64, 3, "GroupMemberStats.path")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_member = CharacterIdentity::decode(r)?;
        let f_level = r.read_bits(7)? as u8;
        let f_effective_level = r.read_bits(7)? as u8;
        let f_unknown_1c = r.read_bits(17)? as u32;
        let f_unknown_20 = F16(r.read_bits(16)? as u16);
        let f_unknown_22 = [GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?];
        let f_health = F16(r.read_bits(16)? as u16);
        let f_health_max = F16(r.read_bits(16)? as u16);
        let f_shield = F16(r.read_bits(16)? as u16);
        let f_shield_max = F16(r.read_bits(16)? as u16);
        let f_interrupt_armor = F16(r.read_bits(16)? as u16);
        let f_interrupt_armor_max = F16(r.read_bits(16)? as u16);
        let f_absorption = F16(r.read_bits(16)? as u16);
        let f_absorption_max = F16(r.read_bits(16)? as u16);
        let f_mana = F16(r.read_bits(16)? as u16);
        let f_mana_max = F16(r.read_bits(16)? as u16);
        let f_healing_absorb = F16(r.read_bits(16)? as u16);
        let f_healing_absorb_max = F16(r.read_bits(16)? as u16);
        let f_phases_occupied = r.read_bits(32)? as u32;
        let f_phases_visible = r.read_bits(32)? as u32;
        let f_path = r.read_bits(3)? as u8;
        Ok(Self { group_id: f_group_id, member: f_member, level: f_level, effective_level: f_effective_level, unknown_1c: f_unknown_1c, unknown_20: f_unknown_20, unknown_22: f_unknown_22, health: f_health, health_max: f_health_max, shield: f_shield, shield_max: f_shield_max, interrupt_armor: f_interrupt_armor, interrupt_armor_max: f_interrupt_armor_max, absorption: f_absorption, absorption_max: f_absorption_max, mana: f_mana, mana_max: f_mana_max, healing_absorb: f_healing_absorb, healing_absorb_max: f_healing_absorb_max, phases_occupied: f_phases_occupied, phases_visible: f_phases_visible, path: f_path })
    }
}

impl Message for GroupMemberStats {
    const OPCODE: u16 = 0x0466;
    const NAME: &'static str = "GroupMemberStats";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0467 GroupMemberPlace (S2C).
///
/// Spec: `spec/protocol/0x0467-GroupMemberLocation.md` (status derived).
///
/// Client functions: read `FUN_1400841d0 -> FUN_1400a8bf0`; handler `FUN_140603450`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberPlace {
    /// Wire: 64 bits.
    pub group_id: u64,
    pub member: CharacterIdentity,
    pub location: GroupMemberLocation,
    pub in_group_instance: bool,
}

impl Wire for GroupMemberPlace {
    const MIN_BITS: usize = 64 + <CharacterIdentity as Wire>::MIN_BITS + <GroupMemberLocation as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        self.member.encode(w)?;
        self.location.encode(w)?;
        w.write_bool(self.in_group_instance);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_member = CharacterIdentity::decode(r)?;
        let f_location = GroupMemberLocation::decode(r)?;
        let f_in_group_instance = r.read_bool()?;
        Ok(Self { group_id: f_group_id, member: f_member, location: f_location, in_group_instance: f_in_group_instance })
    }
}

impl Message for GroupMemberPlace {
    const OPCODE: u16 = 0x0467;
    const NAME: &'static str = "GroupMemberPlace";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0469 GroupMemberPositions (S2C).
///
/// Spec: `spec/protocol/0x0469-GroupMemberPositions.md` (status derived).
///
/// Client functions: read `FUN_140084030`; handler `FUN_140426bc0 (Group_UpdatePosition)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberPositions {
    /// Wire: 64 bits.
    pub group_id: u64,
    /// Wire: 15 bits.
    pub world_id: u16,
    pub members: Vec<CharacterIdentity>,
    pub positions: Vec<GroupWorldPosition>,
    pub zone_ids: Vec<u32>,
    pub combat_flags: Vec<u32>,
}

impl Wire for GroupMemberPositions {
    const MIN_BITS: usize = 64 + 15 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id as u64, 64);
        w.write_uint(self.world_id as u64, 15, "GroupMemberPositions.world_id")?;
        let n_count = self.members.len();
        if self.positions.len() != n_count { return Err(EncodeError::CountMismatch { field: "GroupMemberPositions.count", a: n_count, b: self.positions.len() }); }
        if self.zone_ids.len() != n_count { return Err(EncodeError::CountMismatch { field: "GroupMemberPositions.count", a: n_count, b: self.zone_ids.len() }); }
        if self.combat_flags.len() != n_count { return Err(EncodeError::CountMismatch { field: "GroupMemberPositions.count", a: n_count, b: self.combat_flags.len() }); }
        w.write_count(n_count, 32, "GroupMemberPositions.count")?;
        for e in self.members.iter() {
            (*e).encode(w)?;
        }
        for e in self.positions.iter() {
            (*e).encode(w)?;
        }
        for e in self.zone_ids.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.combat_flags.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)? as u64;
        let f_world_id = r.read_bits(15)? as u16;
        let n_count = r.read_count(32, (<CharacterIdentity as Wire>::MIN_BITS) + (<GroupWorldPosition as Wire>::MIN_BITS) + (32) + (32), "GroupMemberPositions.count")?;
        let mut f_members = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_members.push(CharacterIdentity::decode(r)?); }
        let mut f_positions = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_positions.push(GroupWorldPosition::decode(r)?); }
        let mut f_zone_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_zone_ids.push(r.read_bits(32)? as u32); }
        let mut f_combat_flags = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_combat_flags.push(r.read_bits(32)? as u32); }
        Ok(Self { group_id: f_group_id, world_id: f_world_id, members: f_members, positions: f_positions, zone_ids: f_zone_ids, combat_flags: f_combat_flags })
    }
}

impl Message for GroupMemberPositions {
    const OPCODE: u16 = 0x0469;
    const NAME: &'static str = "GroupMemberPositions";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04DB AbilityButton (C2S).
///
/// Spec: `spec/protocol/0x04DB-AbilityButton.md` (status derived).
///
/// Client functions: write `FUN_140093580 (16 bits from +0, 32 bits from +4, 1 bit from the dword at +8)`; size `FUN_140093570`; sender `FUN_1403bd3d0 (press, bool 1), FUN_1403bd8b0 (release, bool 0); FUN_14039eaf0 (the queued-action executor)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityButton {
    /// the ability's index in the client's ability list: the `location.slot` of its location-4 record (0x025E / 0x0111), read back from the entry (vtable +0x20 -> +4)
    /// Wire: 16 bits.
    pub ability_index: u16,
    /// the unit the client's targeting chose for the spell (FUN_14055bdc0 -> +8), 0 for none
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// 1 = the button went down (cast), 0 = it came up (the end of a held or charged cast)
    pub pressed: bool,
}

impl Wire for AbilityButton {
    const MIN_BITS: usize = 16 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.ability_index as u64, 16);
        w.put(self.target_unit_id as u64, 32);
        w.write_bool(self.pressed);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_ability_index = r.read_bits(16)? as u16;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_pressed = r.read_bool()?;
        Ok(Self { ability_index: f_ability_index, target_unit_id: f_target_unit_id, pressed: f_pressed })
    }
}

impl Message for AbilityButton {
    const OPCODE: u16 = 0x04DB;
    const NAME: &'static str = "AbilityButton";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04DD HousingPlacedResidences (S2C).
///
/// Spec: `spec/protocol/0x04DD-HousingPlacedResidences.md` (status verified).
///
/// Client functions: read `FUN_14009eee0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlacedResidences {
    pub entries: Vec<HousingPlacedResidence>,
}

impl Wire for HousingPlacedResidences {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "HousingPlacedResidences.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <HousingPlacedResidence as Wire>::MIN_BITS, "HousingPlacedResidences.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(HousingPlacedResidence::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for HousingPlacedResidences {
    const OPCODE: u16 = 0x04DD;
    const NAME: &'static str = "HousingPlacedResidences";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04DE HousingDecorRecords (S2C).
///
/// Spec: `spec/protocol/0x04DE-HousingDecorRecords.md` (status derived).
///
/// Client functions: read `FUN_14009e720`; handler `FUN_1404baad0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingDecorRecords {
    /// residence+0x1F4: more decor still to come; the load gate waits while non-zero, so the last chunk carries 0
    /// Wire: 32 bits.
    pub pending: u32,
    /// never empty: the handler reads the first record before the count
    pub entries: Vec<DecorEntry>,
}

impl Wire for HousingDecorRecords {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "HousingDecorRecords.count")?;
        w.put(self.pending as u64, 32);
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <DecorEntry as Wire>::MIN_BITS, "HousingDecorRecords.count")?;
        let f_pending = r.read_bits(32)? as u32;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(DecorEntry::decode(r)?); }
        Ok(Self { pending: f_pending, entries: f_entries })
    }
}

impl Message for HousingDecorRecords {
    const OPCODE: u16 = 0x04DE;
    const NAME: &'static str = "HousingDecorRecords";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04DF HousingResidenceRecords (S2C).
///
/// Spec: `spec/protocol/0x04DF-HousingResidenceRecords.md` (status derived).
///
/// Client functions: read `FUN_14009e3d0`; handler `FUN_1404ba930 -> FUN_1405b0f50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingResidenceRecords {
    pub records: Vec<HousingResidenceRecord>,
}

impl Wire for HousingResidenceRecords {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.records.len();
        w.write_count(n_count, 32, "HousingResidenceRecords.count")?;
        for e in self.records.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <HousingResidenceRecord as Wire>::MIN_BITS, "HousingResidenceRecords.count")?;
        let mut f_records = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_records.push(HousingResidenceRecord::decode(r)?); }
        Ok(Self { records: f_records })
    }
}

impl Message for HousingResidenceRecords {
    const OPCODE: u16 = 0x04DF;
    const NAME: &'static str = "HousingResidenceRecords";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04E1 HousingPlotRecords (S2C).
///
/// Spec: `spec/protocol/0x04E1-HousingPlotRecords.md` (status derived).
///
/// Client functions: read `FUN_14009e6a0`; handler `FUN_1404baf60`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlotRecords {
    /// the residence
    pub residence: HousingIdentity,
    /// plot-index order; a later message must not carry more records than the first
    pub plots: Vec<HousingPlotRecord>,
}

impl Wire for HousingPlotRecords {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        let n_count = self.plots.len();
        w.write_count(n_count, 32, "HousingPlotRecords.count")?;
        for e in self.plots.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let n_count = r.read_count(32, <HousingPlotRecord as Wire>::MIN_BITS, "HousingPlotRecords.count")?;
        let mut f_plots = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_plots.push(HousingPlotRecord::decode(r)?); }
        Ok(Self { residence: f_residence, plots: f_plots })
    }
}

impl Message for HousingPlotRecords {
    const OPCODE: u16 = 0x04E1;
    const NAME: &'static str = "HousingPlotRecords";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04E6 HousingDecorPropTransform (C2S).
///
/// Spec: `spec/protocol/0x04E6-UpdateHousingDecorPropTransform.md` (status complete).
///
/// Client functions: write `FUN_14009ea00`; senders `FUN_1405ae1c0, FUN_1405ae580`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingDecorPropTransform {
    /// the residence
    pub residence: HousingIdentity,
    /// Wire: 64 bits.
    pub decor_id: u64,
    /// Wire: 32 bits.
    pub info_id: u32,
    /// Wire: 3 bits.
    pub op: u8,
    pub position: [f32; 3],
    pub rotation: [f32; 4],
}

impl Wire for HousingDecorPropTransform {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 64 + 32 + 3 + 3 * (32) + 4 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.decor_id as u64, 64);
        w.put(self.info_id as u64, 32);
        w.write_uint(self.op as u64, 3, "HousingDecorPropTransform.op")?;
        for e in self.position.iter() {
            w.write_f32(*e);
        }
        for e in self.rotation.iter() {
            w.write_f32(*e);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_decor_id = r.read_bits(64)? as u64;
        let f_info_id = r.read_bits(32)? as u32;
        let f_op = r.read_bits(3)? as u8;
        let f_position = [r.read_f32()?, r.read_f32()?, r.read_f32()?];
        let f_rotation = [r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?];
        Ok(Self { residence: f_residence, decor_id: f_decor_id, info_id: f_info_id, op: f_op, position: f_position, rotation: f_rotation })
    }
}

impl Message for HousingDecorPropTransform {
    const OPCODE: u16 = 0x04E6;
    const NAME: &'static str = "HousingDecorPropTransform";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04E7 DepositDecorItem (C2S).
///
/// Spec: `spec/protocol/0x04E7-DepositDecorItem.md` (status verified).
///
/// Client functions: write `FUN_14007d840`; senders `HousingLib.AddItemToCrate FUN_1404b99b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DepositDecorItem {
    /// Wire: 64 bits.
    pub item_location: u64,
}

impl Wire for DepositDecorItem {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_location as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_location = r.read_bits(64)? as u64;
        Ok(Self { item_location: f_item_location })
    }
}

impl Message for DepositDecorItem {
    const OPCODE: u16 = 0x04E7;
    const NAME: &'static str = "DepositDecorItem";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04EA RequestCommunityRemoveResidence (C2S).
///
/// Spec: `spec/protocol/0x04EA-RequestCommunityRemoveResidence.md` (status verified).
///
/// Client functions: senders `FUN_1404b6c80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestCommunityRemoveResidence {
    /// my residence
    pub residence: HousingIdentity,
}

impl Wire for RequestCommunityRemoveResidence {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        Ok(Self { residence: f_residence })
    }
}

impl Message for RequestCommunityRemoveResidence {
    const OPCODE: u16 = 0x04EA;
    const NAME: &'static str = "RequestCommunityRemoveResidence";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04EC CrateAllDecor (C2S).
///
/// Spec: `spec/protocol/0x04EC-CrateAllDecor.md` (status verified).
///
/// Client functions: senders `HousingLib.CrateAllDecor FUN_140732450`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CrateAllDecor {
    /// the current residence
    pub residence: HousingIdentity,
}

impl Wire for CrateAllDecor {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        Ok(Self { residence: f_residence })
    }
}

impl Message for CrateAllDecor {
    const OPCODE: u16 = 0x04EC;
    const NAME: &'static str = "CrateAllDecor";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04ED HousingUnsent04ED (C2S).
///
/// Spec: `spec/protocol/0x04ED-HousingMessage04ED.md` (status derived).
///
/// Client functions: senders `none in this client`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingUnsent04ED {
    /// Wire: 2 bits.
    pub kind: u8,
    pub text: WString,
}

impl Wire for HousingUnsent04ED {
    const MIN_BITS: usize = 2 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.kind as u64, 2, "HousingUnsent04ED.kind")?;
        w.write_wstring(&self.text, "HousingUnsent04ED.text")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_kind = r.read_bits(2)? as u8;
        let f_text = r.read_wstring("HousingUnsent04ED.text")?;
        Ok(Self { kind: f_kind, text: f_text })
    }
}

impl Message for HousingUnsent04ED {
    const OPCODE: u16 = 0x04ED;
    const NAME: &'static str = "HousingUnsent04ED";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04F5 DonateDecorToCommunity (C2S).
///
/// Spec: `spec/protocol/0x04F5-DonateCommunityDecor.md` (status derived).
///
/// Client functions: write `FUN_14009da00`; senders `FUN_1404b9ca0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DonateDecorToCommunity {
    /// always 1: {residence, decor_id, info_id}
    pub entries: Vec<DecorEntry>,
}

impl Wire for DonateDecorToCommunity {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "DonateDecorToCommunity.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <DecorEntry as Wire>::MIN_BITS, "DonateDecorToCommunity.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(DecorEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for DonateDecorToCommunity {
    const OPCODE: u16 = 0x04F5;
    const NAME: &'static str = "DonateDecorToCommunity";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04FE HousingHarvestItemsSent (S2C).
///
/// Spec: `spec/protocol/0x04FE-HousingHarvestItemsSentToOwner.md` (status complete).
///
/// Client functions: read `FUN_14009e930`; handler `FUN_1404bbb80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingHarvestItemsSent {
    pub item_ids: Vec<u32>,
    pub counts: Vec<u32>,
}

impl Wire for HousingHarvestItemsSent {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.item_ids.len();
        if self.counts.len() != n_count { return Err(EncodeError::CountMismatch { field: "HousingHarvestItemsSent.count", a: n_count, b: self.counts.len() }); }
        w.write_count(n_count, 32, "HousingHarvestItemsSent.count")?;
        for e in self.item_ids.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.counts.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, (32) + (32), "HousingHarvestItemsSent.count")?;
        let mut f_item_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_item_ids.push(r.read_bits(32)? as u32); }
        let mut f_counts = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_counts.push(r.read_bits(32)? as u32); }
        Ok(Self { item_ids: f_item_ids, counts: f_counts })
    }
}

impl Message for HousingHarvestItemsSent {
    const OPCODE: u16 = 0x04FE;
    const NAME: &'static str = "HousingHarvestItemsSent";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0501 HousingNeighborhoodName (S2C).
///
/// Spec: `spec/protocol/0x0501-HousingNeighborhoodName.md` (status derived).
///
/// Client functions: handler `FUN_1404ba470`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingNeighborhoodName {
    pub record: HousingNeighborhoodRecord,
}

impl Wire for HousingNeighborhoodName {
    const MIN_BITS: usize = <HousingNeighborhoodRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.record.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_record = HousingNeighborhoodRecord::decode(r)?;
        Ok(Self { record: f_record })
    }
}

impl Message for HousingNeighborhoodName {
    const OPCODE: u16 = 0x0501;
    const NAME: &'static str = "HousingNeighborhoodName";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0504 HousingUnsent0504 (C2S).
///
/// Spec: `spec/protocol/0x0504-HousingMessage0504.md` (status derived).
///
/// Client functions: senders `none in this client`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingUnsent0504 {
    /// Wire: 64 bits.
    pub unknown_0: u64,
    pub ident: HousingIdentity,
}

impl Wire for HousingUnsent0504 {
    const MIN_BITS: usize = 64 + <HousingIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 64);
        self.ident.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(64)? as u64;
        let f_ident = HousingIdentity::decode(r)?;
        Ok(Self { unknown_0: f_unknown_0, ident: f_ident })
    }
}

impl Message for HousingUnsent0504 {
    const OPCODE: u16 = 0x0504;
    const NAME: &'static str = "HousingUnsent0504";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0506 HousingNeighborhoodRecords (S2C).
///
/// Spec: `spec/protocol/0x0506-HousingNeighborhoodRecords.md` (status derived).
///
/// Client functions: read `FUN_14009ebf0`; handler `FUN_1404ba4f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingNeighborhoodRecords {
    /// Wire: 14 bits.
    pub unknown_0: u16,
    pub records: Vec<HousingNeighborhoodRecord>,
}

impl Wire for HousingNeighborhoodRecords {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 14, "HousingNeighborhoodRecords.unknown_0")?;
        let n_count = self.records.len();
        w.write_count(n_count, 32, "HousingNeighborhoodRecords.count")?;
        for e in self.records.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(14)? as u16;
        let n_count = r.read_count(32, <HousingNeighborhoodRecord as Wire>::MIN_BITS, "HousingNeighborhoodRecords.count")?;
        let mut f_records = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_records.push(HousingNeighborhoodRecord::decode(r)?); }
        Ok(Self { unknown_0: f_unknown_0, records: f_records })
    }
}

impl Message for HousingNeighborhoodRecords {
    const OPCODE: u16 = 0x0506;
    const NAME: &'static str = "HousingNeighborhoodRecords";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0507 HousingNeighborRecords (S2C).
///
/// Spec: `spec/protocol/0x0507-HousingNeighborRecords.md` (status derived).
///
/// Client functions: read `FUN_14009ecc0`; handler `FUN_1404ba660`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingNeighborRecords {
    pub entries: Vec<HousingNeighborEntry>,
}

impl Wire for HousingNeighborRecords {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "HousingNeighborRecords.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <HousingNeighborEntry as Wire>::MIN_BITS, "HousingNeighborRecords.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(HousingNeighborEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for HousingNeighborRecords {
    const OPCODE: u16 = 0x0507;
    const NAME: &'static str = "HousingNeighborRecords";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0508 HousingPlugCatalog (S2C).
///
/// Spec: `spec/protocol/0x0508-HousingPlugCatalog.md` (status derived).
///
/// Client functions: read `FUN_14009e7f0`; handler `FUN_1404bb220`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlugCatalog {
    pub entries: Vec<HousingPlugCatalogEntry>,
    /// only 0 is used by the handler
    /// Wire: 2 bits.
    pub selector: u8,
}

impl Wire for HousingPlugCatalog {
    const MIN_BITS: usize = 32 + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "HousingPlugCatalog.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        w.write_uint(self.selector as u64, 2, "HousingPlugCatalog.selector")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <HousingPlugCatalogEntry as Wire>::MIN_BITS, "HousingPlugCatalog.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(HousingPlugCatalogEntry::decode(r)?); }
        let f_selector = r.read_bits(2)? as u8;
        Ok(Self { entries: f_entries, selector: f_selector })
    }
}

impl Message for HousingPlugCatalog {
    const OPCODE: u16 = 0x0508;
    const NAME: &'static str = "HousingPlugCatalog";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x050A ModifyResidenceDecor (C2S).
///
/// Spec: `spec/protocol/0x050A-ModifyResidenceDecor.md` (status derived).
///
/// Client functions: write `FUN_14009dbd0`; senders `Residence:ModifyResidenceDecor FUN_1404b77d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModifyResidenceDecor {
    /// the current residence
    pub residence: HousingIdentity,
    /// 0 = no change
    /// Wire: 32 bits.
    pub exterior_wallpaper: u32,
    /// Wire: 32 bits.
    pub roof: u32,
    /// Wire: 32 bits.
    pub entry: u32,
    /// Wire: 32 bits.
    pub door: u32,
    /// Wire: 32 bits.
    pub sky: u32,
    /// Wire: 32 bits.
    pub music: u32,
    /// Wire: 32 bits.
    pub ground: u32,
    /// always 1
    /// Wire: 3 bits.
    pub unknown_tail: u8,
}

impl Wire for ModifyResidenceDecor {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.exterior_wallpaper as u64, 32);
        w.put(self.roof as u64, 32);
        w.put(self.entry as u64, 32);
        w.put(self.door as u64, 32);
        w.put(self.sky as u64, 32);
        w.put(self.music as u64, 32);
        w.put(self.ground as u64, 32);
        w.write_uint(self.unknown_tail as u64, 3, "ModifyResidenceDecor.unknown_tail")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_exterior_wallpaper = r.read_bits(32)? as u32;
        let f_roof = r.read_bits(32)? as u32;
        let f_entry = r.read_bits(32)? as u32;
        let f_door = r.read_bits(32)? as u32;
        let f_sky = r.read_bits(32)? as u32;
        let f_music = r.read_bits(32)? as u32;
        let f_ground = r.read_bits(32)? as u32;
        let f_unknown_tail = r.read_bits(3)? as u8;
        Ok(Self { residence: f_residence, exterior_wallpaper: f_exterior_wallpaper, roof: f_roof, entry: f_entry, door: f_door, sky: f_sky, music: f_music, ground: f_ground, unknown_tail: f_unknown_tail })
    }
}

impl Message for ModifyResidenceDecor {
    const OPCODE: u16 = 0x050A;
    const NAME: &'static str = "ModifyResidenceDecor";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x050B UpdateHousingDecor (C2S).
///
/// Spec: `spec/protocol/0x050B-UpdateHousingDecor.md` (status complete).
///
/// Client functions: write `FUN_14009d760`; senders `Decor:Place, HousingLib.PurchaseDecorIntoCrate, Decor:Crate, Link, Unlink, SetMannequinPose, DestroyDecor, DestroyDecorFromCrate`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateHousingDecor {
    /// 0 place new / purchase into crate, 1 move / place from crate / crate / link / pose, 2 destroy
    /// Wire: 3 bits.
    pub mode: u8,
    pub entries: Vec<DecorEntry>,
    pub flags: Vec<bool>,
}

impl Wire for UpdateHousingDecor {
    const MIN_BITS: usize = 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.mode as u64, 3, "UpdateHousingDecor.mode")?;
        let n_count = self.entries.len();
        if self.flags.len() != n_count { return Err(EncodeError::CountMismatch { field: "UpdateHousingDecor.count", a: n_count, b: self.flags.len() }); }
        w.write_count(n_count, 32, "UpdateHousingDecor.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        for e in self.flags.iter() {
            w.write_bool(*e);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mode = r.read_bits(3)? as u8;
        let n_count = r.read_count(32, (<DecorEntry as Wire>::MIN_BITS) + (1), "UpdateHousingDecor.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(DecorEntry::decode(r)?); }
        let mut f_flags = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_flags.push(r.read_bool()?); }
        Ok(Self { mode: f_mode, entries: f_entries, flags: f_flags })
    }
}

impl Message for UpdateHousingDecor {
    const OPCODE: u16 = 0x050B;
    const NAME: &'static str = "UpdateHousingDecor";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x050D UpdateInteriorWallpaper (C2S).
///
/// Spec: `spec/protocol/0x050D-UpdateInteriorWallpaper.md` (status derived).
///
/// Client functions: write `FUN_14009ddd0`; senders `Residence:PurchaseInteriorWallpaper FUN_1404b79d0, RemoveInteriorWallpaper FUN_1404b7bc0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateInteriorWallpaper {
    pub replaces_existing: [u32; 6],
    /// one per interior option 1..6; unchanged options all-zero
    pub entries: [DecorEntry; 6],
}

impl Wire for UpdateInteriorWallpaper {
    const MIN_BITS: usize = 6 * (32) + 6 * (<DecorEntry as Wire>::MIN_BITS);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.replaces_existing.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_replaces_existing = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_entries = [DecorEntry::decode(r)?, DecorEntry::decode(r)?, DecorEntry::decode(r)?, DecorEntry::decode(r)?, DecorEntry::decode(r)?, DecorEntry::decode(r)?];
        Ok(Self { replaces_existing: f_replaces_existing, entries: f_entries })
    }
}

impl Message for UpdateInteriorWallpaper {
    const OPCODE: u16 = 0x050D;
    const NAME: &'static str = "UpdateInteriorWallpaper";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x050E SetResidenceOptions (C2S).
///
/// Spec: `spec/protocol/0x050E-SetResidenceOptions.md` (status derived).
///
/// Client functions: write `FUN_14009e1b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetResidenceOptions {
    /// the residence
    pub residence: HousingIdentity,
    /// 0x1 ground clutter hidden, 0x2 sky plots hidden
    /// Wire: 32 bits.
    pub flags: u32,
    /// Wire: 3 bits.
    pub harvest_split: u8,
    /// Wire: 3 bits.
    pub garden_split: u8,
}

impl Wire for SetResidenceOptions {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 32 + 3 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.flags as u64, 32);
        w.write_uint(self.harvest_split as u64, 3, "SetResidenceOptions.harvest_split")?;
        w.write_uint(self.garden_split as u64, 3, "SetResidenceOptions.garden_split")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_flags = r.read_bits(32)? as u32;
        let f_harvest_split = r.read_bits(3)? as u8;
        let f_garden_split = r.read_bits(3)? as u8;
        Ok(Self { residence: f_residence, flags: f_flags, harvest_split: f_harvest_split, garden_split: f_garden_split })
    }
}

impl Message for SetResidenceOptions {
    const OPCODE: u16 = 0x050E;
    const NAME: &'static str = "SetResidenceOptions";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0510 UpdateHousingPlug (C2S).
///
/// Spec: `spec/protocol/0x0510-UpdateHousingPlug.md` (status derived).
///
/// Client functions: write `FUN_14009d560`; senders `HousingPlot:PlacePlug / SetPlugRotation FUN_1404b73e0, RemovePlug FUN_1404b7540, RepairPlug FUN_1404b7620`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateHousingPlug {
    /// the current residence
    pub residence: HousingIdentity,
    /// Wire: 32 bits.
    pub plot_info_id: u32,
    /// Wire: 32 bits.
    pub plug_item_id: u32,
    /// Wire: 32 bits.
    pub facing: u32,
    /// always 0
    /// Wire: 32 bits.
    pub unknown_1c: u32,
    /// 1 place / rotate, 2 remove, 4 repair
    /// Wire: 3 bits.
    pub op: u8,
    pub costs: [HousingPlugCostBlock; 5],
}

impl Wire for UpdateHousingPlug {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 32 + 32 + 32 + 32 + 3 + 5 * (<HousingPlugCostBlock as Wire>::MIN_BITS);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.plot_info_id as u64, 32);
        w.put(self.plug_item_id as u64, 32);
        w.put(self.facing as u64, 32);
        w.put(self.unknown_1c as u64, 32);
        w.write_uint(self.op as u64, 3, "UpdateHousingPlug.op")?;
        for e in self.costs.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_plot_info_id = r.read_bits(32)? as u32;
        let f_plug_item_id = r.read_bits(32)? as u32;
        let f_facing = r.read_bits(32)? as u32;
        let f_unknown_1c = r.read_bits(32)? as u32;
        let f_op = r.read_bits(3)? as u8;
        let f_costs = [HousingPlugCostBlock::decode(r)?, HousingPlugCostBlock::decode(r)?, HousingPlugCostBlock::decode(r)?, HousingPlugCostBlock::decode(r)?, HousingPlugCostBlock::decode(r)?];
        Ok(Self { residence: f_residence, plot_info_id: f_plot_info_id, plug_item_id: f_plug_item_id, facing: f_facing, unknown_1c: f_unknown_1c, op: f_op, costs: f_costs })
    }
}

impl Message for UpdateHousingPlug {
    const OPCODE: u16 = 0x0510;
    const NAME: &'static str = "UpdateHousingPlug";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0512 InviteHousingNeighbor (C2S).
///
/// Spec: `spec/protocol/0x0512-InviteHousingNeighbor.md` (status verified).
///
/// Client functions: write `FUN_140086850`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InviteHousingNeighbor {
    /// zero when invited by name
    pub character: CharacterIdentity,
    pub name: WString,
}

impl Wire for InviteHousingNeighbor {
    const MIN_BITS: usize = <CharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.character.encode(w)?;
        w.write_wstring(&self.name, "InviteHousingNeighbor.name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character = CharacterIdentity::decode(r)?;
        let f_name = r.read_wstring("InviteHousingNeighbor.name")?;
        Ok(Self { character: f_character, name: f_name })
    }
}

impl Message for InviteHousingNeighbor {
    const OPCODE: u16 = 0x0512;
    const NAME: &'static str = "InviteHousingNeighbor";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0513 AnswerNeighborInvite (C2S).
///
/// Spec: `spec/protocol/0x0513-AnswerNeighborInvite.md` (status verified).
///
/// Client functions: write `FUN_14007e610`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnswerNeighborInvite {
    pub accept: bool,
}

impl Wire for AnswerNeighborInvite {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.accept);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_accept = r.read_bool()?;
        Ok(Self { accept: f_accept })
    }
}

impl Message for AnswerNeighborInvite {
    const OPCODE: u16 = 0x0513;
    const NAME: &'static str = "AnswerNeighborInvite";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0514 HousingNeighborInvite (S2C).
///
/// Spec: `spec/protocol/0x0514-HousingNeighborInvite.md` (status verified).
///
/// Client functions: read `FUN_140091ef0`; handler `FUN_1404bba70`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingNeighborInvite {
    /// kept as the pending invite
    pub inviter: CharacterIdentity,
    pub inviter_name: WString,
}

impl Wire for HousingNeighborInvite {
    const MIN_BITS: usize = <CharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.inviter.encode(w)?;
        w.write_wstring(&self.inviter_name, "HousingNeighborInvite.inviter_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_inviter = CharacterIdentity::decode(r)?;
        let f_inviter_name = r.read_wstring("HousingNeighborInvite.inviter_name")?;
        Ok(Self { inviter: f_inviter, inviter_name: f_inviter_name })
    }
}

impl Message for HousingNeighborInvite {
    const OPCODE: u16 = 0x0514;
    const NAME: &'static str = "HousingNeighborInvite";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0515 EvictHousingNeighbor (C2S).
///
/// Spec: `spec/protocol/0x0515-EvictHousingNeighbor.md` (status verified).
///
/// Client functions: write `FUN_140086850`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EvictHousingNeighbor {
    pub character: CharacterIdentity,
    pub name: WString,
}

impl Wire for EvictHousingNeighbor {
    const MIN_BITS: usize = <CharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.character.encode(w)?;
        w.write_wstring(&self.name, "EvictHousingNeighbor.name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character = CharacterIdentity::decode(r)?;
        let f_name = r.read_wstring("EvictHousingNeighbor.name")?;
        Ok(Self { character: f_character, name: f_name })
    }
}

impl Message for EvictHousingNeighbor {
    const OPCODE: u16 = 0x0515;
    const NAME: &'static str = "EvictHousingNeighbor";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0516 HousingNeighborEntry0516 (S2C).
///
/// Spec: `spec/protocol/0x0516-HousingNeighborEntryResult.md` (status derived).
///
/// Client functions: read `FUN_14009edd0`; handler `none: registered, no dispatcher case`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingNeighborEntry0516 {
    pub entry: HousingNeighborEntry,
    /// Wire: 7 bits.
    pub unknown: u8,
}

impl Wire for HousingNeighborEntry0516 {
    const MIN_BITS: usize = <HousingNeighborEntry as Wire>::MIN_BITS + 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.entry.encode(w)?;
        w.write_uint(self.unknown as u64, 7, "HousingNeighborEntry0516.unknown")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_entry = HousingNeighborEntry::decode(r)?;
        let f_unknown = r.read_bits(7)? as u8;
        Ok(Self { entry: f_entry, unknown: f_unknown })
    }
}

impl Message for HousingNeighborEntry0516 {
    const OPCODE: u16 = 0x0516;
    const NAME: &'static str = "HousingNeighborEntry0516";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0518 SetNeighborPermission (C2S).
///
/// Spec: `spec/protocol/0x0518-SetNeighborPermission.md` (status verified).
///
/// Client functions: write `FUN_14009e2e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetNeighborPermission {
    pub character: CharacterIdentity,
    pub name: WString,
    /// Wire: 32 bits.
    pub permission: u32,
}

impl Wire for SetNeighborPermission {
    const MIN_BITS: usize = <CharacterIdentity as Wire>::MIN_BITS + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.character.encode(w)?;
        w.write_wstring(&self.name, "SetNeighborPermission.name")?;
        w.put(self.permission as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character = CharacterIdentity::decode(r)?;
        let f_name = r.read_wstring("SetNeighborPermission.name")?;
        let f_permission = r.read_bits(32)? as u32;
        Ok(Self { character: f_character, name: f_name, permission: f_permission })
    }
}

impl Message for SetNeighborPermission {
    const OPCODE: u16 = 0x0518;
    const NAME: &'static str = "SetNeighborPermission";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0519 HousingNeighborUpdate (S2C).
///
/// Spec: `spec/protocol/0x0519-HousingNeighborUpdate.md` (status derived).
///
/// Client functions: read `FUN_14009ed80`; handler `FUN_1404bb790`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingNeighborUpdate {
    pub entry: HousingNeighborEntry,
    /// 0 add, 1 permission changed, 2 removed, 3 refresh the character info
    /// Wire: 3 bits.
    pub op: u8,
}

impl Wire for HousingNeighborUpdate {
    const MIN_BITS: usize = <HousingNeighborEntry as Wire>::MIN_BITS + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.entry.encode(w)?;
        w.write_uint(self.op as u64, 3, "HousingNeighborUpdate.op")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_entry = HousingNeighborEntry::decode(r)?;
        let f_op = r.read_bits(3)? as u8;
        Ok(Self { entry: f_entry, op: f_op })
    }
}

impl Message for HousingNeighborUpdate {
    const OPCODE: u16 = 0x0519;
    const NAME: &'static str = "HousingNeighborUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x051F HousingPlotDecorCrated (S2C).
///
/// Spec: `spec/protocol/0x051F-HousingPlotDecorCrated.md` (status verified).
///
/// Client functions: read `FUN_140086e70`; handler `FUN_1404bbf60 -> FUN_1405add40`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlotDecorCrated {
    /// the residence
    pub residence: HousingIdentity,
    /// Wire: 32 bits.
    pub plot_index: u32,
}

impl Wire for HousingPlotDecorCrated {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.plot_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_plot_index = r.read_bits(32)? as u32;
        Ok(Self { residence: f_residence, plot_index: f_plot_index })
    }
}

impl Message for HousingPlotDecorCrated {
    const OPCODE: u16 = 0x051F;
    const NAME: &'static str = "HousingPlotDecorCrated";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0522 HousingUnsent0522 (C2S).
///
/// Spec: `spec/protocol/0x0522-HousingMessage0522.md` (status derived).
///
/// Client functions: senders `none in this client`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingUnsent0522 {
    /// Wire: 14 bits.
    pub unknown_0: u16,
}

impl Wire for HousingUnsent0522 {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 14, "HousingUnsent0522.unknown_0")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(14)? as u16;
        Ok(Self { unknown_0: f_unknown_0 })
    }
}

impl Message for HousingUnsent0522 {
    const OPCODE: u16 = 0x0522;
    const NAME: &'static str = "HousingUnsent0522";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0523 HousingUnsent0523 (C2S).
///
/// Spec: `spec/protocol/0x0523-HousingMessage0523.md` (status derived).
///
/// Client functions: senders `none in this client`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingUnsent0523 {
    pub ident: HousingIdentity,
}

impl Wire for HousingUnsent0523 {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.ident.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_ident = HousingIdentity::decode(r)?;
        Ok(Self { ident: f_ident })
    }
}

impl Message for HousingUnsent0523 {
    const OPCODE: u16 = 0x0523;
    const NAME: &'static str = "HousingUnsent0523";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0525 RequestPlugCatalog (C2S).
///
/// Spec: `spec/protocol/0x0525-RequestPlugCatalog.md` (status verified).
///
/// Client functions: write `FUN_14009dae0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestPlugCatalog {
    /// the current residence
    pub residence: HousingIdentity,
    /// 0 = RequestVendorList; 1 = a type-2 residence plot interaction
    /// Wire: 2 bits.
    pub kind: u8,
}

impl Wire for RequestPlugCatalog {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.write_uint(self.kind as u64, 2, "RequestPlugCatalog.kind")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_kind = r.read_bits(2)? as u8;
        Ok(Self { residence: f_residence, kind: f_kind })
    }
}

impl Message for RequestPlugCatalog {
    const OPCODE: u16 = 0x0525;
    const NAME: &'static str = "RequestPlugCatalog";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0526 HousingCommunitySearchRecords (S2C).
///
/// Spec: `spec/protocol/0x0526-HousingCommunitySearchRecords.md` (status verified).
///
/// Client functions: read `FUN_14009ee20`; handler `FUN_1404bada0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingCommunitySearchRecords {
    pub records: Vec<HousingSearchRecord>,
}

impl Wire for HousingCommunitySearchRecords {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.records.len();
        w.write_count(n_count, 32, "HousingCommunitySearchRecords.count")?;
        for e in self.records.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <HousingSearchRecord as Wire>::MIN_BITS, "HousingCommunitySearchRecords.count")?;
        let mut f_records = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_records.push(HousingSearchRecord::decode(r)?); }
        Ok(Self { records: f_records })
    }
}

impl Message for HousingCommunitySearchRecords {
    const OPCODE: u16 = 0x0526;
    const NAME: &'static str = "HousingCommunitySearchRecords";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0527 HousingResidenceSearchRecords (S2C).
///
/// Spec: `spec/protocol/0x0527-HousingResidenceSearchRecords.md` (status verified).
///
/// Client functions: read `FUN_14009ee20`; handler `FUN_1404baca0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingResidenceSearchRecords {
    pub records: Vec<HousingSearchRecord>,
}

impl Wire for HousingResidenceSearchRecords {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.records.len();
        w.write_count(n_count, 32, "HousingResidenceSearchRecords.count")?;
        for e in self.records.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <HousingSearchRecord as Wire>::MIN_BITS, "HousingResidenceSearchRecords.count")?;
        let mut f_records = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_records.push(HousingSearchRecord::decode(r)?); }
        Ok(Self { records: f_records })
    }
}

impl Message for HousingResidenceSearchRecords {
    const OPCODE: u16 = 0x0527;
    const NAME: &'static str = "HousingResidenceSearchRecords";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0529 RenameResidence (C2S).
///
/// Spec: `spec/protocol/0x0529-RenameResidence.md` (status verified).
///
/// Client functions: write `FUN_140086850`; senders `RenameProperty FUN_1404b6d00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenameResidence {
    /// my residence
    pub residence: HousingIdentity,
    pub name: WString,
}

impl Wire for RenameResidence {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.write_wstring(&self.name, "RenameResidence.name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_name = r.read_wstring("RenameResidence.name")?;
        Ok(Self { residence: f_residence, name: f_name })
    }
}

impl Message for RenameResidence {
    const OPCODE: u16 = 0x0529;
    const NAME: &'static str = "RenameResidence";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x052A RequestHousingPlacedResidences (C2S).
///
/// Spec: `spec/protocol/0x052A-RequestHousingPlacedResidences.md` (status verified).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestHousingPlacedResidences {
}

impl Wire for RequestHousingPlacedResidences {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for RequestHousingPlacedResidences {
    const OPCODE: u16 = 0x052A;
    const NAME: &'static str = "RequestHousingPlacedResidences";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x052B RequestCommunityPlacement (C2S).
///
/// Spec: `spec/protocol/0x052B-RequestCommunityPlacement.md` (status verified).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestCommunityPlacement {
    /// the residence
    pub residence: HousingIdentity,
    /// zero-based
    /// Wire: 32 bits.
    pub plot_index: u32,
}

impl Wire for RequestCommunityPlacement {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.plot_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_plot_index = r.read_bits(32)? as u32;
        Ok(Self { residence: f_residence, plot_index: f_plot_index })
    }
}

impl Message for RequestCommunityPlacement {
    const OPCODE: u16 = 0x052B;
    const NAME: &'static str = "RequestCommunityPlacement";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x052C RequestRandomCommunityList (C2S).
///
/// Spec: `spec/protocol/0x052C-RequestRandomCommunityList.md` (status verified).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestRandomCommunityList {
}

impl Wire for RequestRandomCommunityList {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for RequestRandomCommunityList {
    const OPCODE: u16 = 0x052C;
    const NAME: &'static str = "RequestRandomCommunityList";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x052D RequestRandomResidenceList (C2S).
///
/// Spec: `spec/protocol/0x052D-RequestRandomResidenceList.md` (status verified).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestRandomResidenceList {
}

impl Wire for RequestRandomResidenceList {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for RequestRandomResidenceList {
    const OPCODE: u16 = 0x052D;
    const NAME: &'static str = "RequestRandomResidenceList";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x052E RequestReturnHome (C2S).
///
/// Spec: `spec/protocol/0x052E-RequestReturnHome.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; senders `HousingLib.RequestTakeMeHome FUN_140736370`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestReturnHome {
}

impl Wire for RequestReturnHome {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for RequestReturnHome {
    const OPCODE: u16 = 0x052E;
    const NAME: &'static str = "RequestReturnHome";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x052F HousingUnnamed052F (C2S).
///
/// Spec: `spec/protocol/0x052F-InteractHousingDecorProp.md` (status complete).
///
/// Client functions: senders `FUN_1405b2390 (meaning not determined)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingUnnamed052F {
    pub ident: HousingIdentity,
}

impl Wire for HousingUnnamed052F {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.ident.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_ident = HousingIdentity::decode(r)?;
        Ok(Self { ident: f_ident })
    }
}

impl Message for HousingUnnamed052F {
    const OPCODE: u16 = 0x052F;
    const NAME: &'static str = "HousingUnnamed052F";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0531 VisitHousingResidence (C2S).
///
/// Spec: `spec/protocol/0x0531-VisitHousingResidence.md` (status derived).
///
/// Client functions: write `FUN_14009dfe0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisitHousingResidence {
    /// always 0
    /// Wire: 64 bits.
    pub unknown_0: u64,
    pub character: CharacterIdentity,
    pub character_name: WString,
    pub community: HousingIdentity,
    pub community_name: WString,
}

impl Wire for VisitHousingResidence {
    const MIN_BITS: usize = 64 + <CharacterIdentity as Wire>::MIN_BITS + 8 + <HousingIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 64);
        self.character.encode(w)?;
        w.write_wstring(&self.character_name, "VisitHousingResidence.character_name")?;
        self.community.encode(w)?;
        w.write_wstring(&self.community_name, "VisitHousingResidence.community_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(64)? as u64;
        let f_character = CharacterIdentity::decode(r)?;
        let f_character_name = r.read_wstring("VisitHousingResidence.character_name")?;
        let f_community = HousingIdentity::decode(r)?;
        let f_community_name = r.read_wstring("VisitHousingResidence.community_name")?;
        Ok(Self { unknown_0: f_unknown_0, character: f_character, character_name: f_character_name, community: f_community, community_name: f_community_name })
    }
}

impl Message for VisitHousingResidence {
    const OPCODE: u16 = 0x0531;
    const NAME: &'static str = "VisitHousingResidence";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0533 HousingResidencePrivilege (S2C).
///
/// Spec: `spec/protocol/0x0533-HousingResidenceValue.md` (status derived).
///
/// Client functions: read `FUN_140086e70`; handler `FUN_1405b1800`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingResidencePrivilege {
    /// the residence
    pub residence: HousingIdentity,
    /// residence+0x1F0: 2 owner, 1 may edit, 0 / 3 no rights
    /// Wire: 32 bits.
    pub privilege: u32,
}

impl Wire for HousingResidencePrivilege {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.privilege as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_privilege = r.read_bits(32)? as u32;
        Ok(Self { residence: f_residence, privilege: f_privilege })
    }
}

impl Message for HousingResidencePrivilege {
    const OPCODE: u16 = 0x0533;
    const NAME: &'static str = "HousingResidencePrivilege";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0536 HousingResult (S2C).
///
/// Spec: `spec/protocol/0x0536-HousingResult.md` (status derived).
///
/// Client functions: read `FUN_14009efa0`; handler `FUN_1404bb380`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingResult {
    /// not read by the handler
    pub residence: HousingIdentity,
    pub name: WString,
    /// HousingResult_*
    /// Wire: 7 bits.
    pub result: u8,
}

impl Wire for HousingResult {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 8 + 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.write_wstring(&self.name, "HousingResult.name")?;
        w.write_uint(self.result as u64, 7, "HousingResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_name = r.read_wstring("HousingResult.name")?;
        let f_result = r.read_bits(7)? as u8;
        Ok(Self { residence: f_residence, name: f_name, result: f_result })
    }
}

impl Message for HousingResult {
    const OPCODE: u16 = 0x0536;
    const NAME: &'static str = "HousingResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0538 SetCommunityPrivacy (C2S).
///
/// Spec: `spec/protocol/0x0538-SetCommunityPrivacy.md` (status verified).
///
/// Client functions: write `FUN_140099030`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetCommunityPrivacy {
    pub community: HousingIdentity,
    pub private: bool,
}

impl Wire for SetCommunityPrivacy {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.community.encode(w)?;
        w.write_bool(self.private);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_community = HousingIdentity::decode(r)?;
        let f_private = r.read_bool()?;
        Ok(Self { community: f_community, private: f_private })
    }
}

impl Message for SetCommunityPrivacy {
    const OPCODE: u16 = 0x0538;
    const NAME: &'static str = "SetCommunityPrivacy";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x053A BindHousingDecorUnit (S2C).
///
/// Spec: `spec/protocol/0x053A-BindHousingDecorUnit.md` (status verified).
///
/// Client functions: read `FUN_140092660`; handler `FUN_1404bbf00 -> FUN_1405ae900`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BindHousingDecorUnit {
    /// the residence
    pub residence: HousingIdentity,
    /// Wire: 64 bits.
    pub decor_id: u64,
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for BindHousingDecorUnit {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.decor_id as u64, 64);
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_decor_id = r.read_bits(64)? as u64;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { residence: f_residence, decor_id: f_decor_id, unit_id: f_unit_id })
    }
}

impl Message for BindHousingDecorUnit {
    const OPCODE: u16 = 0x053A;
    const NAME: &'static str = "BindHousingDecorUnit";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x053B HousingPlotPresentationUpdate (S2C).
///
/// Spec: `spec/protocol/0x053B-HousingPlotPresentationUpdate.md` (status derived).
///
/// Client functions: read `FUN_14009e8a0`; handler `FUN_1404bb2f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HousingPlotPresentationUpdate {
    /// the residence
    pub residence: HousingIdentity,
    /// Wire: 32 bits.
    pub plot_index: u32,
    /// Wire: 32 bits.
    pub build_stage: u32,
    /// 0 is ignored; 4 = built
    /// Wire: 3 bits.
    pub state: u8,
}

impl Wire for HousingPlotPresentationUpdate {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 32 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.put(self.plot_index as u64, 32);
        w.put(self.build_stage as u64, 32);
        w.write_uint(self.state as u64, 3, "HousingPlotPresentationUpdate.state")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_plot_index = r.read_bits(32)? as u32;
        let f_build_stage = r.read_bits(32)? as u32;
        let f_state = r.read_bits(3)? as u8;
        Ok(Self { residence: f_residence, plot_index: f_plot_index, build_stage: f_build_stage, state: f_state })
    }
}

impl Message for HousingPlotPresentationUpdate {
    const OPCODE: u16 = 0x053B;
    const NAME: &'static str = "HousingPlotPresentationUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x053C SetResidenceEditMode (C2S).
///
/// Spec: `spec/protocol/0x053C-SetResidenceEditMode.md` (status verified).
///
/// Client functions: write `FUN_140099030`; senders `HousingLib.SetEditMode FUN_1404b59b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetResidenceEditMode {
    /// the current residence
    pub residence: HousingIdentity,
    pub enabled: bool,
}

impl Wire for SetResidenceEditMode {
    const MIN_BITS: usize = <HousingIdentity as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.residence.encode(w)?;
        w.write_bool(self.enabled);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_residence = HousingIdentity::decode(r)?;
        let f_enabled = r.read_bool()?;
        Ok(Self { residence: f_residence, enabled: f_enabled })
    }
}

impl Message for SetResidenceEditMode {
    const OPCODE: u16 = 0x053C;
    const NAME: &'static str = "SetResidenceEditMode";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0552 InspectUnitRequest (C2S).
///
/// Spec: `spec/protocol/0x0552-InspectUnitRequest.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; size `FUN_14007d000`; sender `FUN_140661cd0 (Unit:Inspect), FUN_14063f2b0 (/inspect)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InspectUnitRequest {
    /// world unit ID of the unit to inspect (`+0x00`, `*(unit + 0x08)`)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for InspectUnitRequest {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { target_unit_id: f_target_unit_id })
    }
}

impl Message for InspectUnitRequest {
    const OPCODE: u16 = 0x0552;
    const NAME: &'static str = "InspectUnitRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0553 InspectUnitResponse (S2C).
///
/// Spec: `spec/protocol/0x0553-InspectUnitResponse.md` (status derived).
///
/// Client functions: read `FUN_14008f8d0`; handler `FUN_1403deff0 (world dispatcher case 0x1403f0ff3)`; uses `FUN_14008c0d0, FUN_140411b60, FUN_140415bb0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InspectUnitResponse {
    /// world unit ID of the inspected player (`+0x00`, passed as arg 1 of `Inspect`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// equipped item records (`*(+0x08)`, `0xa8` bytes in-memory each via `FUN_14008c0d0`; converted to `Game.ItemData` array `arItems`)
    pub items: Vec<ItemRecord>,
}

impl Wire for InspectUnitResponse {
    const MIN_BITS: usize = 32 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        let n_item_count = self.items.len();
        w.write_count(n_item_count, 5, "InspectUnitResponse.item_count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let n_item_count = r.read_count(5, <ItemRecord as Wire>::MIN_BITS, "InspectUnitResponse.item_count")?;
        let mut f_items = Vec::with_capacity(n_item_count);
        for _ in 0..n_item_count { f_items.push(ItemRecord::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, items: f_items })
    }
}

impl Message for InspectUnitResponse {
    const OPCODE: u16 = 0x0553;
    const NAME: &'static str = "InspectUnitResponse";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0567 ItemFlags (S2C).
///
/// Spec: `spec/protocol/0x0567-ItemFlags.md` (status derived).
///
/// Client functions: read `FUN_1400a48d0`; handler `world dispatcher case 0x1403eeeac (inline)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemFlags {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// item+0x80: bit 0 soulbound, bit 3 no return window
    /// Wire: 8 bits.
    pub flags: u8,
}

impl Wire for ItemFlags {
    const MIN_BITS: usize = 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.flags as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_flags = r.read_bits(8)? as u8;
        Ok(Self { item_guid: f_item_guid, flags: f_flags })
    }
}

impl Message for ItemFlags {
    const OPCODE: u16 = 0x0567;
    const NAME: &'static str = "ItemFlags";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0568 ItemSwap (S2C).
///
/// Spec: `spec/protocol/0x0568-ItemSwap.md` (status verified).
///
/// Client functions: read `FUN_1400a4840`; handler `FUN_1403b74e0 (world dispatcher case 0x1403eee9a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemSwap {
    /// exactly two: each item with its new place
    pub placements: [ItemPlacement; 2],
}

impl Wire for ItemSwap {
    const MIN_BITS: usize = 2 * (<ItemPlacement as Wire>::MIN_BITS);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.placements.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_placements = [ItemPlacement::decode(r)?, ItemPlacement::decode(r)?];
        Ok(Self { placements: f_placements })
    }
}

impl Message for ItemSwap {
    const OPCODE: u16 = 0x0568;
    const NAME: &'static str = "ItemSwap";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0569 ItemMove (S2C).
///
/// Spec: `spec/protocol/0x0569-ItemMove.md` (status verified).
///
/// Client functions: read `FUN_1400a47f0`; handler `FUN_1403b7300 (world dispatcher case 0x1403eee88)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemMove {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// the new place: a location packed as the Lua 'inventory id': (location << 8) + slot, each 8 bits (FUN_14041a1d0 `GetInventoryId` builds the same number); the handler splits it with >> 8 and & 0xFF
    /// Wire: 64 bits.
    pub inventory_id: u64,
}

impl Wire for ItemMove {
    const MIN_BITS: usize = 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.inventory_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_inventory_id = r.read_bits(64)? as u64;
        Ok(Self { item_guid: f_item_guid, inventory_id: f_inventory_id })
    }
}

impl Message for ItemMove {
    const OPCODE: u16 = 0x0569;
    const NAME: &'static str = "ItemMove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x056A ItemOperationError (S2C).
///
/// Spec: `spec/protocol/0x056A-ItemOperationError.md` (status derived).
///
/// Client functions: read `FUN_14008de20`; handler `FUN_1403b7770 (world dispatcher case 0x1403eeee0)`; uses `FUN_1403a6770 (item error text + `GenericError`)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemOperationError {
    /// the item the reply is about; not read by the handler
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// 0 = no error. Otherwise a `GameLib.CodeEnumGenericError` code shown with an item-specific text: 27 = 525407 `Inventory full.`, 31, 35, 39, 40, 42, 63, 72, 132, 156 have their own strings, every other code shows text 4000 `You can't use that`
    /// Wire: 32 bits.
    pub error: u32,
}

impl Wire for ItemOperationError {
    const MIN_BITS: usize = 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.error as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_error = r.read_bits(32)? as u32;
        Ok(Self { item_guid: f_item_guid, error: f_error })
    }
}

impl Message for ItemOperationError {
    const OPCODE: u16 = 0x056A;
    const NAME: &'static str = "ItemOperationError";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x056B ItemInstanceData (S2C).
///
/// Spec: `spec/protocol/0x056B-ItemInstanceData.md` (status derived).
///
/// Client functions: read `FUN_1400a3ce0`; handler `FUN_1403b85a0 (world dispatcher case 0x1403eef72)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemInstanceData {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// item+0xE0 (ItemRecord `unknown_38`)
    /// Wire: 64 bits.
    pub unknown_8: u64,
    /// item+0xDC (ItemRecord `unknown_30`)
    /// Wire: 32 bits.
    pub unknown_10: u32,
    /// item+0xB0 (ItemRecord `unknown_28`)
    /// Wire: 64 bits.
    pub unknown_18: u64,
}

impl Wire for ItemInstanceData {
    const MIN_BITS: usize = 64 + 64 + 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.unknown_8 as u64, 64);
        w.put(self.unknown_10 as u64, 32);
        w.put(self.unknown_18 as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(64)? as u64;
        let f_unknown_10 = r.read_bits(32)? as u32;
        let f_unknown_18 = r.read_bits(64)? as u64;
        Ok(Self { item_guid: f_item_guid, unknown_8: f_unknown_8, unknown_10: f_unknown_10, unknown_18: f_unknown_18 })
    }
}

impl Message for ItemInstanceData {
    const OPCODE: u16 = 0x056B;
    const NAME: &'static str = "ItemInstanceData";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x056C ItemMultipliers (S2C).
///
/// Spec: `spec/protocol/0x056C-ItemMultipliers.md` (status derived).
///
/// Client functions: read `FUN_1400a3d50`; handler `FUN_1403b8540 (world dispatcher case 0x1403eef84)`; uses `FUN_14056aa20`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemMultipliers {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// item+0x70 (ItemRecord `unknown_8`)
    /// Wire: 64 bits.
    pub unknown_8: u64,
    /// item+0xB0 (ItemRecord `unknown_28`)
    /// Wire: 64 bits.
    pub unknown_10: u64,
    /// item+0x90 (ItemRecord `unknown_70`)
    /// Wire: 18 bits.
    pub unknown_18: u32,
    /// item+0x98..; missing ones become 1.0
    pub multipliers: Vec<f32>,
}

impl Wire for ItemMultipliers {
    const MIN_BITS: usize = 64 + 64 + 64 + 18 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.unknown_8 as u64, 64);
        w.put(self.unknown_10 as u64, 64);
        w.write_uint(self.unknown_18 as u64, 18, "ItemMultipliers.unknown_18")?;
        let n_multiplier_count = self.multipliers.len();
        w.write_count(n_multiplier_count, 3, "ItemMultipliers.multiplier_count")?;
        for e in self.multipliers.iter() {
            w.write_f32(*e);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(64)? as u64;
        let f_unknown_10 = r.read_bits(64)? as u64;
        let f_unknown_18 = r.read_bits(18)? as u32;
        let n_multiplier_count = r.read_count(3, 32, "ItemMultipliers.multiplier_count")?;
        let mut f_multipliers = Vec::with_capacity(n_multiplier_count);
        for _ in 0..n_multiplier_count { f_multipliers.push(r.read_f32()?); }
        Ok(Self { item_guid: f_item_guid, unknown_8: f_unknown_8, unknown_10: f_unknown_10, unknown_18: f_unknown_18, multipliers: f_multipliers })
    }
}

impl Message for ItemMultipliers {
    const OPCODE: u16 = 0x056C;
    const NAME: &'static str = "ItemMultipliers";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x056D ItemSlotValues (S2C).
///
/// Spec: `spec/protocol/0x056D-ItemSlotValues.md` (status derived).
///
/// Client functions: read `FUN_1400a3e40`; handler `world dispatcher case 0x1403eef96 -> FUN_14056aba0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemSlotValues {
    /// the item
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// item+0xDC (ItemRecord `unknown_30`)
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// item+0xBC..
    pub values: Vec<u32>,
}

impl Wire for ItemSlotValues {
    const MIN_BITS: usize = 64 + 32 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.unknown_8 as u64, 32);
        let n_value_count = self.values.len();
        w.write_count(n_value_count, 4, "ItemSlotValues.value_count")?;
        for e in self.values.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let n_value_count = r.read_count(4, 32, "ItemSlotValues.value_count")?;
        let mut f_values = Vec::with_capacity(n_value_count);
        for _ in 0..n_value_count { f_values.push(r.read_bits(32)? as u32); }
        Ok(Self { item_guid: f_item_guid, unknown_8: f_unknown_8, values: f_values })
    }
}

impl Message for ItemSlotValues {
    const OPCODE: u16 = 0x056D;
    const NAME: &'static str = "ItemSlotValues";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x056F InputKeySet (S2C).
///
/// Spec: `spec/protocol/0x056F-KeyBindingSetData.md` (status derived).
///
/// Client functions: read `FUN_14008cd00`; write `FUN_14008cb70`; size `FUN_14008cb40`; handler `FUN_1404d7090`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InputKeySet {
    /// number of binding records that follow; always 0 from this server (the record is not derived)
    /// Wire: 32 bits.
    pub binding_count: u32,
    /// the owner the client asked for (0x0570), echoed
    /// Wire: 64 bits.
    pub owner_id: u64,
}

impl Wire for InputKeySet {
    const MIN_BITS: usize = 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.binding_count as u64, 32);
        w.put(self.owner_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_binding_count = r.read_bits(32)? as u32;
        let f_owner_id = r.read_bits(64)? as u64;
        Ok(Self { binding_count: f_binding_count, owner_id: f_owner_id })
    }
}

impl Message for InputKeySet {
    const OPCODE: u16 = 0x056F;
    const NAME: &'static str = "InputKeySet";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0570 InputKeySetRequest (C2S).
///
/// Spec: `spec/protocol/0x0570-KeyBindingSetRequest.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; size `FUN_14007d830`; sender `FUN_1404d7330`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InputKeySetRequest {
    /// 0 = the account-wide key set (key set 3); otherwise the character id (key set 4)
    /// Wire: 64 bits.
    pub owner_id: u64,
}

impl Wire for InputKeySetRequest {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.owner_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_owner_id = r.read_bits(64)? as u64;
        Ok(Self { owner_id: f_owner_id })
    }
}

impl Message for InputKeySetRequest {
    const OPCODE: u16 = 0x0570;
    const NAME: &'static str = "InputKeySetRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x057C LeavePendingRemovalInstance (C2S).
///
/// Spec: `spec/protocol/0x057C-LeavePendingRemovalInstance.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; senders `LeavePendingRemovalInstance FUN_1406f56f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeavePendingRemovalInstance {
}

impl Wire for LeavePendingRemovalInstance {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for LeavePendingRemovalInstance {
    const OPCODE: u16 = 0x057C;
    const NAME: &'static str = "LeavePendingRemovalInstance";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x058F SessionAuth (C2S).
///
/// Spec: `spec/protocol/0x058F-SessionAuth.md` (status derived).
///
/// Client functions: write `FUN_14007e320`; senders `FUN_140038120 and FUN_140046340 (on ServerHello from a realm server), inside 0x0244`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionAuth {
    /// DAT_140c635f0+0x1668 (from 0x03DB realm_token): the struct's first dword, written first (FUN_14007e320 writes *param_2 as 32 bits, then calls the Guid16 writer on param_2+1). The spec file lists it second; a real client's 0x058F (real-client capture, 2026-11-16) carries it first
    /// Wire: 32 bits.
    pub realm_token: u32,
    /// first dword of the session GUID (DAT_140c635f0+0x1638): Data1 of the Guid16 that FUN_1400a8780 writes from struct+4
    /// Wire: 32 bits.
    pub session_d0: u32,
    /// session GUID bytes 4..5 (+0x163c)
    /// Wire: 16 bits.
    pub session_d1_lo: u16,
    /// session GUID bytes 6..7
    /// Wire: 16 bits.
    pub session_d1_hi: u16,
    /// session GUID bytes 8..15 (+0x1640, +0x1644), raw
    pub session_tail: [u8; 8],
    /// always 0 in both senders
    /// Wire: 64 bits.
    pub zero: u64,
    /// DAT_140c635f0+0x1670 (set from the redirect's realm_name)
    pub realm_name: WString,
    /// always 3
    /// Wire: 32 bits.
    pub constant_3: u32,
}

impl Wire for SessionAuth {
    const MIN_BITS: usize = 32 + 32 + 16 + 16 + 64 + 64 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.realm_token as u64, 32);
        w.put(self.session_d0 as u64, 32);
        w.put(self.session_d1_lo as u64, 16);
        w.put(self.session_d1_hi as u64, 16);
        w.write_bytes(&self.session_tail);
        w.put(self.zero as u64, 64);
        w.write_wstring(&self.realm_name, "SessionAuth.realm_name")?;
        w.put(self.constant_3 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_token = r.read_bits(32)? as u32;
        let f_session_d0 = r.read_bits(32)? as u32;
        let f_session_d1_lo = r.read_bits(16)? as u16;
        let f_session_d1_hi = r.read_bits(16)? as u16;
        let mut f_session_tail = [0u8; 8];
        r.read_bytes_into(&mut f_session_tail)?;
        let f_zero = r.read_bits(64)? as u64;
        let f_realm_name = r.read_wstring("SessionAuth.realm_name")?;
        let f_constant_3 = r.read_bits(32)? as u32;
        Ok(Self { realm_token: f_realm_token, session_d0: f_session_d0, session_d1_lo: f_session_d1_lo, session_d1_hi: f_session_d1_hi, session_tail: f_session_tail, zero: f_zero, realm_name: f_realm_name, constant_3: f_constant_3 })
    }
}

impl Message for SessionAuth {
    const OPCODE: u16 = 0x058F;
    const NAME: &'static str = "SessionAuth";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0591 LoginFlag (S2C).
///
/// Spec: `spec/protocol/0x0591-LoginFlag.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1400370d0 (states 6/8 -> 9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoginFlag {
    /// bit 0 is stored at DAT_140c635f0+0x166c; FUN_1400114e0 runs first
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for LoginFlag {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_flags = r.read_bits(32)? as u32;
        Ok(Self { flags: f_flags })
    }
}

impl Message for LoginFlag {
    const OPCODE: u16 = 0x0591;
    const NAME: &'static str = "LoginFlag";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0592 LoginRequest (C2S).
///
/// Spec: `spec/protocol/0x0592-LoginRequest.md` (status derived).
///
/// Client functions: write `FUN_14007dd40`; sender `FUN_14003a620 (on ServerHello, login connection), sent inside 0x0244`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoginRequest {
    /// 0x3EAA, written sign-extended
    /// Wire: 32 bits (signed).
    pub build: i32,
    /// from DAT_140c635f0+0x1628
    /// Wire: 64 bits.
    pub unknown_8: u64,
    /// fixed-capacity wide string (FUN_1400c2f70, capacity 0xFB): u16 count = characters + 1, then count UTF-16 units including the terminator. Copied from connection+? by the sender (0x1F6-unit buffer)
    pub account: FixedWString,
    /// UuidFromStringA(DAT_140c671c0)
    pub guid_a: Guid16,
    /// UuidFromStringA(DAT_140c67200)
    pub guid_b: Guid16,
    /// FUN_140335360(DAT_140c66ff0)
    /// Wire: 32 bits.
    pub unknown_228: u32,
    /// *(DAT_140c7aac0+8)
    /// Wire: 32 bits.
    pub unknown_22c: u32,
    /// DAT_140c635f0+0x1708
    /// Wire: 32 bits.
    pub unknown_230: u32,
    /// constant DAT_140c67244
    /// Wire: 32 bits.
    pub unknown_234: u32,
    /// three strings from DAT_140c635f0+0x15c/+0x55c/+0x95c and five u32 from +0xd5c.. (machine description; FUN_14003a620 fills a 0x68-byte block)
    pub hardware_a: HardwareA,
    /// written by FUN_14007d010 inside FUN_14007dc80
    /// Wire: 32 bits.
    pub hardware_mid: u32,
    pub hardware_b: HardwareB,
    pub hardware_c: HardwareC,
    /// **(DAT_140c635f0+0x16e8)
    /// Wire: 32 bits.
    pub unknown_2a0: u32,
}

impl Wire for LoginRequest {
    const MIN_BITS: usize = 32 + 64 + 16 + <Guid16 as Wire>::MIN_BITS + <Guid16 as Wire>::MIN_BITS + 32 + 32 + 32 + 32 + <HardwareA as Wire>::MIN_BITS + 32 + <HardwareB as Wire>::MIN_BITS + <HardwareC as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_int(self.build as i64, 32, "LoginRequest.build")?;
        w.put(self.unknown_8 as u64, 64);
        w.write_wstring_fixed(&self.account, "LoginRequest.account")?;
        self.guid_a.encode(w)?;
        self.guid_b.encode(w)?;
        w.put(self.unknown_228 as u64, 32);
        w.put(self.unknown_22c as u64, 32);
        w.put(self.unknown_230 as u64, 32);
        w.put(self.unknown_234 as u64, 32);
        self.hardware_a.encode(w)?;
        w.put(self.hardware_mid as u64, 32);
        self.hardware_b.encode(w)?;
        self.hardware_c.encode(w)?;
        w.put(self.unknown_2a0 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_build = r.read_int(32)? as i32;
        let f_unknown_8 = r.read_bits(64)? as u64;
        let f_account = r.read_wstring_fixed("LoginRequest.account")?;
        let f_guid_a = Guid16::decode(r)?;
        let f_guid_b = Guid16::decode(r)?;
        let f_unknown_228 = r.read_bits(32)? as u32;
        let f_unknown_22c = r.read_bits(32)? as u32;
        let f_unknown_230 = r.read_bits(32)? as u32;
        let f_unknown_234 = r.read_bits(32)? as u32;
        let f_hardware_a = HardwareA::decode(r)?;
        let f_hardware_mid = r.read_bits(32)? as u32;
        let f_hardware_b = HardwareB::decode(r)?;
        let f_hardware_c = HardwareC::decode(r)?;
        let f_unknown_2a0 = r.read_bits(32)? as u32;
        Ok(Self { build: f_build, unknown_8: f_unknown_8, account: f_account, guid_a: f_guid_a, guid_b: f_guid_b, unknown_228: f_unknown_228, unknown_22c: f_unknown_22c, unknown_230: f_unknown_230, unknown_234: f_unknown_234, hardware_a: f_hardware_a, hardware_mid: f_hardware_mid, hardware_b: f_hardware_b, hardware_c: f_hardware_c, unknown_2a0: f_unknown_2a0 })
    }
}

impl Message for LoginRequest {
    const OPCODE: u16 = 0x0592;
    const NAME: &'static str = "LoginRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0594 LeaveWorld (S2C).
///
/// Spec: `spec/protocol/0x0594-LeaveWorld.md` (status verified).
///
/// Client functions: read `FUN_14007e8f0`; handler `FUN_1403b6a80 (world dispatcher case 0x1403ec81d); FUN_140020ea0 and FUN_140045a70 (pregame) accept it and do nothing`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeaveWorld {
    /// 1 = go to the character screen and keep the connection; 0 = show the error screen. Ignored (taken as 0) when `reason` is one of 6, 7, 8, 12, 15, 16, 19, 20
    pub to_character_select: bool,
    /// selects the text of the error screen (table below). Any value outside the table means a plain logout
    /// Wire: 5 bits.
    pub reason: u8,
}

impl Wire for LeaveWorld {
    const MIN_BITS: usize = 1 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.to_character_select);
        w.write_uint(self.reason as u64, 5, "LeaveWorld.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_to_character_select = r.read_bool()?;
        let f_reason = r.read_bits(5)? as u8;
        Ok(Self { to_character_select: f_to_character_select, reason: f_reason })
    }
}

impl Message for LeaveWorld {
    const OPCODE: u16 = 0x0594;
    const NAME: &'static str = "LeaveWorld";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0597 CharacterInfoRequest (C2S).
///
/// Spec: `spec/protocol/0x0597-CharacterNameLookupRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a2990`; sender `FUN_1403f82f0 (name only: mail senders, loot rolls, buyback, property owner), FUN_1403f8660, FUN_1403f8940`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterInfoRequest {
    /// 0 = name only (answered by 0x0598); 1 ignore, 2 friend, 3 rival entry (wait for 0x0599)
    /// Wire: 4 bits.
    pub kind: u8,
    pub character: ChatCharacterIdentity,
}

impl Wire for CharacterInfoRequest {
    const MIN_BITS: usize = 4 + <ChatCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.kind as u64, 4, "CharacterInfoRequest.kind")?;
        self.character.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_kind = r.read_bits(4)? as u8;
        let f_character = ChatCharacterIdentity::decode(r)?;
        Ok(Self { kind: f_kind, character: f_character })
    }
}

impl Message for CharacterInfoRequest {
    const OPCODE: u16 = 0x0597;
    const NAME: &'static str = "CharacterInfoRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0598 CharacterNameReply (S2C).
///
/// Spec: `spec/protocol/0x0598-CharacterNameLookupRecord.md` (status derived).
///
/// Client functions: read `FUN_1400a2eb0`; handler `FUN_1403f3b50 (case 0x1403ec793): result 0 puts the name in the cache (FUN_1403f8590) and runs the waiting callbacks`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterNameReply {
    /// 0 = found
    /// Wire: 3 bits.
    pub result: u8,
    /// must equal the requested identity
    pub character: ChatCharacterIdentity,
    /// raw UTF-16 units (not the wstring encoding); the client buffer holds 32
    pub name: Vec<u16>,
    /// copied to a friend entry (nFactionId)
    /// Wire: 14 bits.
    pub faction_id: u16,
}

impl Wire for CharacterNameReply {
    const MIN_BITS: usize = 3 + <ChatCharacterIdentity as Wire>::MIN_BITS + 16 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 3, "CharacterNameReply.result")?;
        self.character.encode(w)?;
        let n_name_length = self.name.len();
        w.write_count(n_name_length, 16, "CharacterNameReply.name_length")?;
        for e in self.name.iter() {
            w.put(*e as u64, 16);
        }
        w.write_uint(self.faction_id as u64, 14, "CharacterNameReply.faction_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(3)? as u8;
        let f_character = ChatCharacterIdentity::decode(r)?;
        let n_name_length = r.read_count(16, 16, "CharacterNameReply.name_length")?;
        let mut f_name = Vec::with_capacity(n_name_length);
        for _ in 0..n_name_length { f_name.push(r.read_bits(16)? as u16); }
        let f_faction_id = r.read_bits(14)? as u16;
        Ok(Self { result: f_result, character: f_character, name: f_name, faction_id: f_faction_id })
    }
}

impl Message for CharacterNameReply {
    const OPCODE: u16 = 0x0598;
    const NAME: &'static str = "CharacterNameReply";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0599 CharacterInfoReply (S2C).
///
/// Spec: `spec/protocol/0x0599-CharacterNameLookupResponse.md` (status derived).
///
/// Client functions: read `FUN_1400a2f90`; handler `FUN_1403f3d30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterInfoReply {
    /// 0 is found
    /// Wire: 3 bits.
    pub result: u8,
    pub character: ChatCharacterIdentity,
    pub name: Vec<u16>,
    /// Wire: 14 bits.
    pub faction_id: u16,
    pub has_class_info: bool,
    /// Wire: 3 bits.
    pub path_id: u8,
    /// Wire: 14 bits.
    pub class_id: u16,
    /// Wire: 32 bits.
    pub level: u32,
    pub is_offline: bool,
    /// Nonnegative means no exact last-online time is kept
    pub last_online_days: f32,
}

impl Wire for CharacterInfoReply {
    const MIN_BITS: usize = 3 + <ChatCharacterIdentity as Wire>::MIN_BITS + 16 + 14 + 1 + 3 + 14 + 32 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 3, "CharacterInfoReply.result")?;
        self.character.encode(w)?;
        let n_name_length = self.name.len();
        w.write_count(n_name_length, 16, "CharacterInfoReply.name_length")?;
        for e in self.name.iter() {
            w.put(*e as u64, 16);
        }
        w.write_uint(self.faction_id as u64, 14, "CharacterInfoReply.faction_id")?;
        w.write_bool(self.has_class_info);
        w.write_uint(self.path_id as u64, 3, "CharacterInfoReply.path_id")?;
        w.write_uint(self.class_id as u64, 14, "CharacterInfoReply.class_id")?;
        w.put(self.level as u64, 32);
        w.write_bool(self.is_offline);
        w.write_f32(self.last_online_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(3)? as u8;
        let f_character = ChatCharacterIdentity::decode(r)?;
        let n_name_length = r.read_count(16, 16, "CharacterInfoReply.name_length")?;
        let mut f_name = Vec::with_capacity(n_name_length);
        for _ in 0..n_name_length { f_name.push(r.read_bits(16)? as u16); }
        let f_faction_id = r.read_bits(14)? as u16;
        let f_has_class_info = r.read_bool()?;
        let f_path_id = r.read_bits(3)? as u8;
        let f_class_id = r.read_bits(14)? as u16;
        let f_level = r.read_bits(32)? as u32;
        let f_is_offline = r.read_bool()?;
        let f_last_online_days = r.read_f32()?;
        Ok(Self { result: f_result, character: f_character, name: f_name, faction_id: f_faction_id, has_class_info: f_has_class_info, path_id: f_path_id, class_id: f_class_id, level: f_level, is_offline: f_is_offline, last_online_days: f_last_online_days })
    }
}

impl Message for CharacterInfoReply {
    const OPCODE: u16 = 0x0599;
    const NAME: &'static str = "CharacterInfoReply";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05A2 MailActionResult (S2C).
///
/// Spec: `spec/protocol/0x05A2-MailActionResult.md` (status derived).
///
/// Client functions: read `FUN_14008e820`; handler `FUN_14062a230: result != 0 fires MailResult(result); result 0 with action 2 or 3 zeroes gift and CoD, flags |= 0x0A, RefreshMail`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailActionResult {
    /// which request it answers; only 2 and 3 have a client effect (the server's numbering for the rest)
    /// Wire: 32 bits.
    pub action: u32,
    /// Wire: 64 bits.
    pub mail_id: u64,
    /// 0 ok, else a GenericError (the Mail_* codes)
    /// Wire: 8 bits.
    pub result: u8,
}

impl Wire for MailActionResult {
    const MIN_BITS: usize = 32 + 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.action as u64, 32);
        w.put(self.mail_id as u64, 64);
        w.put(self.result as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_action = r.read_bits(32)? as u32;
        let f_mail_id = r.read_bits(64)? as u64;
        let f_result = r.read_bits(8)? as u8;
        Ok(Self { action: f_action, mail_id: f_mail_id, result: f_result })
    }
}

impl Message for MailActionResult {
    const OPCODE: u16 = 0x05A2;
    const NAME: &'static str = "MailActionResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05A3 MailList (S2C).
///
/// Spec: `spec/protocol/0x05A3-MailMessages.md` (status derived).
///
/// Client functions: read `FUN_1400a9f60 (entry FUN_1400a9900, attachment FUN_1400a9450)`; handler `FUN_14062a340 -> FUN_140629c20 (inserts only unknown ids) -> FUN_140430650 AvailableMail(arItems, bNewMail)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailList {
    /// bNewMail: the new-mail sound and AlertMailInfo for the newest unread
    pub is_new: bool,
    /// a count of 0 makes the client ignore the message
    pub mails: Vec<MailEntry>,
}

impl Wire for MailList {
    const MIN_BITS: usize = 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.is_new);
        let n_mail_count = self.mails.len();
        w.write_count(n_mail_count, 32, "MailList.mail_count")?;
        for e in self.mails.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_is_new = r.read_bool()?;
        let n_mail_count = r.read_count(32, <MailEntry as Wire>::MIN_BITS, "MailList.mail_count")?;
        let mut f_mails = Vec::with_capacity(n_mail_count);
        for _ in 0..n_mail_count { f_mails.push(MailEntry::decode(r)?); }
        Ok(Self { is_new: f_is_new, mails: f_mails })
    }
}

impl Message for MailList {
    const OPCODE: u16 = 0x05A3;
    const NAME: &'static str = "MailList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05A7 MailRemoved (S2C).
///
/// Spec: `spec/protocol/0x05A7-MailUnavailable.md` (status derived).
///
/// Client functions: read `FUN_1400806f0`; handler `inline (case 0x1403ef1d1): FUN_140629b70 then FUN_1404308e0 UnavailableMail`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailRemoved {
    /// Wire: 64 bits.
    pub mail_id: u64,
}

impl Wire for MailRemoved {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.mail_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mail_id = r.read_bits(64)? as u64;
        Ok(Self { mail_id: f_mail_id })
    }
}

impl Message for MailRemoved {
    const OPCODE: u16 = 0x05A7;
    const NAME: &'static str = "MailRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05A8 MailAttachmentTaken (S2C).
///
/// Spec: `spec/protocol/0x05A8-MailTakeAttachmentResult.md` (status derived).
///
/// Client functions: read `FUN_14008e890`; handler `FUN_14062a2b0: result != 0 fires MailResult; else the mail object's vtable+8 (FUN_14079fe80) drops that element, flags |= 0x0A, RefreshMail`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailAttachmentTaken {
    /// Wire: 64 bits.
    pub mail_id: u64,
    /// 0 ok, else a GenericError
    /// Wire: 8 bits.
    pub result: u8,
    /// 0-based position in the client's current array (later ones shift down)
    /// Wire: 32 bits.
    pub attachment_index: u32,
}

impl Wire for MailAttachmentTaken {
    const MIN_BITS: usize = 64 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.mail_id as u64, 64);
        w.put(self.result as u64, 8);
        w.put(self.attachment_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mail_id = r.read_bits(64)? as u64;
        let f_result = r.read_bits(8)? as u8;
        let f_attachment_index = r.read_bits(32)? as u32;
        Ok(Self { mail_id: f_mail_id, result: f_result, attachment_index: f_attachment_index })
    }
}

impl Message for MailAttachmentTaken {
    const OPCODE: u16 = 0x05A8;
    const NAME: &'static str = "MailAttachmentTaken";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05B2 MatchingRoleCheckResponse (C2S).
///
/// Spec: `spec/protocol/0x05B2-MatchingRoleCheckResponse.md` (status verified).
///
/// Client functions: write `FUN_140098e10`; senders `ConfirmRole FUN_1405c36e0, DeclineRoleCheck FUN_1407697a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchingRoleCheckResponse {
    /// the client's role-check MatchType (+0x110, set only by 0x05E3); 16 = none
    /// Wire: 5 bits.
    pub role_check_type: u8,
    /// role bits 1 tank / 2 healer / 4 damage, ANDed with the class mask by ConfirmRole
    /// Wire: 32 bits.
    pub roles: u32,
    /// 1 ConfirmRole, 0 DeclineRoleCheck
    pub accept: bool,
}

impl Wire for MatchingRoleCheckResponse {
    const MIN_BITS: usize = 5 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.role_check_type as u64, 5, "MatchingRoleCheckResponse.role_check_type")?;
        w.put(self.roles as u64, 32);
        w.write_bool(self.accept);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_role_check_type = r.read_bits(5)? as u8;
        let f_roles = r.read_bits(32)? as u32;
        let f_accept = r.read_bool()?;
        Ok(Self { role_check_type: f_role_check_type, roles: f_roles, accept: f_accept })
    }
}

impl Message for MatchingRoleCheckResponse {
    const OPCODE: u16 = 0x05B2;
    const NAME: &'static str = "MatchingRoleCheckResponse";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05B4 LeaveAllQueues (C2S).
///
/// Spec: `spec/protocol/0x05B4-LeaveAllQueues.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; senders `LeaveAllQueues`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeaveAllQueues {
}

impl Wire for LeaveAllQueues {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for LeaveAllQueues {
    const OPCODE: u16 = 0x05B4;
    const NAME: &'static str = "LeaveAllQueues";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05B5 LeaveQueue (C2S).
///
/// Spec: `spec/protocol/0x05B5-LeaveQueue.md` (status verified).
///
/// Client functions: write `FUN_14008a150`; senders `LeaveQueue`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeaveQueue {
    /// MatchType 0..15
    /// Wire: 5 bits.
    pub match_type: u8,
}

impl Wire for LeaveQueue {
    const MIN_BITS: usize = 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "LeaveQueue.match_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        Ok(Self { match_type: f_match_type })
    }
}

impl Message for LeaveQueue {
    const OPCODE: u16 = 0x05B5;
    const NAME: &'static str = "LeaveQueue";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05B6 LeaveQueueAsGroup (C2S).
///
/// Spec: `spec/protocol/0x05B6-LeaveQueueAsGroup.md` (status verified).
///
/// Client functions: write `FUN_14008a150`; senders `LeaveQueueAsGroup`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeaveQueueAsGroup {
    /// MatchType 0..15
    /// Wire: 5 bits.
    pub match_type: u8,
}

impl Wire for LeaveQueueAsGroup {
    const MIN_BITS: usize = 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "LeaveQueueAsGroup.match_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        Ok(Self { match_type: f_match_type })
    }
}

impl Message for LeaveQueueAsGroup {
    const OPCODE: u16 = 0x05B6;
    const NAME: &'static str = "LeaveQueueAsGroup";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05BC MatchReadyCancel (S2C).
///
/// Spec: `spec/protocol/0x05BC-MatchReadyCancel.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1405c3c90: resets the pending state, stops the timer, fires MatchingCancelPendingGame. No reason field: a reason goes in 0x05E1`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchReadyCancel {
}

impl Wire for MatchReadyCancel {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for MatchReadyCancel {
    const OPCODE: u16 = 0x05BC;
    const NAME: &'static str = "MatchReadyCancel";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05BE MatchFinished (S2C).
///
/// Spec: `spec/protocol/0x05BE-MatchFinished.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0`; handler `dispatch case 0x1403ef928: +0x154 = 1; a finished match no longer blocks queueing`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchFinished {
}

impl Wire for MatchFinished {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for MatchFinished {
    const OPCODE: u16 = 0x05BE;
    const NAME: &'static str = "MatchFinished";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05BF MatchEntered (S2C).
///
/// Spec: `spec/protocol/0x05BF-MatchEntered.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `dispatch case 0x1403ef8fc: +0x108 = id, +0x150 (inside) = 1`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchEntered {
    /// MatchingGameMap id (the slot of 0x05C6, +0x108); never 0
    /// Wire: 32 bits.
    pub game_map_id: u32,
}

impl Wire for MatchEntered {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.game_map_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_game_map_id = r.read_bits(32)? as u32;
        Ok(Self { game_map_id: f_game_map_id })
    }
}

impl Message for MatchEntered {
    const OPCODE: u16 = 0x05BF;
    const NAME: &'static str = "MatchEntered";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05C0 MatchExited (S2C).
///
/// Spec: `spec/protocol/0x05C0-MatchExited.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0`; handler `dispatch case 0x1403ef94c: +0x150 = 0; +0x108 kept`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchExited {
}

impl Wire for MatchExited {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for MatchExited {
    const OPCODE: u16 = 0x05C0;
    const NAME: &'static str = "MatchExited";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05C4 MatchReadyInProgress (S2C).
///
/// Spec: `spec/protocol/0x05C4-AlternateMatchReady.md` (status verified).
///
/// Client functions: read `FUN_140099700`; handler `FUN_1405c3af0: the backfill check; timer GameFormula 618 (fallback 30000 ms); MatchingGameReady(true) when not inside the match, else MatchingGamePendingUpdate`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchReadyInProgress {
    /// Wire: 5 bits.
    pub match_type: u8,
    /// allies still to accept
    /// Wire: 32 bits.
    pub allies_pending: u32,
    /// allies accepted
    /// Wire: 32 bits.
    pub allies_accepted: u32,
}

impl Wire for MatchReadyInProgress {
    const MIN_BITS: usize = 5 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "MatchReadyInProgress.match_type")?;
        w.put(self.allies_pending as u64, 32);
        w.put(self.allies_accepted as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        let f_allies_pending = r.read_bits(32)? as u32;
        let f_allies_accepted = r.read_bits(32)? as u32;
        Ok(Self { match_type: f_match_type, allies_pending: f_allies_pending, allies_accepted: f_allies_accepted })
    }
}

impl Message for MatchReadyInProgress {
    const OPCODE: u16 = 0x05C4;
    const NAME: &'static str = "MatchReadyInProgress";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05C6 MatchJoined (S2C).
///
/// Spec: `spec/protocol/0x05C6-MatchJoined.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_1405c4140: +0x108 = id, clears the pending ready state; does not set the current match type (+0x10c, 0x05E3 only)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchJoined {
    /// MatchingGameMap id (+0x108); 0 leaves the client with no current game: never 0
    /// Wire: 14 bits.
    pub game_map_id: u16,
}

impl Wire for MatchJoined {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.game_map_id as u64, 14, "MatchJoined.game_map_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_game_map_id = r.read_bits(14)? as u16;
        Ok(Self { game_map_id: f_game_map_id })
    }
}

impl Message for MatchJoined {
    const OPCODE: u16 = 0x05C6;
    const NAME: &'static str = "MatchJoined";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05C8 MatchReadyResponse (C2S).
///
/// Spec: `spec/protocol/0x05C8-MatchReadyResponse.md` (status verified).
///
/// Client functions: write `FUN_14007e610`; senders `FUN_1405c3500 (MatchingGameRespondToPending): sent only while the 60 s timer runs; nothing is sent on expiry`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchReadyResponse {
    pub accept: bool,
}

impl Wire for MatchReadyResponse {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.accept);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_accept = r.read_bool()?;
        Ok(Self { accept: f_accept })
    }
}

impl Message for MatchReadyResponse {
    const OPCODE: u16 = 0x05C8;
    const NAME: &'static str = "MatchReadyResponse";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05CA MatchReady (S2C).
///
/// Spec: `spec/protocol/0x05CA-MatchReady.md` (status verified).
///
/// Client functions: read `FUN_140099700`; handler `FUN_1405c39f0: arms the GameFormula 618 timer (dataint0 60000 ms) and fires MatchingGameReady(false); no map id, no in-progress flag`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchReady {
    /// Wire: 5 bits.
    pub match_type: u8,
    /// allies to accept (the total at the start: nTotalAllies = pending + accepted)
    /// Wire: 32 bits.
    pub allies_pending: u32,
    /// enemies to accept (PvP)
    /// Wire: 32 bits.
    pub enemies_pending: u32,
}

impl Wire for MatchReady {
    const MIN_BITS: usize = 5 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "MatchReady.match_type")?;
        w.put(self.allies_pending as u64, 32);
        w.put(self.enemies_pending as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        let f_allies_pending = r.read_bits(32)? as u32;
        let f_enemies_pending = r.read_bits(32)? as u32;
        Ok(Self { match_type: f_match_type, allies_pending: f_allies_pending, enemies_pending: f_enemies_pending })
    }
}

impl Message for MatchReady {
    const OPCODE: u16 = 0x05CA;
    const NAME: &'static str = "MatchReady";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05CC PendingMemberUpdate (S2C).
///
/// Spec: `spec/protocol/0x05CC-PendingMemberUpdate.md` (status verified).
///
/// Client functions: read `FUN_1400807f0`; handler `FUN_1405c3c00: MatchingGamePendingUpdate(all accepted)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PendingMemberUpdate {
    /// 1: one ally moves from pending to accepted; 0: an enemy
    pub is_ally: bool,
}

impl Wire for PendingMemberUpdate {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.is_ally);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_is_ally = r.read_bool()?;
        Ok(Self { is_ally: f_is_ally })
    }
}

impl Message for PendingMemberUpdate {
    const OPCODE: u16 = 0x05CC;
    const NAME: &'static str = "PendingMemberUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05D5 LookForMatchReplacements (C2S).
///
/// Spec: `spec/protocol/0x05D5-LookForMatchReplacements.md` (status verified).
///
/// Client functions: write `FUN_14007d010`; senders `FUN_14076aa30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LookForMatchReplacements {
    /// 1 << role for each role < 3
    /// Wire: 32 bits.
    pub roles: u32,
}

impl Wire for LookForMatchReplacements {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.roles as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_roles = r.read_bits(32)? as u32;
        Ok(Self { roles: f_roles })
    }
}

impl Message for LookForMatchReplacements {
    const OPCODE: u16 = 0x05D5;
    const NAME: &'static str = "LookForMatchReplacements";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05DA LeaveGame (C2S).
///
/// Spec: `spec/protocol/0x05DA-LeaveGame.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; senders `FUN_14076a9f0: sent only when the client's current match type (+0x10c) is not 16`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeaveGame {
}

impl Wire for LeaveGame {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for LeaveGame {
    const OPCODE: u16 = 0x05DA;
    const NAME: &'static str = "LeaveGame";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05DC MatchLeft (S2C).
///
/// Spec: `spec/protocol/0x05DC-MatchLeft.md` (status derived).
///
/// Client functions: read `FUN_14007e950`; handler `FUN_1405c1850: +0x108 = 0, +0x10c = +0x110 = 16, fires MatchLeft`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchLeft {
    /// read and ignored; send 0
    /// Wire: 5 bits.
    pub unused: u8,
}

impl Wire for MatchLeft {
    const MIN_BITS: usize = 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unused as u64, 5, "MatchLeft.unused")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unused = r.read_bits(5)? as u8;
        Ok(Self { unused: f_unused })
    }
}

impl Message for MatchLeft {
    const OPCODE: u16 = 0x05DC;
    const NAME: &'static str = "MatchLeft";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05DF QueueJoined (S2C).
///
/// Spec: `spec/protocol/0x05DF-QueueJoined.md` (status derived).
///
/// Client functions: read `FUN_1400995f0`; handler `FUN_1405c0b80 (reader FUN_1400995f0 = FUN_1400988f0 + FUN_1400989d0 + u32)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueJoined {
    /// not read by the handler: send the match type
    /// Wire: 5 bits.
    pub match_type_unread: u8,
    /// MatchingGameMap ids
    pub game_map_ids: Vec<u32>,
    /// entry+0x38: not traced, send 0
    /// Wire: 14 bits.
    pub unknown_14: u16,
    /// entry+0x40 (OR 4 when as_group)
    /// Wire: 32 bits.
    pub options: u32,
    /// the entry key and the MatchingJoinQueue argument
    /// Wire: 5 bits.
    pub match_type: u8,
    pub as_group: bool,
    /// entry+0x44 = now - this
    /// Wire: 32 bits.
    pub queued_ms_ago: u32,
    /// entry+0x48: not traced, send 0
    /// Wire: 32 bits.
    pub unknown_24: u32,
    /// entry+0x4c: not traced, send 0
    /// Wire: 32 bits.
    pub unknown_28: u32,
}

impl Wire for QueueJoined {
    const MIN_BITS: usize = 5 + 32 + 14 + 32 + 5 + 1 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type_unread as u64, 5, "QueueJoined.match_type_unread")?;
        let n_game_map_count = self.game_map_ids.len();
        w.write_count(n_game_map_count, 32, "QueueJoined.game_map_count")?;
        for e in self.game_map_ids.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.unknown_14 as u64, 14, "QueueJoined.unknown_14")?;
        w.put(self.options as u64, 32);
        w.write_uint(self.match_type as u64, 5, "QueueJoined.match_type")?;
        w.write_bool(self.as_group);
        w.put(self.queued_ms_ago as u64, 32);
        w.put(self.unknown_24 as u64, 32);
        w.put(self.unknown_28 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type_unread = r.read_bits(5)? as u8;
        let n_game_map_count = r.read_count(32, 32, "QueueJoined.game_map_count")?;
        let mut f_game_map_ids = Vec::with_capacity(n_game_map_count);
        for _ in 0..n_game_map_count { f_game_map_ids.push(r.read_bits(32)? as u32); }
        let f_unknown_14 = r.read_bits(14)? as u16;
        let f_options = r.read_bits(32)? as u32;
        let f_match_type = r.read_bits(5)? as u8;
        let f_as_group = r.read_bool()?;
        let f_queued_ms_ago = r.read_bits(32)? as u32;
        let f_unknown_24 = r.read_bits(32)? as u32;
        let f_unknown_28 = r.read_bits(32)? as u32;
        Ok(Self { match_type_unread: f_match_type_unread, game_map_ids: f_game_map_ids, unknown_14: f_unknown_14, options: f_options, match_type: f_match_type, as_group: f_as_group, queued_ms_ago: f_queued_ms_ago, unknown_24: f_unknown_24, unknown_28: f_unknown_28 })
    }
}

impl Message for QueueJoined {
    const OPCODE: u16 = 0x05DF;
    const NAME: &'static str = "QueueJoined";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05E1 QueueResult (S2C).
///
/// Spec: `spec/protocol/0x05E1-QueueResult.md` (status derived).
///
/// Client functions: read `FUN_1400998c0`; handler `FUN_1405c3d30: FUN_1405c0760(state, code, NULL, 16) then result 15 MatchLeft, 22 role check cancelled, 23 pending reset; no queue is added or removed`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueResult {
    /// MatchQueueResult 0..51 (no 39)
    /// Wire: 6 bits.
    pub result: u8,
    /// the 0x05E3 update code: 1 and 6 cancel a role check; 2-5, 7-9 nothing; 0 and 10-15 ERASE the current match
    /// Wire: 4 bits.
    pub update_code: u8,
}

impl Wire for QueueResult {
    const MIN_BITS: usize = 6 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 6, "QueueResult.result")?;
        w.write_uint(self.update_code as u64, 4, "QueueResult.update_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(6)? as u8;
        let f_update_code = r.read_bits(4)? as u8;
        Ok(Self { result: f_result, update_code: f_update_code })
    }
}

impl Message for QueueResult {
    const OPCODE: u16 = 0x05E1;
    const NAME: &'static str = "QueueResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05E3 QueueState (S2C).
///
/// Spec: `spec/protocol/0x05E3-QueueState.md` (status derived).
///
/// Client functions: read `FUN_140099650`; handler `FUN_1405c3e40 -> FUN_1405c0760`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueState {
    /// 1 and 6 cancel a role check; 2-5, 7-9 nothing; 0 and 10-15 ERASE the current match
    /// Wire: 4 bits.
    pub update_code: u8,
    /// MatchType of the current match, 16 = none; a value different from the client's erases its match. The only message that sets +0x10c
    /// Wire: 5 bits.
    pub current_match_type: u8,
    /// MatchType of the role check (+0x110), 16 = none
    /// Wire: 5 bits.
    pub role_check_type: u8,
    /// per MatchType: 1 queued (kept or created), 0 not (a queue that was there is removed: MatchingLeaveQueue)
    pub queued: [u8; 16],
}

impl Wire for QueueState {
    const MIN_BITS: usize = 4 + 5 + 5 + 16 * (1);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.update_code as u64, 4, "QueueState.update_code")?;
        w.write_uint(self.current_match_type as u64, 5, "QueueState.current_match_type")?;
        w.write_uint(self.role_check_type as u64, 5, "QueueState.role_check_type")?;
        for e in self.queued.iter() {
            w.write_uint(*e as u64, 1, "QueueState.queued")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_update_code = r.read_bits(4)? as u8;
        let f_current_match_type = r.read_bits(5)? as u8;
        let f_role_check_type = r.read_bits(5)? as u8;
        let f_queued = [r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8, r.read_bits(1)? as u8];
        Ok(Self { update_code: f_update_code, current_match_type: f_current_match_type, role_check_type: f_role_check_type, queued: f_queued })
    }
}

impl Message for QueueState {
    const OPCODE: u16 = 0x05E3;
    const NAME: &'static str = "QueueState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05EF QueueForMatch (C2S).
///
/// Spec: `spec/protocol/0x05EF-QueueForMatch.md` (status derived).
///
/// Client functions: write `FUN_140098a70`; senders `FUN_14076c830 (Queue): the solo branch`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueForMatch {
    /// Wire: 5 bits.
    pub match_type: u8,
    pub game_map_ids: Vec<u32>,
    /// not determined (a game type id, PvP only, per the second reading)
    /// Wire: 14 bits.
    pub unknown_14: u16,
    /// (0x40 or 0x20) | 0x100 | 0x80 by the queue flags, ANDed with the type's mask (Dungeon 0x115); bit meanings not traced
    /// Wire: 32 bits.
    pub options: u32,
    /// role bits 1 / 2 / 4; Dungeon and Adventure with 0 are refused locally (result 6)
    /// Wire: 32 bits.
    pub roles: u32,
    /// inferred: the prime level
    /// Wire: 32 bits.
    pub unknown_last: u32,
}

impl Wire for QueueForMatch {
    const MIN_BITS: usize = 5 + 32 + 14 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "QueueForMatch.match_type")?;
        let n_game_map_count = self.game_map_ids.len();
        w.write_count(n_game_map_count, 32, "QueueForMatch.game_map_count")?;
        for e in self.game_map_ids.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.unknown_14 as u64, 14, "QueueForMatch.unknown_14")?;
        w.put(self.options as u64, 32);
        w.put(self.roles as u64, 32);
        w.put(self.unknown_last as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        let n_game_map_count = r.read_count(32, 32, "QueueForMatch.game_map_count")?;
        let mut f_game_map_ids = Vec::with_capacity(n_game_map_count);
        for _ in 0..n_game_map_count { f_game_map_ids.push(r.read_bits(32)? as u32); }
        let f_unknown_14 = r.read_bits(14)? as u16;
        let f_options = r.read_bits(32)? as u32;
        let f_roles = r.read_bits(32)? as u32;
        let f_unknown_last = r.read_bits(32)? as u32;
        Ok(Self { match_type: f_match_type, game_map_ids: f_game_map_ids, unknown_14: f_unknown_14, options: f_options, roles: f_roles, unknown_last: f_unknown_last })
    }
}

impl Message for QueueForMatch {
    const OPCODE: u16 = 0x05EF;
    const NAME: &'static str = "QueueForMatch";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05F1 RoleCheckStarted (S2C).
///
/// Spec: `spec/protocol/0x05F1-RoleCheckStarted.md` (status verified).
///
/// Client functions: read `FUN_1400807f0`; handler `FUN_1405c0e90: +0xa4 = 1; send 0x05E3 with role_check_type first`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoleCheckStarted {
    /// Lua bRolesRequired: the role buttons are shown
    pub roles_required: bool,
}

impl Wire for RoleCheckStarted {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.roles_required);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_roles_required = r.read_bool()?;
        Ok(Self { roles_required: f_roles_required })
    }
}

impl Message for RoleCheckStarted {
    const OPCODE: u16 = 0x05F1;
    const NAME: &'static str = "RoleCheckStarted";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05F2 MatchLookingForReplacements (S2C).
///
/// Spec: `spec/protocol/0x05F2-MatchLookingForReplacements.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchLookingForReplacements {
}

impl Wire for MatchLookingForReplacements {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for MatchLookingForReplacements {
    const OPCODE: u16 = 0x05F2;
    const NAME: &'static str = "MatchLookingForReplacements";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05F3 QueuePartyForMatch (C2S).
///
/// Spec: `spec/protocol/0x05F3-QueuePartyForMatch.md` (status derived).
///
/// Client functions: write `FUN_140098a70`; senders `FUN_14076c830 (QueueAsGroup): the group branch`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueuePartyForMatch {
    /// Wire: 5 bits.
    pub match_type: u8,
    pub game_map_ids: Vec<u32>,
    /// Wire: 14 bits.
    pub unknown_14: u16,
    /// Wire: 32 bits.
    pub options: u32,
    /// Wire: 32 bits.
    pub roles: u32,
    /// Wire: 32 bits.
    pub unknown_last: u32,
}

impl Wire for QueuePartyForMatch {
    const MIN_BITS: usize = 5 + 32 + 14 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "QueuePartyForMatch.match_type")?;
        let n_game_map_count = self.game_map_ids.len();
        w.write_count(n_game_map_count, 32, "QueuePartyForMatch.game_map_count")?;
        for e in self.game_map_ids.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.unknown_14 as u64, 14, "QueuePartyForMatch.unknown_14")?;
        w.put(self.options as u64, 32);
        w.put(self.roles as u64, 32);
        w.put(self.unknown_last as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        let n_game_map_count = r.read_count(32, 32, "QueuePartyForMatch.game_map_count")?;
        let mut f_game_map_ids = Vec::with_capacity(n_game_map_count);
        for _ in 0..n_game_map_count { f_game_map_ids.push(r.read_bits(32)? as u32); }
        let f_unknown_14 = r.read_bits(14)? as u16;
        let f_options = r.read_bits(32)? as u32;
        let f_roles = r.read_bits(32)? as u32;
        let f_unknown_last = r.read_bits(32)? as u32;
        Ok(Self { match_type: f_match_type, game_map_ids: f_game_map_ids, unknown_14: f_unknown_14, options: f_options, roles: f_roles, unknown_last: f_unknown_last })
    }
}

impl Message for QueuePartyForMatch {
    const OPCODE: u16 = 0x05F3;
    const NAME: &'static str = "QueuePartyForMatch";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05F8 QueueRandomMatch (C2S).
///
/// Spec: `spec/protocol/0x05F8-QueueRandomMatch.md` (status derived).
///
/// Client functions: write `FUN_140098c00`; senders `FUN_14076c830, writer FUN_140098c00 (param[1] options, param[2] roles)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueRandomMatch {
    /// Wire: 5 bits.
    pub match_type: u8,
    /// the capability-masked options
    /// Wire: 32 bits.
    pub options: u32,
    /// role bits 1 / 2 / 4
    /// Wire: 32 bits.
    pub roles: u32,
}

impl Wire for QueueRandomMatch {
    const MIN_BITS: usize = 5 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "QueueRandomMatch.match_type")?;
        w.put(self.options as u64, 32);
        w.put(self.roles as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        let f_options = r.read_bits(32)? as u32;
        let f_roles = r.read_bits(32)? as u32;
        Ok(Self { match_type: f_match_type, options: f_options, roles: f_roles })
    }
}

impl Message for QueueRandomMatch {
    const OPCODE: u16 = 0x05F8;
    const NAME: &'static str = "QueueRandomMatch";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05F9 QueueRandomPartyMatch (C2S).
///
/// Spec: `spec/protocol/0x05F9-QueueRandomPartyMatch.md` (status derived).
///
/// Client functions: write `FUN_140098c00`; senders `FUN_14076c830 (group branch)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueRandomPartyMatch {
    /// Wire: 5 bits.
    pub match_type: u8,
    /// Wire: 32 bits.
    pub options: u32,
    /// Wire: 32 bits.
    pub roles: u32,
}

impl Wire for QueueRandomPartyMatch {
    const MIN_BITS: usize = 5 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "QueueRandomPartyMatch.match_type")?;
        w.put(self.options as u64, 32);
        w.put(self.roles as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        let f_options = r.read_bits(32)? as u32;
        let f_roles = r.read_bits(32)? as u32;
        Ok(Self { match_type: f_match_type, options: f_options, roles: f_roles })
    }
}

impl Message for QueueRandomPartyMatch {
    const OPCODE: u16 = 0x05F9;
    const NAME: &'static str = "QueueRandomPartyMatch";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0602 StopLookingForMatchReplacements (C2S).
///
/// Spec: `spec/protocol/0x0602-StopLookingForMatchReplacements.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StopLookingForMatchReplacements {
}

impl Wire for StopLookingForMatchReplacements {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for StopLookingForMatchReplacements {
    const OPCODE: u16 = 0x0602;
    const NAME: &'static str = "StopLookingForMatchReplacements";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0604 MatchStoppedLookingForReplacements (S2C).
///
/// Spec: `spec/protocol/0x0604-MatchStoppedLookingForReplacements.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchStoppedLookingForReplacements {
}

impl Wire for MatchStoppedLookingForReplacements {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for MatchStoppedLookingForReplacements {
    const OPCODE: u16 = 0x0604;
    const NAME: &'static str = "MatchStoppedLookingForReplacements";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0606 TransferIntoMatch (C2S).
///
/// Spec: `spec/protocol/0x0606-TransferIntoMatch.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; senders `FUN_14076ac30: sent only when +0x108 resolves to a type whose flags have bit 0 (Dungeon yes)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransferIntoMatch {
}

impl Wire for TransferIntoMatch {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for TransferIntoMatch {
    const OPCODE: u16 = 0x0606;
    const NAME: &'static str = "TransferIntoMatch";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0634 MovementControlMode (S2C).
///
/// Spec: `spec/protocol/0x0634-MovementControlMode.md` (status verified).
///
/// Client functions: read `FUN_14007ab50 (32 bits)`; write `FUN_14007d010 (registered; no client sender found)`; handler `inline at world dispatcher case 0x1403ec7fc`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MovementControlMode {
    /// stored at world+0x70a4. FUN_1403a25c0 (local movement update) compares it with 0 and 2, and the input handler FUN_1404d7a10 compares it with a constant; what the values mean is not derived. Initial value 0
    /// Wire: 32 bits.
    pub mode: u32,
}

impl Wire for MovementControlMode {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.mode as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mode = r.read_bits(32)? as u32;
        Ok(Self { mode: f_mode })
    }
}

impl Message for MovementControlMode {
    const OPCODE: u16 = 0x0634;
    const NAME: &'static str = "MovementControlMode";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0635 ControlAck (C2S).
///
/// Spec: `spec/protocol/0x0635-ControlAck.md` (status verified).
///
/// Client functions: write `FUN_14007d010 (32 bits)`; read `FUN_14007ab50 (registered; the world dispatcher has no case for 0x0635)`; sender `FUN_14057a630 (the 0x0636 handler)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ControlAck {
    /// the `token` of the 0x0636 being acknowledged
    /// Wire: 32 bits.
    pub token: u32,
}

impl Wire for ControlAck {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.token as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_token = r.read_bits(32)? as u32;
        Ok(Self { token: f_token })
    }
}

impl Message for ControlAck {
    const OPCODE: u16 = 0x0635;
    const NAME: &'static str = "ControlAck";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0636 SetControlledUnit (S2C).
///
/// Spec: `spec/protocol/0x0636-SetControlledUnit.md` (status derived).
///
/// Client functions: read `FUN_1400b09d0`; write `FUN_1400b07c0 (registered; no client sender found)`; handler `FUN_14057a630 (world dispatcher case 0x1403ec7c9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetControlledUnit {
    /// echoed back in 0x0635; the handler does not use it otherwise
    /// Wire: 32 bits.
    pub token: u32,
    /// when set, clears the controlled unit's command channels first (FUN_1405b3cf0 at the current clock)
    pub reset_commands: bool,
    /// the unit to control. For the player itself: the id from 0x0262 / 0x019B
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for SetControlledUnit {
    const MIN_BITS: usize = 32 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.token as u64, 32);
        w.write_bool(self.reset_commands);
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_token = r.read_bits(32)? as u32;
        let f_reset_commands = r.read_bool()?;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { token: f_token, reset_commands: f_reset_commands, unit_id: f_unit_id })
    }
}

impl Message for SetControlledUnit {
    const OPCODE: u16 = 0x0636;
    const NAME: &'static str = "SetControlledUnit";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0637 ClientUnitCommands (C2S).
///
/// Spec: `spec/protocol/0x0637-ClientUnitCommands.md` (status derived).
///
/// Client functions: write `FUN_1400b0560`; size `FUN_1400b04c0`; read `FUN_1400b06f0 (registered; the world dispatcher has no case for 0x0637)`; sender `FUN_14057a2c0 (timer at world+0x7030; also called directly before a cast and from the local movement update)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientUnitCommands {
    /// the client's game clock (DAT_140c636a8, milliseconds) when the batch is sent
    /// Wire: 32 bits.
    pub time: u32,
    /// in order; a `SetTime` command gives the time at which the commands after it apply
    pub commands: Vec<EntityCommand>,
}

impl Wire for ClientUnitCommands {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.time as u64, 32);
        let n_command_count = self.commands.len();
        w.write_count(n_command_count, 32, "ClientUnitCommands.command_count")?;
        for e in self.commands.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_time = r.read_bits(32)? as u32;
        let n_command_count = r.read_count(32, <EntityCommand as Wire>::MIN_BITS, "ClientUnitCommands.command_count")?;
        let mut f_commands = Vec::with_capacity(n_command_count);
        for _ in 0..n_command_count { f_commands.push(EntityCommand::decode(r)?); }
        Ok(Self { time: f_time, commands: f_commands })
    }
}

impl Message for ClientUnitCommands {
    const OPCODE: u16 = 0x0637;
    const NAME: &'static str = "ClientUnitCommands";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0638 UnitCommands (S2C).
///
/// Spec: `spec/protocol/0x0638-UnitCommands.md` (status derived).
///
/// Client functions: read `FUN_1400b03a0`; write `FUN_1400b0140 (registered; no client sender found)`; handler `FUN_14057a830 (world dispatcher case 0x1403ec7ea)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitCommands {
    /// the unit; an unknown id logs an error and the message is dropped
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// server clock in milliseconds for this batch; feeds the unit's clock estimator (FUN_14079ab90 at unit+0xd5c with the client clock), which maps server command times onto the client clock
    /// Wire: 32 bits.
    pub time: u32,
    /// when set, clears the unit's command channels at the current client clock and restarts its clock estimator before applying
    pub reset_commands: bool,
    /// stored at unit+0xd58 (the flag 0x0636 tests before it sends 0x063A)
    pub server_controlled: bool,
    /// applied in order with FUN_1405b4ab0
    pub commands: Vec<EntityCommand>,
}

impl Wire for UnitCommands {
    const MIN_BITS: usize = 32 + 32 + 1 + 1 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.time as u64, 32);
        w.write_bool(self.reset_commands);
        w.write_bool(self.server_controlled);
        let n_command_count = self.commands.len();
        w.write_count(n_command_count, 5, "UnitCommands.command_count")?;
        for e in self.commands.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_time = r.read_bits(32)? as u32;
        let f_reset_commands = r.read_bool()?;
        let f_server_controlled = r.read_bool()?;
        let n_command_count = r.read_count(5, <EntityCommand as Wire>::MIN_BITS, "UnitCommands.command_count")?;
        let mut f_commands = Vec::with_capacity(n_command_count);
        for _ in 0..n_command_count { f_commands.push(EntityCommand::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, time: f_time, reset_commands: f_reset_commands, server_controlled: f_server_controlled, commands: f_commands })
    }
}

impl Message for UnitCommands {
    const OPCODE: u16 = 0x0638;
    const NAME: &'static str = "UnitCommands";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0639 ControlRevoked (S2C).
///
/// Spec: `spec/protocol/0x0639-ControlRevoked.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0 (no fields)`; write `FUN_140001ba0 (registered; no client sender found)`; handler `FUN_14057a790 (world dispatcher case 0x1403ec7db)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ControlRevoked {
}

impl Wire for ControlRevoked {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for ControlRevoked {
    const OPCODE: u16 = 0x0639;
    const NAME: &'static str = "ControlRevoked";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x063A ZoneChanged (C2S).
///
/// Spec: `spec/protocol/0x063A-ZoneChanged.md` (status verified).
///
/// Client functions: write `FUN_1400b0a50`; size `FUN_1400b0a40`; read `FUN_1400b0be0 (registered; the world dispatcher has no case for 0x063A)`; sender `FUN_14057a2c0 (movement timer), FUN_14057a630 (0x0636 handler)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneChanged {
    /// world+0x7150 before the change (the value last reported, first by 0x00F2)
    /// Wire: 15 bits.
    pub old_zone_id: u16,
    /// controlled_unit+0x17e8, the zone at its current position
    /// Wire: 15 bits.
    pub new_zone_id: u16,
}

impl Wire for ZoneChanged {
    const MIN_BITS: usize = 15 + 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.old_zone_id as u64, 15, "ZoneChanged.old_zone_id")?;
        w.write_uint(self.new_zone_id as u64, 15, "ZoneChanged.new_zone_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_old_zone_id = r.read_bits(15)? as u16;
        let f_new_zone_id = r.read_bits(15)? as u16;
        Ok(Self { old_zone_id: f_old_zone_id, new_zone_id: f_new_zone_id })
    }
}

impl Message for ZoneChanged {
    const OPCODE: u16 = 0x063A;
    const NAME: &'static str = "ZoneChanged";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x063B ClientOptionValue (C2S).
///
/// Spec: `spec/protocol/0x063B-ClientOptionValue.md` (status derived).
///
/// Client functions: write `FUN_14007d010 (32 bits)`; size `FUN_14007d000`; sender `FUN_1403b67e0 (the 0x00F1 handler)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientOptionValue {
    /// `DAT_140c45df0[min(DAT_140c45de0, *DAT_140c63750)]`: the current value of a client option slot. The same slot is compared with 1 in the sprint toggle FUN_1403980a0 (sender of 0x017E), so it is a movement-related option; which one is not derived
    /// Wire: 32 bits.
    pub option_value: u32,
}

impl Wire for ClientOptionValue {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.option_value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_option_value = r.read_bits(32)? as u32;
        Ok(Self { option_value: f_option_value })
    }
}

impl Message for ClientOptionValue {
    const OPCODE: u16 = 0x063B;
    const NAME: &'static str = "ClientOptionValue";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x063D LoginFailure (S2C).
///
/// Spec: `spec/protocol/0x063D-LoginFailure.md` (status verified).
///
/// Client functions: read `FUN_140081b60`; handler `FUN_140037db0 -> FUN_1400384b0 fires LoginError`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoginFailure {
    /// 0x15 = too many attempts (message 0x95D19 with the wait time); any other value is passed through FUN_1400383a0
    /// Wire: 32 bits.
    pub code: u32,
    /// error code shown by LoginError when code != 0x15
    /// Wire: 32 bits.
    pub detail: u32,
    /// shown as "%-1.1f" (scaled by DAT_140b7a064) when code == 0x15
    pub retry_seconds: f32,
}

impl Wire for LoginFailure {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.code as u64, 32);
        w.put(self.detail as u64, 32);
        w.write_f32(self.retry_seconds);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_code = r.read_bits(32)? as u32;
        let f_detail = r.read_bits(32)? as u32;
        let f_retry_seconds = r.read_f32()?;
        Ok(Self { code: f_code, detail: f_detail, retry_seconds: f_retry_seconds })
    }
}

impl Message for LoginFailure {
    const OPCODE: u16 = 0x063D;
    const NAME: &'static str = "LoginFailure";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0640 DisabledGameplaySystems (S2C).
///
/// Spec: `spec/protocol/0x0640-DisabledGameplaySystems.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1403cd760 (world dispatcher case 0x1403f0d74)`; uses `FUN_140619730`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DisabledGameplaySystems {
    /// stored at world+0x7F68. Bit 0 = item auctions disabled, bit 1 = commodity exchange disabled; other bits are stored but not acted on here
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for DisabledGameplaySystems {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_flags = r.read_bits(32)? as u32;
        Ok(Self { flags: f_flags })
    }
}

impl Message for DisabledGameplaySystems {
    const OPCODE: u16 = 0x0640;
    const NAME: &'static str = "DisabledGameplaySystems";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0642 PrerequisiteFailure (S2C).
///
/// Spec: `spec/protocol/0x0642-PrerequisiteFailure.md` (status verified).
///
/// Client functions: read `FUN_1400a3f00`; handler `FUN_14049c1a0 (world dispatcher case 0x1403ef2e4)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrerequisiteFailure {
    /// `Prerequisite.tbl` id; its `localizedTextIdFailure` is the text. 0 or unknown: nothing is shown
    /// Wire: 17 bits.
    pub prerequisite_id: u32,
    /// `PrerequisiteType.tbl` id; its `localizedTextIdError` is used when the prerequisite row has no failure text
    /// Wire: 9 bits.
    pub prerequisite_type_id: u16,
    /// `LocalizedText` id of a format string that receives the failure text as its argument; 0 = the client's default format (0x1409f06e4)
    /// Wire: 21 bits.
    pub wrapper_text_id: u32,
}

impl Wire for PrerequisiteFailure {
    const MIN_BITS: usize = 17 + 9 + 21;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.prerequisite_id as u64, 17, "PrerequisiteFailure.prerequisite_id")?;
        w.write_uint(self.prerequisite_type_id as u64, 9, "PrerequisiteFailure.prerequisite_type_id")?;
        w.write_uint(self.wrapper_text_id as u64, 21, "PrerequisiteFailure.wrapper_text_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_prerequisite_id = r.read_bits(17)? as u32;
        let f_prerequisite_type_id = r.read_bits(9)? as u16;
        let f_wrapper_text_id = r.read_bits(21)? as u32;
        Ok(Self { prerequisite_id: f_prerequisite_id, prerequisite_type_id: f_prerequisite_type_id, wrapper_text_id: f_wrapper_text_id })
    }
}

impl Message for PrerequisiteFailure {
    const OPCODE: u16 = 0x0642;
    const NAME: &'static str = "PrerequisiteFailure";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0667 ExperimentationOpen (S2C).
///
/// Spec: `spec/protocol/0x0667-OpenScientistExperiment.md` (status verified).
///
/// Client functions: read `FUN_14007add0`; handler `FUN_140618ed0`; dispatch_case `0x1403ed20a`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentationOpen {
    /// The experiment unit the player is interacting with. This message is the answer to C2S 0x07EA {unit, 0x1D}: the client needs interaction type 0x1D (ScientistActivate) open, and the unit's creature record gives the experimentation id whose type-22 mission must exist and be incomplete.
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Four PathScientistExperimentationPattern ids, stored IN ORDER as the solution (the client checks guesses against it locally). The choice list shown is their distinct values, filled to four from the experiment's pattern list and shuffled.
    pub pattern: [u32; 4],
}

impl Wire for ExperimentationOpen {
    const MIN_BITS: usize = 32 + 4 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        for e in self.pattern.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_pattern = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { unit_id: f_unit_id, pattern: f_pattern })
    }
}

impl Message for ExperimentationOpen {
    const OPCODE: u16 = 0x0667;
    const NAME: &'static str = "ExperimentationOpen";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0669 ScanBotState (S2C).
///
/// Spec: `spec/protocol/0x0669-PathMessage0669.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1406120b0`; dispatch_case `0x1403eed76 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanBotState {
    /// Non-zero = the scan bot is out (PlayerPathScientistScanBotDeployed); 0 = gone (PlayerPathScientistScanBotDespawned, then ...Cooldown(cooldown_ms / 1000)). The client stores it and only tests it for non-zero; the spec file labels it the deployed scan bot's unit id.
    /// Wire: 32 bits.
    pub deployed: u32,
    /// Non-zero sets the client-side summon cooldown to end at now + cooldown_ms (milliseconds); 0 leaves the stored cooldown alone.
    /// Wire: 32 bits.
    pub cooldown_ms: u32,
}

impl Wire for ScanBotState {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.deployed as u64, 32);
        w.put(self.cooldown_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_deployed = r.read_bits(32)? as u32;
        let f_cooldown_ms = r.read_bits(32)? as u32;
        Ok(Self { deployed: f_deployed, cooldown_ms: f_cooldown_ms })
    }
}

impl Message for ScanBotState {
    const OPCODE: u16 = 0x0669;
    const NAME: &'static str = "ScanBotState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x066A ExperimentationSolved (C2S).
///
/// Spec: `spec/protocol/0x066A-AttemptScientistExperiment.md` (status verified).
///
/// Client functions: write `FUN_14007b030`; size `FUN_14007b020`; sender `FUN_140619220 (AttemptScientistExperimentation)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExperimentationSolved {
    /// The four chosen PathScientistExperimentationPattern ids in slot order (16 raw bytes on the wire). The client compares each guess with the 0x0667 solution itself and sends this ONLY when all four positions match; wrong guesses send nothing.
    pub pattern: [u32; 4],
}

impl Wire for ExperimentationSolved {
    const MIN_BITS: usize = 4 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.pattern.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pattern = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { pattern: f_pattern })
    }
}

impl Message for ExperimentationSolved {
    const OPCODE: u16 = 0x066A;
    const NAME: &'static str = "ExperimentationSolved";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x066C SettlerBuildResult (S2C).
///
/// Spec: `spec/protocol/0x066C-PathMessage066C.md` (status derived).
///
/// Client functions: read `FUN_14007aa70`; dispatch_case `0x1403ed026`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerBuildResult {
    /// Build result code, passed to SettlerBuildResult(result, name). The client has no enum for it and the depot window closes on any result.
    /// Wire: 32 bits.
    pub result: u32,
    /// Non-zero = the name passed to Lua is the group's localizedTextIdName, else empty. The client only tests the 15 bits for non-zero; what retail put here is open. **PROVISIONAL**: 1 is assumed.
    /// Wire: 15 bits.
    pub has_name: u16,
    /// PathSettlerImprovementGroup row id (one depot spot with up to four tiers).
    /// Wire: 14 bits.
    pub group_id: u16,
}

impl Wire for SettlerBuildResult {
    const MIN_BITS: usize = 32 + 15 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.result as u64, 32);
        w.write_uint(self.has_name as u64, 15, "SettlerBuildResult.has_name")?;
        w.write_uint(self.group_id as u64, 14, "SettlerBuildResult.group_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(32)? as u32;
        let f_has_name = r.read_bits(15)? as u16;
        let f_group_id = r.read_bits(14)? as u16;
        Ok(Self { result: f_result, has_name: f_has_name, group_id: f_group_id })
    }
}

impl Message for SettlerBuildResult {
    const OPCODE: u16 = 0x066C;
    const NAME: &'static str = "SettlerBuildResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x066D SettlerDepotOpen (S2C).
///
/// Spec: `spec/protocol/0x066D-PathMessage066D.md` (status derived).
///
/// Client functions: read `FUN_14007a550`; dispatch_case `0x1403ece32`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerDepotOpen {
    /// The depot unit the player interacted with: this message is the answer to C2S 0x07EA {unit, 0x1E} and needs interaction type 0x1E (SettlerImprovement) open on the client.
    /// Wire: 32 bits.
    pub depot_unit_id: u32,
    /// PathSettlerImprovementGroup row ids offered at this depot: InvokeSettlerBuild(unit, improvements); groups the client cannot resolve are left out.
    pub group_ids: Vec<u32>,
}

impl Wire for SettlerDepotOpen {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.depot_unit_id as u64, 32);
        let n_group_count = self.group_ids.len();
        w.write_count(n_group_count, 32, "SettlerDepotOpen.group_count")?;
        for e in self.group_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_depot_unit_id = r.read_bits(32)? as u32;
        let n_group_count = r.read_count(32, 32, "SettlerDepotOpen.group_count")?;
        let mut f_group_ids = Vec::with_capacity(n_group_count);
        for _ in 0..n_group_count { f_group_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { depot_unit_id: f_depot_unit_id, group_ids: f_group_ids })
    }
}

impl Message for SettlerDepotOpen {
    const OPCODE: u16 = 0x066D;
    const NAME: &'static str = "SettlerDepotOpen";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x066E SettlerHubStatus (S2C).
///
/// Spec: `spec/protocol/0x066E-PathMessage066E.md` (status derived).
///
/// Client functions: read `FUN_14007a800`; handler `FUN_140618400 (the spec gives FUN_1406185a0 to 0x0671)`; dispatch_case `0x1403ecead (spec front matter)`; record_read `FUN_14007a730`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerHubStatus {
    /// PathSettlerHub row id.
    /// Wire: 14 bits.
    pub hub_id: u16,
    /// Build status of the hub's improvement groups.
    pub groups: Vec<SettlerGroupRecord>,
}

impl Wire for SettlerHubStatus {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.hub_id as u64, 14, "SettlerHubStatus.hub_id")?;
        let n_group_count = self.groups.len();
        w.write_count(n_group_count, 32, "SettlerHubStatus.group_count")?;
        for e in self.groups.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_hub_id = r.read_bits(14)? as u16;
        let n_group_count = r.read_count(32, <SettlerGroupRecord as Wire>::MIN_BITS, "SettlerHubStatus.group_count")?;
        let mut f_groups = Vec::with_capacity(n_group_count);
        for _ in 0..n_group_count { f_groups.push(SettlerGroupRecord::decode(r)?); }
        Ok(Self { hub_id: f_hub_id, groups: f_groups })
    }
}

impl Message for SettlerHubStatus {
    const OPCODE: u16 = 0x066E;
    const NAME: &'static str = "SettlerHubStatus";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x066F SettlerHubReward (S2C).
///
/// Spec: `spec/protocol/0x066F-PathMessage066F.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; dispatch_case `0x1403edb4b (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerHubReward {
    /// PathSettlerHub row id. Fires SettlerHubReward(text) with the hub's localizedTextIdRewardNotify; unknown hub: nothing.
    /// Wire: 14 bits.
    pub hub_id: u16,
}

impl Wire for SettlerHubReward {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.hub_id as u64, 14, "SettlerHubReward.hub_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_hub_id = r.read_bits(14)? as u16;
        Ok(Self { hub_id: f_hub_id })
    }
}

impl Message for SettlerHubReward {
    const OPCODE: u16 = 0x066F;
    const NAME: &'static str = "SettlerHubReward";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0670 SettlerBuildTier (C2S).
///
/// Spec: `spec/protocol/0x0670-RequestSettlerBuildTier.md` (status verified).
///
/// Client functions: write `FUN_14007ab80`; size `FUN_14007ab70`; sender `FUN_140682320 (SettlerImprovement:BuildTier)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerBuildTier {
    /// PathSettlerImprovementGroup row id (one depot spot with up to four tiers).
    /// Wire: 14 bits.
    pub group_id: u16,
    /// 0-based tier to build (Lua SettlerImprovement:BuildTier(n) sends n-1; the client refuses locally when n is outside the group's tier range).
    /// Wire: 32 bits.
    pub tier_index: u32,
}

impl Wire for SettlerBuildTier {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.group_id as u64, 14, "SettlerBuildTier.group_id")?;
        w.put(self.tier_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(14)? as u16;
        let f_tier_index = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, tier_index: f_tier_index })
    }
}

impl Message for SettlerBuildTier {
    const OPCODE: u16 = 0x0670;
    const NAME: &'static str = "SettlerBuildTier";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0671 SettlerGroupStatus (S2C).
///
/// Spec: `spec/protocol/0x0671-PathMessage0671.md` (status derived).
///
/// Client functions: read `FUN_14007a7b0`; handler `FUN_1406185a0`; dispatch_case `0x1403ecec7 (spec front matter)`; record_read `FUN_14007a730`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerGroupStatus {
    /// PathSettlerHub row id.
    /// Wire: 14 bits.
    pub hub_id: u16,
    /// The one group's build status (the same record 0x066E lists).
    pub group: SettlerGroupRecord,
}

impl Wire for SettlerGroupStatus {
    const MIN_BITS: usize = 14 + <SettlerGroupRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.hub_id as u64, 14, "SettlerGroupStatus.hub_id")?;
        self.group.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_hub_id = r.read_bits(14)? as u16;
        let f_group = SettlerGroupRecord::decode(r)?;
        Ok(Self { hub_id: f_hub_id, group: f_group })
    }
}

impl Message for SettlerGroupStatus {
    const OPCODE: u16 = 0x0671;
    const NAME: &'static str = "SettlerGroupStatus";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0672 SettlerImprovementUsed (S2C).
///
/// Spec: `spec/protocol/0x0672-PathMessage0672.md` (status derived).
///
/// Client functions: read `FUN_14007a6c0`; handler `FUN_14042dcb0`; dispatch_case `0x1403ecee1 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerImprovementUsed {
    /// PathSettlerImprovementGroup row id (one depot spot with up to four tiers).
    /// Wire: 14 bits.
    pub group_id: u16,
    /// The player who used the improvement: prints the '$person used $improvement' system line (text 0x4D443) and fires SettlerNotifyUse.
    pub player_name: WString,
}

impl Wire for SettlerImprovementUsed {
    const MIN_BITS: usize = 14 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.group_id as u64, 14, "SettlerImprovementUsed.group_id")?;
        w.write_wstring(&self.player_name, "SettlerImprovementUsed.player_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(14)? as u16;
        let f_player_name = r.read_wstring("SettlerImprovementUsed.player_name")?;
        Ok(Self { group_id: f_group_id, player_name: f_player_name })
    }
}

impl Message for SettlerImprovementUsed {
    const OPCODE: u16 = 0x0672;
    const NAME: &'static str = "SettlerImprovementUsed";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0673 SettlerInfrastructureComplete (S2C).
///
/// Spec: `spec/protocol/0x0673-PathMessage0673.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; dispatch_case `0x1403ed10a (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerInfrastructureComplete {
    /// 32 bits that no client code reads; send 0. The case only fires SettlerInfrastructureComplete with no arguments.
    /// Wire: 32 bits.
    pub unused: u32,
}

impl Wire for SettlerInfrastructureComplete {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unused as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unused = r.read_bits(32)? as u32;
        Ok(Self { unused: f_unused })
    }
}

impl Message for SettlerInfrastructureComplete {
    const OPCODE: u16 = 0x0673;
    const NAME: &'static str = "SettlerInfrastructureComplete";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0674 SettlerInfrastructureUpdate (S2C).
///
/// Spec: `spec/protocol/0x0674-PathMessage0674.md` (status verified).
///
/// Client functions: read `FUN_14007aae0`; dispatch_case `0x1403ed09d`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerInfrastructureUpdate {
    /// PathSettlerInfrastructure row id (32 bits on the wire). Unknown id: dropped.
    /// Wire: 32 bits.
    pub infrastructure_id: u32,
    /// SettlerInfrastructureState: 0 Inactive, 1 Building, 2 Built.
    /// Wire: 2 bits.
    pub state: u8,
    /// Build progress, 0..100 (read as a float into Lua nPercent).
    pub percent: f32,
}

impl Wire for SettlerInfrastructureUpdate {
    const MIN_BITS: usize = 32 + 2 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.infrastructure_id as u64, 32);
        w.write_uint(self.state as u64, 2, "SettlerInfrastructureUpdate.state")?;
        w.write_f32(self.percent);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_infrastructure_id = r.read_bits(32)? as u32;
        let f_state = r.read_bits(2)? as u8;
        let f_percent = r.read_f32()?;
        Ok(Self { infrastructure_id: f_infrastructure_id, state: f_state, percent: f_percent })
    }
}

impl Message for SettlerInfrastructureUpdate {
    const OPCODE: u16 = 0x0674;
    const NAME: &'static str = "SettlerInfrastructureUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0675 SettlerInfrastructureStarted (S2C).
///
/// Spec: `spec/protocol/0x0675-PathMessage0675.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; dispatch_case `0x1403ed0fa (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerInfrastructureStarted {
    /// 32 bits that no client code reads; send 0. The case only fires SettlerInfrastructureStarted with no arguments.
    /// Wire: 32 bits.
    pub unused: u32,
}

impl Wire for SettlerInfrastructureStarted {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unused as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unused = r.read_bits(32)? as u32;
        Ok(Self { unused: f_unused })
    }
}

impl Message for SettlerInfrastructureStarted {
    const OPCODE: u16 = 0x0675;
    const NAME: &'static str = "SettlerInfrastructureStarted";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0676 SoldierBuildOpen (S2C).
///
/// Spec: `spec/protocol/0x0676-PathMessage0676.md` (status verified).
///
/// Client functions: read `FUN_14007a400`; handler `FUN_1403cb7f0 (spec front matter)`; dispatch_case `0x1403ecf0c (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierBuildOpen {
    /// The build unit the player interacted with: this message is the answer to C2S 0x07EA {unit, 0x21} and needs interaction type 0x21 (SoldierBuild) open on the client.
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing. The event must be in Setup mode.
    /// Wire: 14 bits.
    pub event_id: u16,
    /// PathSoldierTowerDefense row ids added to the event's built set; then InvokeSoldierBuild(unit, event).
    pub tower_ids: Vec<u32>,
}

impl Wire for SoldierBuildOpen {
    const MIN_BITS: usize = 32 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.event_id as u64, 14, "SoldierBuildOpen.event_id")?;
        let n_tower_count = self.tower_ids.len();
        w.write_count(n_tower_count, 32, "SoldierBuildOpen.tower_count")?;
        for e in self.tower_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_event_id = r.read_bits(14)? as u16;
        let n_tower_count = r.read_count(32, 32, "SoldierBuildOpen.tower_count")?;
        let mut f_tower_ids = Vec::with_capacity(n_tower_count);
        for _ in 0..n_tower_count { f_tower_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { unit_id: f_unit_id, event_id: f_event_id, tower_ids: f_tower_ids })
    }
}

impl Message for SoldierBuildOpen {
    const OPCODE: u16 = 0x0676;
    const NAME: &'static str = "SoldierBuildOpen";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0677 SoldierOrdersText (S2C).
///
/// Spec: `spec/protocol/0x0677-PathMessage0677.md` (status verified).
///
/// Client functions: read `FUN_14007a3a0`; handler `FUN_1406122b0`; dispatch_case `0x1403eed97 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierOrdersText {
    /// PathMission row id. Its localizedTextIdSoldierOrders (default text 0x2F9BD) is shown as a bubble on the unit.
    /// Wire: 15 bits.
    pub mission_id: u16,
    /// The unit the bubble is shown on; only when the unit's creature record field +0x148 equals mission_id.
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for SoldierOrdersText {
    const MIN_BITS: usize = 15 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.mission_id as u64, 15, "SoldierOrdersText.mission_id")?;
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mission_id = r.read_bits(15)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { mission_id: f_mission_id, unit_id: f_unit_id })
    }
}

impl Message for SoldierOrdersText {
    const OPCODE: u16 = 0x0677;
    const NAME: &'static str = "SoldierOrdersText";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0678 SoldierHoldoutUnitAdd (S2C).
///
/// Spec: `spec/protocol/0x0678-PathMessage0678.md` (status verified).
///
/// Client functions: read `FUN_14007a280`; handler `FUN_1403cb8e0`; dispatch_case `0x1403ecf91 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierHoldoutUnitAdd {
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing.
    /// Wire: 14 bits.
    pub event_id: u16,
    /// The unit to add to the event's unit list.
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 0 defend unit (GetDefendUnits; GetDefendHealth sums their health), 1 auxiliary (GetAuxiliaryUnits), 2 escaping (GetEscapingUnits).
    /// Wire: 32 bits.
    pub kind: u32,
    /// Kind 0 sets the event's max defend health, kind 1 its max auxiliary health; what it is for kind 2 is open.
    pub max_health: f32,
}

impl Wire for SoldierHoldoutUnitAdd {
    const MIN_BITS: usize = 14 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.event_id as u64, 14, "SoldierHoldoutUnitAdd.event_id")?;
        w.put(self.unit_id as u64, 32);
        w.put(self.kind as u64, 32);
        w.write_f32(self.max_health);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(14)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_kind = r.read_bits(32)? as u32;
        let f_max_health = r.read_f32()?;
        Ok(Self { event_id: f_event_id, unit_id: f_unit_id, kind: f_kind, max_health: f_max_health })
    }
}

impl Message for SoldierHoldoutUnitAdd {
    const OPCODE: u16 = 0x0678;
    const NAME: &'static str = "SoldierHoldoutUnitAdd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0679 SoldierHoldoutNextWave (S2C).
///
/// Spec: `spec/protocol/0x0679-PathMessage0679.md` (status verified).
///
/// Client functions: read `FUN_14007a330`; handler `FUN_140612610`; dispatch_case `0x1403eeda6 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierHoldoutNextWave {
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing. Marks the event active, like 0x067B.
    /// Wire: 14 bits.
    pub event_id: u16,
    /// The wave now released (GetWavesReleased counts the event's waves up to it; the wave's soundZoneKitId becomes the music).
    /// Wire: 32 bits.
    pub wave_index: u32,
    /// The wave is a boss wave (IsBoss).
    pub boss: bool,
}

impl Wire for SoldierHoldoutNextWave {
    const MIN_BITS: usize = 14 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.event_id as u64, 14, "SoldierHoldoutNextWave.event_id")?;
        w.put(self.wave_index as u64, 32);
        w.write_bool(self.boss);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(14)? as u16;
        let f_wave_index = r.read_bits(32)? as u32;
        let f_boss = r.read_bool()?;
        Ok(Self { event_id: f_event_id, wave_index: f_wave_index, boss: f_boss })
    }
}

impl Message for SoldierHoldoutNextWave {
    const OPCODE: u16 = 0x0679;
    const NAME: &'static str = "SoldierHoldoutNextWave";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x067A SoldierHoldoutUnitRemove (S2C).
///
/// Spec: `spec/protocol/0x067A-PathMessage067A.md` (status verified).
///
/// Client functions: read `FUN_14007a2e0`; dispatch_case `0x1403ecfa3 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierHoldoutUnitRemove {
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing.
    /// Wire: 14 bits.
    pub event_id: u16,
    /// The unit to remove from the event's unit list.
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// The kind the unit was added with: 0 defend unit (GetDefendUnits; GetDefendHealth sums their health), 1 auxiliary (GetAuxiliaryUnits), 2 escaping (GetEscapingUnits).
    /// Wire: 32 bits.
    pub kind: u32,
}

impl Wire for SoldierHoldoutUnitRemove {
    const MIN_BITS: usize = 14 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.event_id as u64, 14, "SoldierHoldoutUnitRemove.event_id")?;
        w.put(self.unit_id as u64, 32);
        w.put(self.kind as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(14)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_kind = r.read_bits(32)? as u32;
        Ok(Self { event_id: f_event_id, unit_id: f_unit_id, kind: f_kind })
    }
}

impl Message for SoldierHoldoutUnitRemove {
    const OPCODE: u16 = 0x067A;
    const NAME: &'static str = "SoldierHoldoutUnitRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x067B SoldierHoldoutStatus (S2C).
///
/// Spec: `spec/protocol/0x067B-PathMessage067B.md` (status verified).
///
/// Client functions: read `FUN_14007a0a0`; handler `FUN_140612180 -> FUN_1406163a0`; dispatch_case `0x1403eed85 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierHoldoutStatus {
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing. Marks the event active (a Holdout mission reads as Started while it is).
    /// Wire: 14 bits.
    pub event_id: u16,
    /// Replaces the event's unit list. Each entry is the {unit, kind} pair only.
    pub units: Vec<HoldoutUnit>,
    /// ONCE per message, after the list (as are all fields below). The unit a faction bark may be shown on, on mode 3 (and on Setup for TowerDefense).
    /// Wire: 32 bits.
    pub anchor_unit_id: u32,
    /// The current wave is a boss wave (IsBoss).
    pub boss: bool,
    /// PlayerPathSoldierEventMode (GetState): 0 Inactive, 1 Setup, 2 InitialDelay, 3 Active.
    /// Wire: 32 bits.
    pub mode: u32,
    /// GetElapsedTime = this value + the time since the message, capped at GetMaxTime.
    /// Wire: 32 bits.
    pub elapsed_ms: u32,
    /// Selects the current wave (GetWavesReleased counts the event's waves up to it; the wave's soundZoneKitId becomes the music).
    /// Wire: 32 bits.
    pub wave_index: u32,
    /// GetMaxDefendHealth (the maximum for the kind-0 units).
    pub max_defend_health: f32,
    /// GetMaxAuxiliaryHealth (the maximum for the kind-1 units).
    pub max_aux_health: f32,
    /// Taken only from the first status of a run; it is what GetElapsedTime shows once the last wave is out for event types 0, 1 and 5 (semantics for the last wave:).
    /// Wire: 32 bits.
    pub total_elapsed_ms: u32,
}

impl Wire for SoldierHoldoutStatus {
    const MIN_BITS: usize = 14 + 32 + 32 + 1 + 32 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.event_id as u64, 14, "SoldierHoldoutStatus.event_id")?;
        let n_unit_count = self.units.len();
        w.write_count(n_unit_count, 32, "SoldierHoldoutStatus.unit_count")?;
        for e in self.units.iter() {
            (*e).encode(w)?;
        }
        w.put(self.anchor_unit_id as u64, 32);
        w.write_bool(self.boss);
        w.put(self.mode as u64, 32);
        w.put(self.elapsed_ms as u64, 32);
        w.put(self.wave_index as u64, 32);
        w.write_f32(self.max_defend_health);
        w.write_f32(self.max_aux_health);
        w.put(self.total_elapsed_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(14)? as u16;
        let n_unit_count = r.read_count(32, <HoldoutUnit as Wire>::MIN_BITS, "SoldierHoldoutStatus.unit_count")?;
        let mut f_units = Vec::with_capacity(n_unit_count);
        for _ in 0..n_unit_count { f_units.push(HoldoutUnit::decode(r)?); }
        let f_anchor_unit_id = r.read_bits(32)? as u32;
        let f_boss = r.read_bool()?;
        let f_mode = r.read_bits(32)? as u32;
        let f_elapsed_ms = r.read_bits(32)? as u32;
        let f_wave_index = r.read_bits(32)? as u32;
        let f_max_defend_health = r.read_f32()?;
        let f_max_aux_health = r.read_f32()?;
        let f_total_elapsed_ms = r.read_bits(32)? as u32;
        Ok(Self { event_id: f_event_id, units: f_units, anchor_unit_id: f_anchor_unit_id, boss: f_boss, mode: f_mode, elapsed_ms: f_elapsed_ms, wave_index: f_wave_index, max_defend_health: f_max_defend_health, max_aux_health: f_max_aux_health, total_elapsed_ms: f_total_elapsed_ms })
    }
}

impl Message for SoldierHoldoutStatus {
    const OPCODE: u16 = 0x067B;
    const NAME: &'static str = "SoldierHoldoutStatus";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x067C SoldierHoldoutEnd (S2C).
///
/// Spec: `spec/protocol/0x067C-PathMessage067C.md` (status verified).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_140612740`; dispatch_case `0x1403eedb8 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierHoldoutEnd {
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing. Removes the event from the active set and resets the event object.
    /// Wire: 14 bits.
    pub event_id: u16,
    /// PlayerPathSoldierResult: 0 FailUnknown, 1 FailTimeOut, 2 FailDefenceDeath, 3 FailLostResources, 4 FailNoParticipants, 5 FailLeaveArea, 6 FailDeath, 7 FailParticipation, 8 ScriptCancel, 9 Success (9 shows the victory bark).
    /// Wire: 32 bits.
    pub result: u32,
}

impl Wire for SoldierHoldoutEnd {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.event_id as u64, 14, "SoldierHoldoutEnd.event_id")?;
        w.put(self.result as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(14)? as u16;
        let f_result = r.read_bits(32)? as u32;
        Ok(Self { event_id: f_event_id, result: f_result })
    }
}

impl Message for SoldierHoldoutEnd {
    const OPCODE: u16 = 0x067C;
    const NAME: &'static str = "SoldierHoldoutEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x067D SoldierBuildRequest (C2S).
///
/// Spec: `spec/protocol/0x067D-RequestHoldoutBuild.md` (status verified).
///
/// Client functions: write `FUN_14007a610`; size `FUN_14007a600`; sender `FUN_140682a10 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierBuildRequest {
    /// PathSoldierTowerDefense row id to build (SoldierImprovement:Build(); the client sends it only for a TowerDefense event in Setup mode).
    /// Wire: 14 bits.
    pub tower_id: u16,
}

impl Wire for SoldierBuildRequest {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.tower_id as u64, 14, "SoldierBuildRequest.tower_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tower_id = r.read_bits(14)? as u16;
        Ok(Self { tower_id: f_tower_id })
    }
}

impl Message for SoldierBuildRequest {
    const OPCODE: u16 = 0x067D;
    const NAME: &'static str = "SoldierBuildRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x067E SoldierWhackAMoleBurrows (S2C).
///
/// Spec: `spec/protocol/0x067E-PathMessage067E.md` (status verified).
///
/// Client functions: read `FUN_14007a550`; handler `FUN_14042db70 (spec front matter)`; dispatch_case `0x1403ed009 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierWhackAMoleBurrows {
    /// A time in milliseconds, passed to Lua in seconds: PlayerPathSoldierNewWhackAMoleBurrows(seconds, units) (the spec file reads it as the delay until the burrows pop).
    /// Wire: 32 bits.
    pub time_ms: u32,
    /// The burrow units passed to the event.
    pub unit_ids: Vec<u32>,
}

impl Wire for SoldierWhackAMoleBurrows {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.time_ms as u64, 32);
        let n_unit_count = self.unit_ids.len();
        w.write_count(n_unit_count, 32, "SoldierWhackAMoleBurrows.unit_count")?;
        for e in self.unit_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_time_ms = r.read_bits(32)? as u32;
        let n_unit_count = r.read_count(32, 32, "SoldierWhackAMoleBurrows.unit_count")?;
        let mut f_unit_ids = Vec::with_capacity(n_unit_count);
        for _ in 0..n_unit_count { f_unit_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { time_ms: f_time_ms, unit_ids: f_unit_ids })
    }
}

impl Message for SoldierWhackAMoleBurrows {
    const OPCODE: u16 = 0x067E;
    const NAME: &'static str = "SoldierWhackAMoleBurrows";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x067F SoldierHoldoutDeath (S2C).
///
/// Spec: `spec/protocol/0x067F-PathMessage067F.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_140612850 (spec front matter)`; dispatch_case `0x1403eedca (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierHoldoutDeath {
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing. Effect: music off and SoldierHoldoutDeath.
    /// Wire: 14 bits.
    pub event_id: u16,
}

impl Wire for SoldierHoldoutDeath {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.event_id as u64, 14, "SoldierHoldoutDeath.event_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(14)? as u16;
        Ok(Self { event_id: f_event_id })
    }
}

impl Message for SoldierHoldoutDeath {
    const OPCODE: u16 = 0x067F;
    const NAME: &'static str = "SoldierHoldoutDeath";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0680 SoldierBuildCredits (S2C).
///
/// Spec: `spec/protocol/0x0680-PathMessage0680.md` (status verified).
///
/// Client functions: read `FUN_14007a220`; dispatch_case `0x1403ecf5e (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierBuildCredits {
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing. The event must be in Setup mode.
    /// Wire: 14 bits.
    pub event_id: u16,
    /// The event's build credits (GetBuildCredits).
    /// Wire: 32 bits.
    pub credits: u32,
}

impl Wire for SoldierBuildCredits {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.event_id as u64, 14, "SoldierBuildCredits.event_id")?;
        w.put(self.credits as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(14)? as u16;
        let f_credits = r.read_bits(32)? as u32;
        Ok(Self { event_id: f_event_id, credits: f_credits })
    }
}

impl Message for SoldierBuildCredits {
    const OPCODE: u16 = 0x0680;
    const NAME: &'static str = "SoldierBuildCredits";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0681 SoldierTowerBuilt (S2C).
///
/// Spec: `spec/protocol/0x0681-PathMessage0681.md` (status verified).
///
/// Client functions: read `FUN_14007a4d0`; dispatch_case `0x1403ecf1e (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoldierTowerBuilt {
    /// PathSoldierEvent row id (= the objectId of a Holdout, type 0, mission); unknown id: the message does nothing. The event must be in Setup mode.
    /// Wire: 14 bits.
    pub event_id: u16,
    /// PathSoldierTowerDefense row id, added to the event's built set (IsBuilt).
    /// Wire: 14 bits.
    pub tower_id: u16,
}

impl Wire for SoldierTowerBuilt {
    const MIN_BITS: usize = 14 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.event_id as u64, 14, "SoldierTowerBuilt.event_id")?;
        w.write_uint(self.tower_id as u64, 14, "SoldierTowerBuilt.tower_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(14)? as u16;
        let f_tower_id = r.read_bits(14)? as u16;
        Ok(Self { event_id: f_event_id, tower_id: f_tower_id })
    }
}

impl Message for SoldierTowerBuilt {
    const OPCODE: u16 = 0x0681;
    const NAME: &'static str = "SoldierTowerBuilt";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0687 CancelPendingWorldRemoval0687 (S2C).
///
/// Spec: `spec/protocol/0x0687-CancelPendingWorldRemoval0687.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1403c8690: clears world+0x6768, PendingWorldRemovalCancel`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CancelPendingWorldRemoval0687 {
}

impl Wire for CancelPendingWorldRemoval0687 {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for CancelPendingWorldRemoval0687 {
    const OPCODE: u16 = 0x0687;
    const NAME: &'static str = "CancelPendingWorldRemoval0687";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0688 CancelPendingWorldRemoval0688 (S2C).
///
/// Spec: `spec/protocol/0x0688-CancelPendingWorldRemoval0688.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1403c8690`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CancelPendingWorldRemoval0688 {
}

impl Wire for CancelPendingWorldRemoval0688 {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for CancelPendingWorldRemoval0688 {
    const OPCODE: u16 = 0x0688;
    const NAME: &'static str = "CancelPendingWorldRemoval0688";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0689 PendingWorldRemovalWarning (S2C).
///
/// Spec: `spec/protocol/0x0689-PendingWorldRemovalWarning.md` (status verified).
///
/// Client functions: read `FUN_14007fdc0`; handler `FUN_1403c85c0: GameFormula 1123 timer (30000 ms), PendingWorldRemovalWarning(reason)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PendingWorldRemovalWarning {
    /// GameLib.WorldRemovalReason: GroupMembership 0, KickedFromCommunity 1, CommunityDisband 2, LeftCommunity 3
    /// Wire: 3 bits.
    pub reason: u8,
}

impl Wire for PendingWorldRemovalWarning {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.reason as u64, 3, "PendingWorldRemovalWarning.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reason = r.read_bits(3)? as u8;
        Ok(Self { reason: f_reason })
    }
}

impl Message for PendingWorldRemovalWarning {
    const OPCODE: u16 = 0x0689;
    const NAME: &'static str = "PendingWorldRemovalWarning";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x068A ActionBarUnitPetCommand (C2S).
///
/// Spec: `spec/protocol/0x068A-ActionBarUnitPetCommand.md` (status derived).
///
/// Client functions: write `FUN_14007ec70`; size `FUN_14007d830`; sender `FUN_1405c9b90 (case 11, shortcut_type == 11)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActionBarUnitPetCommand {
    /// `ActionSetLib.CodeEnumShortcutSet` bar index (`shortcut + 0x1f8`, e.g. `1` `PrimaryPetBar` or `2..6` `PetMiniBar0..4`)
    /// Wire: 32 bits.
    pub bar_index: u32,
    /// 0-based slot index within the bar (`(shortcut + 0x1fc) % 12`, `0..11`)
    /// Wire: 32 bits.
    pub slot_index: u32,
}

impl Wire for ActionBarUnitPetCommand {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.bar_index as u64, 32);
        w.put(self.slot_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_bar_index = r.read_bits(32)? as u32;
        let f_slot_index = r.read_bits(32)? as u32;
        Ok(Self { bar_index: f_bar_index, slot_index: f_slot_index })
    }
}

impl Message for ActionBarUnitPetCommand {
    const OPCODE: u16 = 0x068A;
    const NAME: &'static str = "ActionBarUnitPetCommand";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x068C ScanBotName (C2S).
///
/// Spec: `spec/protocol/0x068C-SetScannerName.md` (status derived).
///
/// Client functions: write `FUN_14008b700`; size `FUN_14008b6b0`; sender `FUN_140398540`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanBotName {
    /// Always 0 from the client's only sender (FUN_140398540); meaning open (the spec file calls it a rename kind).
    /// Wire: 2 bits.
    pub unknown_0: u8,
    /// PathScientistScanBotProfile row id, the same value 0x0180 sends.
    /// Wire: 32 bits.
    pub profile_id: u32,
    /// The new scanner name, cut to 16 characters by the client (PlayerPathLib.SetScannerName).
    pub name: WString,
}

impl Wire for ScanBotName {
    const MIN_BITS: usize = 2 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 2, "ScanBotName.unknown_0")?;
        w.put(self.profile_id as u64, 32);
        w.write_wstring(&self.name, "ScanBotName.name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(2)? as u8;
        let f_profile_id = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("ScanBotName.name")?;
        Ok(Self { unknown_0: f_unknown_0, profile_id: f_profile_id, name: f_name })
    }
}

impl Message for ScanBotName {
    const OPCODE: u16 = 0x068C;
    const NAME: &'static str = "ScanBotName";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x068D PetFlairUnlocked (S2C).
///
/// Spec: `spec/protocol/0x068D-PetFlairUnlocked.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetFlairUnlocked {
    /// Wire: 14 bits.
    pub flair_id: u16,
}

impl Wire for PetFlairUnlocked {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.flair_id as u64, 14, "PetFlairUnlocked.flair_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_flair_id = r.read_bits(14)? as u16;
        Ok(Self { flair_id: f_flair_id })
    }
}

impl Message for PetFlairUnlocked {
    const OPCODE: u16 = 0x068D;
    const NAME: &'static str = "PetFlairUnlocked";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x068E PetSetStance (C2S).
///
/// Spec: `spec/protocol/0x068E-PetSetStance.md` (status derived).
///
/// Client functions: write `FUN_1400898b0`; size `FUN_140089240`; sender `FUN_14050a270 (Lua Pet_SetStance)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetSetStance {
    /// world unit ID of the controlled pet (`+0x00`, Lua arg 1)
    /// Wire: 32 bits.
    pub pet_unit_id: u32,
    /// 5-bit stance mask (`+0x04`, `DAT_140b6a874[eStance]`, validated `1..31` before send)
    /// Wire: 5 bits.
    pub stance_mask: u8,
}

impl Wire for PetSetStance {
    const MIN_BITS: usize = 32 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.pet_unit_id as u64, 32);
        w.write_uint(self.stance_mask as u64, 5, "PetSetStance.stance_mask")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pet_unit_id = r.read_bits(32)? as u32;
        let f_stance_mask = r.read_bits(5)? as u8;
        Ok(Self { pet_unit_id: f_pet_unit_id, stance_mask: f_stance_mask })
    }
}

impl Message for PetSetStance {
    const OPCODE: u16 = 0x068E;
    const NAME: &'static str = "PetSetStance";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x068F PetStanceChanged (S2C).
///
/// Spec: `spec/protocol/0x068F-PetStanceChanged.md` (status derived).
///
/// Client functions: read `FUN_14008ce80`; handler `FUN_1403c0a80 (world dispatcher case 0x1403f0b74)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetStanceChanged {
    /// world unit ID of the pet (`+0x00`, looked up in `world + 0x6fa0` and passed to `PetStanceChanged`)
    /// Wire: 32 bits.
    pub pet_unit_id: u32,
    /// updated 5-bit active stance mask (`+0x04`, read via `FUN_14006be30`, stored at `entry + 0x08`)
    /// Wire: 5 bits.
    pub stance_mask: u8,
}

impl Wire for PetStanceChanged {
    const MIN_BITS: usize = 32 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.pet_unit_id as u64, 32);
        w.write_uint(self.stance_mask as u64, 5, "PetStanceChanged.stance_mask")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pet_unit_id = r.read_bits(32)? as u32;
        let f_stance_mask = r.read_bits(5)? as u8;
        Ok(Self { pet_unit_id: f_pet_unit_id, stance_mask: f_stance_mask })
    }
}

impl Message for PetStanceChanged {
    const OPCODE: u16 = 0x068F;
    const NAME: &'static str = "PetStanceChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0693 PlayedTimeRequest (C2S).
///
/// Spec: `spec/protocol/0x0693-PlayedTimeRequest.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_14063d010 (/played)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayedTimeRequest {
}

impl Wire for PlayedTimeRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for PlayedTimeRequest {
    const OPCODE: u16 = 0x0693;
    const NAME: &'static str = "PlayedTimeRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0694 PlayedTimeResponse (S2C).
///
/// Spec: `spec/protocol/0x0694-PlayedTimeResponse.md` (status derived).
///
/// Client functions: read `FUN_14008bf00`; handler `FUN_140409ff0 (world dispatcher case 0x1403eee5b)`; uses `FUN_1400ea3e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayedTimeResponse {
    /// UTC Windows `FILETIME` (100-ns ticks since `1601-01-01T00:00:00Z`) when the character was created (`+0x00`; converted via `FileTimeToLocalFileTime` -> `FileTimeToSystemTime` for `0x6aa15` `"$1n was created on $2n."`)
    /// Wire: 64 bits.
    pub creation_filetime: u64,
    /// seconds played in the current session (`+0x08`, formatted as hours/minutes/seconds in `0x6acbd` `"Time played this session: ..."`)
    /// Wire: 32 bits.
    pub session_seconds: u32,
    /// total seconds played on this character (`+0x0c`, formatted as days/hours/minutes/seconds in `0x6a9ef` `"Total time played: ..."`)
    /// Wire: 32 bits.
    pub total_seconds: u32,
    /// seconds played at the current character level (`+0x10`, formatted as days/hours/minutes/seconds in `0x6aa12` `"Time played this level: ..."`)
    /// Wire: 32 bits.
    pub level_seconds: u32,
}

impl Wire for PlayedTimeResponse {
    const MIN_BITS: usize = 64 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.creation_filetime as u64, 64);
        w.put(self.session_seconds as u64, 32);
        w.put(self.total_seconds as u64, 32);
        w.put(self.level_seconds as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_creation_filetime = r.read_bits(64)? as u64;
        let f_session_seconds = r.read_bits(32)? as u32;
        let f_total_seconds = r.read_bits(32)? as u32;
        let f_level_seconds = r.read_bits(32)? as u32;
        Ok(Self { creation_filetime: f_creation_filetime, session_seconds: f_session_seconds, total_seconds: f_total_seconds, level_seconds: f_level_seconds })
    }
}

impl Message for PlayedTimeResponse {
    const OPCODE: u16 = 0x0694;
    const NAME: &'static str = "PlayedTimeResponse";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06B2 PathChangeRequest (C2S).
///
/// Spec: `spec/protocol/0x06B2-RequestPathChange.md` (status verified).
///
/// Client functions: write `FUN_14008bc60`; size `FUN_14008bc50`; sender `FUN_14056f650 (confirm button ChangePath)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathChangeRequest {
    /// The path to change to: 0 Soldier, 1 Settler, 2 Scientist, 3 Explorer. The client refuses locally (nothing is sent) for the current path, a path that is not unlocked, and a running cooldown without pay_bypass.
    /// Wire: 3 bits.
    pub path: u8,
    /// Pay to skip the 30-minute change cooldown (GameFormula 2366: cooldown 1800 s, bypass cost 10; the client checked its own balance first, service tokens (inferred)).
    pub pay_bypass: bool,
}

impl Wire for PathChangeRequest {
    const MIN_BITS: usize = 3 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.path as u64, 3, "PathChangeRequest.path")?;
        w.write_bool(self.pay_bypass);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_path = r.read_bits(3)? as u8;
        let f_pay_bypass = r.read_bool()?;
        Ok(Self { path: f_path, pay_bypass: f_pay_bypass })
    }
}

impl Message for PathChangeRequest {
    const OPCODE: u16 = 0x06B2;
    const NAME: &'static str = "PathChangeRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06B3 PathChangeResult (S2C).
///
/// Spec: `spec/protocol/0x06B3-PathChangeResult.md` (status verified).
///
/// Client functions: read `FUN_14008d560`; handler `FUN_14056f800`; dispatch_case `0x1403f121d (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathChangeResult {
    /// GenericError: 0 = accepted, 164 PathChange_InsufficientFunds, 165 PathChange_NotUnlocked, 166 PathChange_OnCooldown. Always fires PathChangeResult(result); non-zero clears the client's pending change. Result 0 does NOT change the path and does NOT clear the pending state: a new 0x06BC must follow.
    /// Wire: 8 bits.
    pub result: u8,
}

impl Wire for PathChangeResult {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.result as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(8)? as u8;
        Ok(Self { result: f_result })
    }
}

impl Message for PathChangeResult {
    const OPCODE: u16 = 0x06B3;
    const NAME: &'static str = "PathChangeResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06B4 PathRefresh (S2C).
///
/// Spec: `spec/protocol/0x06B4-RefreshPath.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_14056e380`; dispatch_case `0x1403ecc74 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathRefresh {
}

impl Wire for PathRefresh {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for PathRefresh {
    const OPCODE: u16 = 0x06B4;
    const NAME: &'static str = "PathRefresh";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06B5 PathEpisodeSnapshot (S2C).
///
/// Spec: `spec/protocol/0x06B5-PathEpisodeSnapshot.md` (status verified).
///
/// Client functions: read `FUN_14008d770`; handler `FUN_14056e520`; dispatch_case `0x1403ecd03 (spec front matter)`; record_read `FUN_14008d580`; builder `FUN_14056da50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathEpisodeSnapshot {
    /// PathEpisode row id. Unknown id: the message is ignored; otherwise the stored episode of that id is destroyed and a new one is built from this list (missions are created inactive; one PlayerPathRefresh at the end).
    /// Wire: 14 bits.
    pub episode_id: u16,
    /// Every known mission of the episode. No duplicates: a repeated mission id, or a second mission with the same (type, object id) key, ends the build at that record (the rest is dropped and no PlayerPathRefresh fires). Records whose mission does not resolve or is not of this episode are skipped.
    pub missions: Vec<PathMissionRecord>,
}

impl Wire for PathEpisodeSnapshot {
    const MIN_BITS: usize = 14 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.episode_id as u64, 14, "PathEpisodeSnapshot.episode_id")?;
        let n_mission_count = self.missions.len();
        w.write_count(n_mission_count, 16, "PathEpisodeSnapshot.mission_count")?;
        for e in self.missions.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_episode_id = r.read_bits(14)? as u16;
        let n_mission_count = r.read_count(16, <PathMissionRecord as Wire>::MIN_BITS, "PathEpisodeSnapshot.mission_count")?;
        let mut f_missions = Vec::with_capacity(n_mission_count);
        for _ in 0..n_mission_count { f_missions.push(PathMissionRecord::decode(r)?); }
        Ok(Self { episode_id: f_episode_id, missions: f_missions })
    }
}

impl Message for PathEpisodeSnapshot {
    const OPCODE: u16 = 0x06B5;
    const NAME: &'static str = "PathEpisodeSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06B6 ScavengerClueUnitRemove (S2C).
///
/// Spec: `spec/protocol/0x06B6-PathMessage06B6.md` (status verified).
///
/// Client functions: read `FUN_14007a220`; dispatch_case `0x1403ecda3 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScavengerClueUnitRemove {
    /// PathExplorerScavengerClue row id.
    /// Wire: 14 bits.
    pub clue_id: u16,
    /// The unit whose (clue, unit) pair is removed (pairs are added by 0x06B9).
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for ScavengerClueUnitRemove {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.clue_id as u64, 14, "ScavengerClueUnitRemove.clue_id")?;
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_clue_id = r.read_bits(14)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { clue_id: f_clue_id, unit_id: f_unit_id })
    }
}

impl Message for ScavengerClueUnitRemove {
    const OPCODE: u16 = 0x06B6;
    const NAME: &'static str = "ScavengerClueUnitRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06B7 ScavengerClueRemove (S2C).
///
/// Spec: `spec/protocol/0x06B7-PathMessage06B7.md` (status verified).
///
/// Client functions: read `FUN_14007a530`; dispatch_case `0x1403ecdcb (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScavengerClueRemove {
    /// PathExplorerScavengerClue row id. Removes every (clue, unit) pair of the clue (0x06B9) and its location (0x06B8); **PROVISIONAL**: sent when the clue is found, after the 0x06BB that sets the clue's progress bit.
    /// Wire: 14 bits.
    pub clue_id: u16,
}

impl Wire for ScavengerClueRemove {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.clue_id as u64, 14, "ScavengerClueRemove.clue_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_clue_id = r.read_bits(14)? as u16;
        Ok(Self { clue_id: f_clue_id })
    }
}

impl Message for ScavengerClueRemove {
    const OPCODE: u16 = 0x06B7;
    const NAME: &'static str = "ScavengerClueRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06B8 ScavengerClueLocation (S2C).
///
/// Spec: `spec/protocol/0x06B8-PathMessage06B8.md` (status verified).
///
/// Client functions: read `FUN_14008d960`; dispatch_case `0x1403ecdf3 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScavengerClueLocation {
    /// WorldLocation2 row id: the position and radius of the clue's 'getting warmer' ratio and of the dig. Used for clue types 0 (CreatureDrop) and 2 (Dig).
    /// Wire: 17 bits.
    pub world_location_id: u32,
    /// PathExplorerScavengerClue row id. Dropped unless the clue belongs to a hunt the client has loaded.
    /// Wire: 14 bits.
    pub clue_id: u16,
}

impl Wire for ScavengerClueLocation {
    const MIN_BITS: usize = 17 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.world_location_id as u64, 17, "ScavengerClueLocation.world_location_id")?;
        w.write_uint(self.clue_id as u64, 14, "ScavengerClueLocation.clue_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_world_location_id = r.read_bits(17)? as u32;
        let f_clue_id = r.read_bits(14)? as u16;
        Ok(Self { world_location_id: f_world_location_id, clue_id: f_clue_id })
    }
}

impl Message for ScavengerClueLocation {
    const OPCODE: u16 = 0x06B8;
    const NAME: &'static str = "ScavengerClueLocation";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06B9 ScavengerClueUnits (S2C).
///
/// Spec: `spec/protocol/0x06B9-PathMessage06B9.md` (status verified).
///
/// Client functions: read `FUN_14008d8b0`; handler `FUN_140571ed0 (spec front matter)`; dispatch_case `0x1403ecd7b (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScavengerClueUnits {
    /// PathExplorerScavengerClue row id. Dropped unless the clue belongs to a hunt the client has loaded.
    /// Wire: 14 bits.
    pub clue_id: u16,
    /// Units added as (clue, unit) pairs. Used for clue type 1 (ActivateCreature): the ratio is measured to the average position of those units that exist on the client, radius PathExplorerScavengerClue.activeRadius.
    pub unit_ids: Vec<u32>,
}

impl Wire for ScavengerClueUnits {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.clue_id as u64, 14, "ScavengerClueUnits.clue_id")?;
        let n_unit_count = self.unit_ids.len();
        w.write_count(n_unit_count, 32, "ScavengerClueUnits.unit_count")?;
        for e in self.unit_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_clue_id = r.read_bits(14)? as u16;
        let n_unit_count = r.read_count(32, 32, "ScavengerClueUnits.unit_count")?;
        let mut f_unit_ids = Vec::with_capacity(n_unit_count);
        for _ in 0..n_unit_count { f_unit_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { clue_id: f_clue_id, unit_ids: f_unit_ids })
    }
}

impl Message for ScavengerClueUnits {
    const OPCODE: u16 = 0x06B9;
    const NAME: &'static str = "ScavengerClueUnits";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06BA PathMissionsUnlocked (S2C).
///
/// Spec: `spec/protocol/0x06BA-PathMissionActivations.md` (status derived).
///
/// Client functions: read `FUN_14008d6b0`; handler `FUN_14056ed20`; dispatch_case `0x1403ecd53 (spec front matter)`; record_read `FUN_14008d600`; per_record `FUN_14056dce0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathMissionsUnlocked {
    /// Missions to ADD to the current episode. A mission that already has an entry is skipped (nothing is updated, nothing fires): changes go through 0x06BB. An unknown mission id, or a mission that is not of the current episode, stops the handler and drops the rest. Every new mission becomes active at once.
    pub missions: Vec<PathMissionUnlockRecord>,
}

impl Wire for PathMissionsUnlocked {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_mission_count = self.missions.len();
        w.write_count(n_mission_count, 32, "PathMissionsUnlocked.mission_count")?;
        for e in self.missions.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_mission_count = r.read_count(32, <PathMissionUnlockRecord as Wire>::MIN_BITS, "PathMissionsUnlocked.mission_count")?;
        let mut f_missions = Vec::with_capacity(n_mission_count);
        for _ in 0..n_mission_count { f_missions.push(PathMissionUnlockRecord::decode(r)?); }
        Ok(Self { missions: f_missions })
    }
}

impl Message for PathMissionsUnlocked {
    const OPCODE: u16 = 0x06BA;
    const NAME: &'static str = "PathMissionsUnlocked";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06BB PathMissionUpdate (S2C).
///
/// Spec: `spec/protocol/0x06BB-PathMissionUpdate.md` (status verified).
///
/// Client functions: read `FUN_14008d580`; handler `FUN_14056f150 -> FUN_14056ded0 -> setter FUN_14079d700`; dispatch_case `0x1403eccdb (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathMissionUpdate {
    /// PathMission row id. The mission must already have an entry (from 0x06B5 or 0x06BA) in a stored episode, any stored episode and not only the current one; otherwise nothing happens.
    /// Wire: 15 bits.
    pub mission_id: u16,
    /// 0 -> 1 fires PlayerPathMissionComplete, the communicator call and popup 0x4B and deactivates the mission; if that completes the episode (and 0x08B8 gave the local unit the episode's path) PlayerPathRewardAvailable(episode), else PlayerPathMissionCompleteSound.
    pub complete: bool,
    /// Mission progress. The meaning depends on the mission type (PathMission.pathMissionTypeEnum): a count, a 0..100 percentage (Scan), or a bitmask with one bit per node / clue / checklist entry; not used (0) for Holdout, Door, Experimentation, PowerMap, ExploreZone and script missions. A change fires PlayerPathMissionAdvanced (not on the completing update).
    /// Wire: 32 bits.
    pub progress: u32,
    /// Mission state bits. The meaning depends on the mission type: bit 0 = started for Soldier types 4-7; bit 0 = revealed for Scan (2) and ScanChecklist (14) (clear: the mission reads as NoMission, hidden); bit 30 (0x40000000) = hunt started for ScavengerHunt (13); bits not named are not read by the client.
    /// Wire: 32 bits.
    pub state: u32,
}

impl Wire for PathMissionUpdate {
    const MIN_BITS: usize = 15 + 1 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.mission_id as u64, 15, "PathMissionUpdate.mission_id")?;
        w.write_bool(self.complete);
        w.put(self.progress as u64, 32);
        w.put(self.state as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_mission_id = r.read_bits(15)? as u16;
        let f_complete = r.read_bool()?;
        let f_progress = r.read_bits(32)? as u32;
        let f_state = r.read_bits(32)? as u32;
        Ok(Self { mission_id: f_mission_id, complete: f_complete, progress: f_progress, state: f_state })
    }
}

impl Message for PathMissionUpdate {
    const OPCODE: u16 = 0x06BB;
    const NAME: &'static str = "PathMissionUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06BC PathInitialization (S2C).
///
/// Spec: `spec/protocol/0x06BC-PathInitialization.md` (status verified).
/// Reader widths re-read from the binary (0x14008d4a5: 3 bits; 0x14008d4bb: 16 raw bytes via FUN_140337160; 0x14008d4d1: 4 bits; 0x14008d4ea: the 32-bit read FUN_14006c1c0). Observed 2026-11-16 with an unmodified client: with it PlayerPathLib.GetPlayerPathType() returns the path and the PathTracker addon loads without its 'wndActiveHeader' error.
///
/// Client functions: read `FUN_14008d480`; handler `FUN_1404927d0 (world dispatcher case 0x1403ecc9b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathInitialization {
    /// the character's path: 0 Soldier, 1 Settler, 2 Scientist, 3 Explorer (PlayerPathLib.PlayerPathType_*)
    /// Wire: 3 bits.
    pub active_path: u8,
    /// total path XP per path, in path order (manager +0x10..+0x1c; GetPathXP)
    pub path_xp: [u32; 4],
    /// bit n = path n is unlocked (manager +0x0c; IsPathUnlocked)
    /// Wire: 4 bits.
    pub unlocked_paths: u8,
    /// when the path was last changed, as an offset in days from the client's clock now (negative = in the past; manager +0x30; GetPathChangeCooldown compares it with GameFormula 2366)
    pub last_change_days: f32,
}

impl Wire for PathInitialization {
    const MIN_BITS: usize = 3 + 4 * (32) + 4 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.active_path as u64, 3, "PathInitialization.active_path")?;
        for e in self.path_xp.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.unlocked_paths as u64, 4, "PathInitialization.unlocked_paths")?;
        w.write_f32(self.last_change_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_active_path = r.read_bits(3)? as u8;
        let f_path_xp = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_unlocked_paths = r.read_bits(4)? as u8;
        let f_last_change_days = r.read_f32()?;
        Ok(Self { active_path: f_active_path, path_xp: f_path_xp, unlocked_paths: f_unlocked_paths, last_change_days: f_last_change_days })
    }
}

impl Message for PathInitialization {
    const OPCODE: u16 = 0x06BC;
    const NAME: &'static str = "PathInitialization";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06BD PathUnlockRequest (C2S).
///
/// Spec: `spec/protocol/0x06BD-RequestPathUnlock.md` (status verified).
///
/// Client functions: write `FUN_14007edf0`; size `FUN_14007ede0`; sender `FUN_14056f550`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathUnlockRequest {
    /// The path to unlock: 0 Soldier, 1 Settler, 2 Scientist, 3 Explorer (cost 60, GameFormula 2365; the client refuses locally when it is already unlocked or the balance is short).
    /// Wire: 3 bits.
    pub path: u8,
}

impl Wire for PathUnlockRequest {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.path as u64, 3, "PathUnlockRequest.path")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_path = r.read_bits(3)? as u8;
        Ok(Self { path: f_path })
    }
}

impl Message for PathUnlockRequest {
    const OPCODE: u16 = 0x06BD;
    const NAME: &'static str = "PathUnlockRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06BE PathUnlockResult (S2C).
///
/// Spec: `spec/protocol/0x06BE-PathUnlockResult.md` (status verified).
///
/// Client functions: read `FUN_14008d500`; dispatch_case `0x1403f11df`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathUnlockResult {
    /// GenericError: 0 = unlocked, 162 Path_AlreadyUnlocked, 163 Path_InsufficientFunds. Always fires PathUnlockResult(result).
    /// Wire: 8 bits.
    pub result: u8,
    /// Bit n = path n is unlocked. Stored only when result is 0.
    /// Wire: 4 bits.
    pub unlocked_mask: u8,
}

impl Wire for PathUnlockResult {
    const MIN_BITS: usize = 8 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.result as u64, 8);
        w.write_uint(self.unlocked_mask as u64, 4, "PathUnlockResult.unlocked_mask")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(8)? as u8;
        let f_unlocked_mask = r.read_bits(4)? as u8;
        Ok(Self { result: f_result, unlocked_mask: f_unlocked_mask })
    }
}

impl Message for PathUnlockResult {
    const OPCODE: u16 = 0x06BE;
    const NAME: &'static str = "PathUnlockResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06BF PathSetCurrentEpisode (S2C).
///
/// Spec: `spec/protocol/0x06BF-PathCurrentEpisode.md` (status derived).
///
/// Client functions: read `FUN_14008d850`; handler `FUN_14056ea80`; dispatch_case `0x1403ecd2b (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PathSetCurrentEpisode {
    /// Assumed to be the WorldZone id (the 15-bit width is the zone id width of 0x00F2) (inferred); the client decodes it and never reads it.
    /// Wire: 15 bits.
    pub zone_id: u16,
    /// PathEpisode row id of the zone's episode for the current path, or 0 for no current episode. An episode already stored by 0x06B5 becomes current (an empty one is created only when none is stored) and is activated: every incomplete mission becomes active and fires PlayerPathMissionActivate.
    /// Wire: 14 bits.
    pub episode_id: u16,
}

impl Wire for PathSetCurrentEpisode {
    const MIN_BITS: usize = 15 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.zone_id as u64, 15, "PathSetCurrentEpisode.zone_id")?;
        w.write_uint(self.episode_id as u64, 14, "PathSetCurrentEpisode.episode_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_zone_id = r.read_bits(15)? as u16;
        let f_episode_id = r.read_bits(14)? as u16;
        Ok(Self { zone_id: f_zone_id, episode_id: f_episode_id })
    }
}

impl Message for PathSetCurrentEpisode {
    const OPCODE: u16 = 0x06BF;
    const NAME: &'static str = "PathSetCurrentEpisode";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06E7 PTRCharacterCopy (C2S).
///
/// Spec: `spec/protocol/0x06E7-PTRCharacterCopy.md` (status verified).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_140022270 (CharacterScreenLib.InitiatePTRCharacterCopy), inside 0x0244`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PTRCharacterCopy {
    /// Wire: 64 bits.
    pub character_id: u64,
}

impl Wire for PTRCharacterCopy {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)? as u64;
        Ok(Self { character_id: f_character_id })
    }
}

impl Message for PTRCharacterCopy {
    const OPCODE: u16 = 0x06E7;
    const NAME: &'static str = "PTRCharacterCopy";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06EA PTRCharacterCopyQueued (S2C).
///
/// Spec: `spec/protocol/0x06EA-PTRCharacterCopyQueued.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0 (empty reader)`; handler `FUN_140020ea0 fires PTRCharacterCopyQueued`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PTRCharacterCopyQueued {
}

impl Wire for PTRCharacterCopyQueued {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for PTRCharacterCopyQueued {
    const OPCODE: u16 = 0x06EA;
    const NAME: &'static str = "PTRCharacterCopyQueued";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06EE PublicEventCastVote (C2S).
///
/// Spec: `spec/protocol/0x06EE-PublicEventCastVote.md` (status derived).
///
/// Client functions: write `FUN_14007c3d0`; size `FUN_14007c3c0`; sender `FUN_1405f4d60 (PublicEventsLib.CastVote FUN_140689480)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventCastVote {
    /// 14-bit context/event ID (`+0x00`, copied from `*(vote + 0x08)`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// `PublicEventVote.tbl` row ID (`+0x04`, `**(vote + 0x00)`, `maxid = 126`)
    /// Wire: 14 bits.
    pub vote_id: u16,
    /// secondary 14-bit context ID (`+0x08`, `*(vote + 0x0c)`)
    /// Wire: 14 bits.
    pub vote_context_id: u16,
    /// 0-based option index (`+0x0c`, `0..4`, validated that `option[choice_index]` exists)
    /// Wire: 32 bits.
    pub choice_index: u32,
}

impl Wire for PublicEventCastVote {
    const MIN_BITS: usize = 14 + 14 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventCastVote.public_event_id")?;
        w.write_uint(self.vote_id as u64, 14, "PublicEventCastVote.vote_id")?;
        w.write_uint(self.vote_context_id as u64, 14, "PublicEventCastVote.vote_context_id")?;
        w.put(self.choice_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_vote_id = r.read_bits(14)? as u16;
        let f_vote_context_id = r.read_bits(14)? as u16;
        let f_choice_index = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, vote_id: f_vote_id, vote_context_id: f_vote_context_id, choice_index: f_choice_index })
    }
}

impl Message for PublicEventCastVote {
    const OPCODE: u16 = 0x06EE;
    const NAME: &'static str = "PublicEventCastVote";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06F1 PublicEventVoteStart (S2C).
///
/// Spec: `spec/protocol/0x06F1-PublicEventVoteStart.md` (status derived).
///
/// Client functions: read `FUN_14007c120`; handler `FUN_1405f5170 (world dispatcher case 0x1403edcc7)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventVoteStart {
    /// 14-bit `PublicEvent.tbl` / context ID (`+0x00`, stored at `vote + 0x08`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// `PublicEventVote.tbl` row ID (`+0x04`, `maxid = 126`)
    /// Wire: 14 bits.
    pub vote_id: u16,
    /// secondary 14-bit context ID (`+0x08`, stored at `vote + 0x0c`)
    /// Wire: 14 bits.
    pub vote_context_id: u16,
}

impl Wire for PublicEventVoteStart {
    const MIN_BITS: usize = 14 + 14 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventVoteStart.public_event_id")?;
        w.write_uint(self.vote_id as u64, 14, "PublicEventVoteStart.vote_id")?;
        w.write_uint(self.vote_context_id as u64, 14, "PublicEventVoteStart.vote_context_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_vote_id = r.read_bits(14)? as u16;
        let f_vote_context_id = r.read_bits(14)? as u16;
        Ok(Self { public_event_id: f_public_event_id, vote_id: f_vote_id, vote_context_id: f_vote_context_id })
    }
}

impl Message for PublicEventVoteStart {
    const OPCODE: u16 = 0x06F1;
    const NAME: &'static str = "PublicEventVoteStart";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06FD PublicEventVoteEnd (S2C).
///
/// Spec: `spec/protocol/0x06FD-PublicEventVoteEnd.md` (status derived).
///
/// Client functions: read `FUN_14007c190`; handler `FUN_1405f53f0 (world dispatcher case 0x1403edce5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventVoteEnd {
    /// 14-bit event/context ID matched against `*(vote + 0x08)` (`+0x00`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// `PublicEventVote.tbl` row ID matched against `**(vote + 0x00)` (`+0x04`)
    /// Wire: 14 bits.
    pub vote_id: u16,
    /// winning option index passed to `PublicEventVoteEnded` (`+0x08`)
    /// Wire: 32 bits.
    pub winning_choice: u32,
}

impl Wire for PublicEventVoteEnd {
    const MIN_BITS: usize = 14 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventVoteEnd.public_event_id")?;
        w.write_uint(self.vote_id as u64, 14, "PublicEventVoteEnd.vote_id")?;
        w.put(self.winning_choice as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_vote_id = r.read_bits(14)? as u16;
        let f_winning_choice = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, vote_id: f_vote_id, winning_choice: f_winning_choice })
    }
}

impl Message for PublicEventVoteEnd {
    const OPCODE: u16 = 0x06FD;
    const NAME: &'static str = "PublicEventVoteEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06FE PublicEventVoteSync (S2C).
///
/// Spec: `spec/protocol/0x06FE-PublicEventVoteSync.md` (status derived).
///
/// Client functions: read `FUN_14007c200`; handler `FUN_1405f54c0 (world dispatcher case 0x1403edcf4)`; uses `FUN_14007a040, FUN_1405f4b60`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventVoteSync {
    /// 14-bit event/context ID (`+0x00`, stored at `vote + 0x08`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// `PublicEventVote.tbl` row ID (`+0x04`, `maxid = 126`)
    /// Wire: 14 bits.
    pub vote_id: u16,
    /// secondary 14-bit context ID (`+0x08`, stored at `vote + 0x0c`)
    /// Wire: 14 bits.
    pub vote_context_id: u16,
    /// per-option vote counts (`*(+0x10)`, `64` bits each via `FUN_14007a040`)
    pub tallies: Vec<PublicEventVoteTally>,
    /// `1` if the local player has not yet voted (`+0x18`, stored at `vote + 0x14`, `PublicEventsLib.CanVote`)
    pub can_vote: bool,
    /// milliseconds already elapsed (`+0x1c`; sets `vote + 0x10 = now_ms - elapsed_time_ms`)
    /// Wire: 32 bits.
    pub elapsed_time_ms: u32,
}

impl Wire for PublicEventVoteSync {
    const MIN_BITS: usize = 14 + 14 + 14 + 32 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventVoteSync.public_event_id")?;
        w.write_uint(self.vote_id as u64, 14, "PublicEventVoteSync.vote_id")?;
        w.write_uint(self.vote_context_id as u64, 14, "PublicEventVoteSync.vote_context_id")?;
        let n_tally_count = self.tallies.len();
        w.write_count(n_tally_count, 32, "PublicEventVoteSync.tally_count")?;
        for e in self.tallies.iter() {
            (*e).encode(w)?;
        }
        w.write_bool(self.can_vote);
        w.put(self.elapsed_time_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_vote_id = r.read_bits(14)? as u16;
        let f_vote_context_id = r.read_bits(14)? as u16;
        let n_tally_count = r.read_count(32, <PublicEventVoteTally as Wire>::MIN_BITS, "PublicEventVoteSync.tally_count")?;
        let mut f_tallies = Vec::with_capacity(n_tally_count);
        for _ in 0..n_tally_count { f_tallies.push(PublicEventVoteTally::decode(r)?); }
        let f_can_vote = r.read_bool()?;
        let f_elapsed_time_ms = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, vote_id: f_vote_id, vote_context_id: f_vote_context_id, tallies: f_tallies, can_vote: f_can_vote, elapsed_time_ms: f_elapsed_time_ms })
    }
}

impl Message for PublicEventVoteSync {
    const OPCODE: u16 = 0x06FE;
    const NAME: &'static str = "PublicEventVoteSync";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06FF PublicEventVoteTallied (S2C).
///
/// Spec: `spec/protocol/0x06FF-PublicEventVoteTallied.md` (status derived).
///
/// Client functions: read `FUN_14007c190`; handler `FUN_1405f5300 (world dispatcher case 0x1403edcd6)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventVoteTallied {
    /// 14-bit event/context ID matched against `*(vote + 0x08)` (`+0x00`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// `PublicEventVote.tbl` row ID matched against `**(vote + 0x00)` (`+0x04`)
    /// Wire: 14 bits.
    pub vote_id: u16,
    /// option index whose tally is incremented (`+0x08`)
    /// Wire: 32 bits.
    pub choice_index: u32,
}

impl Wire for PublicEventVoteTallied {
    const MIN_BITS: usize = 14 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventVoteTallied.public_event_id")?;
        w.write_uint(self.vote_id as u64, 14, "PublicEventVoteTallied.vote_id")?;
        w.put(self.choice_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_vote_id = r.read_bits(14)? as u16;
        let f_choice_index = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, vote_id: f_vote_id, choice_index: f_choice_index })
    }
}

impl Message for PublicEventVoteTallied {
    const OPCODE: u16 = 0x06FF;
    const NAME: &'static str = "PublicEventVoteTallied";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0715 QueueFinished (S2C).
///
/// Spec: `spec/protocol/0x0715-QueueFinished.md` (status verified).
///
/// Client functions: read `FUN_14007d8e0 (empty reader)`; handler `FUN_140020ea0 fires QueueFinished`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueFinished {
}

impl Wire for QueueFinished {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for QueueFinished {
    const OPCODE: u16 = 0x0715;
    const NAME: &'static str = "QueueFinished";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0717 QueueStatus (S2C).
///
/// Spec: `spec/protocol/0x0717-QueueStatus.md` (status derived).
///
/// Client functions: read `FUN_14007ea30`; handler `FUN_140020ea0 fires QueueStatus(a, b, c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueStatus {
    /// first QueueStatus argument
    /// Wire: 32 bits.
    pub position_a: u32,
    /// second argument
    /// Wire: 32 bits.
    pub position_b: u32,
    /// third argument
    pub flag: bool,
}

impl Wire for QueueStatus {
    const MIN_BITS: usize = 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.position_a as u64, 32);
        w.put(self.position_b as u64, 32);
        w.write_bool(self.flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_position_a = r.read_bits(32)? as u32;
        let f_position_b = r.read_bits(32)? as u32;
        let f_flag = r.read_bool()?;
        Ok(Self { position_a: f_position_a, position_b: f_position_b, flag: f_flag })
    }
}

impl Message for QueueStatus {
    const OPCODE: u16 = 0x0717;
    const NAME: &'static str = "QueueStatus";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x071B RandomRollRequest (C2S).
///
/// Spec: `spec/protocol/0x071B-RandomRollRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a2a60`; size `FUN_140083180`; sender `FUN_14063f320 (/roll and /random)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RandomRollRequest {
    /// 14-bit `realm_id` + 64-bit `character_id` (`+0x00..+0x0f`, zeroed `{0, 0}` on C2S send by `FUN_14063f320`; filled by server in `0x071C`)
    pub roller: ItemCharacterIdentity,
    /// inclusive minimum roll (`+0x10`; default `1`)
    /// Wire: 32 bits.
    pub min_roll: u32,
    /// inclusive maximum roll (`+0x14`; default `100` `0x64`, client rejects `> 1000000` `0xf4240` or `< min_roll`)
    /// Wire: 32 bits.
    pub max_roll: u32,
    /// placeholder result (`+0x18`, always `0` on C2S send; filled by server in `0x071C`)
    /// Wire: 32 bits.
    pub roll_result: u32,
}

impl Wire for RandomRollRequest {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.roller.encode(w)?;
        w.put(self.min_roll as u64, 32);
        w.put(self.max_roll as u64, 32);
        w.put(self.roll_result as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_roller = ItemCharacterIdentity::decode(r)?;
        let f_min_roll = r.read_bits(32)? as u32;
        let f_max_roll = r.read_bits(32)? as u32;
        let f_roll_result = r.read_bits(32)? as u32;
        Ok(Self { roller: f_roller, min_roll: f_min_roll, max_roll: f_max_roll, roll_result: f_roll_result })
    }
}

impl Message for RandomRollRequest {
    const OPCODE: u16 = 0x071B;
    const NAME: &'static str = "RandomRollRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x071C RandomRollResult (S2C).
///
/// Spec: `spec/protocol/0x071C-RandomRollResult.md` (status derived).
///
/// Client functions: read `FUN_1400a35a0`; write `FUN_1400a2a60`; size `FUN_140083180`; handler `FUN_14040aa40 (world dispatcher case 0x1403eee6a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RandomRollResult {
    /// 14-bit `realm_id` (`+0x00`) + 64-bit `character_id` (`+0x08`); matched against local player `*(world+0x78)+0x1a0/+0x1a8` or group roster `world+0x6c50` (`FUN_14079ee60`) to resolve roller name
    pub roller: ItemCharacterIdentity,
    /// minimum roll bound (`+0x10`, fourth format arg `%d`)
    /// Wire: 32 bits.
    pub min_roll: u32,
    /// maximum roll bound (`+0x14`, fifth format arg `%d`)
    /// Wire: 32 bits.
    pub max_roll: u32,
    /// rolled number (`+0x18`, third format arg `%d` in `"%s rolls %d (%d-%d) "`)
    /// Wire: 32 bits.
    pub roll_result: u32,
}

impl Wire for RandomRollResult {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.roller.encode(w)?;
        w.put(self.min_roll as u64, 32);
        w.put(self.max_roll as u64, 32);
        w.put(self.roll_result as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_roller = ItemCharacterIdentity::decode(r)?;
        let f_min_roll = r.read_bits(32)? as u32;
        let f_max_roll = r.read_bits(32)? as u32;
        let f_roll_result = r.read_bits(32)? as u32;
        Ok(Self { roller: f_roller, min_roll: f_min_roll, max_roll: f_max_roll, roll_result: f_roll_result })
    }
}

impl Message for RandomRollResult {
    const OPCODE: u16 = 0x071C;
    const NAME: &'static str = "RandomRollResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x071D CinematicCameraVectorReport (C2S).
///
/// Spec: `spec/protocol/0x071D-CinematicCameraVectorReport.md` (status derived).
///
/// Client functions: write `FUN_14007cf80`; size `FUN_14007cf70`; sender `FUN_1405d3700 / FUN_1405d1c00; selector 3`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCameraVectorReport {
    /// camera or pinned listener world X
    pub x: f32,
    /// world Y
    pub y: f32,
    /// world Z
    pub z: f32,
    /// world X velocity in m/s
    pub velocity_x: f32,
    /// world Y velocity in m/s
    pub velocity_y: f32,
    /// world Z velocity in m/s
    pub velocity_z: f32,
}

impl Wire for CinematicCameraVectorReport {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        w.write_f32(self.velocity_x);
        w.write_f32(self.velocity_y);
        w.write_f32(self.velocity_z);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        let f_velocity_x = r.read_f32()?;
        let f_velocity_y = r.read_f32()?;
        let f_velocity_z = r.read_f32()?;
        Ok(Self { x: f_x, y: f_y, z: f_z, velocity_x: f_velocity_x, velocity_y: f_velocity_y, velocity_z: f_velocity_z })
    }
}

impl Message for CinematicCameraVectorReport {
    const OPCODE: u16 = 0x071D;
    const NAME: &'static str = "CinematicCameraVectorReport";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x071E CinematicCameraSplineReport (C2S).
///
/// Spec: `spec/protocol/0x071E-CinematicCameraSplineReport.md` (status derived).
///
/// Client functions: write `FUN_14007d0c0`; size `FUN_14007d0b0`; sender `FUN_1405d3700; selector 3`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCameraSplineReport {
    /// Spline2.tbl row id
    /// Wire: 32 bits.
    pub spline2_id: u32,
    /// Spline2 traversal mode
    /// Wire: 32 bits.
    pub spline_mode: u32,
    /// effective spline traversal speed in m/s
    pub effective_speed: f32,
}

impl Wire for CinematicCameraSplineReport {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.spline2_id as u64, 32);
        w.put(self.spline_mode as u64, 32);
        w.write_f32(self.effective_speed);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spline2_id = r.read_bits(32)? as u32;
        let f_spline_mode = r.read_bits(32)? as u32;
        let f_effective_speed = r.read_f32()?;
        Ok(Self { spline2_id: f_spline2_id, spline_mode: f_spline_mode, effective_speed: f_effective_speed })
    }
}

impl Message for CinematicCameraSplineReport {
    const OPCODE: u16 = 0x071E;
    const NAME: &'static str = "CinematicCameraSplineReport";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x071F CinematicCameraUnitReport (C2S).
///
/// Spec: `spec/protocol/0x071F-CinematicCameraModeOneReport.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; size `FUN_14007d000`; sender `FUN_1405d3700; selector 3`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicCameraUnitReport {
    /// tracked world or cinematic actor unit id
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for CinematicCameraUnitReport {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id })
    }
}

impl Message for CinematicCameraUnitReport {
    const OPCODE: u16 = 0x071F;
    const NAME: &'static str = "CinematicCameraUnitReport";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0720 CinematicState (C2S).
///
/// Spec: `spec/protocol/0x0720-CinematicClientEvent.md` (status derived).
///
/// Client functions: write `FUN_14007cdf0`; size `FUN_14007cde0`; sender `FUN_14050bd70 (Play), FUN_1405cd990 (auto-accept), FUN_1405ce500 (end sequence), FUN_14062cd90 / FUN_14062cf20 (camera), FUN_1405d3270 / FUN_1405d3310 (exit wait); selector 3 (senders-world.tsv)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicState {
    /// 0 accepted, 1 the end sequence ran (a natural end, a server-scheduled end or Escape with skip mode 2: not told apart), 2 scripted camera created, 3 scripted camera destroyed, 4 exit transition done, waiting for 0x021F
    /// Wire: 8 bits.
    pub state: u8,
    /// state 2: the 0x0218 flags bit 3; else 0
    pub flag: bool,
}

impl Wire for CinematicState {
    const MIN_BITS: usize = 8 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.state as u64, 8);
        w.write_bool(self.flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_state = r.read_bits(8)? as u8;
        let f_flag = r.read_bool()?;
        Ok(Self { state: f_state, flag: f_flag })
    }
}

impl Message for CinematicState {
    const OPCODE: u16 = 0x0720;
    const NAME: &'static str = "CinematicState";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0721 CinematicWhiteOutFinished (C2S).
///
/// Spec: `spec/protocol/0x0721-CinematicTransitionReady.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_1405ce4a0; selector 3`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CinematicWhiteOutFinished {
}

impl Wire for CinematicWhiteOutFinished {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for CinematicWhiteOutFinished {
    const OPCODE: u16 = 0x0721;
    const NAME: &'static str = "CinematicWhiteOutFinished";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0738 LocalizedFloater (S2C).
///
/// Spec: `spec/protocol/0x0738-LocalizedFloater.md` (status verified).
///
/// Client functions: read `FUN_140081080 (a jump into FUN_140080f80)`; handler `FUN_140641ae0 (world dispatcher case 0x1403ee6be)`; uses `FUN_1406416d0, event `GenericFloater``.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LocalizedFloater {
    /// the text (`text_id` is a `LocalizedText` id) and its arguments
    pub message: LocalizedMessage,
}

impl Wire for LocalizedFloater {
    const MIN_BITS: usize = <LocalizedMessage as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.message.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_message = LocalizedMessage::decode(r)?;
        Ok(Self { message: f_message })
    }
}

impl Message for LocalizedFloater {
    const OPCODE: u16 = 0x0738;
    const NAME: &'static str = "LocalizedFloater";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x073A CommunicatorText (S2C).
///
/// Spec: `spec/protocol/0x073A-CommunicatorText.md` (status verified).
///
/// Client functions: read `FUN_1400811a0 (nested FUN_140080f80)`; handler `FUN_140641fa0 (world dispatcher case 0x1403ee6eb)`; uses `FUN_1406416d0 (builds the text), FUN_14043b880 (builds the communicator record), FUN_14043bf30 (shows it)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommunicatorText {
    /// the line (see the struct; shared with the unit speech and floater messages)
    pub text: LocalizedMessage,
    /// `Creature2.tbl` id of the caller shown in the portrait (event argument idCreature). When `text.text_line_id` is non-zero the client also looks a unit up under this number and picks the line variant from that unit's race and gender (FUN_140612e30); with no such unit the default variant is used
    /// Wire: 18 bits.
    pub creature_id: u32,
    /// copied to the record field that a table row fills from `displayDuration` (event argument 4)
    /// Wire: 32 bits.
    pub display_duration: u32,
    /// record field a table row fills from `communicatorPortraitPlacementEnum`
    /// Wire: 2 bits.
    pub portrait_placement: u8,
    /// record field a table row fills from `communicatorOverlayEnum`
    /// Wire: 2 bits.
    pub overlay: u8,
    /// record field a table row fills from `communicatorBackgroundEnum`
    /// Wire: 3 bits.
    pub background: u8,
}

impl Wire for CommunicatorText {
    const MIN_BITS: usize = <LocalizedMessage as Wire>::MIN_BITS + 18 + 32 + 2 + 2 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.text.encode(w)?;
        w.write_uint(self.creature_id as u64, 18, "CommunicatorText.creature_id")?;
        w.put(self.display_duration as u64, 32);
        w.write_uint(self.portrait_placement as u64, 2, "CommunicatorText.portrait_placement")?;
        w.write_uint(self.overlay as u64, 2, "CommunicatorText.overlay")?;
        w.write_uint(self.background as u64, 3, "CommunicatorText.background")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text = LocalizedMessage::decode(r)?;
        let f_creature_id = r.read_bits(18)? as u32;
        let f_display_duration = r.read_bits(32)? as u32;
        let f_portrait_placement = r.read_bits(2)? as u8;
        let f_overlay = r.read_bits(2)? as u8;
        let f_background = r.read_bits(3)? as u8;
        Ok(Self { text: f_text, creature_id: f_creature_id, display_duration: f_display_duration, portrait_placement: f_portrait_placement, overlay: f_overlay, background: f_background })
    }
}

impl Message for CommunicatorText {
    const OPCODE: u16 = 0x073A;
    const NAME: &'static str = "CommunicatorText";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0753 UnitSay (S2C).
///
/// Spec: `spec/protocol/0x0753-UnitSay.md` (status verified).
///
/// Client functions: read `FUN_140081090 (nested FUN_140080f80)`; handler `FUN_140641bd0 (world dispatcher case 0x1403ee6cd)`; uses `FUN_1406416d0 (formats a LocalizedMessage), FUN_1403e0020 (NPCSay line + bubble), FUN_140475ef0 (bubble, fires `UnitTextBubbleCreate`), FUN_140472ed0 (plays the line's voice-over)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitSay {
    /// the line and its arguments
    pub message: LocalizedMessage,
    /// the speaking unit; unknown to the client: the whole message is ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 1: no bubble; the text becomes a line on channel 8 (Emote) with the unit's name as sender
    pub as_emote: bool,
    /// when `as_emote` is 0: 0 = line on channel 20 (NPCSay) with the unit's name plus the bubble; 1 = the bubble alone
    pub bubble_only: bool,
    /// how long the bubble stays; 0 or less = the client's default for its text-speed option
    pub bubble_seconds: f32,
}

impl Wire for UnitSay {
    const MIN_BITS: usize = <LocalizedMessage as Wire>::MIN_BITS + 32 + 1 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.message.encode(w)?;
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.as_emote);
        w.write_bool(self.bubble_only);
        w.write_f32(self.bubble_seconds);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_message = LocalizedMessage::decode(r)?;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_as_emote = r.read_bool()?;
        let f_bubble_only = r.read_bool()?;
        let f_bubble_seconds = r.read_f32()?;
        Ok(Self { message: f_message, unit_id: f_unit_id, as_emote: f_as_emote, bubble_only: f_bubble_only, bubble_seconds: f_bubble_seconds })
    }
}

impl Message for UnitSay {
    const OPCODE: u16 = 0x0753;
    const NAME: &'static str = "UnitSay";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0755 UnitDialogBlocked (S2C).
///
/// Spec: `spec/protocol/0x0755-UnitDialogBlocked.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `FUN_140641640 (world dispatcher case 0x1403ee6ac)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitDialogBlocked {
    /// the unit
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// new value of unit+0x1e4. Candidate meaning: the unit is busy and cannot be talked to
    pub blocked: bool,
}

impl Wire for UnitDialogBlocked {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.blocked);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_blocked = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, blocked: f_blocked })
    }
}

impl Message for UnitDialogBlocked {
    const OPCODE: u16 = 0x0755;
    const NAME: &'static str = "UnitDialogBlocked";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0757 CommunicatorMessage (S2C).
///
/// Spec: `spec/protocol/0x0757-CommunicatorMessage.md` (status verified).
///
/// Client functions: read `FUN_14007c0c0`; handler `FUN_14043b7b0 (world dispatcher case 0x1403ee6fa)`; uses `FUN_1401f4fa0 (`CommunicatorMessages.tbl` row), FUN_14043bd20 (delayed queue), FUN_14043bf30 (show), FUN_14043d3d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommunicatorMessage {
    /// `CommunicatorMessages.tbl` row id. The row must have flag bit 0 set, else the message is ignored
    /// Wire: 15 bits.
    pub communicator_message_id: u16,
    /// 1 = do nothing when the client has already shown or queued this row (FUN_14043d3d0). Only checked for rows without a delay
    pub skip_if_shown: bool,
}

impl Wire for CommunicatorMessage {
    const MIN_BITS: usize = 15 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.communicator_message_id as u64, 15, "CommunicatorMessage.communicator_message_id")?;
        w.write_bool(self.skip_if_shown);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_communicator_message_id = r.read_bits(15)? as u16;
        let f_skip_if_shown = r.read_bool()?;
        Ok(Self { communicator_message_id: f_communicator_message_id, skip_if_shown: f_skip_if_shown })
    }
}

impl Message for CommunicatorMessage {
    const OPCODE: u16 = 0x0757;
    const NAME: &'static str = "CommunicatorMessage";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x075A StoryPanelById (S2C).
///
/// Spec: `spec/protocol/0x075A-StoryPanelById.md` (status verified).
///
/// Client functions: read `FUN_140081080 (a jump into FUN_140080f80)`; handler `FUN_140642060 (world dispatcher case 0x1403ee70c)`; uses `FUN_1402402c0 (`StoryPanel.tbl` row), FUN_1406416d0, FUN_14042a360 (fires `StoryPanelDialog_Show`), FUN_140003890`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoryPanelById {
    /// `message.text_id` is the **`StoryPanel.tbl` id** here, not a text id; the row's `localizedTextIdBody` is formatted with the message's arguments. `text_line_id` is not used
    pub message: LocalizedMessage,
}

impl Wire for StoryPanelById {
    const MIN_BITS: usize = <LocalizedMessage as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.message.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_message = LocalizedMessage::decode(r)?;
        Ok(Self { message: f_message })
    }
}

impl Message for StoryPanelById {
    const OPCODE: u16 = 0x075A;
    const NAME: &'static str = "StoryPanelById";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x075B StoryPanelText (S2C).
///
/// Spec: `spec/protocol/0x075B-StoryPanelText.md` (status verified).
///
/// Client functions: read `FUN_140081250 (nested FUN_140080f80)`; handler `FUN_140642240 (world dispatcher case 0x1403ee71b)`; uses `FUN_1406416d0, FUN_14042a360, FUN_140003890`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoryPanelText {
    /// the text (`text_id` is a `LocalizedText` id) and its arguments
    pub message: LocalizedMessage,
    /// sound to play with the panel, 0 for none
    /// Wire: 32 bits.
    pub sound_event_id: u32,
    /// Lua `eWindowType` (`GameLib.CodeEnumStoryPanel`; the values `StoryPanel.tbl.windowTypeId` uses). The addon falls back to 1 for a value above its table
    /// Wire: 32 bits.
    pub window_type: u32,
    /// display time in milliseconds. 0: no panel and no chat line
    /// Wire: 32 bits.
    pub duration_ms: u32,
    /// Lua `eStyle` (`GameLib.CodeEnumStoryPanelStyle`)
    /// Wire: 32 bits.
    pub style: u32,
}

impl Wire for StoryPanelText {
    const MIN_BITS: usize = <LocalizedMessage as Wire>::MIN_BITS + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.message.encode(w)?;
        w.put(self.sound_event_id as u64, 32);
        w.put(self.window_type as u64, 32);
        w.put(self.duration_ms as u64, 32);
        w.put(self.style as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_message = LocalizedMessage::decode(r)?;
        let f_sound_event_id = r.read_bits(32)? as u32;
        let f_window_type = r.read_bits(32)? as u32;
        let f_duration_ms = r.read_bits(32)? as u32;
        let f_style = r.read_bits(32)? as u32;
        Ok(Self { message: f_message, sound_event_id: f_sound_event_id, window_type: f_window_type, duration_ms: f_duration_ms, style: f_style })
    }
}

impl Message for StoryPanelText {
    const OPCODE: u16 = 0x075B;
    const NAME: &'static str = "StoryPanelText";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x075C UnitYell (S2C).
///
/// Spec: `spec/protocol/0x075C-UnitYell.md` (status verified).
///
/// Client functions: read `FUN_140081120 (nested FUN_140080f80)`; handler `FUN_140641d80 (world dispatcher case 0x1403ee6dc)`; uses `FUN_1406416d0, FUN_140003890, FUN_140475ef0, FUN_140472ed0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitYell {
    /// the line and its arguments
    pub message: LocalizedMessage,
    /// the yelling unit
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// creature row used for the sender name when the client does not know `unit_id` (looked up with FUN_1404835c0 in the creature store DAT_140c65918)
    /// Wire: 18 bits.
    pub creature_id: u32,
    /// bubble duration, as in 0x0753
    pub bubble_seconds: f32,
}

impl Wire for UnitYell {
    const MIN_BITS: usize = <LocalizedMessage as Wire>::MIN_BITS + 32 + 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.message.encode(w)?;
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.creature_id as u64, 18, "UnitYell.creature_id")?;
        w.write_f32(self.bubble_seconds);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_message = LocalizedMessage::decode(r)?;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_creature_id = r.read_bits(18)? as u32;
        let f_bubble_seconds = r.read_f32()?;
        Ok(Self { message: f_message, unit_id: f_unit_id, creature_id: f_creature_id, bubble_seconds: f_bubble_seconds })
    }
}

impl Message for UnitYell {
    const OPCODE: u16 = 0x075C;
    const NAME: &'static str = "UnitYell";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0761 RealmList (S2C).
///
/// Spec: `spec/protocol/0x0761-RealmList.md` (status derived).
///
/// Client functions: read `FUN_1400ac9d0`; write `FUN_1400ac770`; handler `FUN_140045e30 (fires RealmListChanged); FUN_140020ea0 ignores it on the character screen`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmList {
    /// Wire: 64 bits.
    pub unknown_0: u64,
    /// see RealmEntry
    pub realms: Vec<RealmEntry>,
    /// see RealmMessageGroup
    pub messages: Vec<RealmMessageGroup>,
}

impl Wire for RealmList {
    const MIN_BITS: usize = 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 64);
        let n_realm_count = self.realms.len();
        w.write_count(n_realm_count, 32, "RealmList.realm_count")?;
        for e in self.realms.iter() {
            (*e).encode(w)?;
        }
        let n_message_count = self.messages.len();
        w.write_count(n_message_count, 32, "RealmList.message_count")?;
        for e in self.messages.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(64)? as u64;
        let n_realm_count = r.read_count(32, <RealmEntry as Wire>::MIN_BITS, "RealmList.realm_count")?;
        let mut f_realms = Vec::with_capacity(n_realm_count);
        for _ in 0..n_realm_count { f_realms.push(RealmEntry::decode(r)?); }
        let n_message_count = r.read_count(32, <RealmMessageGroup as Wire>::MIN_BITS, "RealmList.message_count")?;
        let mut f_messages = Vec::with_capacity(n_message_count);
        for _ in 0..n_message_count { f_messages.push(RealmMessageGroup::decode(r)?); }
        Ok(Self { unknown_0: f_unknown_0, realms: f_realms, messages: f_messages })
    }
}

impl Message for RealmList {
    const OPCODE: u16 = 0x0761;
    const NAME: &'static str = "RealmList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0765 RealmTransferResult (S2C).
///
/// Spec: `spec/protocol/0x0765-RealmTransferResult.md` (status verified).
///
/// Client functions: read `FUN_1400804e0`; handler `FUN_140020ea0 fires RealmTransferResult(result)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmTransferResult {
    /// the UI has strings RealmTransferOk and RealmTransferFailed_* for the values
    /// Wire: 6 bits.
    pub result: u8,
}

impl Wire for RealmTransferResult {
    const MIN_BITS: usize = 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 6, "RealmTransferResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(6)? as u8;
        Ok(Self { result: f_result })
    }
}

impl Message for RealmTransferResult {
    const OPCODE: u16 = 0x0765;
    const NAME: &'static str = "RealmTransferResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x077F PetDespawned (S2C).
///
/// Spec: `spec/protocol/0x077F-PetDespawned.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1403c09b0 (world dispatcher case 0x1403f0b62)`; uses `FUN_1403d60d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetDespawned {
    /// world unit ID of the despawned pet (`+0x00`, erased from `world + 0x6fa0`)
    /// Wire: 32 bits.
    pub pet_unit_id: u32,
}

impl Wire for PetDespawned {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.pet_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pet_unit_id = r.read_bits(32)? as u32;
        Ok(Self { pet_unit_id: f_pet_unit_id })
    }
}

impl Message for PetDespawned {
    const OPCODE: u16 = 0x077F;
    const NAME: &'static str = "PetDespawned";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0786 CharacterRename (C2S).
///
/// Spec: `spec/protocol/0x0786-CharacterRename.md` (status verified).
///
/// Client functions: write `FUN_14007e540`; sender `FUN_140024dd0 (CharacterScreenLib.RenameCharacter), inside 0x0244`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterRename {
    /// Wire: 64 bits.
    pub character_id: u64,
    pub new_name: WString,
}

impl Wire for CharacterRename {
    const MIN_BITS: usize = 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id as u64, 64);
        w.write_wstring(&self.new_name, "CharacterRename.new_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)? as u64;
        let f_new_name = r.read_wstring("CharacterRename.new_name")?;
        Ok(Self { character_id: f_character_id, new_name: f_new_name })
    }
}

impl Message for CharacterRename {
    const OPCODE: u16 = 0x0786;
    const NAME: &'static str = "CharacterRename";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x078E SetCharacterTitle (C2S).
///
/// Spec: `spec/protocol/0x078E-SetCharacterTitle.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetCharacterTitle {
    /// Wire: 14 bits.
    pub title_id: u16,
}

impl Wire for SetCharacterTitle {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.title_id as u64, 14, "SetCharacterTitle.title_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_title_id = r.read_bits(14)? as u16;
        Ok(Self { title_id: f_title_id })
    }
}

impl Message for SetCharacterTitle {
    const OPCODE: u16 = 0x078E;
    const NAME: &'static str = "SetCharacterTitle";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x078F ClaimDailyLoginRewards (C2S).
///
/// Spec: no file in `spec/protocol` yet; the layout below was read from the client functions listed. **PROVISIONAL**.
///
/// Client functions: write `FUN_140001ba0 (0 bits)`; sender `FUN_1404e6a80 -> FUN_1400070f0 -> FUN_140016010 (selector 11)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClaimDailyLoginRewards {
}

impl Wire for ClaimDailyLoginRewards {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for ClaimDailyLoginRewards {
    const OPCODE: u16 = 0x078F;
    const NAME: &'static str = "ClaimDailyLoginRewards";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0793 OpenFortunesWorldNotify (C2S).
///
/// Spec: `spec/protocol/0x0793-OpenFortunesWorldNotify.md` (status derived).
///
/// Client functions: write `FUN_140001ba0 (0 bits)`; size `FUN_140001b70`; sender `FUN_1404d6290 (GameLib.OpenFortunes, via FUN_1403f4900 selector 3)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OpenFortunesWorldNotify {
}

impl Wire for OpenFortunesWorldNotify {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for OpenFortunesWorldNotify {
    const OPCODE: u16 = 0x0793;
    const NAME: &'static str = "OpenFortunesWorldNotify";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x079E ClaimPremiumLockboxKey (C2S).
///
/// Spec: no file in `spec/protocol` yet; the layout below was read from the client functions listed. **PROVISIONAL**.
///
/// Client functions: write `FUN_140001ba0 (0 bits)`; sender `FUN_1404e6aa0 -> FUN_140016010 (selector 11)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClaimPremiumLockboxKey {
}

impl Wire for ClaimPremiumLockboxKey {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for ClaimPremiumLockboxKey {
    const OPCODE: u16 = 0x079E;
    const NAME: &'static str = "ClaimPremiumLockboxKey";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07A1 RealmJoinRedirect (S2C).
///
/// Spec: `spec/protocol/0x07A1-RealmJoinRedirect.md` (status derived).
///
/// Client functions: read `FUN_1400a2110`; handler `FUN_1400461e0 (realm-select handler, state -> 2)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmJoinRedirect {
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// 16 bytes copied to DAT_140c635f0+0x1638.. (same slots as 0x03DB's session)
    pub session: Guid16,
    /// realm server to connect to (msg+0x14 ip, +0x18 port in FUN_1400461e0)
    pub address: HostPort,
    pub unknown_1c: bool,
    /// FUN_140011800
    pub realm_name: WString,
    /// stored at +0x1684
    /// Wire: 32 bits.
    pub unknown_28: u32,
    /// stored at +0x1688
    /// Wire: 2 bits.
    pub unknown_2c: u8,
    /// stored at +0x168c
    /// Wire: 21 bits.
    pub unknown_30: u32,
}

impl Wire for RealmJoinRedirect {
    const MIN_BITS: usize = 32 + <Guid16 as Wire>::MIN_BITS + <HostPort as Wire>::MIN_BITS + 1 + 8 + 32 + 2 + 21;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        self.session.encode(w)?;
        self.address.encode(w)?;
        w.write_bool(self.unknown_1c);
        w.write_wstring(&self.realm_name, "RealmJoinRedirect.realm_name")?;
        w.put(self.unknown_28 as u64, 32);
        w.write_uint(self.unknown_2c as u64, 2, "RealmJoinRedirect.unknown_2c")?;
        w.write_uint(self.unknown_30 as u64, 21, "RealmJoinRedirect.unknown_30")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_session = Guid16::decode(r)?;
        let f_address = HostPort::decode(r)?;
        let f_unknown_1c = r.read_bool()?;
        let f_realm_name = r.read_wstring("RealmJoinRedirect.realm_name")?;
        let f_unknown_28 = r.read_bits(32)? as u32;
        let f_unknown_2c = r.read_bits(2)? as u8;
        let f_unknown_30 = r.read_bits(21)? as u32;
        Ok(Self { unknown_0: f_unknown_0, session: f_session, address: f_address, unknown_1c: f_unknown_1c, realm_name: f_realm_name, unknown_28: f_unknown_28, unknown_2c: f_unknown_2c, unknown_30: f_unknown_30 })
    }
}

impl Message for RealmJoinRedirect {
    const OPCODE: u16 = 0x07A1;
    const NAME: &'static str = "RealmJoinRedirect";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07A4 RealmListRefreshRequest (C2S).
///
/// Spec: `spec/protocol/0x07A4-RealmListRefreshRequest.md` (status derived).
///
/// Client functions: write `FUN_140001ba0 (writes nothing)`; size `FUN_140001b70`; sender `FUN_140045760 (opening the RealmSelect screen), inside 0x0244 via FUN_140332920`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmListRefreshRequest {
}

impl Wire for RealmListRefreshRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for RealmListRefreshRequest {
    const OPCODE: u16 = 0x07A4;
    const NAME: &'static str = "RealmListRefreshRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07B4 ResetInstancesSlashRequest (C2S).
///
/// Spec: `spec/protocol/0x07B4-ResetInstancesSlashRequest.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; size `FUN_140001b70`; sender `FUN_14063cfe0 (/resetinstances)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResetInstancesSlashRequest {
}

impl Wire for ResetInstancesSlashRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for ResetInstancesSlashRequest {
    const OPCODE: u16 = 0x07B4;
    const NAME: &'static str = "ResetInstancesSlashRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07CD RewardTrackEntryUpdate (S2C).
///
/// Spec: `spec/protocol/0x07CD-RewardTrackEntryUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008fcb0`; handler `FUN_1404d16d0 (world dispatcher case 0x1403f1115)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardTrackEntryUpdate {
    /// RewardTrackEntry added or replaced in DAT_140c65a38 with silent=0
    pub track: RewardTrackEntry,
}

impl Wire for RewardTrackEntryUpdate {
    const MIN_BITS: usize = <RewardTrackEntry as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.track.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_track = RewardTrackEntry::decode(r)?;
        Ok(Self { track: f_track })
    }
}

impl Message for RewardTrackEntryUpdate {
    const OPCODE: u16 = 0x07CD;
    const NAME: &'static str = "RewardTrackEntryUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07CE ClaimRewardTrackPoint (C2S).
///
/// Spec: `spec/protocol/0x07CE-ClaimRewardTrackPoint.md` (status derived).
///
/// Client functions: write `FUN_14007ab80`; size `FUN_14007ab70`; sender `FUN_1404d1490 (RewardTrack:ClaimRewardPoint FUN_1406bb960)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClaimRewardTrackPoint {
    /// RewardTrackRewards.tbl row ID (+0x00, maxid = 559)
    /// Wire: 14 bits.
    pub reward_id: u16,
    /// 0-based reward choice index (0..2), or 0xffffffff when the milestone has no selectable choices (+0x04)
    /// Wire: 32 bits.
    pub choice_index: u32,
}

impl Wire for ClaimRewardTrackPoint {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.reward_id as u64, 14, "ClaimRewardTrackPoint.reward_id")?;
        w.put(self.choice_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reward_id = r.read_bits(14)? as u16;
        let f_choice_index = r.read_bits(32)? as u32;
        Ok(Self { reward_id: f_reward_id, choice_index: f_choice_index })
    }
}

impl Message for ClaimRewardTrackPoint {
    const OPCODE: u16 = 0x07CE;
    const NAME: &'static str = "ClaimRewardTrackPoint";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07CF ChooseActiveRewardTrack (C2S).
///
/// Spec: `spec/protocol/0x07CF-ChooseActiveRewardTrack.md` (status derived).
///
/// Client functions: write `FUN_14007a610`; size `FUN_14007a600`; sender `FUN_1404d1e40 (RewardTrackLib.ChooseRewardTrack FUN_1406f3050)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChooseActiveRewardTrack {
    /// RewardTrack.tbl row ID (+0x00, maxid = 40)
    /// Wire: 14 bits.
    pub reward_track_id: u16,
}

impl Wire for ChooseActiveRewardTrack {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.reward_track_id as u64, 14, "ChooseActiveRewardTrack.reward_track_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reward_track_id = r.read_bits(14)? as u16;
        Ok(Self { reward_track_id: f_reward_track_id })
    }
}

impl Message for ChooseActiveRewardTrack {
    const OPCODE: u16 = 0x07CF;
    const NAME: &'static str = "ChooseActiveRewardTrack";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07D3 RewardTracksSnapshot (S2C).
///
/// Spec: `spec/protocol/0x07D3-RewardTracksSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14008fdc0`; handler `FUN_1404d1640 (world dispatcher case 0x1403f1106)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardTracksSnapshot {
    /// reward track entries (FUN_14008fcb0 each)
    pub tracks: Vec<RewardTrackEntry>,
}

impl Wire for RewardTracksSnapshot {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.tracks.len();
        w.write_count(n_count, 32, "RewardTracksSnapshot.count")?;
        for e in self.tracks.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <RewardTrackEntry as Wire>::MIN_BITS, "RewardTracksSnapshot.count")?;
        let mut f_tracks = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_tracks.push(RewardTrackEntry::decode(r)?); }
        Ok(Self { tracks: f_tracks })
    }
}

impl Message for RewardTracksSnapshot {
    const OPCODE: u16 = 0x07D3;
    const NAME: &'static str = "RewardTracksSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07D5 RewardTrackProgressUpdate (S2C).
///
/// Spec: `spec/protocol/0x07D5-RewardTrackProgressUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008fe80`; handler `FUN_1404d18e0 (world dispatcher case 0x1403f112e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardTrackProgressUpdate {
    /// RewardTrack.tbl row ID (+0x00, maxid = 40)
    /// Wire: 14 bits.
    pub reward_track_id: u16,
    /// updated reward points (+0x04, stored at track+0x24)
    /// Wire: 32 bits.
    pub progress_points: u32,
    /// updated claimed milestone bitmask (+0x08, bit 1<<milestone_idx, stored at track+0x20)
    /// Wire: 32 bits.
    pub claimed_reward_mask: u32,
    /// track completion count (+0x0c, stored at track+0x28)
    /// Wire: 32 bits.
    pub completion_count: u32,
    /// 1 if active for its rewardTrackTypeEnum (+0x10)
    pub is_active: bool,
}

impl Wire for RewardTrackProgressUpdate {
    const MIN_BITS: usize = 14 + 32 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.reward_track_id as u64, 14, "RewardTrackProgressUpdate.reward_track_id")?;
        w.put(self.progress_points as u64, 32);
        w.put(self.claimed_reward_mask as u64, 32);
        w.put(self.completion_count as u64, 32);
        w.write_bool(self.is_active);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reward_track_id = r.read_bits(14)? as u16;
        let f_progress_points = r.read_bits(32)? as u32;
        let f_claimed_reward_mask = r.read_bits(32)? as u32;
        let f_completion_count = r.read_bits(32)? as u32;
        let f_is_active = r.read_bool()?;
        Ok(Self { reward_track_id: f_reward_track_id, progress_points: f_progress_points, claimed_reward_mask: f_claimed_reward_mask, completion_count: f_completion_count, is_active: f_is_active })
    }
}

impl Message for RewardTrackProgressUpdate {
    const OPCODE: u16 = 0x07D5;
    const NAME: &'static str = "RewardTrackProgressUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07DD CharacterSelect (C2S).
///
/// Spec: `spec/protocol/0x07DD-CharacterSelect.md` (status verified).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_140023400 (from CharacterScreenLib.SelectCharacter FUN_140024d60), inside 0x0244`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterSelect {
    /// Wire: 64 bits.
    pub character_id: u64,
}

impl Wire for CharacterSelect {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)? as u64;
        Ok(Self { character_id: f_character_id })
    }
}

impl Message for CharacterSelect {
    const OPCODE: u16 = 0x07DD;
    const NAME: &'static str = "CharacterSelect";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07DF SelectRealm (C2S).
///
/// Spec: `spec/protocol/0x07DF-SelectRealm.md` (status verified).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_140045b70 (PreGameLib.SelectRealm), inside 0x0244`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectRealm {
    /// RealmEntry.realm_id of the chosen realm
    /// Wire: 32 bits.
    pub realm_id: u32,
}

impl Wire for SelectRealm {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.realm_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_id = r.read_bits(32)? as u32;
        Ok(Self { realm_id: f_realm_id })
    }
}

impl Message for SelectRealm {
    const OPCODE: u16 = 0x07DF;
    const NAME: &'static str = "SelectRealm";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07E0 CharacterListRequest (C2S).
///
/// Spec: `spec/protocol/0x07E0-CharacterListRequest.md` (status verified).
///
/// Client functions: write `FUN_140001ba0 (writes nothing)`; size `FUN_140001b70`; sender `FUN_140020bc0 (common entry of the character screen; the only sender)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterListRequest {
}

impl Wire for CharacterListRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for CharacterListRequest {
    const OPCODE: u16 = 0x07E0;
    const NAME: &'static str = "CharacterListRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07EA SetInteraction (C2S).
///
/// Spec: `spec/protocol/0x07EA-SetInteraction.md` (status verified).
///
/// Client functions: write `FUN_14008b080`; size `FUN_14008b070`; sender `FUN_1403a71f0 (the interaction-window switch; called by the per-type activation handlers FUN_14039d5a0 / FUN_14039d5d0, the dialog FUN_140558930, the per-tick range check in FUN_1403e85d0, the Lua `Event_Cancel*` / `Event_Close*` functions FUN_14042e470.. / FUN_14042ef80..)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetInteraction {
    /// the unit interacted with (world+0x6640); 0 when the interaction ends
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// activation type id (world+0x6644); written from a signed int with 7 bits. 0x31 = Vendor, 0x25 = TalkTo (dialog), 0x2D shuttle, 0x2E / 0x2F / 0x30 taxi, 0x2A trainer, 0x2B tradeskill trainer, 0x65 = None (close). Full list in Behaviour
    /// Wire: 7 bits.
    pub interaction_type: u8,
}

impl Wire for SetInteraction {
    const MIN_BITS: usize = 32 + 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.interaction_type as u64, 7, "SetInteraction.interaction_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_interaction_type = r.read_bits(7)? as u8;
        Ok(Self { unit_id: f_unit_id, interaction_type: f_interaction_type })
    }
}

impl Message for SetInteraction {
    const OPCODE: u16 = 0x07EA;
    const NAME: &'static str = "SetInteraction";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07ED PetSetFlairInSlot (C2S).
///
/// Spec: `spec/protocol/0x07ED-PetSetFlairInSlot.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetSetFlairInSlot {
    /// Wire: 2 bits.
    pub pet_type: u8,
    /// Wire: 32 bits.
    pub pet_id: u32,
    /// Wire: 16 bits.
    pub flair_slot_index: u16,
    /// Wire: 14 bits.
    pub flair_id: u16,
}

impl Wire for PetSetFlairInSlot {
    const MIN_BITS: usize = 2 + 32 + 16 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.pet_type as u64, 2, "PetSetFlairInSlot.pet_type")?;
        w.put(self.pet_id as u64, 32);
        w.put(self.flair_slot_index as u64, 16);
        w.write_uint(self.flair_id as u64, 14, "PetSetFlairInSlot.flair_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pet_type = r.read_bits(2)? as u8;
        let f_pet_id = r.read_bits(32)? as u32;
        let f_flair_slot_index = r.read_bits(16)? as u16;
        let f_flair_id = r.read_bits(14)? as u16;
        Ok(Self { pet_type: f_pet_type, pet_id: f_pet_id, flair_slot_index: f_flair_slot_index, flair_id: f_flair_id })
    }
}

impl Message for PetSetFlairInSlot {
    const OPCODE: u16 = 0x07ED;
    const NAME: &'static str = "PetSetFlairInSlot";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07F2 LootList (S2C).
///
/// Spec: `spec/protocol/0x07F2-LootList.md` (status derived).
///
/// Client functions: read `FUN_1400a4b20 (nested FUN_1400a4920, FUN_1400852f0)`; handler `FUN_1403daf90 (world dispatcher case 0x1403ef681)`; uses `FUN_1405fe2f0 (loot manager world+0x7D90), FUN_14047f0c0 / FUN_14047f210 (schedule the drops), FUN_14047f770 (creates the loot units)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootList {
    /// the unit the drops come from; must be known to the client or nothing is shown
    /// Wire: 32 bits.
    pub owner_unit_id: u32,
    /// stored at owner+0x36A8; not traced
    /// Wire: 32 bits.
    pub unknown_4: u32,
    /// when set the client numbers the drops itself (0xC0000000 + a counter) and shows them at once. Candidate: drops that are display-only because the server already granted them. 0 for normal loot
    pub local_ids: bool,
    /// the drops
    pub items: Vec<LootItem>,
}

impl Wire for LootList {
    const MIN_BITS: usize = 32 + 32 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.owner_unit_id as u64, 32);
        w.put(self.unknown_4 as u64, 32);
        w.write_bool(self.local_ids);
        let n_item_count = self.items.len();
        w.write_count(n_item_count, 32, "LootList.item_count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_owner_unit_id = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(32)? as u32;
        let f_local_ids = r.read_bool()?;
        let n_item_count = r.read_count(32, <LootItem as Wire>::MIN_BITS, "LootList.item_count")?;
        let mut f_items = Vec::with_capacity(n_item_count);
        for _ in 0..n_item_count { f_items.push(LootItem::decode(r)?); }
        Ok(Self { owner_unit_id: f_owner_unit_id, unknown_4: f_unknown_4, local_ids: f_local_ids, items: f_items })
    }
}

impl Message for LootList {
    const OPCODE: u16 = 0x07F2;
    const NAME: &'static str = "LootList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07F4 SpellGo (S2C).
///
/// Spec: `spec/protocol/0x07F4-SpellGo.md` (status derived).
///
/// Client functions: read `FUN_1400953f0`; handler `FUN_14053e5a0 (world dispatcher case 0x1403ee1c9: cast = FUN_140561c30(mgr, casting_id))`; uses `FUN_14053d680 (per target: create / update the target node), FUN_140717990, FUN_140718120 (per effect), FUN_14046b1e0 (spell cooldown), FUN_1405450f0, FUN_140541130 (visuals)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellGo {
    /// the cast (from 0x07FF / 0x07FD). Unknown ids are ignored
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// stored at cast+0x144. When 0 the client starts the spell's own cooldown on this message (FUN_14046b1e0); when 1 it does not. Candidate: the cast continues (more executions follow)
    pub unknown_4: bool,
    /// cast+0x180: position of this execution
    pub position: Vector3,
    /// see [SpellTargetInfo](_STRUCTS.md#spelltargetinfo): unit, hit kind, stack count and the effects applied
    pub targets: Vec<SpellTargetInfo>,
    /// see [SpellPositionA](_STRUCTS.md#spellpositiona): one placement record per unit (added to cast+0x350)
    pub positions_a: Vec<SpellPositionA>,
    /// see [SpellPositionB](_STRUCTS.md#spellpositionb): placement records with a 16-bit key (added to cast+0x370)
    pub positions_b: Vec<SpellPositionB>,
    /// see [SpellMissileInfo](_STRUCTS.md#spellmissileinfo); consumed by FUN_1405450f0 (layout derived, meaning candidate)
    pub missiles: Vec<SpellMissileInfo>,
    /// cast+0x1b0: index of this execution within a multi-phase spell (compared with the phase count cast+0x1a0 and used to index the spell's per-phase flags)
    /// Wire: 8 bits.
    pub phase: u8,
}

impl Wire for SpellGo {
    const MIN_BITS: usize = 32 + 1 + <Vector3 as Wire>::MIN_BITS + 8 + 8 + 8 + 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.write_bool(self.unknown_4);
        self.position.encode(w)?;
        let n_target_count = self.targets.len();
        w.write_count(n_target_count, 8, "SpellGo.target_count")?;
        for e in self.targets.iter() {
            (*e).encode(w)?;
        }
        let n_position_a_count = self.positions_a.len();
        w.write_count(n_position_a_count, 8, "SpellGo.position_a_count")?;
        for e in self.positions_a.iter() {
            (*e).encode(w)?;
        }
        let n_position_b_count = self.positions_b.len();
        w.write_count(n_position_b_count, 8, "SpellGo.position_b_count")?;
        for e in self.positions_b.iter() {
            (*e).encode(w)?;
        }
        let n_missile_count = self.missiles.len();
        w.write_count(n_missile_count, 8, "SpellGo.missile_count")?;
        for e in self.missiles.iter() {
            (*e).encode(w)?;
        }
        w.put(self.phase as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bool()?;
        let f_position = Vector3::decode(r)?;
        let n_target_count = r.read_count(8, <SpellTargetInfo as Wire>::MIN_BITS, "SpellGo.target_count")?;
        let mut f_targets = Vec::with_capacity(n_target_count);
        for _ in 0..n_target_count { f_targets.push(SpellTargetInfo::decode(r)?); }
        let n_position_a_count = r.read_count(8, <SpellPositionA as Wire>::MIN_BITS, "SpellGo.position_a_count")?;
        let mut f_positions_a = Vec::with_capacity(n_position_a_count);
        for _ in 0..n_position_a_count { f_positions_a.push(SpellPositionA::decode(r)?); }
        let n_position_b_count = r.read_count(8, <SpellPositionB as Wire>::MIN_BITS, "SpellGo.position_b_count")?;
        let mut f_positions_b = Vec::with_capacity(n_position_b_count);
        for _ in 0..n_position_b_count { f_positions_b.push(SpellPositionB::decode(r)?); }
        let n_missile_count = r.read_count(8, <SpellMissileInfo as Wire>::MIN_BITS, "SpellGo.missile_count")?;
        let mut f_missiles = Vec::with_capacity(n_missile_count);
        for _ in 0..n_missile_count { f_missiles.push(SpellMissileInfo::decode(r)?); }
        let f_phase = r.read_bits(8)? as u8;
        Ok(Self { casting_id: f_casting_id, unknown_4: f_unknown_4, position: f_position, targets: f_targets, positions_a: f_positions_a, positions_b: f_positions_b, missiles: f_missiles, phase: f_phase })
    }
}

impl Message for SpellGo {
    const OPCODE: u16 = 0x07F4;
    const NAME: &'static str = "SpellGo";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07F5 SpellEffectRemoved (S2C).
///
/// Spec: `spec/protocol/0x07F5-SpellEffectRemoved.md` (status verified).
///
/// Client functions: read `FUN_140080bf0`; handler `world dispatcher case 0x1403ee277 (inline)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellEffectRemoved {
    /// the cast
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// selects the target node (node+0x40)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// selects the effect (effect+0x64, the `effect_instance_id` of [SpellEffectInfo](_STRUCTS.md#spelleffectinfo)); the handler calls its vtable +0x10
    /// Wire: 32 bits.
    pub effect_instance_id: u32,
}

impl Wire for SpellEffectRemoved {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        w.put(self.effect_instance_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_effect_instance_id = r.read_bits(32)? as u32;
        Ok(Self { casting_id: f_casting_id, target_unit_id: f_target_unit_id, effect_instance_id: f_effect_instance_id })
    }
}

impl Message for SpellEffectRemoved {
    const OPCODE: u16 = 0x07F5;
    const NAME: &'static str = "SpellEffectRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07F6 SpellReflectedDamage (S2C).
///
/// Spec: `spec/protocol/0x07F6-SpellReflectedDamage.md` (status derived).
///
/// Client functions: read `FUN_140095910`; handler `FUN_1405a5800 (world dispatcher case 0x1403ee268) -> FUN_14053f3f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellReflectedDamage {
    /// the cast; unknown ids are ignored
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// `Spell4Effects.tbl` row; copied into the floater record only
    /// Wire: 19 bits.
    pub spell4_effect_id: u32,
    /// the unit that takes the damage (floater record +0, log header target)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// the unit credited (floater record +4, log header caster)
    /// Wire: 32 bits.
    pub caster_unit_id: u32,
    /// see [DamageDescription](_STRUCTS.md#damagedescription)
    pub damage: DamageDescription,
}

impl Wire for SpellReflectedDamage {
    const MIN_BITS: usize = 32 + 19 + 32 + 32 + <DamageDescription as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.write_uint(self.spell4_effect_id as u64, 19, "SpellReflectedDamage.spell4_effect_id")?;
        w.put(self.target_unit_id as u64, 32);
        w.put(self.caster_unit_id as u64, 32);
        self.damage.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_spell4_effect_id = r.read_bits(19)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_caster_unit_id = r.read_bits(32)? as u32;
        let f_damage = DamageDescription::decode(r)?;
        Ok(Self { casting_id: f_casting_id, spell4_effect_id: f_spell4_effect_id, target_unit_id: f_target_unit_id, caster_unit_id: f_caster_unit_id, damage: f_damage })
    }
}

impl Message for SpellReflectedDamage {
    const OPCODE: u16 = 0x07F6;
    const NAME: &'static str = "SpellReflectedDamage";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07F7 PlayerEffectRemoved (S2C).
///
/// Spec: `spec/protocol/0x07F7-PlayerEffectRemoved.md` (status verified).
///
/// Client functions: read `FUN_140080bf0`; handler `world dispatcher case 0x1403ee48c: FUN_14046a300(player, a, b, c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerEffectRemoved {
    /// matched against effect vtable +0x30 when non-zero
    /// Wire: 32 bits.
    pub spell4_effect_id: u32,
    /// matched against the effect's cast (effect+0x50 -> +0x5c) when non-zero
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// matched against effect+0x64 when non-zero
    /// Wire: 32 bits.
    pub effect_instance_id: u32,
}

impl Wire for PlayerEffectRemoved {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.spell4_effect_id as u64, 32);
        w.put(self.casting_id as u64, 32);
        w.put(self.effect_instance_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_effect_id = r.read_bits(32)? as u32;
        let f_casting_id = r.read_bits(32)? as u32;
        let f_effect_instance_id = r.read_bits(32)? as u32;
        Ok(Self { spell4_effect_id: f_spell4_effect_id, casting_id: f_casting_id, effect_instance_id: f_effect_instance_id })
    }
}

impl Message for PlayerEffectRemoved {
    const OPCODE: u16 = 0x07F7;
    const NAME: &'static str = "PlayerEffectRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07F8 SpellEffectDamageList (S2C).
///
/// Spec: `spec/protocol/0x07F8-SpellEffectDamageList.md` (status derived).
///
/// Client functions: read `FUN_140095810`; handler `FUN_14053f340 (world dispatcher case 0x1403ee233)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellEffectDamageList {
    /// the cast
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// matched against the effect objects of the target node (effect vtable +0x30)
    /// Wire: 19 bits.
    pub spell4_effect_id: u32,
    /// selects the cast's target node (node+0x40)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// see [DamageDescription](_STRUCTS.md#damagedescription)
    pub damages: Vec<DamageDescription>,
}

impl Wire for SpellEffectDamageList {
    const MIN_BITS: usize = 32 + 19 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.write_uint(self.spell4_effect_id as u64, 19, "SpellEffectDamageList.spell4_effect_id")?;
        w.put(self.target_unit_id as u64, 32);
        let n_damage_count = self.damages.len();
        w.write_count(n_damage_count, 8, "SpellEffectDamageList.damage_count")?;
        for e in self.damages.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_spell4_effect_id = r.read_bits(19)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let n_damage_count = r.read_count(8, <DamageDescription as Wire>::MIN_BITS, "SpellEffectDamageList.damage_count")?;
        let mut f_damages = Vec::with_capacity(n_damage_count);
        for _ in 0..n_damage_count { f_damages.push(DamageDescription::decode(r)?); }
        Ok(Self { casting_id: f_casting_id, spell4_effect_id: f_spell4_effect_id, target_unit_id: f_target_unit_id, damages: f_damages })
    }
}

impl Message for SpellEffectDamageList {
    const OPCODE: u16 = 0x07F8;
    const NAME: &'static str = "SpellEffectDamageList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07F9 SpellFinishWithReason (S2C).
///
/// Spec: `spec/protocol/0x07F9-SpellFinishWithReason.md` (status derived).
///
/// Client functions: read `FUN_140095020`; handler `FUN_1405a5550 (world dispatcher case 0x1403ee181)`; uses `FUN_14053e1b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellFinishWithReason {
    /// the cast; unknown ids are ignored
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// row id of the client table `Spell4CastResult.tbl` (ID, enumName, combatMessageTypeEnum, localizedTextIdDisplayText, soundEventId; the client accepts ids below 0x14C). 0 `Ok`, 6 `SpellCancelled`, 8 `SpellRemoved`, 9 `SpellCountered`, 11 `SpellInterrupted`, 13 `SpellAlreadyCasting`, 14 `SpellGlobalCooldown`, 15 `SpellCooldown`, 34 `CasterMovement`, 317 `Queued`, ...
    /// Wire: 9 bits.
    pub reason: u16,
    /// third argument of FUN_14053e1b0: for charge-release spells (cast method 6) the threshold bookkeeping is only cleared when this is non-zero and not the caster. Candidate: the unit that caused the end (the interrupter)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// passed to FUN_14053ff40 (visual teardown mode); not derived further
    pub unknown_c: bool,
}

impl Wire for SpellFinishWithReason {
    const MIN_BITS: usize = 32 + 9 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.write_uint(self.reason as u64, 9, "SpellFinishWithReason.reason")?;
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.unknown_c);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_reason = r.read_bits(9)? as u16;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unknown_c = r.read_bool()?;
        Ok(Self { casting_id: f_casting_id, reason: f_reason, unit_id: f_unit_id, unknown_c: f_unknown_c })
    }
}

impl Message for SpellFinishWithReason {
    const OPCODE: u16 = 0x07F9;
    const NAME: &'static str = "SpellFinishWithReason";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07FA SpellFailed (S2C).
///
/// Spec: `spec/protocol/0x07FA-SpellFailed.md` (status derived).
///
/// Client functions: read `FUN_1400950a0`; handler `FUN_1405a56b0 (world dispatcher case 0x1403ee193)`; uses `FUN_14053df40`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellFailed {
    /// the cast; unknown ids are ignored
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// row id of the client table `Spell4CastResult.tbl` (ID, enumName, combatMessageTypeEnum, localizedTextIdDisplayText, soundEventId; the client accepts ids below 0x14C). 0 `Ok`, 6 `SpellCancelled`, 8 `SpellRemoved`, 9 `SpellCountered`, 11 `SpellInterrupted`, 13 `SpellAlreadyCasting`, 14 `SpellGlobalCooldown`, 15 `SpellCooldown`, 34 `CasterMovement`, 317 `Queued`, ...
    /// Wire: 9 bits.
    pub reason: u16,
    /// read but not used by the handler
    /// Wire: 32 bits.
    pub unknown_8: u32,
}

impl Wire for SpellFailed {
    const MIN_BITS: usize = 32 + 9 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.write_uint(self.reason as u64, 9, "SpellFailed.reason")?;
        w.put(self.unknown_8 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_reason = r.read_bits(9)? as u16;
        let f_unknown_8 = r.read_bits(32)? as u32;
        Ok(Self { casting_id: f_casting_id, reason: f_reason, unknown_8: f_unknown_8 })
    }
}

impl Message for SpellFailed {
    const OPCODE: u16 = 0x07FA;
    const NAME: &'static str = "SpellFailed";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07FB SpellTargetResults (S2C).
///
/// Spec: `spec/protocol/0x07FB-SpellTargetResults.md` (status derived).
///
/// Client functions: read `FUN_1400956e0`; handler `FUN_14053f090 (world dispatcher case 0x1403ee1fe)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetResults {
    /// the cast; unknown ids are ignored
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// see [SpellTargetResult](_STRUCTS.md#spelltargetresult)
    pub entries: Vec<SpellTargetResult>,
}

impl Wire for SpellTargetResults {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        let n_entry_count = self.entries.len();
        w.write_count(n_entry_count, 32, "SpellTargetResults.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let n_entry_count = r.read_count(32, <SpellTargetResult as Wire>::MIN_BITS, "SpellTargetResults.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(SpellTargetResult::decode(r)?); }
        Ok(Self { casting_id: f_casting_id, entries: f_entries })
    }
}

impl Message for SpellTargetResults {
    const OPCODE: u16 = 0x07FB;
    const NAME: &'static str = "SpellTargetResults";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07FC SpellCastResult (S2C).
///
/// Spec: `spec/protocol/0x07FC-SpellCastResult.md` (status verified).
///
/// Client functions: read `FUN_140094fb0`; handler `FUN_1405a5010 (world dispatcher case 0x1403ee1a5)`; uses `FUN_1403a12a0 (fires `SpellCastFailed`), FUN_14046aa00 (drops the predicted global cooldown)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellCastResult {
    /// the number from the client's cast request; selects the pending cast (cast+0x60)
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// the spell that failed. Used to find the spell object for the message; when 0 nothing is shown
    /// Wire: 18 bits.
    pub spell4_id: u32,
    /// row id of the client table `Spell4CastResult.tbl` (ID, enumName, combatMessageTypeEnum, localizedTextIdDisplayText, soundEventId; the client accepts ids below 0x14C). 0 `Ok`, 6 `SpellCancelled`, 8 `SpellRemoved`, 9 `SpellCountered`, 11 `SpellInterrupted`, 13 `SpellAlreadyCasting`, 14 `SpellGlobalCooldown`, 15 `SpellCooldown`, 34 `CasterMovement`, 317 `Queued`, ...
    /// Wire: 9 bits.
    pub reason: u16,
}

impl Wire for SpellCastResult {
    const MIN_BITS: usize = 32 + 18 + 9;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.write_uint(self.spell4_id as u64, 18, "SpellCastResult.spell4_id")?;
        w.write_uint(self.reason as u64, 9, "SpellCastResult.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_spell4_id = r.read_bits(18)? as u32;
        let f_reason = r.read_bits(9)? as u16;
        Ok(Self { client_cast_id: f_client_cast_id, spell4_id: f_spell4_id, reason: f_reason })
    }
}

impl Message for SpellCastResult {
    const OPCODE: u16 = 0x07FC;
    const NAME: &'static str = "SpellCastResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07FD SpellStartOwn (S2C).
///
/// Spec: `spec/protocol/0x07FD-SpellStartOwn.md` (status derived).
///
/// Client functions: read `FUN_140094e10`; handler `FUN_1405a4e60 (world dispatcher case 0x1403ee16f)`; uses `FUN_14055de80 (bind the pending cast to the server id), FUN_14053d890, FUN_14053dd00, FUN_14046afc0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellStartOwn {
    /// the number the client sent in its cast request (cast+0x60). The handler searches the pending list for it; if none matches it logs an error and ignores the message
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// the server's id for the cast (stored at cast+0x5c; the cast moves from the pending list into the map keyed by this id). This is the value [0x0801](0x0801-CancelCast.md) sends back
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// primary target as the server resolved it (overwrites cast+0x158)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// cast+0x160
    pub position: Vector3,
    /// cast+0x170; candidate: facing of the cast (see 0x07FF)
    pub yaw: f32,
    /// see [SpellPositionA](_STRUCTS.md#spellpositiona): one placement record per unit
    pub positions_a: Vec<SpellPositionA>,
    /// see [SpellPositionB](_STRUCTS.md#spellpositionb): placement records with a 16-bit key
    pub positions_b: Vec<SpellPositionB>,
}

impl Wire for SpellStartOwn {
    const MIN_BITS: usize = 32 + 32 + 32 + <Vector3 as Wire>::MIN_BITS + 32 + 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        w.put(self.casting_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        self.position.encode(w)?;
        w.write_f32(self.yaw);
        let n_position_a_count = self.positions_a.len();
        w.write_count(n_position_a_count, 8, "SpellStartOwn.position_a_count")?;
        for e in self.positions_a.iter() {
            (*e).encode(w)?;
        }
        let n_position_b_count = self.positions_b.len();
        w.write_count(n_position_b_count, 8, "SpellStartOwn.position_b_count")?;
        for e in self.positions_b.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_casting_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_position = Vector3::decode(r)?;
        let f_yaw = r.read_f32()?;
        let n_position_a_count = r.read_count(8, <SpellPositionA as Wire>::MIN_BITS, "SpellStartOwn.position_a_count")?;
        let mut f_positions_a = Vec::with_capacity(n_position_a_count);
        for _ in 0..n_position_a_count { f_positions_a.push(SpellPositionA::decode(r)?); }
        let n_position_b_count = r.read_count(8, <SpellPositionB as Wire>::MIN_BITS, "SpellStartOwn.position_b_count")?;
        let mut f_positions_b = Vec::with_capacity(n_position_b_count);
        for _ in 0..n_position_b_count { f_positions_b.push(SpellPositionB::decode(r)?); }
        Ok(Self { client_cast_id: f_client_cast_id, casting_id: f_casting_id, target_unit_id: f_target_unit_id, position: f_position, yaw: f_yaw, positions_a: f_positions_a, positions_b: f_positions_b })
    }
}

impl Message for SpellStartOwn {
    const OPCODE: u16 = 0x07FD;
    const NAME: &'static str = "SpellStartOwn";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07FE SpellFinish (S2C).
///
/// Spec: `spec/protocol/0x07FE-SpellFinish.md` (status verified).
///
/// Client functions: read `FUN_14007ab50 (one 32-bit read)`; handler `world dispatcher case 0x1403ee438: FUN_14053e1b0(cast, 8, 0, 0), then FUN_140561ad0(mgr, cast)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellFinish {
    /// the cast to remove; unknown ids are ignored
    /// Wire: 32 bits.
    pub casting_id: u32,
}

impl Wire for SpellFinish {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        Ok(Self { casting_id: f_casting_id })
    }
}

impl Message for SpellFinish {
    const OPCODE: u16 = 0x07FE;
    const NAME: &'static str = "SpellFinish";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07FF SpellStart (S2C).
///
/// Spec: `spec/protocol/0x07FF-SpellStart.md` (status derived).
///
/// Client functions: read `FUN_140095110`; handler `FUN_1405a51a0 (world dispatcher case 0x1403ee1b7)`; uses `FUN_140561780 (create the cast object), FUN_14053d1f0 (fill it), FUN_14053d890 (position lists), FUN_14053dd00 (start), FUN_14046afc0 (global cooldown)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellStart {
    /// the server's id for this cast (cast+0x5c). Every later message about the cast names it, and the client's [0x0801](0x0801-CancelCast.md) sends it back
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// `Spell4.tbl` row of the spell being cast (cast params +0; cast+0x130 holds the id of the spell object that results)
    /// Wire: 18 bits.
    pub spell4_id: u32,
    /// cast params +4 (cast+0x6c). When non-zero the global cooldown and cooldown bookkeeping use this spell instead of `spell4_id` (FUN_14046afc0, cast methods 2 and 7); 0 = same spell. Name inferred from that use
    /// Wire: 18 bits.
    pub root_spell4_id: u32,
    /// cast params +8 (cast+0x70). When non-zero it is the spell the threshold / phase bookkeeping and the finish path look up instead of `spell4_id` (FUN_14053e1b0, FUN_14053e5a0); 0 = none. Name inferred from that use
    /// Wire: 18 bits.
    pub parent_spell4_id: u32,
    /// the casting unit (cast+0x154). The cast is linked into that unit's cast list (unit+0x15c0)
    /// Wire: 32 bits.
    pub caster_unit_id: u32,
    /// cast params +0x20 (cast+0x88); no reader found
    /// Wire: 16 bits.
    pub unknown_14: u16,
    /// primary target (cast+0x158); 0 = none
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// cast+0x160: where the spell is cast (x, y, z as f32)
    pub position: Vector3,
    /// cast+0x170: stored next to the position; candidate: facing of the cast in radians (not confirmed from a consumer)
    pub yaw: f32,
    /// see [SpellPositionA](_STRUCTS.md#spellpositiona): one placement record per unit
    pub positions_a: Vec<SpellPositionA>,
    /// see [SpellPositionB](_STRUCTS.md#spellpositionb): placement records with a 16-bit key
    pub positions_b: Vec<SpellPositionB>,
    /// cast params +0x58 (cast+0xc0); read by the miss floater code FUN_140542a30 only
    pub unknown_48: bool,
    /// cast params +0x54 (cast+0xbc). When set and the target unit has its own spell data (unit+0x18), the cast time and the cast-bar name are taken from the target (FUN_14053d1f0: FUN_14054e340), and a non-zero cast time shows the cast bar (FUN_14053dd00). Used for casts whose bar is defined by the thing being used
    pub use_target_cast_info: bool,
}

impl Wire for SpellStart {
    const MIN_BITS: usize = 32 + 18 + 18 + 18 + 32 + 16 + 32 + <Vector3 as Wire>::MIN_BITS + 32 + 8 + 8 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.write_uint(self.spell4_id as u64, 18, "SpellStart.spell4_id")?;
        w.write_uint(self.root_spell4_id as u64, 18, "SpellStart.root_spell4_id")?;
        w.write_uint(self.parent_spell4_id as u64, 18, "SpellStart.parent_spell4_id")?;
        w.put(self.caster_unit_id as u64, 32);
        w.put(self.unknown_14 as u64, 16);
        w.put(self.target_unit_id as u64, 32);
        self.position.encode(w)?;
        w.write_f32(self.yaw);
        let n_position_a_count = self.positions_a.len();
        w.write_count(n_position_a_count, 8, "SpellStart.position_a_count")?;
        for e in self.positions_a.iter() {
            (*e).encode(w)?;
        }
        let n_position_b_count = self.positions_b.len();
        w.write_count(n_position_b_count, 8, "SpellStart.position_b_count")?;
        for e in self.positions_b.iter() {
            (*e).encode(w)?;
        }
        w.write_bool(self.unknown_48);
        w.write_bool(self.use_target_cast_info);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_spell4_id = r.read_bits(18)? as u32;
        let f_root_spell4_id = r.read_bits(18)? as u32;
        let f_parent_spell4_id = r.read_bits(18)? as u32;
        let f_caster_unit_id = r.read_bits(32)? as u32;
        let f_unknown_14 = r.read_bits(16)? as u16;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_position = Vector3::decode(r)?;
        let f_yaw = r.read_f32()?;
        let n_position_a_count = r.read_count(8, <SpellPositionA as Wire>::MIN_BITS, "SpellStart.position_a_count")?;
        let mut f_positions_a = Vec::with_capacity(n_position_a_count);
        for _ in 0..n_position_a_count { f_positions_a.push(SpellPositionA::decode(r)?); }
        let n_position_b_count = r.read_count(8, <SpellPositionB as Wire>::MIN_BITS, "SpellStart.position_b_count")?;
        let mut f_positions_b = Vec::with_capacity(n_position_b_count);
        for _ in 0..n_position_b_count { f_positions_b.push(SpellPositionB::decode(r)?); }
        let f_unknown_48 = r.read_bool()?;
        let f_use_target_cast_info = r.read_bool()?;
        Ok(Self { casting_id: f_casting_id, spell4_id: f_spell4_id, root_spell4_id: f_root_spell4_id, parent_spell4_id: f_parent_spell4_id, caster_unit_id: f_caster_unit_id, unknown_14: f_unknown_14, target_unit_id: f_target_unit_id, position: f_position, yaw: f_yaw, positions_a: f_positions_a, positions_b: f_positions_b, unknown_48: f_unknown_48, use_target_cast_info: f_use_target_cast_info })
    }
}

impl Message for SpellStart {
    const OPCODE: u16 = 0x07FF;
    const NAME: &'static str = "SpellStart";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0801 CancelCast (C2S).
///
/// Spec: `spec/protocol/0x0801-CancelCast.md` (status derived).
///
/// Client functions: write `FUN_1400941a0`; size `FUN_140094190`; sender `FUN_14039cce0 (flag 1: FUN_1403981c0, FUN_14045e740, FUN_14055afc0, FUN_1404d8a90, FUN_1404d9f20, FUN_1405c0b80), FUN_14039cc30 (flag 0: FUN_1403be120, FUN_1403bef30)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CancelCast {
    /// cast object +0x5c, copied from cast params +0x18: the id of the running cast as the server announced it (the S2C message that carries it was not derived in this batch)
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// a cast result code (< 0x14C; the client shows the text of that row through FUN_140237240). FUN_1403981c0 uses 6
    /// Wire: 9 bits.
    pub reason: u16,
    /// 1 from FUN_14039cce0, 0 from FUN_14039cc30 (whose callers are the charge/threshold code that fires `StartSpellThreshold`); not derived further
    pub unknown_8: bool,
}

impl Wire for CancelCast {
    const MIN_BITS: usize = 32 + 9 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.write_uint(self.reason as u64, 9, "CancelCast.reason")?;
        w.write_bool(self.unknown_8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_reason = r.read_bits(9)? as u16;
        let f_unknown_8 = r.read_bool()?;
        Ok(Self { casting_id: f_casting_id, reason: f_reason, unknown_8: f_unknown_8 })
    }
}

impl Message for CancelCast {
    const OPCODE: u16 = 0x0801;
    const NAME: &'static str = "CancelCast";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0802 CancelBuff (C2S).
///
/// Spec: `spec/protocol/0x0802-CancelBuff.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; size `FUN_14007d000`; sender `FUN_14039cda0 (sole caller: FUN_1405ba010 BuffWindow right-click)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CancelBuff {
    /// active server cast ID (*(u32 *)(cast + 0x5c)) of the right-clicked CBuff's last casting_id entry
    /// Wire: 32 bits.
    pub casting_id: u32,
}

impl Wire for CancelBuff {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        Ok(Self { casting_id: f_casting_id })
    }
}

impl Message for CancelBuff {
    const OPCODE: u16 = 0x0802;
    const NAME: &'static str = "CancelBuff";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0804 SpellCooldown (S2C).
///
/// Spec: `spec/protocol/0x0804-SpellCooldown.md` (status verified).
///
/// Client functions: read `FUN_140095660`; handler `world dispatcher case 0x1403ee4e6: FUN_14046a3d0(player, type, spell4_id, id, duration_ms)`; readers of the state `Lua `Spell:GetCooldownRemaining` FUN_1405ea720, `Spell:GetCooldownTime` FUN_1405ea630`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellCooldown {
    /// 0 = global cooldown, 1 = one spell, 2 = a cooldown group (`SpellCoolDown.tbl` id shared by several spells). Values 3..7 are stored like any other but nothing reads them
    /// Wire: 3 bits.
    pub r#type: u8,
    /// the spell the entry is shown for (entry+8). For type 0 the client passes 0
    /// Wire: 18 bits.
    pub spell4_id: u32,
    /// entry+0xc: for type 1 the spell's `Spell4` id again, for type 2 the `SpellCoolDown.tbl` id (one of the spell's `spellCoolDownId00..02`), for type 0 the global-cooldown row id (the match ignores it for type 0)
    /// Wire: 32 bits.
    pub cooldown_id: u32,
    /// time left in milliseconds. 0 removes the matching entry
    /// Wire: 32 bits.
    pub duration_ms: u32,
}

impl Wire for SpellCooldown {
    const MIN_BITS: usize = 3 + 18 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.r#type as u64, 3, "SpellCooldown.type")?;
        w.write_uint(self.spell4_id as u64, 18, "SpellCooldown.spell4_id")?;
        w.put(self.cooldown_id as u64, 32);
        w.put(self.duration_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_type = r.read_bits(3)? as u8;
        let f_spell4_id = r.read_bits(18)? as u32;
        let f_cooldown_id = r.read_bits(32)? as u32;
        let f_duration_ms = r.read_bits(32)? as u32;
        Ok(Self { r#type: f_type, spell4_id: f_spell4_id, cooldown_id: f_cooldown_id, duration_ms: f_duration_ms })
    }
}

impl Message for SpellCooldown {
    const OPCODE: u16 = 0x0804;
    const NAME: &'static str = "SpellCooldown";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x080E SpellCooldownsCleared (S2C).
///
/// Spec: `spec/protocol/0x080E-SpellCooldownsCleared.md` (status derived).
///
/// Client functions: read `FUN_1400807f0 (one 1-bit read)`; handler `world dispatcher case 0x1403ee4c9: FUN_14046b440(player); world+0x7180 = flag`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellCooldownsCleared {
    /// stored at world+0x7180 as a 32-bit value; its readers were not traced
    pub unknown_0: bool,
}

impl Wire for SpellCooldownsCleared {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.unknown_0);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bool()?;
        Ok(Self { unknown_0: f_unknown_0 })
    }
}

impl Message for SpellCooldownsCleared {
    const OPCODE: u16 = 0x080E;
    const NAME: &'static str = "SpellCooldownsCleared";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x080F SpellTargetDurationReset (S2C).
///
/// Spec: `spec/protocol/0x080F-SpellTargetDurationReset.md` (status derived).
///
/// Client functions: read `FUN_140095da0`; handler `FUN_1405a5a10 (world dispatcher case 0x1403ee33a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetDurationReset {
    /// see [SpellTargetValue](_STRUCTS.md#spelltargetvalue); `value` unused here
    pub entries: Vec<SpellTargetValue>,
}

impl Wire for SpellTargetDurationReset {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_entry_count = self.entries.len();
        w.write_count(n_entry_count, 32, "SpellTargetDurationReset.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_entry_count = r.read_count(32, <SpellTargetValue as Wire>::MIN_BITS, "SpellTargetDurationReset.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(SpellTargetValue::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for SpellTargetDurationReset {
    const OPCODE: u16 = 0x080F;
    const NAME: &'static str = "SpellTargetDurationReset";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0810 SpellTargetStacks (S2C).
///
/// Spec: `spec/protocol/0x0810-SpellTargetStacks.md` (status verified).
///
/// Client functions: read `FUN_140095da0`; handler `FUN_1405a5980 (world dispatcher case 0x1403ee32b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetStacks {
    /// see [SpellTargetValue](_STRUCTS.md#spelltargetvalue); `value` = the new stack count
    pub entries: Vec<SpellTargetValue>,
}

impl Wire for SpellTargetStacks {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_entry_count = self.entries.len();
        w.write_count(n_entry_count, 32, "SpellTargetStacks.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_entry_count = r.read_count(32, <SpellTargetValue as Wire>::MIN_BITS, "SpellTargetStacks.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(SpellTargetValue::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for SpellTargetStacks {
    const OPCODE: u16 = 0x0810;
    const NAME: &'static str = "SpellTargetStacks";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0811 SpellTargetsRemoved (S2C).
///
/// Spec: `spec/protocol/0x0811-SpellTargetsRemoved.md` (status verified).
///
/// Client functions: read `FUN_14007a550`; handler `FUN_1405a5aa0 (world dispatcher case 0x1403ee3a0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetsRemoved {
    /// the cast; unknown ids are ignored
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// units to remove (read as one raw block of 4 x count bytes)
    pub unit_ids: Vec<u32>,
}

impl Wire for SpellTargetsRemoved {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        let n_unit_count = self.unit_ids.len();
        w.write_count(n_unit_count, 32, "SpellTargetsRemoved.unit_count")?;
        for e in self.unit_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let n_unit_count = r.read_count(32, 32, "SpellTargetsRemoved.unit_count")?;
        let mut f_unit_ids = Vec::with_capacity(n_unit_count);
        for _ in 0..n_unit_count { f_unit_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { casting_id: f_casting_id, unit_ids: f_unit_ids })
    }
}

impl Message for SpellTargetsRemoved {
    const OPCODE: u16 = 0x0811;
    const NAME: &'static str = "SpellTargetsRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0812 SpellEffectDuration (S2C).
///
/// Spec: `spec/protocol/0x0812-SpellEffectDuration.md` (status verified).
///
/// Client functions: read `FUN_14007fef0`; handler `FUN_14053f620 (world dispatcher case 0x1403ee2f6)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellEffectDuration {
    /// the cast
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// the effect (effect+0x64)
    /// Wire: 32 bits.
    pub effect_instance_id: u32,
    /// new duration from now (effect+0xbc)
    /// Wire: 32 bits.
    pub duration_ms: u32,
    /// the target node (node+0x40)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for SpellEffectDuration {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.put(self.effect_instance_id as u64, 32);
        w.put(self.duration_ms as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_effect_instance_id = r.read_bits(32)? as u32;
        let f_duration_ms = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { casting_id: f_casting_id, effect_instance_id: f_effect_instance_id, duration_ms: f_duration_ms, target_unit_id: f_target_unit_id })
    }
}

impl Message for SpellEffectDuration {
    const OPCODE: u16 = 0x0812;
    const NAME: &'static str = "SpellEffectDuration";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0813 SpellTargetStackRemoved (S2C).
///
/// Spec: `spec/protocol/0x0813-SpellTargetStackRemoved.md` (status verified).
///
/// Client functions: read `FUN_14007a040`; handler `world dispatcher case 0x1403ee349: FUN_140717df0(node, node+0x50 - 1)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetStackRemoved {
    /// the cast
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// the target node
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for SpellTargetStackRemoved {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { casting_id: f_casting_id, target_unit_id: f_target_unit_id })
    }
}

impl Message for SpellTargetStackRemoved {
    const OPCODE: u16 = 0x0813;
    const NAME: &'static str = "SpellTargetStackRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0814 SpellThresholdClear (S2C).
///
/// Spec: `spec/protocol/0x0814-SpellThresholdClear.md` (status derived).
///
/// Client functions: read `FUN_140096000`; handler `FUN_1403bee40 (world dispatcher case 0x1403ef384) -> FUN_1403bf4e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellThresholdClear {
    /// the threshold spell; 0 is ignored
    /// Wire: 18 bits.
    pub spell4_id: u32,
    /// third argument of FUN_1403bf4e0; not derived
    pub unknown_4: bool,
}

impl Wire for SpellThresholdClear {
    const MIN_BITS: usize = 18 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_id as u64, 18, "SpellThresholdClear.spell4_id")?;
        w.write_bool(self.unknown_4);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_id = r.read_bits(18)? as u32;
        let f_unknown_4 = r.read_bool()?;
        Ok(Self { spell4_id: f_spell4_id, unknown_4: f_unknown_4 })
    }
}

impl Message for SpellThresholdClear {
    const OPCODE: u16 = 0x0814;
    const NAME: &'static str = "SpellThresholdClear";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0815 SpellThresholdCancel (S2C).
///
/// Spec: `spec/protocol/0x0815-SpellThresholdCancel.md` (status verified).
///
/// Client functions: read `FUN_140080d30 (one 18-bit read)`; handler `FUN_1403bed60 (world dispatcher case 0x1403ef372) -> FUN_1403bef30(world, id, 0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellThresholdCancel {
    /// the threshold spell; 0 is ignored
    /// Wire: 18 bits.
    pub spell4_id: u32,
}

impl Wire for SpellThresholdCancel {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_id as u64, 18, "SpellThresholdCancel.spell4_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_id = r.read_bits(18)? as u32;
        Ok(Self { spell4_id: f_spell4_id })
    }
}

impl Message for SpellThresholdCancel {
    const OPCODE: u16 = 0x0815;
    const NAME: &'static str = "SpellThresholdCancel";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0816 SpellThresholdStart (S2C).
///
/// Spec: `spec/protocol/0x0816-SpellThresholdStart.md` (status derived).
///
/// Client functions: read `FUN_140095f30`; handler `FUN_1403be940 (world dispatcher case 0x1403ef34e) -> FUN_1403be620`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellThresholdStart {
    /// the threshold spell (map key); 0 is ignored
    /// Wire: 18 bits.
    pub spell4_id: u32,
    /// second argument of FUN_1403be620; candidate: the root spell
    /// Wire: 18 bits.
    pub unknown_4: u32,
    /// third argument; candidate: the spell of the first threshold
    /// Wire: 18 bits.
    pub unknown_8: u32,
    /// fourth argument; candidate: a time in ms
    /// Wire: 32 bits.
    pub unknown_c: u32,
}

impl Wire for SpellThresholdStart {
    const MIN_BITS: usize = 18 + 18 + 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_id as u64, 18, "SpellThresholdStart.spell4_id")?;
        w.write_uint(self.unknown_4 as u64, 18, "SpellThresholdStart.unknown_4")?;
        w.write_uint(self.unknown_8 as u64, 18, "SpellThresholdStart.unknown_8")?;
        w.put(self.unknown_c as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_id = r.read_bits(18)? as u32;
        let f_unknown_4 = r.read_bits(18)? as u32;
        let f_unknown_8 = r.read_bits(18)? as u32;
        let f_unknown_c = r.read_bits(32)? as u32;
        Ok(Self { spell4_id: f_spell4_id, unknown_4: f_unknown_4, unknown_8: f_unknown_8, unknown_c: f_unknown_c })
    }
}

impl Message for SpellThresholdStart {
    const OPCODE: u16 = 0x0816;
    const NAME: &'static str = "SpellThresholdStart";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0817 SpellThresholdUpdate (S2C).
///
/// Spec: `spec/protocol/0x0817-SpellThresholdUpdate.md` (status verified).
///
/// Client functions: read `FUN_140095fb0`; handler `FUN_1403bea90 (world dispatcher case 0x1403ef360)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellThresholdUpdate {
    /// the threshold spell; 0 is ignored
    /// Wire: 18 bits.
    pub spell4_id: u32,
    /// 0-based index of the threshold reached (stored signed)
    /// Wire: 8 bits.
    pub threshold_index: u8,
}

impl Wire for SpellThresholdUpdate {
    const MIN_BITS: usize = 18 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_id as u64, 18, "SpellThresholdUpdate.spell4_id")?;
        w.put(self.threshold_index as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_id = r.read_bits(18)? as u32;
        let f_threshold_index = r.read_bits(8)? as u8;
        Ok(Self { spell4_id: f_spell4_id, threshold_index: f_threshold_index })
    }
}

impl Message for SpellThresholdUpdate {
    const OPCODE: u16 = 0x0817;
    const NAME: &'static str = "SpellThresholdUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0818 SpellTargetAdded (S2C).
///
/// Spec: `spec/protocol/0x0818-SpellTargetAdded.md` (status derived).
///
/// Client functions: read `FUN_140095e60`; handler `FUN_14053f710 (world dispatcher case 0x1403ee403)`; uses `FUN_14053d680, FUN_140717990, FUN_140543630 (impact visuals)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetAdded {
    /// the cast; unknown ids are ignored
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// see [SpellTargetInfo](_STRUCTS.md#spelltargetinfo)
    pub target: SpellTargetInfo,
}

impl Wire for SpellTargetAdded {
    const MIN_BITS: usize = 32 + <SpellTargetInfo as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        self.target.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_target = SpellTargetInfo::decode(r)?;
        Ok(Self { casting_id: f_casting_id, target: f_target })
    }
}

impl Message for SpellTargetAdded {
    const OPCODE: u16 = 0x0818;
    const NAME: &'static str = "SpellTargetAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0819 SpellTargetEffectsExpired (S2C).
///
/// Spec: `spec/protocol/0x0819-SpellTargetEffectsExpired.md` (status verified).
///
/// Client functions: read `FUN_14007a040`; handler `world dispatcher case 0x1403ee3af: FUN_140718af0(node)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellTargetEffectsExpired {
    /// the target node
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// the cast
    /// Wire: 32 bits.
    pub casting_id: u32,
}

impl Wire for SpellTargetEffectsExpired {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.target_unit_id as u64, 32);
        w.put(self.casting_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_casting_id = r.read_bits(32)? as u32;
        Ok(Self { target_unit_id: f_target_unit_id, casting_id: f_casting_id })
    }
}

impl Message for SpellTargetEffectsExpired {
    const OPCODE: u16 = 0x0819;
    const NAME: &'static str = "SpellTargetEffectsExpired";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0828 StorefrontGiftOffer (C2S).
///
/// Spec: `spec/protocol/0x0828-StorefrontGiftOffer.md` (status derived).
///
/// Client functions: write `FUN_140080a20`; sender `FUN_1404507e0 -> FUN_140016010 (selector 11)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorefrontGiftOffer {
    pub purchase: StorePurchaseOfferCore,
    /// Wire: 32 bits.
    pub zero: u32,
    pub recipient: ItemCharacterIdentity,
    pub recipient_character_name: WString,
}

impl Wire for StorefrontGiftOffer {
    const MIN_BITS: usize = <StorePurchaseOfferCore as Wire>::MIN_BITS + 32 + <ItemCharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.purchase.encode(w)?;
        w.put(self.zero as u64, 32);
        self.recipient.encode(w)?;
        w.write_wstring(&self.recipient_character_name, "StorefrontGiftOffer.recipient_character_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_purchase = StorePurchaseOfferCore::decode(r)?;
        let f_zero = r.read_bits(32)? as u32;
        let f_recipient = ItemCharacterIdentity::decode(r)?;
        let f_recipient_character_name = r.read_wstring("StorefrontGiftOffer.recipient_character_name")?;
        Ok(Self { purchase: f_purchase, zero: f_zero, recipient: f_recipient, recipient_character_name: f_recipient_character_name })
    }
}

impl Message for StorefrontGiftOffer {
    const OPCODE: u16 = 0x0828;
    const NAME: &'static str = "StorefrontGiftOffer";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x082A StorefrontPurchaseOffer (C2S).
///
/// Spec: `spec/protocol/0x082A-StorefrontPurchaseOffer.md` (status derived).
///
/// Client functions: write `FUN_1400a17e0 (a thunk to FUN_1400acf80)`; sender `FUN_140450720 -> FUN_1400161d0 (selector 19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorefrontPurchaseOffer {
    pub purchase: StorePurchaseOfferCore,
}

impl Wire for StorefrontPurchaseOffer {
    const MIN_BITS: usize = <StorePurchaseOfferCore as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.purchase.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_purchase = StorePurchaseOfferCore::decode(r)?;
        Ok(Self { purchase: f_purchase })
    }
}

impl Message for StorefrontPurchaseOffer {
    const OPCODE: u16 = 0x082A;
    const NAME: &'static str = "StorefrontPurchaseOffer";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x082D StorefrontCatalogRequest (C2S).
///
/// Spec: `spec/protocol/0x082D-StorefrontCatalogRequest.md` (status derived).
///
/// Client functions: write `FUN_14007a610 (14 bits)`; sender `FUN_1404eae10 / FUN_14044db80 -> FUN_1400161d0 (selector 19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorefrontCatalogRequest {
    /// the client's language (FUN_14007a610 masks it to 14 bits); not read by the server
    /// Wire: 14 bits.
    pub language_id: u16,
}

impl Wire for StorefrontCatalogRequest {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.language_id as u64, 14, "StorefrontCatalogRequest.language_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_language_id = r.read_bits(14)? as u16;
        Ok(Self { language_id: f_language_id })
    }
}

impl Message for StorefrontCatalogRequest {
    const OPCODE: u16 = 0x082D;
    const NAME: &'static str = "StorefrontCatalogRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x082E StorefrontHistoryRequest (C2S).
///
/// Spec: `spec/protocol/0x082E-StorefrontHistoryRequest.md` (status derived).
///
/// Client functions: write `FUN_140001ba0 (0 bits)`; sender `FUN_1400161d0 (selector 19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorefrontHistoryRequest {
}

impl Wire for StorefrontHistoryRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for StorefrontHistoryRequest {
    const OPCODE: u16 = 0x082E;
    const NAME: &'static str = "StorefrontHistoryRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0830 ReportBug (C2S).
///
/// Spec: `spec/protocol/0x0830-ReportBug.md` (status derived).
///
/// Client functions: write `FUN_14007c990`; size `FUN_14007c940`; sender `FUN_140700340 (GameLib.ReportBug), through FUN_1403f4900 (0x038C selector 3)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReportBug {
    /// the bug category (GameLib.ReportBug argument 1)
    /// Wire: 16 bits.
    pub category_id: u16,
    /// the target's unit id (argument 2); 0 when nil
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// a quest id or subcategory (argument 3); 0 when nil
    /// Wire: 32 bits.
    pub context_id: u32,
    /// the player's text (argument 4); untrusted
    pub description: WString,
}

impl Wire for ReportBug {
    const MIN_BITS: usize = 16 + 32 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.category_id as u64, 16);
        w.put(self.target_unit_id as u64, 32);
        w.put(self.context_id as u64, 32);
        w.write_wstring(&self.description, "ReportBug.description")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_category_id = r.read_bits(16)? as u16;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_context_id = r.read_bits(32)? as u32;
        let f_description = r.read_wstring("ReportBug.description")?;
        Ok(Self { category_id: f_category_id, target_unit_id: f_target_unit_id, context_id: f_context_id, description: f_description })
    }
}

impl Message for ReportBug {
    const OPCODE: u16 = 0x0830;
    const NAME: &'static str = "ReportBug";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0831 SupportStuck (C2S).
///
/// Spec: `spec/protocol/0x0831-SupportStuck.md` (status verified).
///
/// Client functions: write `FUN_14007c7c0`; size `FUN_14007c7b0`; sender `FUN_14053bcc0 (GameLib.SupportStuck FUN_140700450: actions 1..3 only)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SupportStuck {
    /// GameLib.SupportStuckAction: 1 RecallBind (GameFormula 971, spell 49881), 2 RecallHouse (972, 49882), 3 RecallDeath (994, 52577); the sender casts the action's spell locally first
    /// Wire: 3 bits.
    pub action: u8,
    /// the client's pending cast (cast object +0x60) for the action's spell: the id the server's cast start must carry to bind the cast bar
    /// Wire: 32 bits.
    pub client_cast_id: u32,
}

impl Wire for SupportStuck {
    const MIN_BITS: usize = 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.action as u64, 3, "SupportStuck.action")?;
        w.put(self.client_cast_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_action = r.read_bits(3)? as u8;
        let f_client_cast_id = r.read_bits(32)? as u32;
        Ok(Self { action: f_action, client_cast_id: f_client_cast_id })
    }
}

impl Message for SupportStuck {
    const OPCODE: u16 = 0x0831;
    const NAME: &'static str = "SupportStuck";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0839 TakeAccountItem (C2S).
///
/// Spec: `spec/protocol/0x0839-TakeAccountItem.md` (status derived).
///
/// Client functions: write `FUN_14007d840 (64 bits)`; sender `FUN_140016010 (selector 11)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TakeAccountItem {
    /// Wire: 64 bits.
    pub guid: u64,
}

impl Wire for TakeAccountItem {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.guid as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guid = r.read_bits(64)? as u64;
        Ok(Self { guid: f_guid })
    }
}

impl Message for TakeAccountItem {
    const OPCODE: u16 = 0x0839;
    const NAME: &'static str = "TakeAccountItem";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x083A TaxiLanding (S2C).
///
/// Spec: `spec/protocol/0x083A-TaxiRideEffect.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1403da300: the local player attached to a kind-9 unit whose UnitVehicle row has soundEventIdLanding (+0x68) != 0 plays that sound event`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaxiLanding {
}

impl Wire for TaxiLanding {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for TaxiLanding {
    const OPCODE: u16 = 0x083A;
    const NAME: &'static str = "TaxiLanding";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0845 ServerTimeOfDay (S2C).
///
/// Spec: no file in `spec/protocol` yet; the layout below was read from the client functions listed. **PROVISIONAL**.
///
/// Client functions: read `FUN_140080bf0`; handler `FUN_1403ec6a0 (case 0x1403ec841)`; uses `FUN_1406f8540 (GetWorldTimeOfDay)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerTimeOfDay {
    /// seconds into the game day (0..86399)
    /// Wire: 32 bits.
    pub game_seconds: u32,
    /// stored at world +0x72d4, meaning unproven
    /// Wire: 32 bits.
    pub unknown_04: u32,
    /// real seconds per game day, divisor of 86400 in the client
    /// Wire: 32 bits.
    pub day_length_seconds: u32,
}

impl Wire for ServerTimeOfDay {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.game_seconds as u64, 32);
        w.put(self.unknown_04 as u64, 32);
        w.put(self.day_length_seconds as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_game_seconds = r.read_bits(32)? as u32;
        let f_unknown_04 = r.read_bits(32)? as u32;
        let f_day_length_seconds = r.read_bits(32)? as u32;
        Ok(Self { game_seconds: f_game_seconds, unknown_04: f_unknown_04, day_length_seconds: f_day_length_seconds })
    }
}

impl Message for ServerTimeOfDay {
    const OPCODE: u16 = 0x0845;
    const NAME: &'static str = "ServerTimeOfDay";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x084A CraftingAdditive (C2S).
///
/// Spec: `spec/protocol/0x084A-AddCraftingAdditive.md` (status verified).
///
/// Client functions: write `FUN_1400a5f20`; sender `FUN_14059b7c0 (CraftingLib.AddAdditive): the additive is paid for, not taken from the bag`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftingAdditive {
    /// Wire: 32 bits.
    pub station_unit_id: u32,
    /// Wire: 18 bits.
    pub additive_item_id: u32,
    /// 0 from the stock UI
    /// Wire: 18 bits.
    pub catalyst_item_id: u32,
}

impl Wire for CraftingAdditive {
    const MIN_BITS: usize = 32 + 18 + 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.station_unit_id as u64, 32);
        w.write_uint(self.additive_item_id as u64, 18, "CraftingAdditive.additive_item_id")?;
        w.write_uint(self.catalyst_item_id as u64, 18, "CraftingAdditive.catalyst_item_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_station_unit_id = r.read_bits(32)? as u32;
        let f_additive_item_id = r.read_bits(18)? as u32;
        let f_catalyst_item_id = r.read_bits(18)? as u32;
        Ok(Self { station_unit_id: f_station_unit_id, additive_item_id: f_additive_item_id, catalyst_item_id: f_catalyst_item_id })
    }
}

impl Message for CraftingAdditive {
    const OPCODE: u16 = 0x084A;
    const NAME: &'static str = "CraftingAdditive";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x084C ProfessionModifiers (S2C).
///
/// Spec: `spec/protocol/0x084C-TradeskillTalentRecords.md` (status derived).
///
/// Client functions: read `FUN_1400a3ba0`; handler `FUN_1405e57f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProfessionModifiers {
    /// every active bonus; the client resets all 66 slots first
    pub entries: Vec<TradeskillBonusEntry>,
}

impl Wire for ProfessionModifiers {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "ProfessionModifiers.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <TradeskillBonusEntry as Wire>::MIN_BITS, "ProfessionModifiers.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(TradeskillBonusEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for ProfessionModifiers {
    const OPCODE: u16 = 0x084C;
    const NAME: &'static str = "ProfessionModifiers";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x084D CraftingAbandon (C2S).
///
/// Spec: `spec/protocol/0x084D-CraftRequest084D.md` (status verified).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_14051ba60 (the resume prompt's Abandon button); the client does not clear its craft itself`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftingAbandon {
}

impl Wire for CraftingAbandon {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for CraftingAbandon {
    const OPCODE: u16 = 0x084D;
    const NAME: &'static str = "CraftingAbandon";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x084E TradeskillPickTalent (C2S).
///
/// Spec: `spec/protocol/0x084E-PickTradeskillTalent.md` (status verified).
///
/// Client functions: write `FUN_1400a5b50`; sender `FUN_14059a900 (CraftingLib.PickTradeskillTalent)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradeskillPickTalent {
    /// Wire: 32 bits.
    pub tradeskill_id: u32,
    /// Lua talent level - 1 (< 10)
    /// Wire: 32 bits.
    pub tier_index: u32,
    /// a TradeskillBonus id of that TradeskillTalentTier row
    /// Wire: 32 bits.
    pub talent_id: u32,
}

impl Wire for TradeskillPickTalent {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.tradeskill_id as u64, 32);
        w.put(self.tier_index as u64, 32);
        w.put(self.talent_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tradeskill_id = r.read_bits(32)? as u32;
        let f_tier_index = r.read_bits(32)? as u32;
        let f_talent_id = r.read_bits(32)? as u32;
        Ok(Self { tradeskill_id: f_tradeskill_id, tier_index: f_tier_index, talent_id: f_talent_id })
    }
}

impl Message for TradeskillPickTalent {
    const OPCODE: u16 = 0x084E;
    const NAME: &'static str = "TradeskillPickTalent";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x084F CraftingCompleteCircuit (C2S).
///
/// Spec: `spec/protocol/0x084F-CompleteCraftExtendedRequest.md` (status verified).
///
/// Client functions: write `FUN_1400a5d70`; sender `FUN_1405a1ee0 through FUN_140399780 (CraftingLib.CompleteCraft, circuit board)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftingCompleteCircuit {
    /// Wire: 32 bits.
    pub cast_token: u32,
    /// Wire: 32 bits.
    pub station_unit_id: u32,
    /// Wire: 32 bits.
    pub schematic_id: u32,
    /// +0x10: not re-derived
    /// Wire: 64 bits.
    pub packed_socket_properties: u64,
    /// Wire: 18 bits.
    pub power_core_item_id: u32,
    /// Wire: 32 bits (signed).
    pub ap_sp_split_delta: i32,
    /// raw
    pub charge_deltas: Vec<u32>,
}

impl Wire for CraftingCompleteCircuit {
    const MIN_BITS: usize = 32 + 32 + 32 + 64 + 18 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.cast_token as u64, 32);
        w.put(self.station_unit_id as u64, 32);
        w.put(self.schematic_id as u64, 32);
        w.put(self.packed_socket_properties as u64, 64);
        w.write_uint(self.power_core_item_id as u64, 18, "CraftingCompleteCircuit.power_core_item_id")?;
        w.write_int(self.ap_sp_split_delta as i64, 32, "CraftingCompleteCircuit.ap_sp_split_delta")?;
        let n_charge_count = self.charge_deltas.len();
        w.write_count(n_charge_count, 3, "CraftingCompleteCircuit.charge_count")?;
        for e in self.charge_deltas.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_cast_token = r.read_bits(32)? as u32;
        let f_station_unit_id = r.read_bits(32)? as u32;
        let f_schematic_id = r.read_bits(32)? as u32;
        let f_packed_socket_properties = r.read_bits(64)? as u64;
        let f_power_core_item_id = r.read_bits(18)? as u32;
        let f_ap_sp_split_delta = r.read_int(32)? as i32;
        let n_charge_count = r.read_count(3, 32, "CraftingCompleteCircuit.charge_count")?;
        let mut f_charge_deltas = Vec::with_capacity(n_charge_count);
        for _ in 0..n_charge_count { f_charge_deltas.push(r.read_bits(32)? as u32); }
        Ok(Self { cast_token: f_cast_token, station_unit_id: f_station_unit_id, schematic_id: f_schematic_id, packed_socket_properties: f_packed_socket_properties, power_core_item_id: f_power_core_item_id, ap_sp_split_delta: f_ap_sp_split_delta, charge_deltas: f_charge_deltas })
    }
}

impl Message for CraftingCompleteCircuit {
    const OPCODE: u16 = 0x084F;
    const NAME: &'static str = "CraftingCompleteCircuit";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0850 CraftingComplete (C2S).
///
/// Spec: `spec/protocol/0x0850-CompleteCraftRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a5b50`; sender `FUN_1405a1df0 through FUN_140399780 (CraftingLib.CompleteCraft, coordinate)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftingComplete {
    /// the client cast id of the crafting spell (GameFormula 417)
    /// Wire: 32 bits.
    pub cast_token: u32,
    /// Wire: 32 bits.
    pub station_unit_id: u32,
    /// Wire: 32 bits.
    pub schematic_id: u32,
}

impl Wire for CraftingComplete {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.cast_token as u64, 32);
        w.put(self.station_unit_id as u64, 32);
        w.put(self.schematic_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_cast_token = r.read_bits(32)? as u32;
        let f_station_unit_id = r.read_bits(32)? as u32;
        let f_schematic_id = r.read_bits(32)? as u32;
        Ok(Self { cast_token: f_cast_token, station_unit_id: f_station_unit_id, schematic_id: f_schematic_id })
    }
}

impl Message for CraftingComplete {
    const OPCODE: u16 = 0x0850;
    const NAME: &'static str = "CraftingComplete";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0851 CraftingCraftItemCatalyst (C2S).
///
/// Spec: `spec/protocol/0x0851-CraftItemExtendedRequest.md` (status verified).
///
/// Client functions: write `FUN_1400a5a70`; sender `FUN_1405a1970 (a coordinate tradeskill's CraftItem)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftingCraftItemCatalyst {
    /// 0
    /// Wire: 32 bits.
    pub cast_token: u32,
    /// Wire: 32 bits.
    pub station_unit_id: u32,
    /// Wire: 32 bits.
    pub schematic_id: u32,
    /// Wire: 32 bits.
    pub count: u32,
    /// 0 = none
    /// Wire: 18 bits.
    pub catalyst_item_id: u32,
}

impl Wire for CraftingCraftItemCatalyst {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.cast_token as u64, 32);
        w.put(self.station_unit_id as u64, 32);
        w.put(self.schematic_id as u64, 32);
        w.put(self.count as u64, 32);
        w.write_uint(self.catalyst_item_id as u64, 18, "CraftingCraftItemCatalyst.catalyst_item_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_cast_token = r.read_bits(32)? as u32;
        let f_station_unit_id = r.read_bits(32)? as u32;
        let f_schematic_id = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        let f_catalyst_item_id = r.read_bits(18)? as u32;
        Ok(Self { cast_token: f_cast_token, station_unit_id: f_station_unit_id, schematic_id: f_schematic_id, count: f_count, catalyst_item_id: f_catalyst_item_id })
    }
}

impl Message for CraftingCraftItemCatalyst {
    const OPCODE: u16 = 0x0851;
    const NAME: &'static str = "CraftingCraftItemCatalyst";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0852 CraftingCraftItem (C2S).
///
/// Spec: `spec/protocol/0x0852-CraftItemRequest.md` (status verified).
///
/// Client functions: write `FUN_14007d4a0`; sender `FUN_1405a1970 (CraftingLib.CraftItem) / FUN_140399630; the client makes the craft current itself`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftingCraftItem {
    /// the client cast id for an auto-craft (schematic flag 8) or Runecrafting; 0 for a circuit-board start
    /// Wire: 32 bits.
    pub cast_token: u32,
    /// the unit the client interacts with: type 0x2C, 0x57 for a tier-0 flag-4 schematic, 0x4F for tradeskill 22
    /// Wire: 32 bits.
    pub station_unit_id: u32,
    /// Wire: 32 bits.
    pub schematic_id: u32,
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for CraftingCraftItem {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.cast_token as u64, 32);
        w.put(self.station_unit_id as u64, 32);
        w.put(self.schematic_id as u64, 32);
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_cast_token = r.read_bits(32)? as u32;
        let f_station_unit_id = r.read_bits(32)? as u32;
        let f_schematic_id = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { cast_token: f_cast_token, station_unit_id: f_station_unit_id, schematic_id: f_schematic_id, count: f_count })
    }
}

impl Message for CraftingCraftItem {
    const OPCODE: u16 = 0x0852;
    const NAME: &'static str = "CraftingCraftItem";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0853 CraftingFinish (S2C).
///
/// Spec: `spec/protocol/0x0853-CraftState0853.md` (status derived).
///
/// Client functions: read `FUN_1400a4560`; handler `FUN_1405e6690 (dispatch 0x1403ef2fa); fires CraftingSchematicComplete and zeroes the current craft`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftingFinish {
    pub passed: bool,
    /// the variant landed on, or the schematic itself
    /// Wire: 15 bits.
    pub crafted_schematic_id: u16,
    /// 0 = silent: clears the client's current craft with no window
    /// Wire: 18 bits.
    pub crafted_item_id: u32,
    /// never read by the handler; send 0
    /// Wire: 32 bits.
    pub unknown_0c: u32,
    /// 0 Cold, 1 Warm, 2 Hot, 3 Success (3 suppresses the hint event)
    /// Wire: 32 bits.
    pub hot_cold: u32,
    /// 0 none, 1 N .. 8 NW
    /// Wire: 4 bits.
    pub direction: u8,
    /// the summary draws the XP bar as current XP + this, so this message precedes the 0x0860 carrying it
    /// Wire: 32 bits.
    pub earned_xp: u32,
    /// materials given back (zeros skipped by the client)
    pub returned_item_ids: Vec<u32>,
}

impl Wire for CraftingFinish {
    const MIN_BITS: usize = 1 + 15 + 18 + 32 + 32 + 4 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.passed);
        w.write_uint(self.crafted_schematic_id as u64, 15, "CraftingFinish.crafted_schematic_id")?;
        w.write_uint(self.crafted_item_id as u64, 18, "CraftingFinish.crafted_item_id")?;
        w.put(self.unknown_0c as u64, 32);
        w.put(self.hot_cold as u64, 32);
        w.write_uint(self.direction as u64, 4, "CraftingFinish.direction")?;
        w.put(self.earned_xp as u64, 32);
        let n_returned_count = self.returned_item_ids.len();
        w.write_count(n_returned_count, 32, "CraftingFinish.returned_count")?;
        for e in self.returned_item_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_passed = r.read_bool()?;
        let f_crafted_schematic_id = r.read_bits(15)? as u16;
        let f_crafted_item_id = r.read_bits(18)? as u32;
        let f_unknown_0c = r.read_bits(32)? as u32;
        let f_hot_cold = r.read_bits(32)? as u32;
        let f_direction = r.read_bits(4)? as u8;
        let f_earned_xp = r.read_bits(32)? as u32;
        let n_returned_count = r.read_count(32, 32, "CraftingFinish.returned_count")?;
        let mut f_returned_item_ids = Vec::with_capacity(n_returned_count);
        for _ in 0..n_returned_count { f_returned_item_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { passed: f_passed, crafted_schematic_id: f_crafted_schematic_id, crafted_item_id: f_crafted_item_id, unknown_0c: f_unknown_0c, hot_cold: f_hot_cold, direction: f_direction, earned_xp: f_earned_xp, returned_item_ids: f_returned_item_ids })
    }
}

impl Message for CraftingFinish {
    const OPCODE: u16 = 0x0853;
    const NAME: &'static str = "CraftingFinish";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0854 CraftingCurrentCraft (S2C).
///
/// Spec: `spec/protocol/0x0854-CraftState0854.md` (status derived).
///
/// Client functions: read `FUN_1400a46b0`; handler `FUN_1405e6830 (dispatch 0x1403ef310); fires CraftingUpdateCurrent`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CraftingCurrentCraft {
    /// 0 = no current craft (GetCurrentCraft returns nil)
    /// Wire: 15 bits.
    pub schematic_id: u16,
    /// circuit boards: eight bytes -> world+0x1ADC..; 0 for a coordinate craft
    /// Wire: 64 bits.
    pub packed_parameters: u64,
    /// circuit boards: low byte + five 3-bit socket selectors from bit 8; 0 for a coordinate craft
    /// Wire: 32 bits.
    pub packed_groups: u32,
    /// nSchematicCount
    /// Wire: 32 bits.
    pub schematic_count: u32,
    /// nAdditiveCount
    /// Wire: 32 bits.
    pub additive_count: u32,
    /// bounds the scan of additive_ids
    /// Wire: 32 bits.
    pub additive_list_count: u32,
    /// 20 raw bytes: the additive item ids in the order added
    pub additive_ids: [u32; 5],
    /// Wire: 18 bits.
    pub catalyst_item_id: u32,
    /// the marker (grid origin 0, 0)
    pub vector_x: f32,
    pub vector_y: f32,
    /// multiplies fRadius (1.0)
    pub radius_multiplier: f32,
    /// no reader anywhere; send 1.0
    pub unused_44: f32,
    /// multiplies the discovery distance (1.0)
    pub discovery_multiplier: f32,
}

impl Wire for CraftingCurrentCraft {
    const MIN_BITS: usize = 15 + 64 + 32 + 32 + 32 + 32 + 5 * (32) + 18 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.schematic_id as u64, 15, "CraftingCurrentCraft.schematic_id")?;
        w.put(self.packed_parameters as u64, 64);
        w.put(self.packed_groups as u64, 32);
        w.put(self.schematic_count as u64, 32);
        w.put(self.additive_count as u64, 32);
        w.put(self.additive_list_count as u64, 32);
        for e in self.additive_ids.iter() {
            w.put(*e as u64, 32);
        }
        w.write_uint(self.catalyst_item_id as u64, 18, "CraftingCurrentCraft.catalyst_item_id")?;
        w.write_f32(self.vector_x);
        w.write_f32(self.vector_y);
        w.write_f32(self.radius_multiplier);
        w.write_f32(self.unused_44);
        w.write_f32(self.discovery_multiplier);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_schematic_id = r.read_bits(15)? as u16;
        let f_packed_parameters = r.read_bits(64)? as u64;
        let f_packed_groups = r.read_bits(32)? as u32;
        let f_schematic_count = r.read_bits(32)? as u32;
        let f_additive_count = r.read_bits(32)? as u32;
        let f_additive_list_count = r.read_bits(32)? as u32;
        let f_additive_ids = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_catalyst_item_id = r.read_bits(18)? as u32;
        let f_vector_x = r.read_f32()?;
        let f_vector_y = r.read_f32()?;
        let f_radius_multiplier = r.read_f32()?;
        let f_unused_44 = r.read_f32()?;
        let f_discovery_multiplier = r.read_f32()?;
        Ok(Self { schematic_id: f_schematic_id, packed_parameters: f_packed_parameters, packed_groups: f_packed_groups, schematic_count: f_schematic_count, additive_count: f_additive_count, additive_list_count: f_additive_list_count, additive_ids: f_additive_ids, catalyst_item_id: f_catalyst_item_id, vector_x: f_vector_x, vector_y: f_vector_y, radius_multiplier: f_radius_multiplier, unused_44: f_unused_44, discovery_multiplier: f_discovery_multiplier })
    }
}

impl Message for CraftingCurrentCraft {
    const OPCODE: u16 = 0x0854;
    const NAME: &'static str = "CraftingCurrentCraft";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0856 ProfessionsLoad (S2C).
///
/// Spec: `spec/protocol/0x0856-TradeskillState.md` (status derived).
///
/// Client functions: read `FUN_1400a3900`; handler `FUN_1405e4cd0 (dispatch 0x1403ec92f); silent: no floaters, fires ProfessionsLoaded / ProfessionUpdated`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProfessionsLoad {
    /// one per tradeskill ever learned (replaces the client's whole profession state)
    pub tradeskills: Vec<TradeskillRecord>,
    /// known schematics that are NOT auto-learn-by-tier (the client adds those itself; a second copy duplicates its list)
    pub schematic_ids: Vec<u32>,
    /// the discovered variants' centres
    pub coordinates: Vec<SchematicCoordinate>,
    /// bit i = schematic_ids[i] has been crafted at least once
    pub crafted_bits: Vec<u32>,
    /// 0 = none; else the client's cooldown ends now + seconds
    /// Wire: 32 bits.
    pub relearn_cooldown_seconds: u32,
}

impl Wire for ProfessionsLoad {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_tradeskill_count = self.tradeskills.len();
        w.write_count(n_tradeskill_count, 32, "ProfessionsLoad.tradeskill_count")?;
        for e in self.tradeskills.iter() {
            (*e).encode(w)?;
        }
        let n_schematic_count = self.schematic_ids.len();
        w.write_count(n_schematic_count, 32, "ProfessionsLoad.schematic_count")?;
        for e in self.schematic_ids.iter() {
            w.put(*e as u64, 32);
        }
        let n_coordinate_count = self.coordinates.len();
        w.write_count(n_coordinate_count, 32, "ProfessionsLoad.coordinate_count")?;
        for e in self.coordinates.iter() {
            (*e).encode(w)?;
        }
        let n_bitset_word_count = self.crafted_bits.len();
        w.write_count(n_bitset_word_count, 32, "ProfessionsLoad.bitset_word_count")?;
        for e in self.crafted_bits.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.relearn_cooldown_seconds as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_tradeskill_count = r.read_count(32, <TradeskillRecord as Wire>::MIN_BITS, "ProfessionsLoad.tradeskill_count")?;
        let mut f_tradeskills = Vec::with_capacity(n_tradeskill_count);
        for _ in 0..n_tradeskill_count { f_tradeskills.push(TradeskillRecord::decode(r)?); }
        let n_schematic_count = r.read_count(32, 32, "ProfessionsLoad.schematic_count")?;
        let mut f_schematic_ids = Vec::with_capacity(n_schematic_count);
        for _ in 0..n_schematic_count { f_schematic_ids.push(r.read_bits(32)? as u32); }
        let n_coordinate_count = r.read_count(32, <SchematicCoordinate as Wire>::MIN_BITS, "ProfessionsLoad.coordinate_count")?;
        let mut f_coordinates = Vec::with_capacity(n_coordinate_count);
        for _ in 0..n_coordinate_count { f_coordinates.push(SchematicCoordinate::decode(r)?); }
        let n_bitset_word_count = r.read_count(32, 32, "ProfessionsLoad.bitset_word_count")?;
        let mut f_crafted_bits = Vec::with_capacity(n_bitset_word_count);
        for _ in 0..n_bitset_word_count { f_crafted_bits.push(r.read_bits(32)? as u32); }
        let f_relearn_cooldown_seconds = r.read_bits(32)? as u32;
        Ok(Self { tradeskills: f_tradeskills, schematic_ids: f_schematic_ids, coordinates: f_coordinates, crafted_bits: f_crafted_bits, relearn_cooldown_seconds: f_relearn_cooldown_seconds })
    }
}

impl Message for ProfessionsLoad {
    const OPCODE: u16 = 0x0856;
    const NAME: &'static str = "ProfessionsLoad";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0857 TradeskillLearn (C2S).
///
/// Spec: `spec/protocol/0x0857-LearnTradeskillRequest.md` (status verified).
///
/// Client functions: write `FUN_14007ec70`; sender `FUN_140593db0 (CraftingLib.LearnTradeskill): not sent when the learn id is already active`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradeskillLearn {
    /// Wire: 32 bits.
    pub learn_tradeskill_id: u32,
    /// 0 = none (a free slot)
    /// Wire: 32 bits.
    pub drop_tradeskill_id: u32,
}

impl Wire for TradeskillLearn {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.learn_tradeskill_id as u64, 32);
        w.put(self.drop_tradeskill_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_learn_tradeskill_id = r.read_bits(32)? as u32;
        let f_drop_tradeskill_id = r.read_bits(32)? as u32;
        Ok(Self { learn_tradeskill_id: f_learn_tradeskill_id, drop_tradeskill_id: f_drop_tradeskill_id })
    }
}

impl Message for TradeskillLearn {
    const OPCODE: u16 = 0x0857;
    const NAME: &'static str = "TradeskillLearn";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0858 TradeskillResetTalents (C2S).
///
/// Spec: `spec/protocol/0x0858-ResetTradeskillTalents.md` (status verified).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_14059acb0: profession active and a talent picked`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradeskillResetTalents {
    /// Wire: 32 bits.
    pub tradeskill_id: u32,
}

impl Wire for TradeskillResetTalents {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.tradeskill_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tradeskill_id = r.read_bits(32)? as u32;
        Ok(Self { tradeskill_id: f_tradeskill_id })
    }
}

impl Message for TradeskillResetTalents {
    const OPCODE: u16 = 0x0858;
    const NAME: &'static str = "TradeskillResetTalents";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0859 RuneSlotAdd (C2S).
///
/// Spec: `spec/protocol/0x0859-RuneSlotAddRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a53c0`; sender `FUN_14051ed80 (RuneSlotAdded); layout only`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuneSlotAdd {
    /// Wire: 64 bits.
    pub item_guid: u64,
    pub flag: bool,
    /// Wire: 5 bits.
    pub value: u8,
}

impl Wire for RuneSlotAdd {
    const MIN_BITS: usize = 64 + 1 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.write_bool(self.flag);
        w.write_uint(self.value as u64, 5, "RuneSlotAdd.value")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_flag = r.read_bool()?;
        let f_value = r.read_bits(5)? as u8;
        Ok(Self { item_guid: f_item_guid, flag: f_flag, value: f_value })
    }
}

impl Message for RuneSlotAdd {
    const OPCODE: u16 = 0x0859;
    const NAME: &'static str = "RuneSlotAdd";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x085A RuneSlotClear (C2S).
///
/// Spec: `spec/protocol/0x085A-RuneSlotClearRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a5550`; sender `FUN_14051e580 (RuneSlotCleared); layout only`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuneSlotClear {
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// Wire: 32 bits.
    pub slot_index: u32,
    pub flag_a: bool,
    pub flag_b: bool,
}

impl Wire for RuneSlotClear {
    const MIN_BITS: usize = 64 + 32 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.slot_index as u64, 32);
        w.write_bool(self.flag_a);
        w.write_bool(self.flag_b);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_slot_index = r.read_bits(32)? as u32;
        let f_flag_a = r.read_bool()?;
        let f_flag_b = r.read_bool()?;
        Ok(Self { item_guid: f_item_guid, slot_index: f_slot_index, flag_a: f_flag_a, flag_b: f_flag_b })
    }
}

impl Message for RuneSlotClear {
    const OPCODE: u16 = 0x085A;
    const NAME: &'static str = "RuneSlotClear";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x085B RuneInstall (C2S).
///
/// Spec: `spec/protocol/0x085B-InstallRuneIntoSlotRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a5900`; sender `FUN_14059d250 (CraftingLib.InstallRuneIntoSlot); layout only`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuneInstall {
    /// Wire: 64 bits.
    pub item_guid: u64,
    pub rune_item_ids: Vec<u32>,
}

impl Wire for RuneInstall {
    const MIN_BITS: usize = 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        let n_rune_count = self.rune_item_ids.len();
        w.write_count(n_rune_count, 32, "RuneInstall.rune_count")?;
        for e in self.rune_item_ids.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let n_rune_count = r.read_count(32, 32, "RuneInstall.rune_count")?;
        let mut f_rune_item_ids = Vec::with_capacity(n_rune_count);
        for _ in 0..n_rune_count { f_rune_item_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { item_guid: f_item_guid, rune_item_ids: f_rune_item_ids })
    }
}

impl Message for RuneInstall {
    const OPCODE: u16 = 0x085B;
    const NAME: &'static str = "RuneInstall";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x085C RuneSlotReroll (C2S).
///
/// Spec: `spec/protocol/0x085C-RuneSlotRerollRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a5780`; sender `FUN_14051dc00 (RuneSlotRerolled); layout only`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuneSlotReroll {
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// Wire: 32 bits.
    pub slot_index: u32,
    /// Wire: 5 bits.
    pub value: u8,
}

impl Wire for RuneSlotReroll {
    const MIN_BITS: usize = 64 + 32 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid as u64, 64);
        w.put(self.slot_index as u64, 32);
        w.write_uint(self.value as u64, 5, "RuneSlotReroll.value")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)? as u64;
        let f_slot_index = r.read_bits(32)? as u32;
        let f_value = r.read_bits(5)? as u8;
        Ok(Self { item_guid: f_item_guid, slot_index: f_slot_index, value: f_value })
    }
}

impl Message for RuneSlotReroll {
    const OPCODE: u16 = 0x085C;
    const NAME: &'static str = "RuneSlotReroll";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x085D TradeskillSigilResult (S2C).
///
/// Spec: `spec/protocol/0x085D-TradeskillNotification085D.md` (status verified).
///
/// Client functions: read `FUN_140099110`; handler `dispatch 0x1403ef326; fires TradeSkillSigilResult`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradeskillSigilResult {
    /// engraving result code
    /// Wire: 4 bits.
    pub result: u8,
}

impl Wire for TradeskillSigilResult {
    const MIN_BITS: usize = 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 4, "TradeskillSigilResult.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(4)? as u8;
        Ok(Self { result: f_result })
    }
}

impl Message for TradeskillSigilResult {
    const OPCODE: u16 = 0x085D;
    const NAME: &'static str = "TradeskillSigilResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x085E SchematicRemoveLearned (S2C).
///
/// Spec: `spec/protocol/0x085E-TradeskillState085E.md` (status verified).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1405e5760 (dispatch 0x1403ec96d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SchematicRemoveLearned {
    /// Wire: 32 bits.
    pub tradeskill_id: u32,
    /// Wire: 32 bits.
    pub schematic_id: u32,
}

impl Wire for SchematicRemoveLearned {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.tradeskill_id as u64, 32);
        w.put(self.schematic_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tradeskill_id = r.read_bits(32)? as u32;
        let f_schematic_id = r.read_bits(32)? as u32;
        Ok(Self { tradeskill_id: f_tradeskill_id, schematic_id: f_schematic_id })
    }
}

impl Message for SchematicRemoveLearned {
    const OPCODE: u16 = 0x085E;
    const NAME: &'static str = "SchematicRemoveLearned";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x085F SchematicAddLearned (S2C).
///
/// Spec: `spec/protocol/0x085F-TradeskillState085F.md` (status verified).
///
/// Client functions: read `FUN_1400a3c60`; handler `FUN_1403b6760 (dispatch 0x1403ec95b): 'Learned schematic: %s', CraftingSchematicLearned`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SchematicAddLearned {
    /// the schematic row's own tradeskill
    /// Wire: 32 bits.
    pub tradeskill_id: u32,
    /// Wire: 32 bits.
    pub schematic_id: u32,
    /// the variant's centre (0 for a schematic that is not a discovery)
    pub x: f32,
    pub y: f32,
}

impl Wire for SchematicAddLearned {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.tradeskill_id as u64, 32);
        w.put(self.schematic_id as u64, 32);
        w.write_f32(self.x);
        w.write_f32(self.y);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tradeskill_id = r.read_bits(32)? as u32;
        let f_schematic_id = r.read_bits(32)? as u32;
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        Ok(Self { tradeskill_id: f_tradeskill_id, schematic_id: f_schematic_id, x: f_x, y: f_y })
    }
}

impl Message for SchematicAddLearned {
    const OPCODE: u16 = 0x085F;
    const NAME: &'static str = "SchematicAddLearned";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0860 ProfessionUpdate (S2C).
///
/// Spec: `spec/protocol/0x0860-TradeskillRecord.md` (status derived).
///
/// Client functions: read `FUN_1400a3850`; handler `FUN_1405e52f0 (dispatch 0x1403ec945): creates the profession on first sight; the client prints learned / dropped, the XP gain (new - old) and the tier-up from the difference, and learns the tier's auto-learn schematics itself`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProfessionUpdate {
    pub record: TradeskillRecord,
}

impl Wire for ProfessionUpdate {
    const MIN_BITS: usize = <TradeskillRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.record.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_record = TradeskillRecord::decode(r)?;
        Ok(Self { record: f_record })
    }
}

impl Message for ProfessionUpdate {
    const OPCODE: u16 = 0x0860;
    const NAME: &'static str = "ProfessionUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0861 TradeskillRelearnCooldown (S2C).
///
/// Spec: `spec/protocol/0x0861-TradeskillNotification0861.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `inline at 0x1403ec999; CraftingLib.GetRelearnCooldown returns days`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TradeskillRelearnCooldown {
    /// 0 clears the cooldown
    /// Wire: 32 bits.
    pub seconds: u32,
}

impl Wire for TradeskillRelearnCooldown {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.seconds as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_seconds = r.read_bits(32)? as u32;
        Ok(Self { seconds: f_seconds })
    }
}

impl Message for TradeskillRelearnCooldown {
    const OPCODE: u16 = 0x0861;
    const NAME: &'static str = "TradeskillRelearnCooldown";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0862 RealmTransferDestinations (S2C).
///
/// Spec: `spec/protocol/0x0862-RealmTransferDestinations.md` (status derived).
///
/// Client functions: read `FUN_1400acc80`; write `FUN_1400acb90`; handler `FUN_1400226c0 builds the Lua table for CharacterScreenLib.GetRealmTransferDestinations (keys nRealmId, nPopulation, nRealmStatus, nCount, nRealmPVPType, bIsFree)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmTransferDestinations {
    /// each entry is a RealmEntry followed by 1 bit is_free (Lua bIsFree); 0x60-byte struct
    pub destinations: Vec<RealmTransferDestination>,
}

impl Wire for RealmTransferDestinations {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.destinations.len();
        w.write_count(n_count, 32, "RealmTransferDestinations.count")?;
        for e in self.destinations.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <RealmTransferDestination as Wire>::MIN_BITS, "RealmTransferDestinations.count")?;
        let mut f_destinations = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_destinations.push(RealmTransferDestination::decode(r)?); }
        Ok(Self { destinations: f_destinations })
    }
}

impl Message for RealmTransferDestinations {
    const OPCODE: u16 = 0x0862;
    const NAME: &'static str = "RealmTransferDestinations";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x086F VehiclePassengerAdded (S2C).
///
/// Spec: `spec/protocol/0x086F-VehiclePassengerAdd.md` (status verified).
///
/// Client functions: read `FUN_140097990`; handler `FUN_14047b820 (world dispatcher case 0x1403ed5d4)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VehiclePassengerAdded {
    /// the vehicle or mount (must be known: dropped otherwise)
    /// Wire: 32 bits.
    pub vehicle_unit_id: u32,
    /// appended to the vehicle's seats (unit+0x190) unless that seat is taken; a known passenger is sheathed, gets its link (unit+0xc0 = the vehicle, +0xc4 seat type, +0xc8 seat index) and, when it is the local player, the Lua event Mount(true)
    pub passenger: VehiclePassenger,
}

impl Wire for VehiclePassengerAdded {
    const MIN_BITS: usize = 32 + <VehiclePassenger as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.vehicle_unit_id as u64, 32);
        self.passenger.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_vehicle_unit_id = r.read_bits(32)? as u32;
        let f_passenger = VehiclePassenger::decode(r)?;
        Ok(Self { vehicle_unit_id: f_vehicle_unit_id, passenger: f_passenger })
    }
}

impl Message for VehiclePassengerAdded {
    const OPCODE: u16 = 0x086F;
    const NAME: &'static str = "VehiclePassengerAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0876 PlayUnitVoiceSound (S2C).
///
/// Spec: `spec/protocol/0x0876-PlayUnitVoiceSound.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1403dc950 (world dispatcher case 0x1403edacb)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayUnitVoiceSound {
    /// the creature whose aggro sting plays (Creature2.soundEventIdAggro, else UnitRace.soundEventIdAggro: Play_GlobalAggro 44598)
    /// Wire: 32 bits.
    pub source_unit_id: u32,
    /// the player it aggroed; the client plays the sting only when this is its own unit
    /// Wire: 32 bits.
    pub listener_unit_id: u32,
}

impl Wire for PlayUnitVoiceSound {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.source_unit_id as u64, 32);
        w.put(self.listener_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_source_unit_id = r.read_bits(32)? as u32;
        let f_listener_unit_id = r.read_bits(32)? as u32;
        Ok(Self { source_unit_id: f_source_unit_id, listener_unit_id: f_listener_unit_id })
    }
}

impl Message for PlayUnitVoiceSound {
    const OPCODE: u16 = 0x0876;
    const NAME: &'static str = "PlayUnitVoiceSound";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0879 UnitAware (S2C).
///
/// Spec: `spec/protocol/0x0879-UnitAware.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1403dc300 (world dispatcher case 0x1403edaa7)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitAware {
    /// creature unit ID becoming aware (+0x00, resolved via FUN_1403d90d0)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// second u32 (+0x04) decoded by FUN_14007a040 and ignored by FUN_1403dc300 (triggering target unit ID)
    /// Wire: 32 bits.
    pub unused_target_id: u32,
}

impl Wire for UnitAware {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.unused_target_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_unused_target_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, unused_target_id: f_unused_target_id })
    }
}

impl Message for UnitAware {
    const OPCODE: u16 = 0x0879;
    const NAME: &'static str = "UnitAware";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x087F UnitCCStateSet (S2C).
///
/// Spec: `spec/protocol/0x087F-UnitCCStateSet.md` (status verified).
///
/// Client functions: read `FUN_140097620`; handler `world dispatcher case 0x1403ed818: FUN_14045d310(unit, msg)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitCCStateSet {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 0 Stun, 1 Sleep, 2 Root, 3 Disarm, 4 Silence, 5 Polymorph, 6 Fear, 7 Hold, 8 Knockdown, 9 Vulnerability, 10 VulnerabilityWithAct, 11 Disorient, 12 Disable, 13 Taunt, 14 DeTaunt, 15 Blind, 16 Knockback, 17 Pushback, 18 Pull, 19 PositionSwitch, 20 Tether, 21 Snare, 22 Interrupt, 23 Daze, 24 Subdue, 25 Grounded, 26 DisableCinematic, 27 AbilityRestriction (the client's own name table at 0x140c38870). Values above 27 are ignored
    /// Wire: 5 bits.
    pub cc_state: u8,
    /// the effect instance (effect+0x64) that causes the state; it is looked up in the unit's effect lists (unit+0x15d0, +0x15d8)
    /// Wire: 32 bits.
    pub effect_instance_id: u32,
}

impl Wire for UnitCCStateSet {
    const MIN_BITS: usize = 32 + 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.cc_state as u64, 5, "UnitCCStateSet.cc_state")?;
        w.put(self.effect_instance_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_cc_state = r.read_bits(5)? as u8;
        let f_effect_instance_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, cc_state: f_cc_state, effect_instance_id: f_effect_instance_id })
    }
}

impl Message for UnitCCStateSet {
    const OPCODE: u16 = 0x087F;
    const NAME: &'static str = "UnitCCStateSet";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0880 UnitCCStateRemove (S2C).
///
/// Spec: `spec/protocol/0x0880-UnitCCStateRemove.md` (status derived).
///
/// Client functions: read `FUN_140097fe0`; handler `world dispatcher case 0x1403ed83d: FUN_14045d9c0(unit, msg, cc_state)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitCCStateRemove {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// same enum as [0x087F](0x087F-UnitCCStateSet.md); values above 27 are ignored
    /// Wire: 5 bits.
    pub cc_state: u8,
    /// 0 = any; else only state entries of that cast are removed
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// 0 = clear every cause of the state; else remove that instance
    /// Wire: 32 bits.
    pub effect_instance_id: u32,
    /// when set, entries whose effect has flag 4 (effect+0x154) are kept
    pub unknown_10: bool,
}

impl Wire for UnitCCStateRemove {
    const MIN_BITS: usize = 32 + 5 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.cc_state as u64, 5, "UnitCCStateRemove.cc_state")?;
        w.put(self.casting_id as u64, 32);
        w.put(self.effect_instance_id as u64, 32);
        w.write_bool(self.unknown_10);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_cc_state = r.read_bits(5)? as u8;
        let f_casting_id = r.read_bits(32)? as u32;
        let f_effect_instance_id = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, cc_state: f_cc_state, casting_id: f_casting_id, effect_instance_id: f_effect_instance_id, unknown_10: f_unknown_10 })
    }
}

impl Message for UnitCCStateRemove {
    const OPCODE: u16 = 0x0880;
    const NAME: &'static str = "UnitCCStateRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0889 UnitDisplayFlags (S2C).
///
/// Spec: `spec/protocol/0x0889-UnitDisplayFlags.md` (status derived).
///
/// Client functions: read `FUN_140080bf0`; handler `FUN_1403dede0 (world dispatcher case 0x1403ede04)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitDisplayFlags {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// stored at unit+0x24; bits not derived
    /// Wire: 32 bits.
    pub flags_24: u32,
    /// stored at unit+0x28. Bit 0: `GetHealth` / `GetShieldCapacity` / `GetAbsorptionValue` return nil (vitals hidden); bit 1: `GetFocus` returns nil; bit 2: `GetLevel` returns nil; bit 0x100: when it turns on, unit+0x1348 = 1, unit+0x40 = 0 and the resource floats are zeroed; bit 0x4000: the unit cannot be targeted (if it is the controlled unit's target, the target is cleared)
    /// Wire: 32 bits.
    pub flags_28: u32,
}

impl Wire for UnitDisplayFlags {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.flags_24 as u64, 32);
        w.put(self.flags_28 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_flags_24 = r.read_bits(32)? as u32;
        let f_flags_28 = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, flags_24: f_flags_24, flags_28: f_flags_28 })
    }
}

impl Message for UnitDisplayFlags {
    const OPCODE: u16 = 0x0889;
    const NAME: &'static str = "UnitDisplayFlags";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x088C UnitDeathState (S2C).
///
/// Spec: `spec/protocol/0x088C-UnitDeathState.md` (status derived).
///
/// Client functions: read `FUN_140097a60`; handler `FUN_1403db870 (world dispatcher case 0x1403ed704)`; uses `FUN_14045e740, FUN_14045ec90`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitDeathState {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 1 = dead, 0 = alive
    pub dead: bool,
    /// read but not used by the handler; candidate: cause of death
    /// Wire: 5 bits.
    pub unknown_8: u8,
    /// only tested for non-zero: when the unit is the controlled one and comes back to life, the controlled unit's vtable +0x50 (set health) is called. Candidate: health after resurrection
    /// Wire: 32 bits.
    pub unknown_c: u32,
}

impl Wire for UnitDeathState {
    const MIN_BITS: usize = 32 + 1 + 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.dead);
        w.write_uint(self.unknown_8 as u64, 5, "UnitDeathState.unknown_8")?;
        w.put(self.unknown_c as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_dead = r.read_bool()?;
        let f_unknown_8 = r.read_bits(5)? as u8;
        let f_unknown_c = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, dead: f_dead, unknown_8: f_unknown_8, unknown_c: f_unknown_c })
    }
}

impl Message for UnitDeathState {
    const OPCODE: u16 = 0x088C;
    const NAME: &'static str = "UnitDeathState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0893 DuelAccepted (S2C).
///
/// Spec: `spec/protocol/0x0893-DuelAccepted.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed338)`; uses `FUN_14042cea0 (DuelStateChanged), FUN_14042cf30 (DuelAccepted)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelAccepted {
    /// challenger's world unit ID (`+0x00`)
    /// Wire: 32 bits.
    pub challenger_unit_id: u32,
    /// accepter's world unit ID (`+0x04`; if equal to `playerUnit->id`, sets `world + 0x6ee4 = 2` `Pending` and fires `DuelStateChanged`)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for DuelAccepted {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.challenger_unit_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_challenger_unit_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { challenger_unit_id: f_challenger_unit_id, target_unit_id: f_target_unit_id })
    }
}

impl Message for DuelAccepted {
    const OPCODE: u16 = 0x0893;
    const NAME: &'static str = "DuelAccepted";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0894 DuelFinished (S2C).
///
/// Spec: `spec/protocol/0x0894-DuelFinished.md` (status derived).
///
/// Client functions: read `FUN_14007bf40`; handler `FUN_1403de240 (world dispatcher case 0x1403ed3dc)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelFinished {
    /// winning (or non-forfeiting/challenger) player's world unit ID (`+0x00`)
    /// Wire: 32 bits.
    pub winner_unit_id: u32,
    /// defeated, forfeiting, or declining player's world unit ID (`+0x04`)
    /// Wire: 32 bits.
    pub loser_unit_id: u32,
    /// duel end reason (`+0x08`: `0` defeated `0x694f5`/`0x694f6`/`0x694f8`, `1..3` forfeited `0x69600`/`0x69602`/`0x69601` [or zone-disallowed `0x6d76d`], `4` declined `0x695c2`/`0x695c1`/`0x6d76b`, `5` canceled `0x8ff9d`)
    /// Wire: 3 bits.
    pub reason: u8,
}

impl Wire for DuelFinished {
    const MIN_BITS: usize = 32 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.winner_unit_id as u64, 32);
        w.put(self.loser_unit_id as u64, 32);
        w.write_uint(self.reason as u64, 3, "DuelFinished.reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_winner_unit_id = r.read_bits(32)? as u32;
        let f_loser_unit_id = r.read_bits(32)? as u32;
        let f_reason = r.read_bits(3)? as u8;
        Ok(Self { winner_unit_id: f_winner_unit_id, loser_unit_id: f_loser_unit_id, reason: f_reason })
    }
}

impl Message for DuelFinished {
    const OPCODE: u16 = 0x0894;
    const NAME: &'static str = "DuelFinished";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0895 DuelBegin (S2C).
///
/// Spec: `spec/protocol/0x0895-DuelBegin.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed37b)`; uses `FUN_14042cea0 (DuelStateChanged), FUN_14055bac0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelBegin {
    /// first duelist's world unit ID (`+0x00`)
    /// Wire: 32 bits.
    pub challenger_unit_id: u32,
    /// second duelist's world unit ID (`+0x04`)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for DuelBegin {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.challenger_unit_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_challenger_unit_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { challenger_unit_id: f_challenger_unit_id, target_unit_id: f_target_unit_id })
    }
}

impl Message for DuelBegin {
    const OPCODE: u16 = 0x0895;
    const NAME: &'static str = "DuelBegin";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0896 DuelRequest (S2C).
///
/// Spec: `spec/protocol/0x0896-DuelRequest.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1403ddec0 (world dispatcher case 0x1403ed326)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DuelRequest {
    /// challenging player's world unit ID (`+0x00`)
    /// Wire: 32 bits.
    pub challenger_unit_id: u32,
    /// challenged player's world unit ID (`+0x04`)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
}

impl Wire for DuelRequest {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.challenger_unit_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_challenger_unit_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        Ok(Self { challenger_unit_id: f_challenger_unit_id, target_unit_id: f_target_unit_id })
    }
}

impl Message for DuelRequest {
    const OPCODE: u16 = 0x0896;
    const NAME: &'static str = "DuelRequest";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0897 UnitEvaded (S2C).
///
/// Spec: `spec/protocol/0x0897-UnitEvaded.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1403db920 (world dispatcher case 0x1403ed759)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitEvaded {
    /// the unit that evaded
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// only 4 is acted on
    /// Wire: 32 bits.
    pub kind: u32,
}

impl Wire for UnitEvaded {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.kind as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_kind = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, kind: f_kind })
    }
}

impl Message for UnitEvaded {
    const OPCODE: u16 = 0x0897;
    const NAME: &'static str = "UnitEvaded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x089A UnitCombatState (S2C).
///
/// Spec: `spec/protocol/0x089A-UnitCombatState.md` (status verified).
///
/// Client functions: read `FUN_14007c340`; handler `world dispatcher case 0x1403ed716: FUN_14045c500(unit, in_combat), then FUN_1403a2550(world) for the controlled unit`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitCombatState {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 1 = in combat, 0 = out of combat
    pub in_combat: bool,
}

impl Wire for UnitCombatState {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.in_combat);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_in_combat = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, in_combat: f_in_combat })
    }
}

impl Message for UnitCombatState {
    const OPCODE: u16 = 0x089A;
    const NAME: &'static str = "UnitCombatState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x089B UnitMountLink (S2C).
///
/// Spec: `spec/protocol/0x089B-UnitMountLink.md` (status verified).
///
/// Client functions: read `FUN_1400979e0`; handler `FUN_14047b710 (world dispatcher case 0x1403ed5af)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitMountLink {
    /// the rider / passenger
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// stored at unit+0xc0; 0 = none
    /// Wire: 32 bits.
    pub vehicle_unit_id: u32,
    /// stored at unit+0xc4
    /// Wire: 2 bits.
    pub unknown_8: u8,
    /// stored at unit+0xc8
    /// Wire: 3 bits.
    pub unknown_c: u8,
}

impl Wire for UnitMountLink {
    const MIN_BITS: usize = 32 + 32 + 2 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.vehicle_unit_id as u64, 32);
        w.write_uint(self.unknown_8 as u64, 2, "UnitMountLink.unknown_8")?;
        w.write_uint(self.unknown_c as u64, 3, "UnitMountLink.unknown_c")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_vehicle_unit_id = r.read_bits(32)? as u32;
        let f_unknown_8 = r.read_bits(2)? as u8;
        let f_unknown_c = r.read_bits(3)? as u8;
        Ok(Self { unit_id: f_unit_id, vehicle_unit_id: f_vehicle_unit_id, unknown_8: f_unknown_8, unknown_c: f_unknown_c })
    }
}

impl Message for UnitMountLink {
    const OPCODE: u16 = 0x089B;
    const NAME: &'static str = "UnitMountLink";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08A1 LootOwnerCleared (S2C).
///
/// Spec: `spec/protocol/0x08A1-LootOwnerCleared.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1405ff100 (world dispatcher case 0x1403ef6b7)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootOwnerCleared {
    /// the owner named in 0x07F2
    /// Wire: 32 bits.
    pub owner_unit_id: u32,
}

impl Wire for LootOwnerCleared {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.owner_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_owner_unit_id = r.read_bits(32)? as u32;
        Ok(Self { owner_unit_id: f_owner_unit_id })
    }
}

impl Message for LootOwnerCleared {
    const OPCODE: u16 = 0x08A1;
    const NAME: &'static str = "LootOwnerCleared";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08A2 LootRollChoiceNotice (S2C).
///
/// Spec: `spec/protocol/0x08A2-LootRollChoiceNotice.md` (status derived).
///
/// Client functions: read `FUN_1400a4d90`; handler `FUN_1403db510`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootRollChoiceNotice {
    /// 0 = no event
    /// Wire: 32 bits.
    pub loot_id: u32,
    /// the local player's own: the roll is removed from the client's maps
    pub roller: CharacterIdentity,
    /// not read: 0
    /// Wire: 18 bits.
    pub unknown_18: u32,
    /// 0 need, 1 greed, 2 pass
    /// Wire: 32 bits.
    pub choice: u32,
}

impl Wire for LootRollChoiceNotice {
    const MIN_BITS: usize = 32 + <CharacterIdentity as Wire>::MIN_BITS + 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.loot_id as u64, 32);
        self.roller.encode(w)?;
        w.write_uint(self.unknown_18 as u64, 18, "LootRollChoiceNotice.unknown_18")?;
        w.put(self.choice as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_loot_id = r.read_bits(32)? as u32;
        let f_roller = CharacterIdentity::decode(r)?;
        let f_unknown_18 = r.read_bits(18)? as u32;
        let f_choice = r.read_bits(32)? as u32;
        Ok(Self { loot_id: f_loot_id, roller: f_roller, unknown_18: f_unknown_18, choice: f_choice })
    }
}

impl Message for LootRollChoiceNotice {
    const OPCODE: u16 = 0x08A2;
    const NAME: &'static str = "LootRollChoiceNotice";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08A3 LootRollResult (S2C).
///
/// Spec: `spec/protocol/0x08A3-LootRollResult.md` (status derived).
///
/// Client functions: read `FUN_1400a4e50`; handler `FUN_1403db610`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootRollResult {
    /// Wire: 32 bits.
    pub loot_id: u32,
    /// all zero = everyone passed
    pub winner: CharacterIdentity,
    /// 0xFFFFFFFF = master assigned; a need roll is roll + 100
    /// Wire: 32 bits.
    pub winner_roll: u32,
    /// not read: 0
    /// Wire: 18 bits.
    pub unknown_18: u32,
    pub rolls: Vec<LootRollEntry>,
}

impl Wire for LootRollResult {
    const MIN_BITS: usize = 32 + <CharacterIdentity as Wire>::MIN_BITS + 32 + 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.loot_id as u64, 32);
        self.winner.encode(w)?;
        w.put(self.winner_roll as u64, 32);
        w.write_uint(self.unknown_18 as u64, 18, "LootRollResult.unknown_18")?;
        let n_roll_count = self.rolls.len();
        w.write_count(n_roll_count, 32, "LootRollResult.roll_count")?;
        for e in self.rolls.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_loot_id = r.read_bits(32)? as u32;
        let f_winner = CharacterIdentity::decode(r)?;
        let f_winner_roll = r.read_bits(32)? as u32;
        let f_unknown_18 = r.read_bits(18)? as u32;
        let n_roll_count = r.read_count(32, <LootRollEntry as Wire>::MIN_BITS, "LootRollResult.roll_count")?;
        let mut f_rolls = Vec::with_capacity(n_roll_count);
        for _ in 0..n_roll_count { f_rolls.push(LootRollEntry::decode(r)?); }
        Ok(Self { loot_id: f_loot_id, winner: f_winner, winner_roll: f_winner_roll, unknown_18: f_unknown_18, rolls: f_rolls })
    }
}

impl Message for LootRollResult {
    const OPCODE: u16 = 0x08A3;
    const NAME: &'static str = "LootRollResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08A5 UnitDestroyedByEvent (S2C).
///
/// Spec: `spec/protocol/0x08A5-UnitDestroyedByEvent.md` (status derived).
///
/// Client functions: read `FUN_1400a4c30 (nested FUN_1400a4920, FUN_1400852f0)`; handler `FUN_1403db050 (world dispatcher case 0x1403ef693)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitDestroyedByEvent {
    /// unit used for the log entry when `removed_unit_id` is not known to the client
    /// Wire: 32 bits.
    pub fallback_unit_id: u32,
    /// the other unit of the event; passed with `removed_unit_id` to FUN_140427d40 and FUN_1403dab40
    /// Wire: 32 bits.
    pub source_unit_id: u32,
    /// see DestroyEventInfo; its first field is the unit that is removed
    pub info: DestroyEventInfo,
}

impl Wire for UnitDestroyedByEvent {
    const MIN_BITS: usize = 32 + 32 + <DestroyEventInfo as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.fallback_unit_id as u64, 32);
        w.put(self.source_unit_id as u64, 32);
        self.info.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_fallback_unit_id = r.read_bits(32)? as u32;
        let f_source_unit_id = r.read_bits(32)? as u32;
        let f_info = DestroyEventInfo::decode(r)?;
        Ok(Self { fallback_unit_id: f_fallback_unit_id, source_unit_id: f_source_unit_id, info: f_info })
    }
}

impl Message for UnitDestroyedByEvent {
    const OPCODE: u16 = 0x08A5;
    const NAME: &'static str = "UnitDestroyedByEvent";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08A6 LootItemNotice (S2C).
///
/// Spec: `spec/protocol/0x08A6-LootItemNotice.md` (status derived).
///
/// Client functions: read `FUN_1400a4cb0`; handler `FUN_1403db1f0 (world dispatcher case 0x1403ef6a5)`; uses `FUN_1405ff500, FUN_140427fa0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootItemNotice {
    /// the drop
    /// Wire: 32 bits.
    pub loot_id: u32,
    /// as LootItem `static_id`
    /// Wire: 32 bits.
    pub static_id: u32,
    /// Lua `nCount`
    /// Wire: 32 bits.
    pub count: u32,
    /// who got it; **the message is ignored when this is the local player**
    /// Wire: 32 bits.
    pub looter_unit_id: u32,
    /// as LootItem `type`
    /// Wire: 32 bits.
    pub r#type: u32,
    /// copied to the manager entry +0x18
    /// Wire: 64 bits.
    pub unknown_18: u64,
    /// entry +0x20
    /// Wire: 32 bits.
    pub unknown_20: u32,
    /// entry +0x24
    /// Wire: 32 bits.
    pub unknown_24: u32,
}

impl Wire for LootItemNotice {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.loot_id as u64, 32);
        w.put(self.static_id as u64, 32);
        w.put(self.count as u64, 32);
        w.put(self.looter_unit_id as u64, 32);
        w.put(self.r#type as u64, 32);
        w.put(self.unknown_18 as u64, 64);
        w.put(self.unknown_20 as u64, 32);
        w.put(self.unknown_24 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_loot_id = r.read_bits(32)? as u32;
        let f_static_id = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        let f_looter_unit_id = r.read_bits(32)? as u32;
        let f_type = r.read_bits(32)? as u32;
        let f_unknown_18 = r.read_bits(64)? as u64;
        let f_unknown_20 = r.read_bits(32)? as u32;
        let f_unknown_24 = r.read_bits(32)? as u32;
        Ok(Self { loot_id: f_loot_id, static_id: f_static_id, count: f_count, looter_unit_id: f_looter_unit_id, r#type: f_type, unknown_18: f_unknown_18, unknown_20: f_unknown_20, unknown_24: f_unknown_24 })
    }
}

impl Message for LootItemNotice {
    const OPCODE: u16 = 0x08A6;
    const NAME: &'static str = "LootItemNotice";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08B2 UnitScanCreatureInfo (S2C).
///
/// Spec: `spec/protocol/0x08B2-PathMessage08B2.md` (status verified).
///
/// Client functions: read `FUN_14007ad00`; handler `FUN_1404842a0`; dispatch_case `0x1403edbae (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitScanCreatureInfo {
    /// A unit of the creature. The client writes to its record of the unit's CREATURE id, so every unit of the same creature shares the data.
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// PathScientistCreatureInfo row id, added to the creature's scan-info set. Scan (2) and ScanChecklist (14) missions key on this id.
    /// Wire: 14 bits.
    pub creature_info_id: u16,
}

impl Wire for UnitScanCreatureInfo {
    const MIN_BITS: usize = 32 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.creature_info_id as u64, 14, "UnitScanCreatureInfo.creature_info_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_creature_info_id = r.read_bits(14)? as u16;
        Ok(Self { unit_id: f_unit_id, creature_info_id: f_creature_info_id })
    }
}

impl Message for UnitScanCreatureInfo {
    const OPCODE: u16 = 0x08B2;
    const NAME: &'static str = "UnitScanCreatureInfo";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08B3 UnitScanState (S2C).
///
/// Spec: `spec/protocol/0x08B3-PathMessage08B3.md` (status verified).
///
/// Client functions: read `FUN_14007ea30`; handler `FUN_1403ded30`; dispatch_case `0x1403edb9c (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitScanState {
    /// The unit (this one is per unit: unit+0x3750 / +0x3754).
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// A set bit hides the scan reward icon: bit 0 for mission scans, bit 1 for the plain 'scannable creature' icon (the tests are read from the code; the bit names are inferred).
    /// Wire: 32 bits.
    pub scanned_flags: u32,
    /// The scan icon is shown only when this is set, the creature has scan info (0x08B2) and the flag bit is clear.
    pub scannable: bool,
}

impl Wire for UnitScanState {
    const MIN_BITS: usize = 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.scanned_flags as u64, 32);
        w.write_bool(self.scannable);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_scanned_flags = r.read_bits(32)? as u32;
        let f_scannable = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, scanned_flags: f_scanned_flags, scannable: f_scannable })
    }
}

impl Message for UnitScanState {
    const OPCODE: u16 = 0x08B3;
    const NAME: &'static str = "UnitScanState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08B4 UnitScanSpecimenSurvey (S2C).
///
/// Spec: `spec/protocol/0x08B4-PathMessage08B4.md` (status verified).
///
/// Client functions: read `FUN_14007ad60`; handler `FUN_140484420`; dispatch_case `0x1403edc12 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitScanSpecimenSurvey {
    /// A unit of the creature (stored per creature id, like 0x08B2).
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// PathScientistSpecimenSurvey row id.
    /// Wire: 14 bits.
    pub specimen_survey_id: u16,
    /// The zero-based survey objective slot (0-9, the raw PathScientistSpecimenSurvey slot, not the visible row) the creature counts for; stored in the creature's map survey -> value. The survey icon test FUN_140574160 (0x08B3 bit 3 clear, then the mission's per-slot check with this value) and the survey tracker FUN_14056c320 read it (client checked 2026-11-17).
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for UnitScanSpecimenSurvey {
    const MIN_BITS: usize = 32 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.specimen_survey_id as u64, 14, "UnitScanSpecimenSurvey.specimen_survey_id")?;
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_specimen_survey_id = r.read_bits(14)? as u16;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, specimen_survey_id: f_specimen_survey_id, value: f_value })
    }
}

impl Message for UnitScanSpecimenSurvey {
    const OPCODE: u16 = 0x08B4;
    const NAME: &'static str = "UnitScanSpecimenSurvey";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08B5 UnitScanFieldStudy (S2C).
///
/// Spec: `spec/protocol/0x08B5-PathMessage08B5.md` (status verified).
///
/// Client functions: read `FUN_14007ad00`; handler `FUN_140484360`; dispatch_case `0x1403edbe0 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitScanFieldStudy {
    /// A unit of the creature (stored per creature id, like 0x08B2).
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// PathScientistFieldStudy row id, added to the creature's field-study set.
    /// Wire: 14 bits.
    pub field_study_id: u16,
}

impl Wire for UnitScanFieldStudy {
    const MIN_BITS: usize = 32 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.field_study_id as u64, 14, "UnitScanFieldStudy.field_study_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_field_study_id = r.read_bits(14)? as u16;
        Ok(Self { unit_id: f_unit_id, field_study_id: f_field_study_id })
    }
}

impl Message for UnitScanFieldStudy {
    const OPCODE: u16 = 0x08B5;
    const NAME: &'static str = "UnitScanFieldStudy";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08B6 UnitSettlerImprovementInfo (S2C).
///
/// Spec: `spec/protocol/0x08B6-PathMessage08B6.md` (status verified).
///
/// Client functions: read `FUN_14007a8d0`; handler `FUN_14047c4b0`; dispatch_case `0x1403edb26 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitSettlerImprovementInfo {
    /// The built improvement unit; the info is stored on the unit (Unit:GetSettlerImprovementInfo, IsSettlerImprovement, IsSettlerReward, GetSettlerRewardName).
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// PathSettlerImprovementGroup row id (one depot spot with up to four tiers).
    /// Wire: 14 bits.
    pub group_id: u16,
    /// Milliseconds left (nRemainingTime); 0xFFFFFFFF = infinite (bIsInfiniteDuration), any other value is stored as now + value.
    /// Wire: 32 bits.
    pub remaining_ms: u32,
    /// Owner names (Lua arOwnerNames).
    pub owners: Vec<WString>,
    /// The improvement's tiers (Lua strName / nTier).
    pub tiers: Vec<SettlerTierName>,
}

impl Wire for UnitSettlerImprovementInfo {
    const MIN_BITS: usize = 32 + 14 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.group_id as u64, 14, "UnitSettlerImprovementInfo.group_id")?;
        w.put(self.remaining_ms as u64, 32);
        let n_owner_count = self.owners.len();
        w.write_count(n_owner_count, 32, "UnitSettlerImprovementInfo.owner_count")?;
        for e in self.owners.iter() {
            w.write_wstring(&(*e), "UnitSettlerImprovementInfo.owners")?;
        }
        let n_tier_count = self.tiers.len();
        w.write_count(n_tier_count, 32, "UnitSettlerImprovementInfo.tier_count")?;
        for e in self.tiers.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_group_id = r.read_bits(14)? as u16;
        let f_remaining_ms = r.read_bits(32)? as u32;
        let n_owner_count = r.read_count(32, 8, "UnitSettlerImprovementInfo.owner_count")?;
        let mut f_owners = Vec::with_capacity(n_owner_count);
        for _ in 0..n_owner_count { f_owners.push(r.read_wstring("UnitSettlerImprovementInfo.owners")?); }
        let n_tier_count = r.read_count(32, <SettlerTierName as Wire>::MIN_BITS, "UnitSettlerImprovementInfo.tier_count")?;
        let mut f_tiers = Vec::with_capacity(n_tier_count);
        for _ in 0..n_tier_count { f_tiers.push(SettlerTierName::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, group_id: f_group_id, remaining_ms: f_remaining_ms, owners: f_owners, tiers: f_tiers })
    }
}

impl Message for UnitSettlerImprovementInfo {
    const OPCODE: u16 = 0x08B6;
    const NAME: &'static str = "UnitSettlerImprovementInfo";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08B7 SettlerHubValues (S2C).
///
/// Spec: `spec/protocol/0x08B7-PathMessage08B7.md` (status verified).
///
/// Client functions: read `FUN_1400981c0`; handler `FUN_140611eb0 (spec front matter)`; dispatch_case `0x1403eed52 (spec front matter)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettlerHubValues {
    /// PathSettlerHub row id.
    /// Wire: 14 bits.
    pub hub_id: u16,
    /// The hub's three avenue values (hub+0x60 / +0x64 / +0x68), shown by GetSettlerHubValues against maxAvenueEconomy / maxAvenueSecurity / maxAvenueQualityOfLife, in that order (order inferred).
    pub avenue_values: [u32; 3],
}

impl Wire for SettlerHubValues {
    const MIN_BITS: usize = 14 + 3 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.hub_id as u64, 14, "SettlerHubValues.hub_id")?;
        for e in self.avenue_values.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_hub_id = r.read_bits(14)? as u16;
        let f_avenue_values = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { hub_id: f_hub_id, avenue_values: f_avenue_values })
    }
}

impl Message for SettlerHubValues {
    const OPCODE: u16 = 0x08B7;
    const NAME: &'static str = "SettlerHubValues";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08B8 UnitPath (S2C).
///
/// Spec: `spec/protocol/0x08B8-UnitPath.md` (status verified).
///
/// Client functions: read `FUN_140098220`; dispatch_case `0x1403edc48`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitPath {
    /// The player unit. Send it for every player unit, the LOCAL one included (the episode-complete test reads the local unit's path), after the unit exists.
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 0 Soldier, 1 Settler, 2 Scientist, 3 Explorer. This message is the only writer of a unit's path on the client (0x7FFFFFFF until it arrives); Unit:GetPlayerPathType reads it.
    /// Wire: 3 bits.
    pub path: u8,
}

impl Wire for UnitPath {
    const MIN_BITS: usize = 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.path as u64, 3, "UnitPath.path")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_path = r.read_bits(3)? as u8;
        Ok(Self { unit_id: f_unit_id, path: f_path })
    }
}

impl Message for UnitPath {
    const OPCODE: u16 = 0x08B8;
    const NAME: &'static str = "UnitPath";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08C7 VehiclePassengerRemoved (S2C).
///
/// Spec: `spec/protocol/0x08C7-VehiclePassengerRemove.md` (status verified).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_14047b9b0 then FUN_14047bac0 (world dispatcher case 0x1403ed5f9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VehiclePassengerRemoved {
    /// Wire: 32 bits.
    pub vehicle_unit_id: u32,
    /// its seat is removed; the passenger's link is cleared (seat type 3) and, for the local player, the Lua event Mount(false) fires
    /// Wire: 32 bits.
    pub passenger_unit_id: u32,
}

impl Wire for VehiclePassengerRemoved {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.vehicle_unit_id as u64, 32);
        w.put(self.passenger_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_vehicle_unit_id = r.read_bits(32)? as u32;
        let f_passenger_unit_id = r.read_bits(32)? as u32;
        Ok(Self { vehicle_unit_id: f_vehicle_unit_id, passenger_unit_id: f_passenger_unit_id })
    }
}

impl Message for VehiclePassengerRemoved {
    const OPCODE: u16 = 0x08C7;
    const NAME: &'static str = "VehiclePassengerRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08F4 UnitIndexedValue (S2C).
///
/// Spec: `spec/protocol/0x08F4-UnitIndexedValue.md` (status derived).
///
/// Client functions: read `FUN_140097620`; dispatch_case `0x1403ed7a3`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitIndexedValue {
    /// Lookup key passed to `FUN_1403d90d0`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Client applies indices 0–23
    /// Wire: 5 bits.
    pub index: u8,
    /// Stored at unit offset `0x510 + 4 × index`
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for UnitIndexedValue {
    const MIN_BITS: usize = 32 + 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.index as u64, 5, "UnitIndexedValue.index")?;
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_index = r.read_bits(5)? as u8;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, index: f_index, value: f_value })
    }
}

impl Message for UnitIndexedValue {
    const OPCODE: u16 = 0x08F4;
    const NAME: &'static str = "UnitIndexedValue";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08F5 UnitStealth (S2C).
///
/// Spec: `spec/protocol/0x08F5-UnitStealth.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `world dispatcher case 0x1403edea5 -> FUN_14047dcf0 (CUnit vtable+0xb0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitStealth {
    /// target world unit ID (+0x00, resolved via FUN_1403d90d0); unknown IDs are ignored [code]
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 1 = enter stealth, 0 = exit stealth (+0x04, passed to FUN_14047dcf0(unit, stealthed)) [code]
    pub stealthed: bool,
}

impl Wire for UnitStealth {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.stealthed);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_stealthed = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, stealthed: f_stealthed })
    }
}

impl Message for UnitStealth {
    const OPCODE: u16 = 0x08F5;
    const NAME: &'static str = "UnitStealth";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0902 UnitUnaware (S2C).
///
/// Spec: `spec/protocol/0x0902-UnitUnaware.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1403dc650 (world dispatcher case 0x1403edab9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitUnaware {
    /// creature unit ID returning to unaware state (+0x00, resolved via FUN_1403d90d0)
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for UnitUnaware {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id })
    }
}

impl Message for UnitUnaware {
    const OPCODE: u16 = 0x0902;
    const NAME: &'static str = "UnitUnaware";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0905 UnitModelUpdate (S2C).
///
/// Spec: `spec/protocol/0x0905-UnitModelUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400982d0`; handler `FUN_1403dbb70 (world dispatcher case 0x1403ed8db)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitModelUpdate {
    /// target unit ID (+0x00) [code]
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 5-bit Race.tbl ID (+0x04, passed to FUN_14045a840) [code][table]
    /// Wire: 5 bits.
    pub race_id: u8,
    /// 2-bit gender enum (+0x08, passed to FUN_14045a8f0) [code]
    /// Wire: 2 bits.
    pub gender: u8,
    /// 18-bit Creature2.tbl row ID (+0x0c, resolved via FUN_1404835c0 into unit+0x18 / unit+0x20) [code][table]
    /// Wire: 18 bits.
    pub creature_id: u32,
    /// 17-bit Creature2DisplayInfo.tbl row ID (+0x10, resolved via FUN_14047c210 into unit+0xd08; 0 clears) [code][table]
    /// Wire: 17 bits.
    pub display_info_id: u32,
    /// 15-bit Creature2OutfitInfo.tbl row ID (+0x14, resolved via FUN_14047c320 into unit+0xd10; 0 clears) [code][table]
    /// Wire: 15 bits.
    pub outfit_info_id: u16,
    /// 32-bit value (+0x18, read via FUN_14006c1c0; unread by FUN_1403dbb70) [code][unproven]
    /// Wire: 32 bits.
    pub unknown_18: u32,
    /// 1-bit morph/disguise flag (+0x1c, stored at unit+0xf0; when 1, suppresses player ModelBone sliders unit+0xd28 in FUN_140466ec0) [code]
    pub is_morphed: bool,
    /// equipment/costume visual records (*( +0x28), FUN_1400ab890 -> FUN_140466d20) [code][table]
    pub visuals: Vec<Visual16>,
}

impl Wire for UnitModelUpdate {
    const MIN_BITS: usize = 32 + 5 + 2 + 18 + 17 + 15 + 32 + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.race_id as u64, 5, "UnitModelUpdate.race_id")?;
        w.write_uint(self.gender as u64, 2, "UnitModelUpdate.gender")?;
        w.write_uint(self.creature_id as u64, 18, "UnitModelUpdate.creature_id")?;
        w.write_uint(self.display_info_id as u64, 17, "UnitModelUpdate.display_info_id")?;
        w.write_uint(self.outfit_info_id as u64, 15, "UnitModelUpdate.outfit_info_id")?;
        w.put(self.unknown_18 as u64, 32);
        w.write_bool(self.is_morphed);
        let n_visual_count = self.visuals.len();
        w.write_count(n_visual_count, 32, "UnitModelUpdate.visual_count")?;
        for e in self.visuals.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_race_id = r.read_bits(5)? as u8;
        let f_gender = r.read_bits(2)? as u8;
        let f_creature_id = r.read_bits(18)? as u32;
        let f_display_info_id = r.read_bits(17)? as u32;
        let f_outfit_info_id = r.read_bits(15)? as u16;
        let f_unknown_18 = r.read_bits(32)? as u32;
        let f_is_morphed = r.read_bool()?;
        let n_visual_count = r.read_count(32, <Visual16 as Wire>::MIN_BITS, "UnitModelUpdate.visual_count")?;
        let mut f_visuals = Vec::with_capacity(n_visual_count);
        for _ in 0..n_visual_count { f_visuals.push(Visual16::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, race_id: f_race_id, gender: f_gender, creature_id: f_creature_id, display_info_id: f_display_info_id, outfit_info_id: f_outfit_info_id, unknown_18: f_unknown_18, is_morphed: f_is_morphed, visuals: f_visuals })
    }
}

impl Message for UnitModelUpdate {
    const OPCODE: u16 = 0x0905;
    const NAME: &'static str = "UnitModelUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0908 UnitTargetThreat (S2C).
///
/// Spec: `spec/protocol/0x0908-UnitTargetThreat.md` (status derived).
///
/// Client functions: read `FUN_140080bf0`; handler `FUN_1403db7f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitTargetThreat {
    /// the subject unit (a creature); unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// the unit's new current target (unit+0x108, Unit:GetTarget), and the key of its threat entry; 0 = no target
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// non-zero: the target is on the unit's threat map (hostile to it whatever the factions); 0: erases that key
    /// Wire: 32 bits.
    pub aggro_value: u32,
}

impl Wire for UnitTargetThreat {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        w.put(self.aggro_value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_aggro_value = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, target_unit_id: f_target_unit_id, aggro_value: f_aggro_value })
    }
}

impl Message for UnitTargetThreat {
    const OPCODE: u16 = 0x0908;
    const NAME: &'static str = "UnitTargetThreat";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0909 TargetThreatList (S2C).
///
/// Spec: `spec/protocol/0x0909-TargetThreatList.md` (status derived).
///
/// Client functions: read `FUN_140098080`; handler `FUN_14055c0f0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TargetThreatList {
    /// the unit whose threat table this is; dropped unless it is the viewer's current target
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// up to five unit ids on its threat table, packed from index 0; the first 0 ends the list
    pub threat_unit_ids: [u32; 5],
    /// the parallel threat amounts (Lua reads them as signed 32-bit)
    pub threat_values: [u32; 5],
}

impl Wire for TargetThreatList {
    const MIN_BITS: usize = 32 + 5 * (32) + 5 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        for e in self.threat_unit_ids.iter() {
            w.put(*e as u64, 32);
        }
        for e in self.threat_values.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_threat_unit_ids = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_threat_values = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { unit_id: f_unit_id, threat_unit_ids: f_threat_unit_ids, threat_values: f_threat_values })
    }
}

impl Message for TargetThreatList {
    const OPCODE: u16 = 0x0909;
    const NAME: &'static str = "TargetThreatList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x090A UnitThreatEntry (S2C).
///
/// Spec: `spec/protocol/0x090A-UnitThreatEntry.md` (status derived).
///
/// Client functions: read `FUN_140080bf0`; handler `world dispatcher case 0x1403ed698: FUN_1403d90d0, then FUN_14045bdc0(unit, other_unit_id, aggro_value)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitThreatEntry {
    /// the subject unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// the key in the unit's threat map (unit+0x148); the unit's current target is not changed
    /// Wire: 32 bits.
    pub other_unit_id: u32,
    /// non-zero inserts or updates (hostile to other_unit_id); 0 erases
    /// Wire: 32 bits.
    pub aggro_value: u32,
}

impl Wire for UnitThreatEntry {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.other_unit_id as u64, 32);
        w.put(self.aggro_value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_other_unit_id = r.read_bits(32)? as u32;
        let f_aggro_value = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, other_unit_id: f_other_unit_id, aggro_value: f_aggro_value })
    }
}

impl Message for UnitThreatEntry {
    const OPCODE: u16 = 0x090A;
    const NAME: &'static str = "UnitThreatEntry";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x090B VendorItems (S2C).
///
/// Spec: `spec/protocol/0x090B-VendorItems.md` (status derived).
///
/// Client functions: read `FUN_140097ca0 (item record FUN_140097ae0)`; handler `FUN_1403db9a0 (world dispatcher case 0x1403ed76b)`; uses `FUN_14047aba0 (add an item), FUN_14047b160 (update one item), FUN_14047b500 (add a category); Lua `Unit:GetVendorItems` FUN_14065a560, `Unit:GetVendorGroups` FUN_14065a310, price table FUN_140659eb0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VendorItems {
    /// the vendor unit. The message is ignored unless it equals the unit of the open interaction (world+0x6640, set by the 0x07EA the client just sent) and the unit exists
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// when non-empty, replaces the unit's category list (`GetVendorGroups`)
    pub categories: Vec<VendorCategory>,
    /// stock entries (`GetVendorItems`)
    pub items: Vec<VendorItem>,
    /// unit+0x36DC (default 1.0). Applied to an item's buy prices when the price's currency type is 1; `Item:GetBuyPrice` uses it
    pub buy_price_multiplier: f32,
    /// unit+0x36E0 (default 1.0). Applied to sell prices the same way; `Item:GetSellPrice` uses it
    pub sell_price_multiplier: f32,
    /// 1 = fire `InvokeVendorWindow(unit)`: the Vendor addon opens
    pub open_window: bool,
    /// 1 = `items` always replaces the whole list. With 0 (and `open_window` 0) a message with exactly one item updates or adds that one item
    pub full_list: bool,
    /// only read when `open_window` is 1: the interaction is closed instead (FUN_1403a71f0(world, 0, 0x65, 1): `CloseVendorWindow`, C2S 0x07EA {0, 0x65}) and the rest of the message is dropped
    pub cancel_open: bool,
}

impl Wire for VendorItems {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 1 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        let n_category_count = self.categories.len();
        w.write_count(n_category_count, 32, "VendorItems.category_count")?;
        for e in self.categories.iter() {
            (*e).encode(w)?;
        }
        let n_item_count = self.items.len();
        w.write_count(n_item_count, 32, "VendorItems.item_count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        w.write_f32(self.buy_price_multiplier);
        w.write_f32(self.sell_price_multiplier);
        w.write_bool(self.open_window);
        w.write_bool(self.full_list);
        w.write_bool(self.cancel_open);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let n_category_count = r.read_count(32, <VendorCategory as Wire>::MIN_BITS, "VendorItems.category_count")?;
        let mut f_categories = Vec::with_capacity(n_category_count);
        for _ in 0..n_category_count { f_categories.push(VendorCategory::decode(r)?); }
        let n_item_count = r.read_count(32, <VendorItem as Wire>::MIN_BITS, "VendorItems.item_count")?;
        let mut f_items = Vec::with_capacity(n_item_count);
        for _ in 0..n_item_count { f_items.push(VendorItem::decode(r)?); }
        let f_buy_price_multiplier = r.read_f32()?;
        let f_sell_price_multiplier = r.read_f32()?;
        let f_open_window = r.read_bool()?;
        let f_full_list = r.read_bool()?;
        let f_cancel_open = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, categories: f_categories, items: f_items, buy_price_multiplier: f_buy_price_multiplier, sell_price_multiplier: f_sell_price_multiplier, open_window: f_open_window, full_list: f_full_list, cancel_open: f_cancel_open })
    }
}

impl Message for VendorItems {
    const OPCODE: u16 = 0x090B;
    const NAME: &'static str = "VendorItems";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x090F CostumeUnlockItemFromInventory (C2S).
///
/// Spec: `spec/protocol/0x090F-CostumeUnlockItemFromInventory.md` (status derived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeUnlockItemFromInventory {
    pub item_location: ItemLocation,
}

impl Wire for CostumeUnlockItemFromInventory {
    const MIN_BITS: usize = <ItemLocation as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.item_location.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_location = ItemLocation::decode(r)?;
        Ok(Self { item_location: f_item_location })
    }
}

impl Message for CostumeUnlockItemFromInventory {
    const OPCODE: u16 = 0x090F;
    const NAME: &'static str = "CostumeUnlockItemFromInventory";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0914 AbilityCharges (S2C).
///
/// Spec: `spec/protocol/0x0914-AbilityCharges.md` (status verified).
///
/// Client functions: read `FUN_140095ed0`; handler `FUN_1405a6c90 (world dispatcher case 0x1403ef339)`; reader of the state `Lua `Spell:GetAbilityCharges` FUN_1405edff0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityCharges {
    /// the ability (key of the charge map at world+0x6d98; resolved to the player's current tier with FUN_1403bad30)
    /// Wire: 18 bits.
    pub spell4_base_id: u32,
    /// charges available now; clamped to the ability's maximum (`Spell4.abilityChargeCount` plus bonuses, FUN_1405a76a0)
    /// Wire: 32 bits.
    pub charges: u32,
}

impl Wire for AbilityCharges {
    const MIN_BITS: usize = 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_base_id as u64, 18, "AbilityCharges.spell4_base_id")?;
        w.put(self.charges as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_base_id = r.read_bits(18)? as u32;
        let f_charges = r.read_bits(32)? as u32;
        Ok(Self { spell4_base_id: f_spell4_base_id, charges: f_charges })
    }
}

impl Message for AbilityCharges {
    const OPCODE: u16 = 0x0914;
    const NAME: &'static str = "AbilityCharges";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0919 PlayerCounterUpdate (S2C).
///
/// Spec: `spec/protocol/0x0919-PlayerCounterUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008d3b0`; handler `FUN_1403c70e0 (world dispatcher case 0x1403ec9ed)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerCounterUpdate {
    /// 0..21 -> FUN_1403b5730(world, type + 1, value); 22 -> world+0x1b40; 23..28 -> FUN_1403c7ac0 (`CombatMomentum`); 29 -> world+0x1b58 (64-bit); 30 -> world+0x1670 (64-bit); others log an error
    /// Wire: 5 bits.
    pub r#type: u8,
    /// the new value
    /// Wire: 64 bits.
    pub value: u64,
    /// not traced
    /// Wire: 32 bits.
    pub unknown_10: u32,
    /// not traced
    /// Wire: 32 bits.
    pub unknown_14: u32,
}

impl Wire for PlayerCounterUpdate {
    const MIN_BITS: usize = 5 + 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.r#type as u64, 5, "PlayerCounterUpdate.type")?;
        w.put(self.value as u64, 64);
        w.put(self.unknown_10 as u64, 32);
        w.put(self.unknown_14 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_type = r.read_bits(5)? as u8;
        let f_value = r.read_bits(64)? as u64;
        let f_unknown_10 = r.read_bits(32)? as u32;
        let f_unknown_14 = r.read_bits(32)? as u32;
        Ok(Self { r#type: f_type, value: f_value, unknown_10: f_unknown_10, unknown_14: f_unknown_14 })
    }
}

impl Message for PlayerCounterUpdate {
    const OPCODE: u16 = 0x0919;
    const NAME: &'static str = "PlayerCounterUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x092C RewardProperties (S2C).
///
/// Spec: `spec/protocol/0x092C-RewardProperties.md` (status derived).
///
/// Client functions: read `FUN_140097800`; handler `FUN_1403ab820`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardProperties {
    /// upserted into world+0x1c00 by (property_id, object_id); omitted keys are kept
    pub entries: Vec<RewardPropertyEntry>,
}

impl Wire for RewardProperties {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 8, "RewardProperties.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(8, <RewardPropertyEntry as Wire>::MIN_BITS, "RewardProperties.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(RewardPropertyEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for RewardProperties {
    const OPCODE: u16 = 0x092C;
    const NAME: &'static str = "RewardProperties";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x092F PlayerHealth (S2C).
///
/// Spec: `spec/protocol/0x092F-PlayerHealth.md` (status derived).
///
/// Client functions: read `FUN_1400974d0`; handler `FUN_1403da0b0 (world dispatcher case 0x1403ed44a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerHealth {
    /// must be the local player's unit
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// new current health (unit vtable +0x50 = set health; `unit:GetHealth()` reads it through vtable +0x40)
    /// Wire: 32 bits.
    pub health: u32,
    /// why it changed. Bit 0x40: the loss is shown as a damage floater (`DamageOrHealingDone` with type 6); bit 0x200: the same with type 7 and `Breath_FlashEvent(health / max)`. Other bits are not read
    /// Wire: 18 bits.
    pub flags: u32,
}

impl Wire for PlayerHealth {
    const MIN_BITS: usize = 32 + 32 + 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.health as u64, 32);
        w.write_uint(self.flags as u64, 18, "PlayerHealth.flags")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_health = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(18)? as u32;
        Ok(Self { unit_id: f_unit_id, health: f_health, flags: f_flags })
    }
}

impl Message for PlayerHealth {
    const OPCODE: u16 = 0x092F;
    const NAME: &'static str = "PlayerHealth";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0933 UnitItemVisuals (S2C).
///
/// Spec: `spec/protocol/0x0933-UnitVisualSlotsUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400978c0`; handler `FUN_1403da490 (world dispatcher case 0x1403ed662)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitItemVisuals {
    /// the unit whose item visuals change (an unknown id is dropped)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// the 0x0262 entries_b8 record (reader FUN_1400ab890: 7 bits ItemSlot, 15 bits ItemDisplay, 14 bits ItemColorSet, 32 bits dye); each goes to FUN_140466d20(unit, slot, display, dye). Display 0 empties the slot
    pub visuals: Vec<RegisterUnitEntriesB8>,
}

impl Wire for UnitItemVisuals {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        let n_count = self.visuals.len();
        w.write_count(n_count, 32, "UnitItemVisuals.count")?;
        for e in self.visuals.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let n_count = r.read_count(32, <RegisterUnitEntriesB8 as Wire>::MIN_BITS, "UnitItemVisuals.count")?;
        let mut f_visuals = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_visuals.push(RegisterUnitEntriesB8::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, visuals: f_visuals })
    }
}

impl Message for UnitItemVisuals {
    const OPCODE: u16 = 0x0933;
    const NAME: &'static str = "UnitItemVisuals";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0934 UnitAffiliationUpdate (S2C).
///
/// Spec: `spec/protocol/0x0934-UnitAffiliationUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007ad00`; handler `FUN_14045ab70 (world dispatcher case 0x1403ed9bf)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitAffiliationUpdate {
    /// target unit ID (`+0x00`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 14-bit Faction2 ID resolved and stored at `unit + 0x118` (`+0x04`; `0` clears `unit + 0x118`)
    /// Wire: 14 bits.
    pub entry_id: u16,
}

impl Wire for UnitAffiliationUpdate {
    const MIN_BITS: usize = 32 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.entry_id as u64, 14, "UnitAffiliationUpdate.entry_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_entry_id = r.read_bits(14)? as u16;
        Ok(Self { unit_id: f_unit_id, entry_id: f_entry_id })
    }
}

impl Message for UnitAffiliationUpdate {
    const OPCODE: u16 = 0x0934;
    const NAME: &'static str = "UnitAffiliationUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0935 UnitStatFloat (S2C).
///
/// Spec: `spec/protocol/0x0935-UnitStatFloat.md` (status verified).
///
/// Client functions: read `FUN_1400975b0`; handler `world dispatcher case 0x1403ed517 -> FUN_1403d9a60(world, unit, index, 0, value)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitStatFloat {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Index (5 bits) as the shared handler FUN_1403d9a60 switches on it: 1 = the value `unit:GetFocus()` returns (unit+0x218, float); 2..9 = `unit:GetResource(0..7)` (floats at unit+0x21c..0x238); 23, 24, 25 = `GetResource(8..10)` (unit+0x23c..0x244); 10 = level (unit vtable +0x30 -> unit+0x38); 11 = unit vtable +0x38 (second level value, unit+0x3c: the one `GetLevel` prefers when non-zero); 15 = FUN_140470650; 17 = FUN_14045ad90 (unit+0x138); 19 = unit vtable +0x68 (float); 20 = shield (unit vtable +0x80; `GetShieldCapacity` reads vtable +0x70); 21 = interrupt armor (unit+0x4b0, clamped to the unit's maximum from properties; `GetInterruptArmorValue`); 22 = absorption (unit vtable +0x98; `GetAbsorptionValue` reads vtable +0x88); 26 = healing absorption (unit+0x50; `GetHealingAbsorptionValue`). 0 (health, by position in the list) and the other values are accepted and ignored by the switch
    /// Wire: 5 bits.
    pub stat: u8,
    /// the new value
    pub value: f32,
}

impl Wire for UnitStatFloat {
    const MIN_BITS: usize = 32 + 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.stat as u64, 5, "UnitStatFloat.stat")?;
        w.write_f32(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_stat = r.read_bits(5)? as u8;
        let f_value = r.read_f32()?;
        Ok(Self { unit_id: f_unit_id, stat: f_stat, value: f_value })
    }
}

impl Message for UnitStatFloat {
    const OPCODE: u16 = 0x0935;
    const NAME: &'static str = "UnitStatFloat";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0937 UnitHealth (S2C).
///
/// Spec: `spec/protocol/0x0937-UnitHealth.md` (status verified).
///
/// Client functions: read `FUN_14007ea30`; handler `FUN_1403da270 (world dispatcher case 0x1403ed45c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitHealth {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// new current health (unit vtable +0x50)
    /// Wire: 32 bits.
    pub health: u32,
    /// when set and `health` is 0 the client marks the unit dead at once (FUN_14045ec90(unit, 1)), without waiting for [0x088C](0x088C-UnitDeathState.md)
    pub dead_at_zero: bool,
}

impl Wire for UnitHealth {
    const MIN_BITS: usize = 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.health as u64, 32);
        w.write_bool(self.dead_at_zero);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_health = r.read_bits(32)? as u32;
        let f_dead_at_zero = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, health: f_health, dead_at_zero: f_dead_at_zero })
    }
}

impl Message for UnitHealth {
    const OPCODE: u16 = 0x0937;
    const NAME: &'static str = "UnitHealth";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0938 UnitStatInteger (S2C).
///
/// Spec: `spec/protocol/0x0938-UnitStatInteger.md` (status verified).
///
/// Client functions: read `FUN_140097620`; handler `world dispatcher case 0x1403ed54e -> FUN_1403d9a60(world, unit, index, value, 0.0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitStatInteger {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Index (5 bits) as the shared handler FUN_1403d9a60 switches on it: 1 = the value `unit:GetFocus()` returns (unit+0x218, float); 2..9 = `unit:GetResource(0..7)` (floats at unit+0x21c..0x238); 23, 24, 25 = `GetResource(8..10)` (unit+0x23c..0x244); 10 = level (unit vtable +0x30 -> unit+0x38); 11 = unit vtable +0x38 (second level value, unit+0x3c: the one `GetLevel` prefers when non-zero); 15 = FUN_140470650; 17 = FUN_14045ad90 (unit+0x138); 19 = unit vtable +0x68 (float); 20 = shield (unit vtable +0x80; `GetShieldCapacity` reads vtable +0x70); 21 = interrupt armor (unit+0x4b0, clamped to the unit's maximum from properties; `GetInterruptArmorValue`); 22 = absorption (unit vtable +0x98; `GetAbsorptionValue` reads vtable +0x88); 26 = healing absorption (unit+0x50; `GetHealingAbsorptionValue`). 0 (health, by position in the list) and the other values are accepted and ignored by the switch
    /// Wire: 5 bits.
    pub stat: u8,
    /// the new value
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for UnitStatInteger {
    const MIN_BITS: usize = 32 + 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.stat as u64, 5, "UnitStatInteger.stat")?;
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_stat = r.read_bits(5)? as u8;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, stat: f_stat, value: f_value })
    }
}

impl Message for UnitStatInteger {
    const OPCODE: u16 = 0x0938;
    const NAME: &'static str = "UnitStatInteger";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x093A UnitProperties (S2C).
///
/// Spec: `spec/protocol/0x093A-UnitProperties.md` (status verified).
///
/// Client functions: read `FUN_140097710`; handler `FUN_1403da360 (world dispatcher case 0x1403ed63a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitProperties {
    /// the unit; unknown ids are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// see [UnitPropertyValue](_STRUCTS.md#unitpropertyvalue)
    pub properties: Vec<UnitPropertyValue>,
}

impl Wire for UnitProperties {
    const MIN_BITS: usize = 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        let n_property_count = self.properties.len();
        w.write_count(n_property_count, 8, "UnitProperties.property_count")?;
        for e in self.properties.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let n_property_count = r.read_count(8, <UnitPropertyValue as Wire>::MIN_BITS, "UnitProperties.property_count")?;
        let mut f_properties = Vec::with_capacity(n_property_count);
        for _ in 0..n_property_count { f_properties.push(UnitPropertyValue::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, properties: f_properties })
    }
}

impl Message for UnitProperties {
    const OPCODE: u16 = 0x093A;
    const NAME: &'static str = "UnitProperties";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x093C UnitPostureStateUpdate (S2C).
///
/// Spec: `spec/protocol/0x093C-UnitPostureStateUpdate.md` (status derived).
///
/// Client functions: read `FUN_140097540`; handler `FUN_14045bf30 (world dispatcher case 0x1403edaf8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitPostureStateUpdate {
    /// the unit
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// posture state 0..13 (unit+0x1b8, the previous at unit+0x1bc): 3 AP_State0 (a Door unit bound to a world prop: closed, its collision on), 4 AP_State1 (open, collision off; 3 -> 4 plays the dissolve)
    /// Wire: 4 bits.
    pub state_enum: u8,
    /// an Emotes.tbl row when state_enum is 7, else an auxiliary state parameter (unit+0x1cc)
    /// Wire: 14 bits.
    pub visual_or_emote_id: u16,
}

impl Wire for UnitPostureStateUpdate {
    const MIN_BITS: usize = 32 + 4 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.state_enum as u64, 4, "UnitPostureStateUpdate.state_enum")?;
        w.write_uint(self.visual_or_emote_id as u64, 14, "UnitPostureStateUpdate.visual_or_emote_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_state_enum = r.read_bits(4)? as u8;
        let f_visual_or_emote_id = r.read_bits(14)? as u16;
        Ok(Self { unit_id: f_unit_id, state_enum: f_state_enum, visual_or_emote_id: f_visual_or_emote_id })
    }
}

impl Message for UnitPostureStateUpdate {
    const OPCODE: u16 = 0x093C;
    const NAME: &'static str = "UnitPostureStateUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x093D UnitStatMax (S2C).
///
/// Spec: `spec/protocol/0x093D-UnitStatMax.md` (status derived).
///
/// Client functions: read `FUN_140097690`; handler `world dispatcher case 0x1403ed56a`; uses `FUN_1403d90d0, FUN_1403d9a60, FUN_14045e720, FUN_140466510, FUN_14064fbe0, FUN_14064fd10, FUN_140653fc0, FUN_1406054d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitStatMax {
    /// target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]`
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 5-bit stat index `0..26` (`+0x04`; values `> 26` are ignored at `0x1403ed589`), matching the `stat` enum of [0x0938](0x0938-UnitStatInteger.md) / [0x0935](0x0935-UnitStatFloat.md) `[code]`
    /// Wire: 5 bits.
    pub stat: u8,
    /// base value stored at `*(f32 *)(unit + 0xbe8 + stat * 8)` (`+0x08`) `[code]`
    pub base_value: f32,
    /// effective value stored at `*(f32 *)(unit + 0xbec + stat * 8)` (`+0x0c`) `[code]`
    pub value: f32,
}

impl Wire for UnitStatMax {
    const MIN_BITS: usize = 32 + 5 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.stat as u64, 5, "UnitStatMax.stat")?;
        w.write_f32(self.base_value);
        w.write_f32(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_stat = r.read_bits(5)? as u8;
        let f_base_value = r.read_f32()?;
        let f_value = r.read_f32()?;
        Ok(Self { unit_id: f_unit_id, stat: f_stat, base_value: f_base_value, value: f_value })
    }
}

impl Message for UnitStatMax {
    const OPCODE: u16 = 0x093D;
    const NAME: &'static str = "UnitStatMax";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0943 ItemUseRequest (C2S).
///
/// Spec: `spec/protocol/0x0943-ItemUseRequest.md` (status verified).
///
/// Client functions: write `FUN_1400937b0`; size `FUN_1400937a0`; sender `FUN_140398cc0`; callers `FUN_1403998e0 (use an item: bag right-click, `DDUseItemWithInventory`, `DDUseItemWithTarget`, action-bar item shortcut FUN_14039d8c0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemUseRequest {
    /// client cast counter (cast+0x60), as in 0x009A
    /// Wire: 32 bits.
    pub client_cast_id: u32,
    /// the item being used
    pub item_location: ItemLocation,
    /// the cast's target (cast+0x158), 0 for none
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// a second item the first is used on; location 300, slot 0xFFFFFFFF when there is none
    pub target_item_location: ItemLocation,
    /// the stored ground-target position (world+0x6D10)
    pub position: Vector3,
}

impl Wire for ItemUseRequest {
    const MIN_BITS: usize = 32 + <ItemLocation as Wire>::MIN_BITS + 32 + <ItemLocation as Wire>::MIN_BITS + <Vector3 as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.client_cast_id as u64, 32);
        self.item_location.encode(w)?;
        w.put(self.target_unit_id as u64, 32);
        self.target_item_location.encode(w)?;
        self.position.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_client_cast_id = r.read_bits(32)? as u32;
        let f_item_location = ItemLocation::decode(r)?;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_target_item_location = ItemLocation::decode(r)?;
        let f_position = Vector3::decode(r)?;
        Ok(Self { client_cast_id: f_client_cast_id, item_location: f_item_location, target_unit_id: f_target_unit_id, target_item_location: f_target_item_location, position: f_position })
    }
}

impl Message for ItemUseRequest {
    const OPCODE: u16 = 0x0943;
    const NAME: &'static str = "ItemUseRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0966 AccountCurrencyList (S2C).
///
/// Spec: `spec/protocol/0x0966-AccountCurrencyList.md` (status derived).
///
/// Client functions: read `FUN_1400a0430`; handler `FUN_140005600 (types 1..3 skipped; fires AccountCurrencyChanged on normal addons only)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountCurrencyList {
    pub entries: Vec<AccountCurrencyEntry>,
}

impl Wire for AccountCurrencyList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "AccountCurrencyList.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <AccountCurrencyEntry as Wire>::MIN_BITS, "AccountCurrencyList.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(AccountCurrencyEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for AccountCurrencyList {
    const OPCODE: u16 = 0x0966;
    const NAME: &'static str = "AccountCurrencyList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0967 AccountCurrencyUpdate (S2C).
///
/// Spec: `spec/protocol/0x0967-AccountCurrencyUpdate.md` (status derived).
///
/// Client functions: read `FUN_140082110`; handler `FUN_140005730 (returns at once when total equals the balance; otherwise AccountCurrencyChanged on normal and protected addons)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountCurrencyUpdate {
    /// AccountCurrencyType.tbl id
    /// Wire: 5 bits.
    pub currency_type: u8,
    /// the new balance
    /// Wire: 64 bits.
    pub total: u64,
    /// Wire: 64 bits.
    pub base_gain: u64,
    /// Wire: 64 bits.
    pub bonus_gain: u64,
}

impl Wire for AccountCurrencyUpdate {
    const MIN_BITS: usize = 5 + 64 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.currency_type as u64, 5, "AccountCurrencyUpdate.currency_type")?;
        w.put(self.total as u64, 64);
        w.put(self.base_gain as u64, 64);
        w.put(self.bonus_gain as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_currency_type = r.read_bits(5)? as u8;
        let f_total = r.read_bits(64)? as u64;
        let f_base_gain = r.read_bits(64)? as u64;
        let f_bonus_gain = r.read_bits(64)? as u64;
        Ok(Self { currency_type: f_currency_type, total: f_total, base_gain: f_base_gain, bonus_gain: f_bonus_gain })
    }
}

impl Message for AccountCurrencyUpdate {
    const OPCODE: u16 = 0x0967;
    const NAME: &'static str = "AccountCurrencyUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x096D AccountItemList (S2C).
///
/// Spec: `spec/protocol/0x096D-AccountItemList.md` (status derived).
///
/// Client functions: read `FUN_140080630`; handler `FUN_140004ae0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountItemList {
    pub items: Vec<AccountItemRecord>,
}

impl Wire for AccountItemList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.items.len();
        w.write_count(n_count, 32, "AccountItemList.count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <AccountItemRecord as Wire>::MIN_BITS, "AccountItemList.count")?;
        let mut f_items = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_items.push(AccountItemRecord::decode(r)?); }
        Ok(Self { items: f_items })
    }
}

impl Message for AccountItemList {
    const OPCODE: u16 = 0x096D;
    const NAME: &'static str = "AccountItemList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x096E DailyLoginRewardState (S2C).
///
/// Spec: no file in `spec/protocol` yet; the layout below was read from the client functions listed. **PROVISIONAL**.
///
/// Client functions: read `FUN_140080810 (195 bits)`; handler `FUN_140005540 -> FUN_140006fc0 (DailyLoginUpdate)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DailyLoginRewardState {
    /// Wire: 32 bits.
    pub login_days: u32,
    /// Wire: 32 bits.
    pub unknown_04: u32,
    /// Wire: 32 bits.
    pub claimed_days: u32,
    /// Wire: 32 bits.
    pub unknown_0c: u32,
    /// Wire: 32 bits.
    pub rollover_ms: u32,
    pub days_until_key: f32,
    /// Wire: 3 bits.
    pub premium_key_status: u8,
}

impl Wire for DailyLoginRewardState {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.login_days as u64, 32);
        w.put(self.unknown_04 as u64, 32);
        w.put(self.claimed_days as u64, 32);
        w.put(self.unknown_0c as u64, 32);
        w.put(self.rollover_ms as u64, 32);
        w.write_f32(self.days_until_key);
        w.write_uint(self.premium_key_status as u64, 3, "DailyLoginRewardState.premium_key_status")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_login_days = r.read_bits(32)? as u32;
        let f_unknown_04 = r.read_bits(32)? as u32;
        let f_claimed_days = r.read_bits(32)? as u32;
        let f_unknown_0c = r.read_bits(32)? as u32;
        let f_rollover_ms = r.read_bits(32)? as u32;
        let f_days_until_key = r.read_f32()?;
        let f_premium_key_status = r.read_bits(3)? as u8;
        Ok(Self { login_days: f_login_days, unknown_04: f_unknown_04, claimed_days: f_claimed_days, unknown_0c: f_unknown_0c, rollover_ms: f_rollover_ms, days_until_key: f_days_until_key, premium_key_status: f_premium_key_status })
    }
}

impl Message for DailyLoginRewardState {
    const OPCODE: u16 = 0x096E;
    const NAME: &'static str = "DailyLoginRewardState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0970 AccountOperationResults (S2C).
///
/// Spec: `spec/protocol/0x0970-AccountOperationResults.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_140003fb0 case 0x970: AccountOperationResults(operation, result) on normal and protected addons`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountOperationResults {
    /// AccountItemLib.CodeEnumAccountOperation
    /// Wire: 32 bits.
    pub operation_type: u32,
    /// AccountItemLib.CodeEnumAccountOperationResult (0 Ok)
    /// Wire: 32 bits.
    pub result_code: u32,
}

impl Wire for AccountOperationResults {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.operation_type as u64, 32);
        w.put(self.result_code as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_operation_type = r.read_bits(32)? as u32;
        let f_result_code = r.read_bits(32)? as u32;
        Ok(Self { operation_type: f_operation_type, result_code: f_result_code })
    }
}

impl Message for AccountOperationResults {
    const OPCODE: u16 = 0x0970;
    const NAME: &'static str = "AccountOperationResults";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0973 AccountEntitlementUpdate (S2C).
///
/// Spec: `spec/protocol/0x0973-AccountEntitlementUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1400062c0(mgr, entry, 0): set; a raise prints the entitlement's name in chat; AccountEntitlementUpdate`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountEntitlementUpdate {
    /// Wire: 32 bits.
    pub entitlement_id: u32,
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for AccountEntitlementUpdate {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.entitlement_id as u64, 32);
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_entitlement_id = r.read_bits(32)? as u32;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { entitlement_id: f_entitlement_id, count: f_count })
    }
}

impl Message for AccountEntitlementUpdate {
    const OPCODE: u16 = 0x0973;
    const NAME: &'static str = "AccountEntitlementUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0975 AccountItemAdd (S2C).
///
/// Spec: `spec/protocol/0x0975-AccountItemAdd.md` (status derived).
///
/// Client functions: read `FUN_140080620`; handler `FUN_1400049b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountItemAdd {
    pub item: AccountItemRecord,
}

impl Wire for AccountItemAdd {
    const MIN_BITS: usize = <AccountItemRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.item.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item = AccountItemRecord::decode(r)?;
        Ok(Self { item: f_item })
    }
}

impl Message for AccountItemAdd {
    const OPCODE: u16 = 0x0975;
    const NAME: &'static str = "AccountItemAdd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0976 AccountPendingItemAdd (S2C).
///
/// Spec: `spec/protocol/0x0976-AccountPendingItemAdd.md` (status derived).
///
/// Client functions: read `FUN_140080500`; handler `FUN_140004470 -> FUN_140005bf0 (an empty group id goes to the ungrouped list the stock UI never shows)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountPendingItemAdd {
    pub item: AccountPendingItemRecord,
}

impl Wire for AccountPendingItemAdd {
    const MIN_BITS: usize = <AccountPendingItemRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.item.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item = AccountPendingItemRecord::decode(r)?;
        Ok(Self { item: f_item })
    }
}

impl Message for AccountPendingItemAdd {
    const OPCODE: u16 = 0x0976;
    const NAME: &'static str = "AccountPendingItemAdd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0977 AccountPendingItemsClear (S2C).
///
/// Spec: `spec/protocol/0x0977-AccountPendingItemsClear.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_140005a90`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountPendingItemsClear {
}

impl Wire for AccountPendingItemsClear {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for AccountPendingItemsClear {
    const OPCODE: u16 = 0x0977;
    const NAME: &'static str = "AccountPendingItemsClear";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0979 AccountPendingItemsList (S2C).
///
/// Spec: `spec/protocol/0x0979-AccountPendingItemsList.md` (status derived).
///
/// Client functions: read `FUN_140080510`; handler `FUN_140004540`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountPendingItemsList {
    pub items: Vec<AccountPendingItemRecord>,
}

impl Wire for AccountPendingItemsList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.items.len();
        w.write_count(n_count, 32, "AccountPendingItemsList.count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <AccountPendingItemRecord as Wire>::MIN_BITS, "AccountPendingItemsList.count")?;
        let mut f_items = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_items.push(AccountPendingItemRecord::decode(r)?); }
        Ok(Self { items: f_items })
    }
}

impl Message for AccountPendingItemsList {
    const OPCODE: u16 = 0x0979;
    const NAME: &'static str = "AccountPendingItemsList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x097C AccountItemRemove (S2C).
///
/// Spec: `spec/protocol/0x097C-AccountItemRemove.md` (status derived).
///
/// Client functions: read `FUN_1400806f0`; handler `FUN_140004c40`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountItemRemove {
    /// Wire: 64 bits.
    pub guid: u64,
}

impl Wire for AccountItemRemove {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.guid as u64, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guid = r.read_bits(64)? as u64;
        Ok(Self { guid: f_guid })
    }
}

impl Message for AccountItemRemove {
    const OPCODE: u16 = 0x097C;
    const NAME: &'static str = "AccountItemRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x097D AccountPendingItemGroupRemove (S2C).
///
/// Spec: `spec/protocol/0x097D-AccountPendingItemGroupRemove.md` (status derived).
///
/// Client functions: read `FUN_1400805d0`; handler `FUN_1400047c0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountPendingItemGroupRemove {
    pub group_id: WString,
    /// not read by the handler's callers we traced; 0
    pub unknown_claimed_flag: bool,
}

impl Wire for AccountPendingItemGroupRemove {
    const MIN_BITS: usize = 8 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.group_id, "AccountPendingItemGroupRemove.group_id")?;
        w.write_bool(self.unknown_claimed_flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_wstring("AccountPendingItemGroupRemove.group_id")?;
        let f_unknown_claimed_flag = r.read_bool()?;
        Ok(Self { group_id: f_group_id, unknown_claimed_flag: f_unknown_claimed_flag })
    }
}

impl Message for AccountPendingItemGroupRemove {
    const OPCODE: u16 = 0x097D;
    const NAME: &'static str = "AccountPendingItemGroupRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x097F AccountTier (S2C).
///
/// Spec: `spec/protocol/0x097F-AccountTier.md` (status derived).
///
/// Client functions: read `FUN_140080920`; handler `FUN_140003fb0 case 0x97f: mgr+0x208 = tier, then FUN_1404369d0 (PremiumTierChanged when it changed)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountTier {
    /// 0 Free, 1 Signature (Hybrid)
    /// Wire: 5 bits.
    pub tier: u8,
}

impl Wire for AccountTier {
    const MIN_BITS: usize = 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.tier as u64, 5, "AccountTier.tier")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_tier = r.read_bits(5)? as u8;
        Ok(Self { tier: f_tier })
    }
}

impl Message for AccountTier {
    const OPCODE: u16 = 0x097F;
    const NAME: &'static str = "AccountTier";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0987 StoreCatalogReady (S2C).
///
/// Spec: `spec/protocol/0x0987-StoreCatalogReady.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_14044b630 inline: builds the tree under root 26, the links, the expiry timer; IsStoreReady = 1`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreCatalogReady {
}

impl Wire for StoreCatalogReady {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for StoreCatalogReady {
    const OPCODE: u16 = 0x0987;
    const NAME: &'static str = "StoreCatalogReady";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0988 StoreCatalogHeader (S2C).
///
/// Spec: `spec/protocol/0x0988-StoreCatalogHeader.md` (status derived).
///
/// Client functions: read `FUN_1400a12d0`; handler `FUN_14044c170 (wipes the catalog, opens the build gate mgr+0x08)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreCatalogHeader {
    pub categories: Vec<StoreCategoryEntry>,
    /// 0 USD, 1 GBP, 2 EUR
    /// Wire: 3 bits.
    pub real_currency: u8,
    pub packages: Vec<StoreVirtualCurrencyPackage>,
}

impl Wire for StoreCatalogHeader {
    const MIN_BITS: usize = 32 + 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_category_count = self.categories.len();
        w.write_count(n_category_count, 32, "StoreCatalogHeader.category_count")?;
        for e in self.categories.iter() {
            (*e).encode(w)?;
        }
        w.write_uint(self.real_currency as u64, 3, "StoreCatalogHeader.real_currency")?;
        let n_package_count = self.packages.len();
        w.write_count(n_package_count, 32, "StoreCatalogHeader.package_count")?;
        for e in self.packages.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_category_count = r.read_count(32, <StoreCategoryEntry as Wire>::MIN_BITS, "StoreCatalogHeader.category_count")?;
        let mut f_categories = Vec::with_capacity(n_category_count);
        for _ in 0..n_category_count { f_categories.push(StoreCategoryEntry::decode(r)?); }
        let f_real_currency = r.read_bits(3)? as u8;
        let n_package_count = r.read_count(32, <StoreVirtualCurrencyPackage as Wire>::MIN_BITS, "StoreCatalogHeader.package_count")?;
        let mut f_packages = Vec::with_capacity(n_package_count);
        for _ in 0..n_package_count { f_packages.push(StoreVirtualCurrencyPackage::decode(r)?); }
        Ok(Self { categories: f_categories, real_currency: f_real_currency, packages: f_packages })
    }
}

impl Message for StoreCatalogHeader {
    const OPCODE: u16 = 0x0988;
    const NAME: &'static str = "StoreCatalogHeader";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0989 StoreCatalogUpdated (S2C).
///
/// Spec: `spec/protocol/0x0989-StoreCatalogUpdated.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_14044cf40 (IsStoreCatalogDirty = 1, StoreCatalogUpdated)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreCatalogUpdated {
}

impl Wire for StoreCatalogUpdated {
    const MIN_BITS: usize = 0;

    fn encode(&self, _w: &mut BitWriter) -> Result<(), EncodeError> {
        Ok(())
    }

    fn decode(_r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
}

impl Message for StoreCatalogUpdated {
    const OPCODE: u16 = 0x0989;
    const NAME: &'static str = "StoreCatalogUpdated";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x098B StoreCatalogOffers (S2C).
///
/// Spec: `spec/protocol/0x098B-StoreCatalogOffers.md` (status derived).
///
/// Client functions: read `FUN_1400a1400`; handler `FUN_14044b750 (appends; ignored unless 0x0988 opened the build)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreCatalogOffers {
    pub groups: Vec<StoreOfferGroup>,
}

impl Wire for StoreCatalogOffers {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_group_count = self.groups.len();
        w.write_count(n_group_count, 32, "StoreCatalogOffers.group_count")?;
        for e in self.groups.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_group_count = r.read_count(32, <StoreOfferGroup as Wire>::MIN_BITS, "StoreCatalogOffers.group_count")?;
        let mut f_groups = Vec::with_capacity(n_group_count);
        for _ in 0..n_group_count { f_groups.push(StoreOfferGroup::decode(r)?); }
        Ok(Self { groups: f_groups })
    }
}

impl Message for StoreCatalogOffers {
    const OPCODE: u16 = 0x098B;
    const NAME: &'static str = "StoreCatalogOffers";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x098C StorePurchaseOfferResult (S2C).
///
/// Spec: `spec/protocol/0x098C-StorePurchaseOfferResult.md` (status derived).
///
/// Client functions: read `FUN_14007e8f0`; handler `FUN_14044c780 (StorePurchaseOfferResult(success, error))`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorePurchaseOfferResult {
    pub success: bool,
    /// StorefrontLib.CodeEnumStoreError
    /// Wire: 5 bits.
    pub error_code: u8,
}

impl Wire for StorePurchaseOfferResult {
    const MIN_BITS: usize = 1 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.success);
        w.write_uint(self.error_code as u64, 5, "StorePurchaseOfferResult.error_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_success = r.read_bool()?;
        let f_error_code = r.read_bits(5)? as u8;
        Ok(Self { success: f_success, error_code: f_error_code })
    }
}

impl Message for StorePurchaseOfferResult {
    const OPCODE: u16 = 0x098C;
    const NAME: &'static str = "StorePurchaseOfferResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x098D StoreGiftOfferResult (S2C).
///
/// Spec: `spec/protocol/0x098D-StoreGiftOfferResult.md` (status derived).
///
/// Client functions: read `FUN_14007e8f0`; handler `FUN_14044c780 (shared with 0x098C)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreGiftOfferResult {
    pub success: bool,
    /// StorefrontLib.CodeEnumStoreError
    /// Wire: 5 bits.
    pub error_code: u8,
}

impl Wire for StoreGiftOfferResult {
    const MIN_BITS: usize = 1 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.success);
        w.write_uint(self.error_code as u64, 5, "StoreGiftOfferResult.error_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_success = r.read_bool()?;
        let f_error_code = r.read_bits(5)? as u8;
        Ok(Self { success: f_success, error_code: f_error_code })
    }
}

impl Message for StoreGiftOfferResult {
    const OPCODE: u16 = 0x098D;
    const NAME: &'static str = "StoreGiftOfferResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x098E StorePurchaseHistory (S2C).
///
/// Spec: `spec/protocol/0x098E-StorePurchaseHistory.md` (status derived).
///
/// Client functions: read `FUN_1400a15b0`; handler `FUN_14044c540`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorePurchaseHistory {
    pub entries: Vec<StoreHistoryEntry>,
}

impl Wire for StorePurchaseHistory {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.entries.len();
        w.write_count(n_count, 32, "StorePurchaseHistory.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <StoreHistoryEntry as Wire>::MIN_BITS, "StorePurchaseHistory.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(StoreHistoryEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for StorePurchaseHistory {
    const OPCODE: u16 = 0x098E;
    const NAME: &'static str = "StorePurchaseHistory";
    const DIRECTION: Direction = Direction::S2c;
}
