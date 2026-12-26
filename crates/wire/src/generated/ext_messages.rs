// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

//! Messages whose specs were written after the imported codec (`tools/gen_wire.py`).

use crate::bits::{BitReader, BitWriter};
use crate::error::{DecodeError, EncodeError};
use crate::wstring::WString;
use crate::{Direction, Message, Wire};
#[allow(unused_imports)]
use super::structs::*;
#[allow(unused_imports)]
use super::ext_structs::*;

/// 0x0070 MovementSendIntervalUpdate (S2C).
///
/// Spec: `spec/protocol/0x0070-MovementSendIntervalUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1403d1e10 (world dispatcher case 0x1403ef663)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MovementSendIntervalUpdate {
    /// desired movement send interval in milliseconds (`+0x00`; clamped `< 0x19 -> 0x19` (25 ms) and `> 1000 -> 1000` (1000 ms), stored in `DAT_140c3a004`)
    /// Wire: 32 bits.
    pub interval_ms: u32,
}

impl Wire for MovementSendIntervalUpdate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.interval_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_interval_ms = r.read_bits(32)? as u32;
        Ok(Self { interval_ms: f_interval_ms })
    }
}

impl Message for MovementSendIntervalUpdate {
    const OPCODE: u16 = 0x0070;
    const NAME: &'static str = "MovementSendIntervalUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0093 CancelCommodityOrder (C2S).
///
/// Spec: `spec/protocol/0x0093-CancelCommodityOrder.md` (status derived).
///
/// Client functions: write `FUN_14009a020`; sender `FUN_1406a1270 (CommodityOrder:Cancel)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CancelCommodityOrder {
    /// active `CommodityOrderRecord.order_id` (`+0x00`, must be nonzero)
    /// Wire: 64 bits.
    pub order_id: u64,
    /// `Item2.tbl` commodity item ID (`+0x08`)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// `1` for buy order, `0` for sell order (`+0x0c`)
    pub is_buy: bool,
}

impl Wire for CancelCommodityOrder {
    const MIN_BITS: usize = 64 + 18 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.order_id, 64);
        w.write_uint(self.item_id as u64, 18, "CancelCommodityOrder.item_id")?;
        w.write_bool(self.is_buy);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_order_id = r.read_bits(64)?;
        let f_item_id = r.read_bits(18)? as u32;
        let f_is_buy = r.read_bool()?;
        Ok(Self { order_id: f_order_id, item_id: f_item_id, is_buy: f_is_buy })
    }
}

impl Message for CancelCommodityOrder {
    const OPCODE: u16 = 0x0093;
    const NAME: &'static str = "CancelCommodityOrder";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0094 CancelItemAuction (C2S).
///
/// Spec: `spec/protocol/0x0094-CancelItemAuction.md` (status derived).
///
/// Client functions: write `FUN_14009ab70`; sender `FUN_1406a20c0 (ItemAuction:Cancel)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CancelItemAuction {
    /// `Item2.tbl` item ID (`+0x00`, `auction->item_id`)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// `ItemAuctionRecord.auction_id` to cancel (`+0x08`)
    /// Wire: 64 bits.
    pub auction_id: u64,
}

impl Wire for CancelItemAuction {
    const MIN_BITS: usize = 18 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "CancelItemAuction.item_id")?;
        w.put(self.auction_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        let f_auction_id = r.read_bits(64)?;
        Ok(Self { item_id: f_item_id, auction_id: f_auction_id })
    }
}

impl Message for CancelItemAuction {
    const OPCODE: u16 = 0x0094;
    const NAME: &'static str = "CancelItemAuction";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00A9 ChallengeSharedPrompt (S2C).
///
/// Spec: `spec/protocol/0x00A9-ChallengeSharedPrompt.md` (status derived).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_14048f960 (world dispatcher case 0x1403ef26a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeSharedPrompt {
    /// `Challenge.tbl` row ID (`+0x00`, `maxid = 834`)
    /// Wire: 14 bits.
    pub challenge_id: u16,
    /// world unit ID of the sharing player (`+0x04`)
    /// Wire: 32 bits.
    pub sharer_unit_id: u32,
}

impl Wire for ChallengeSharedPrompt {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.challenge_id as u64, 14, "ChallengeSharedPrompt.challenge_id")?;
        w.put(self.sharer_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_challenge_id = r.read_bits(14)? as u16;
        let f_sharer_unit_id = r.read_bits(32)? as u32;
        Ok(Self { challenge_id: f_challenge_id, sharer_unit_id: f_sharer_unit_id })
    }
}

impl Message for ChallengeSharedPrompt {
    const OPCODE: u16 = 0x00A9;
    const NAME: &'static str = "ChallengeSharedPrompt";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00AA ChallengeShareTimedOut (S2C).
///
/// Spec: `spec/protocol/0x00AA-ChallengeShareTimedOut.md` (status derived).
///
/// Client functions: read `FUN_14007a530`; handler `0x1403ef279 (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeShareTimedOut {
    /// `Challenge.tbl` row ID (`+0x00`, passed as `'i'` to `ChallengeShareTimedOut`)
    /// Wire: 14 bits.
    pub challenge_id: u16,
}

impl Wire for ChallengeShareTimedOut {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.challenge_id as u64, 14, "ChallengeShareTimedOut.challenge_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_challenge_id = r.read_bits(14)? as u16;
        Ok(Self { challenge_id: f_challenge_id })
    }
}

impl Message for ChallengeShareTimedOut {
    const OPCODE: u16 = 0x00AA;
    const NAME: &'static str = "ChallengeShareTimedOut";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00B5 LootMasterAssign (C2S).
///
/// Spec: `spec/protocol/0x00B5-LootMasterAssign.md` (status derived).
///
/// Client functions: write `FUN_140088c00`; sender `FUN_140700b30 (GameLib.AssignMasterLoot)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootMasterAssign {
    /// corpse/source unit ID owning the drop (`+0x00`, copied from `loot_entry + 0x2c`)
    /// Wire: 32 bits.
    pub owner_unit_id: u32,
    /// loot entry ID (`+0x04`, Lua `nLootId` looked up in `world + 0x7d90` map `+0x28`)
    /// Wire: 32 bits.
    pub loot_id: u32,
    /// recipient `(realm_id, character_id)` (`+0x08..+0x17`, copied from `unitLooter + 0x1a0/+0x1a8`)
    pub target: ItemCharacterIdentity,
}

impl Wire for LootMasterAssign {
    const MIN_BITS: usize = 32 + 32 + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.owner_unit_id as u64, 32);
        w.put(self.loot_id as u64, 32);
        self.target.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_owner_unit_id = r.read_bits(32)? as u32;
        let f_loot_id = r.read_bits(32)? as u32;
        let f_target = ItemCharacterIdentity::decode(r)?;
        Ok(Self { owner_unit_id: f_owner_unit_id, loot_id: f_loot_id, target: f_target })
    }
}

impl Message for LootMasterAssign {
    const OPCODE: u16 = 0x00B5;
    const NAME: &'static str = "LootMasterAssign";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x00CA ItemCharges (S2C).
///
/// Spec: `spec/protocol/0x00CA-ItemCharges.md` (status derived).
///
/// Client functions: read `FUN_14008de20`; handler `FUN_1403c0f90 (world dispatcher case 0x1403ef099)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemCharges {
    /// unique server instance ID of the item (`FUN_1403acbb0(world + 0xa0, item_guid)`)
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// new remaining charge count written to `item + 0x7c` (`ItemRecord.charges`)
    /// Wire: 32 bits.
    pub charges: u32,
}

impl Wire for ItemCharges {
    const MIN_BITS: usize = 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid, 64);
        w.put(self.charges as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)?;
        let f_charges = r.read_bits(32)? as u32;
        Ok(Self { item_guid: f_item_guid, charges: f_charges })
    }
}

impl Message for ItemCharges {
    const OPCODE: u16 = 0x00CA;
    const NAME: &'static str = "ItemCharges";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00D3 HideInstanceGameModeDialog (S2C).
///
/// Spec: `spec/protocol/0x00D3-HideInstanceGameModeDialog.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef82c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HideInstanceGameModeDialog {
    /// 32-bit value (`+0x00`, unread by `0x1403ef82c`; `[inferred]` portal `unit_id` matching `0x00D2` / `0x0164`)
    /// Wire: 32 bits.
    pub portal_unit_id: u32,
}

impl Wire for HideInstanceGameModeDialog {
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

impl Message for HideInstanceGameModeDialog {
    const OPCODE: u16 = 0x00D3;
    const NAME: &'static str = "HideInstanceGameModeDialog";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x00EE ElderPointsLimitReached (S2C).
///
/// Spec: `spec/protocol/0x00EE-ElderPointsLimitReached.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1403c9180 (world dispatcher case 0x1403eca4f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ElderPointsLimitReached {
}

impl Wire for ElderPointsLimitReached {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for ElderPointsLimitReached {
    const OPCODE: u16 = 0x00EE;
    const NAME: &'static str = "ElderPointsLimitReached";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0100 CountdownTimer (S2C).
///
/// Spec: `spec/protocol/0x0100-CountdownTimer.md` (status derived).
///
/// Client functions: read `FUN_14008e6d0`; handler `FUN_1403cb990 (world dispatcher case 0x1403ed2ad)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CountdownTimer {
    /// `1` to start/restart the countdown timer at `world + 0x7078` (`FUN_1406077d0`), `0` to cancel and free it (`+0x00`)
    pub active: bool,
    /// stored as `u32` at `world + 0x1b6c` (`+0x04`, `FUN_14006be30`)
    /// Wire: 8 bits.
    pub reason_or_value: u8,
}

impl Wire for CountdownTimer {
    const MIN_BITS: usize = 1 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.active);
        w.put(self.reason_or_value as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_active = r.read_bool()?;
        let f_reason_or_value = r.read_bits(8)? as u8;
        Ok(Self { active: f_active, reason_or_value: f_reason_or_value })
    }
}

impl Message for CountdownTimer {
    const OPCODE: u16 = 0x0100;
    const NAME: &'static str = "CountdownTimer";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0102 GalacticArchiveReset (S2C).
///
/// Spec: `spec/protocol/0x0102-GalacticArchiveReset.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_14049a790 (world dispatcher case 0x1403ef631)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GalacticArchiveReset {
}

impl Wire for GalacticArchiveReset {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for GalacticArchiveReset {
    const OPCODE: u16 = 0x0102;
    const NAME: &'static str = "GalacticArchiveReset";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0103 GalacticArchiveUnlockRequest (C2S).
///
/// Spec: `spec/protocol/0x0103-GalacticArchiveUnlockRequest.md` (status derived).
///
/// Client functions: write `FUN_14007a610`; sender `FUN_14049aa10 (called by FUN_14039d2c0 and FUN_140431a00)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GalacticArchiveUnlockRequest {
    /// `ArchiveArticle.tbl` row ID (`+0x00`, `maxid = 1264`; rejected locally if `archiveArticleFlags & 1` is set)
    /// Wire: 14 bits.
    pub article_id: u16,
}

impl Wire for GalacticArchiveUnlockRequest {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.article_id as u64, 14, "GalacticArchiveUnlockRequest.article_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_article_id = r.read_bits(14)? as u16;
        Ok(Self { article_id: f_article_id })
    }
}

impl Message for GalacticArchiveUnlockRequest {
    const OPCODE: u16 = 0x0103;
    const NAME: &'static str = "GalacticArchiveUnlockRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0104 GalacticArchiveArticleUpdate (S2C).
///
/// Spec: `spec/protocol/0x0104-GalacticArchiveArticleUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007bb10`; handler `FUN_14049a860 (world dispatcher case 0x1403ef622)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GalacticArchiveArticleUpdate {
    /// `ArchiveArticle.tbl` row ID (`+0x00`, `maxid = 1264`)
    /// Wire: 14 bits.
    pub article_id: u16,
    /// unlocked bitmask (`+0x04`, stored at `node + 0x10` via `FUN_140499a20`): bit 31 (`0x80000000`) = base article unlocked (`GalacticArchiveArticleAdded`), bits `0..15` = `archiveEntryId00..15` unlocked (`GalacticArchiveEntryAdded` + sound `0x6f`)
    /// Wire: 32 bits.
    pub unlock_mask: u32,
    /// viewed bitmask (`+0x08`, stored at `node + 0x14`): bit 30 (`0x40000000`) = base article viewed, bits `0..15` = `archiveEntryId00..15` viewed (`GalacticArchiveArticle:IsViewed`)
    /// Wire: 32 bits.
    pub viewed_mask: u32,
}

impl Wire for GalacticArchiveArticleUpdate {
    const MIN_BITS: usize = 14 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.article_id as u64, 14, "GalacticArchiveArticleUpdate.article_id")?;
        w.put(self.unlock_mask as u64, 32);
        w.put(self.viewed_mask as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_article_id = r.read_bits(14)? as u16;
        let f_unlock_mask = r.read_bits(32)? as u32;
        let f_viewed_mask = r.read_bits(32)? as u32;
        Ok(Self { article_id: f_article_id, unlock_mask: f_unlock_mask, viewed_mask: f_viewed_mask })
    }
}

impl Message for GalacticArchiveArticleUpdate {
    const OPCODE: u16 = 0x0104;
    const NAME: &'static str = "GalacticArchiveArticleUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0105 GalacticArchiveSetViewed (C2S).
///
/// Spec: `spec/protocol/0x0105-GalacticArchiveSetViewed.md` (status derived).
///
/// Client functions: write `FUN_14007a610`; sender `FUN_14066c1a0 (GalacticArchiveArticle:SetViewed)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GalacticArchiveSetViewed {
    /// `ArchiveArticle.tbl` row ID (`+0x00`, `*(article + 0x08)`)
    /// Wire: 14 bits.
    pub article_id: u16,
}

impl Wire for GalacticArchiveSetViewed {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.article_id as u64, 14, "GalacticArchiveSetViewed.article_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_article_id = r.read_bits(14)? as u16;
        Ok(Self { article_id: f_article_id })
    }
}

impl Message for GalacticArchiveSetViewed {
    const OPCODE: u16 = 0x0105;
    const NAME: &'static str = "GalacticArchiveSetViewed";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x010C ShowGuildHolomark (C2S).
///
/// Spec: `spec/protocol/0x010C-ShowGuildHolomark.md` (status derived).
///
/// Client functions: write `FUN_140089710`; sender `FUN_1403cc480 (GameLib.ShowGuildHolomark)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShowGuildHolomark {
    /// `1` to hide the left-shoulder guild holomark (`+0x00`, `GameLib.GuildHolomark.Left`; character flag bit 5)
    pub hide_left: bool,
    /// `1` to hide the right-shoulder guild holomark (`+0x04`, `GameLib.GuildHolomark.Right`; character flag bit 6)
    pub hide_right: bool,
    /// `1` to hide the back/center guild holomark (`+0x08`, `GameLib.GuildHolomark.Back`; character flag bit 7)
    pub hide_back: bool,
    /// `1` to display holomarks at close camera distance (`+0x0c`, `GameLib.GetGuildHolomarkDistance`; character flag bit 9)
    pub display_near: bool,
}

impl Wire for ShowGuildHolomark {
    const MIN_BITS: usize = 1 + 1 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.hide_left);
        w.write_bool(self.hide_right);
        w.write_bool(self.hide_back);
        w.write_bool(self.display_near);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_hide_left = r.read_bool()?;
        let f_hide_right = r.read_bool()?;
        let f_hide_back = r.read_bool()?;
        let f_display_near = r.read_bool()?;
        Ok(Self { hide_left: f_hide_left, hide_right: f_hide_right, hide_back: f_hide_back, display_near: f_display_near })
    }
}

impl Message for ShowGuildHolomark {
    const OPCODE: u16 = 0x010C;
    const NAME: &'static str = "ShowGuildHolomark";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x012B SetPlayerPreferenceOption (C2S).
///
/// Spec: `spec/protocol/0x012B-SetPlayerPreferenceOption.md` (status derived).
///
/// Client functions: write `FUN_14007ec70`; sender `FUN_1403f7510, FUN_1403f7570, FUN_1403f75d0, FUN_1407055b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetPlayerPreferenceOption {
    /// `0` = `world+0x7ba0` preference bitmask; `1` = shared challenge preference (`world+0x7bac`)
    /// Wire: 32 bits.
    pub option_type: u32,
    /// new 32-bit bitmask or enum value for `option_type`
    /// Wire: 32 bits.
    pub value: u32,
}

impl Wire for SetPlayerPreferenceOption {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.option_type as u64, 32);
        w.put(self.value as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_option_type = r.read_bits(32)? as u32;
        let f_value = r.read_bits(32)? as u32;
        Ok(Self { option_type: f_option_type, value: f_value })
    }
}

impl Message for SetPlayerPreferenceOption {
    const OPCODE: u16 = 0x012B;
    const NAME: &'static str = "SetPlayerPreferenceOption";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x012C QuestObjectiveLocationUpdate (S2C).
///
/// Spec: `spec/protocol/0x012C-QuestObjectiveLocationUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008ef10`; handler `FUN_1403b9620 (world dispatcher case 0x1403ef768)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestObjectiveLocationUpdate {
    /// `Quest2.tbl` ID (`+0x00`, looked up in `*DAT_140c65b80` via `FUN_1405fc7b0`)
    /// Wire: 15 bits.
    pub quest_id: u16,
    /// 0-based objective index (`+0x04`, checked `< *(quest_static + 0x10)` and used as `quest[objective_index + 2]`)
    /// Wire: 32 bits.
    pub objective_index: u32,
    /// `WorldLocation2.tbl` ID (`+0x08`, validated via `FUN_1403f8270` and stored at `objective_entry + 0x38`)
    /// Wire: 17 bits.
    pub world_location_id: u32,
}

impl Wire for QuestObjectiveLocationUpdate {
    const MIN_BITS: usize = 15 + 32 + 17;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.quest_id as u64, 15, "QuestObjectiveLocationUpdate.quest_id")?;
        w.put(self.objective_index as u64, 32);
        w.write_uint(self.world_location_id as u64, 17, "QuestObjectiveLocationUpdate.world_location_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_quest_id = r.read_bits(15)? as u16;
        let f_objective_index = r.read_bits(32)? as u32;
        let f_world_location_id = r.read_bits(17)? as u32;
        Ok(Self { quest_id: f_quest_id, objective_index: f_objective_index, world_location_id: f_world_location_id })
    }
}

impl Message for QuestObjectiveLocationUpdate {
    const OPCODE: u16 = 0x012C;
    const NAME: &'static str = "QuestObjectiveLocationUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0130 PublicEventLiveStatsUpdate (S2C).
///
/// Spec: `spec/protocol/0x0130-PublicEventLiveStatsUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007bde0`; handler `0x1403ef545 -> vtable+0x118 (FUN_1405f3870)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventLiveStatsUpdate {
    /// `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// per-team live stats (`*(+0x08)`, `FUN_14007b9e0`)
    /// Wire: a 32-bit count (`team_count`), then the elements.
    pub teams: Vec<PublicEventTeamStats>,
    /// per-participant live stats (`*(+0x18)`, `FUN_14007ba50`)
    /// Wire: a 32-bit count (`participant_count`), then the elements.
    pub participants: Vec<PublicEventParticipantStats>,
}

impl Wire for PublicEventLiveStatsUpdate {
    const MIN_BITS: usize = 14 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventLiveStatsUpdate.public_event_id")?;
        w.write_count(self.teams.len(), 32, "PublicEventLiveStatsUpdate.team_count")?;
        for e in self.teams.iter() {
            (*e).encode(w)?;
        }
        w.write_count(self.participants.len(), 32, "PublicEventLiveStatsUpdate.participant_count")?;
        for e in self.participants.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let n_team_count = r.read_count(32, <PublicEventTeamStats as Wire>::MIN_BITS, "PublicEventLiveStatsUpdate.team_count")?;
        let mut f_teams = Vec::with_capacity(n_team_count);
        for _ in 0..n_team_count { f_teams.push(PublicEventTeamStats::decode(r)?); }
        let n_participant_count = r.read_count(32, <PublicEventParticipantStats as Wire>::MIN_BITS, "PublicEventLiveStatsUpdate.participant_count")?;
        let mut f_participants = Vec::with_capacity(n_participant_count);
        for _ in 0..n_participant_count { f_participants.push(PublicEventParticipantStats::decode(r)?); }
        Ok(Self { public_event_id: f_public_event_id, teams: f_teams, participants: f_participants })
    }
}

impl Message for PublicEventLiveStatsUpdate {
    const OPCODE: u16 = 0x0130;
    const NAME: &'static str = "PublicEventLiveStatsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0131 PublicEventLocationUpdate (S2C).
///
/// Spec: `spec/protocol/0x0131-PublicEventLocationUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007b850`; handler `FUN_1405f5010 (world dispatcher case 0x1403ef484)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventLocationUpdate {
    /// `PublicEvent.tbl` ID when `op` is `0` or `1`; `PublicEventObjective.tbl` ID when `op` is `2` or `3` (`+0x00`)
    /// Wire: 32 bits.
    pub target_id: u32,
    /// `0` = add event location (`vtable + 0x138 = FUN_1405f3dc0`), `1` = remove event location (`vtable + 0x140 = FUN_1405f3e60`), `2` = add objective location (`vtable + 0x148 = FUN_1405f3f00`), `3` = remove objective location (`vtable + 0x150 = FUN_1405f3fa0`) (`+0x04`)
    /// Wire: 3 bits.
    pub op: u8,
    /// `WorldLocation2.tbl` row ID (`+0x08`)
    /// Wire: 17 bits.
    pub world_location_id: u32,
}

impl Wire for PublicEventLocationUpdate {
    const MIN_BITS: usize = 32 + 3 + 17;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.target_id as u64, 32);
        w.write_uint(self.op as u64, 3, "PublicEventLocationUpdate.op")?;
        w.write_uint(self.world_location_id as u64, 17, "PublicEventLocationUpdate.world_location_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target_id = r.read_bits(32)? as u32;
        let f_op = r.read_bits(3)? as u8;
        let f_world_location_id = r.read_bits(17)? as u32;
        Ok(Self { target_id: f_target_id, op: f_op, world_location_id: f_world_location_id })
    }
}

impl Message for PublicEventLocationUpdate {
    const OPCODE: u16 = 0x0131;
    const NAME: &'static str = "PublicEventLocationUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0133 PublicEventObjectiveSecondaryUpdate (S2C).
///
/// Spec: `spec/protocol/0x0133-PublicEventObjectiveSecondaryUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a3a0`; handler `0x1403ef423 -> vtable+0xf8 (FUN_1405f37e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveSecondaryUpdate {
    /// `PublicEventObjective.tbl` row ID (`+0x00`, `maxid = 5150`)
    /// Wire: 15 bits.
    pub objective_id: u16,
    /// `PublicEventObjectiveNotificationMode` (`0..5`, passed to `objective->vtable + 0x1c8` `FUN_1405f1820` -> `objective + 0x14`, same field as `PublicEventObjectiveEntry.notification_mode`)
    /// Wire: 32 bits.
    pub notification_mode: u32,
}

impl Wire for PublicEventObjectiveSecondaryUpdate {
    const MIN_BITS: usize = 15 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.objective_id as u64, 15, "PublicEventObjectiveSecondaryUpdate.objective_id")?;
        w.put(self.notification_mode as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_objective_id = r.read_bits(15)? as u16;
        let f_notification_mode = r.read_bits(32)? as u32;
        Ok(Self { objective_id: f_objective_id, notification_mode: f_notification_mode })
    }
}

impl Message for PublicEventObjectiveSecondaryUpdate {
    const OPCODE: u16 = 0x0133;
    const NAME: &'static str = "PublicEventObjectiveSecondaryUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0138 PublicEventObjectiveRegionUpdate (S2C).
///
/// Spec: `spec/protocol/0x0138-PublicEventObjectiveRegionUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007b8c0`; handler `FUN_1405f50f0 (world dispatcher case 0x1403ef493)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveRegionUpdate {
    /// `PublicEventObjective.tbl` row ID (`+0x00`)
    /// Wire: 32 bits.
    pub objective_id: u32,
    /// `2` = add objective region (`vtable + 0x160 = FUN_1405f4040`), `3` = remove objective region (`vtable + 0x168 = FUN_1405f40f0`) (`+0x04`)
    /// Wire: 3 bits.
    pub op: u8,
    /// 14-bit `world_zone_id` + 17-bit `hex_group_id` (`+0x08..+0x0f`, `FUN_14007b430`)
    pub region: PublicEventRegionPair,
}

impl Wire for PublicEventObjectiveRegionUpdate {
    const MIN_BITS: usize = 32 + 3 + <PublicEventRegionPair as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.objective_id as u64, 32);
        w.write_uint(self.op as u64, 3, "PublicEventObjectiveRegionUpdate.op")?;
        self.region.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_objective_id = r.read_bits(32)? as u32;
        let f_op = r.read_bits(3)? as u8;
        let f_region = PublicEventRegionPair::decode(r)?;
        Ok(Self { objective_id: f_objective_id, op: f_op, region: f_region })
    }
}

impl Message for PublicEventObjectiveRegionUpdate {
    const OPCODE: u16 = 0x0138;
    const NAME: &'static str = "PublicEventObjectiveRegionUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x013A PublicEventTeamChange (S2C).
///
/// Spec: `spec/protocol/0x013A-PublicEventTeamChange.md` (status derived).
///
/// Client functions: read `FUN_14007a4d0`; handler `0x1403ef515 -> vtable+0x130 (FUN_1405f3c50)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventTeamChange {
    /// `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// new `PublicEventTeam.tbl` row ID stored at `event + 0xb8` (`+0x04`, `PublicEvent:GetJoinedTeam`)
    /// Wire: 14 bits.
    pub team_id: u16,
}

impl Wire for PublicEventTeamChange {
    const MIN_BITS: usize = 14 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventTeamChange.public_event_id")?;
        w.write_uint(self.team_id as u64, 14, "PublicEventTeamChange.team_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_team_id = r.read_bits(14)? as u16;
        Ok(Self { public_event_id: f_public_event_id, team_id: f_team_id })
    }
}

impl Message for PublicEventTeamChange {
    const OPCODE: u16 = 0x013A;
    const NAME: &'static str = "PublicEventTeamChange";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x013C PveRatingUpdate (S2C).
///
/// Spec: `spec/protocol/0x013C-PveRatingUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008fa60`; handler `FUN_1405c0040 (world dispatcher case 0x1403edf73)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PveRatingUpdate {
    /// personal best Prime PvE run records (`*(+0x08)`, inserted into `DAT_140c65b98`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<PveRatingEntry>,
}

impl Wire for PveRatingUpdate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entries.len(), 32, "PveRatingUpdate.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <PveRatingEntry as Wire>::MIN_BITS, "PveRatingUpdate.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(PveRatingEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for PveRatingUpdate {
    const OPCODE: u16 = 0x013C;
    const NAME: &'static str = "PveRatingUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x013D PvpFlagCooldownClear (S2C).
///
/// Spec: `spec/protocol/0x013D-PvpFlagCooldownClear.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403efcae)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpFlagCooldownClear {
}

impl Wire for PvpFlagCooldownClear {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for PvpFlagCooldownClear {
    const OPCODE: u16 = 0x013D;
    const NAME: &'static str = "PvpFlagCooldownClear";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x013E PvpFlagCooldownSet (S2C).
///
/// Spec: `spec/protocol/0x013E-PvpFlagCooldownSet.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403efc72)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpFlagCooldownSet {
    /// remaining milliseconds before PvP flag turns off (`+0x00`; `FUN_140700cc0` exposes `(world_6de8 - now_ms) / 1000` as Lua `nCooldown`)
    /// Wire: 32 bits.
    pub cooldown_ms: u32,
}

impl Wire for PvpFlagCooldownSet {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.cooldown_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_cooldown_ms = r.read_bits(32)? as u32;
        Ok(Self { cooldown_ms: f_cooldown_ms })
    }
}

impl Message for PvpFlagCooldownSet {
    const OPCODE: u16 = 0x013E;
    const NAME: &'static str = "PvpFlagCooldownSet";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0140 PvpRatingSnapshot (S2C).
///
/// Spec: `spec/protocol/0x0140-PvpRatingSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14008fbd0`; handler `FUN_1405c0420 (world dispatcher case 0x1403edf89)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpRatingSnapshot {
    /// personal PvP season rating records (`*(+0x08)`, inserted into `DAT_140c65b98 + 0x20`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<PvpRatingEntry>,
}

impl Wire for PvpRatingSnapshot {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entries.len(), 32, "PvpRatingSnapshot.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <PvpRatingEntry as Wire>::MIN_BITS, "PvpRatingSnapshot.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(PvpRatingEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for PvpRatingSnapshot {
    const OPCODE: u16 = 0x0140;
    const NAME: &'static str = "PvpRatingSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0141 RapidTransportRequest (C2S).
///
/// Spec: `spec/protocol/0x0141-RapidTransportRequest.md` (status derived).
///
/// Client functions: write `FUN_14007ab80`; sender `FUN_1403993c0 (ActionConfirmButton kind 0x10 `RapidTransport` handler FUN_140520710; queued stand-up executor FUN_14039eaf0 case 12)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RapidTransportRequest {
    /// `TaxiNode.tbl` destination ID (`msg[0]`, stored at taxi manager `DAT_140c659d0 + 0x188` during local cast validation)
    /// Wire: 14 bits.
    pub taxi_node_id: u16,
    /// client cast counter (`cast_object + 0x60`, incremented from `DAT_140c1e71c` in `FUN_14053c500`)
    /// Wire: 32 bits.
    pub client_cast_id: u32,
}

impl Wire for RapidTransportRequest {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.taxi_node_id as u64, 14, "RapidTransportRequest.taxi_node_id")?;
        w.put(self.client_cast_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_taxi_node_id = r.read_bits(14)? as u16;
        let f_client_cast_id = r.read_bits(32)? as u32;
        Ok(Self { taxi_node_id: f_taxi_node_id, client_cast_id: f_client_cast_id })
    }
}

impl Message for RapidTransportRequest {
    const OPCODE: u16 = 0x0141;
    const NAME: &'static str = "RapidTransportRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0144 CommitCharacterCustomization (C2S).
///
/// Spec: `spec/protocol/0x0144-CommitCharacterCustomization.md` (status derived).
///
/// Client functions: write `FUN_14008b9d0`; sender `FUN_1404fd1c0 (ActionConfirmButton FUN_140520280)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommitCharacterCustomization {
    /// `UnitRace.tbl` ID (`+0x00`, `*(editor + 0x1c14) & 0x1f`)
    /// Wire: 5 bits.
    pub race_id: u8,
    /// unit gender enum (`+0x04`, `*(editor + 0x1c18) & 3`)
    /// Wire: 2 bits.
    pub gender: u8,
    /// raw block of `slider_count x 4` bytes (`*(+0x10)`, `FUN_1403360d0`): `CharacterCustomizationLabel.tbl` IDs (`node + 0x20` in `editor + 0x1b98`)
    /// Wire: the elements; their number is the 32-bit count `slider_count`.
    pub custom_labels: Vec<u32>,
    /// raw block of `slider_count x 4` bytes (`*(+0x18)`, `FUN_1403360d0`): `CharacterCustomizationSelection.tbl` values (`node + 0x24` in `editor + 0x1b98`)
    /// Wire: the elements; their number is the 32-bit count `slider_count`.
    pub custom_values: Vec<u32>,
    /// raw block of `bone_count x 4` bytes (`*(+0x28)`, `FUN_1403360d0`): bone slider floats extracted via model `vtable + 0x140`
    /// Wire: a 32-bit count (`bone_count`), then the elements.
    pub bones: Vec<f32>,
    /// `0` = pay in standard currency, `1` = pay with Service Tokens (`+0x30`, `FUN_1400a7250`)
    pub use_service_tokens: bool,
}

impl Wire for CommitCharacterCustomization {
    const MIN_BITS: usize = 5 + 2 + 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.race_id as u64, 5, "CommitCharacterCustomization.race_id")?;
        w.write_uint(self.gender as u64, 2, "CommitCharacterCustomization.gender")?;
        let n_slider_count = self.custom_labels.len();
        if self.custom_values.len() != n_slider_count { return Err(EncodeError::CountMismatch { field: "CommitCharacterCustomization.slider_count", a: n_slider_count, b: self.custom_values.len() }); }
        w.write_count(n_slider_count, 32, "CommitCharacterCustomization.slider_count")?;
        for e in self.custom_labels.iter() {
            w.write_uint(*e as u64, 32, "CommitCharacterCustomization.custom_labels")?;
        }
        for e in self.custom_values.iter() {
            w.write_uint(*e as u64, 32, "CommitCharacterCustomization.custom_values")?;
        }
        w.write_count(self.bones.len(), 32, "CommitCharacterCustomization.bone_count")?;
        for e in self.bones.iter() {
            w.write_f32(*e);
        }
        w.write_bool(self.use_service_tokens);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_race_id = r.read_bits(5)? as u8;
        let f_gender = r.read_bits(2)? as u8;
        let n_slider_count = r.read_count(32, (32) + (32), "CommitCharacterCustomization.slider_count")?;
        let mut f_custom_labels = Vec::with_capacity(n_slider_count);
        for _ in 0..n_slider_count { f_custom_labels.push(r.read_bits(32)? as u32); }
        let mut f_custom_values = Vec::with_capacity(n_slider_count);
        for _ in 0..n_slider_count { f_custom_values.push(r.read_bits(32)? as u32); }
        let n_bone_count = r.read_count(32, 32, "CommitCharacterCustomization.bone_count")?;
        let mut f_bones = Vec::with_capacity(n_bone_count);
        for _ in 0..n_bone_count { f_bones.push(r.read_f32()?); }
        let f_use_service_tokens = r.read_bool()?;
        Ok(Self { race_id: f_race_id, gender: f_gender, custom_labels: f_custom_labels, custom_values: f_custom_values, bones: f_bones, use_service_tokens: f_use_service_tokens })
    }
}

impl Message for CommitCharacterCustomization {
    const OPCODE: u16 = 0x0144;
    const NAME: &'static str = "CommitCharacterCustomization";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x014D RepairItemCompleted (S2C).
///
/// Spec: `spec/protocol/0x014D-RepairItemCompleted.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed28c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RepairItemCompleted {
}

impl Wire for RepairItemCompleted {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for RepairItemCompleted {
    const OPCODE: u16 = 0x014D;
    const NAME: &'static str = "RepairItemCompleted";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0153 ResetSingleInstance (C2S).
///
/// Spec: `spec/protocol/0x0153-ResetSingleInstance.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_1407017d0 (GameLib.ResetSingleInstance)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResetSingleInstance {
    /// world unit ID of the active instance portal (`+0x00`, copied from `world + 0x7d84`)
    /// Wire: 32 bits.
    pub portal_unit_id: u32,
}

impl Wire for ResetSingleInstance {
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

impl Message for ResetSingleInstance {
    const OPCODE: u16 = 0x0153;
    const NAME: &'static str = "ResetSingleInstance";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0158 ShowInstanceRestrictedDialog (S2C).
///
/// Spec: `spec/protocol/0x0158-ShowInstanceRestrictedDialog.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef850)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShowInstanceRestrictedDialog {
    /// 32-bit value (`+0x00`, unread by `0x1403ef850`; `[inferred]` portal `unit_id` symmetric with `0x0164` and `0x00D3`)
    /// Wire: 32 bits.
    pub portal_unit_id: u32,
}

impl Wire for ShowInstanceRestrictedDialog {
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

impl Message for ShowInstanceRestrictedDialog {
    const OPCODE: u16 = 0x0158;
    const NAME: &'static str = "ShowInstanceRestrictedDialog";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x016F SetClassInnateAbilityIndex (C2S).
///
/// Spec: `spec/protocol/0x016F-SetClassInnateAbilityIndex.md` (status derived).
///
/// Client functions: write `FUN_140088120`; sender `FUN_1405e7490 (GameLib.SetCurrentClassInnateAbilityIndex, FUN_1406f7080; ActionBarButton FUN_14063e440; SetStance1..3 keybinds FUN_1404d7a10)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetClassInnateAbilityIndex {
    /// 0-based class innate index (`+0x00`, validated `< FUN_1405e73e0(mgr)` and `!= *(mgr + 0x30)` before storing at `mgr + 0x30`, updating `DAT_140c89d90` via `FUN_1405c7960`, and sending `0x016F`)
    /// Wire: 8 bits.
    pub innate_index: u8,
}

impl Wire for SetClassInnateAbilityIndex {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.innate_index as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_innate_index = r.read_bits(8)? as u8;
        Ok(Self { innate_index: f_innate_index })
    }
}

impl Message for SetClassInnateAbilityIndex {
    const OPCODE: u16 = 0x016F;
    const NAME: &'static str = "SetClassInnateAbilityIndex";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0171 PlayerPhaseMasks (S2C).
///
/// Spec: `spec/protocol/0x0171-PlayerPhaseMasks.md` (status derived).
///
/// Client functions: read `FUN_14007a040`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerPhaseMasks {
    /// bitmask of phases (`0..31`) the controlled player occupies; stored at `world+0x674c`
    /// Wire: 32 bits.
    pub player_phase_mask: u32,
    /// bitmask of phases (`0..31`) visible to the controlled player; stored at `world+0x6750`
    /// Wire: 32 bits.
    pub visible_phase_mask: u32,
}

impl Wire for PlayerPhaseMasks {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.player_phase_mask as u64, 32);
        w.put(self.visible_phase_mask as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_player_phase_mask = r.read_bits(32)? as u32;
        let f_visible_phase_mask = r.read_bits(32)? as u32;
        Ok(Self { player_phase_mask: f_player_phase_mask, visible_phase_mask: f_visible_phase_mask })
    }
}

impl Message for PlayerPhaseMasks {
    const OPCODE: u16 = 0x0171;
    const NAME: &'static str = "PlayerPhaseMasks";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0172 QuestWorldStateUpdate (S2C).
///
/// Spec: `spec/protocol/0x0172-QuestWorldStateUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008e670`; handler `0x1403ef0e3 (inline in FUN_1403ec6a0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestWorldStateUpdate {
    /// 8-bit bitmask of planes (`0..7`) the controlled player occupies; stored at `world + 0x6754` (`+0x00`, `FUN_14006c090(..., 8)`) ``
    /// Wire: 8 bits.
    pub occupied_plane_mask: u8,
    /// 8-bit bitmask of planes (`0..7`) visible to the controlled player; stored at `world + 0x6758` (`+0x04`, `FUN_14006c090(..., 8)`, tested by `0x14049e610`) ``
    /// Wire: 8 bits.
    pub visible_plane_mask: u8,
}

impl Wire for QuestWorldStateUpdate {
    const MIN_BITS: usize = 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.occupied_plane_mask as u64, 8);
        w.put(self.visible_plane_mask as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_occupied_plane_mask = r.read_bits(8)? as u8;
        let f_visible_plane_mask = r.read_bits(8)? as u8;
        Ok(Self { occupied_plane_mask: f_occupied_plane_mask, visible_plane_mask: f_visible_plane_mask })
    }
}

impl Message for QuestWorldStateUpdate {
    const OPCODE: u16 = 0x0172;
    const NAME: &'static str = "QuestWorldStateUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0173 TogglePvpFlags (C2S).
///
/// Spec: `spec/protocol/0x0173-TogglePvpFlags.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; sender `FUN_140701090 (GameLib.TogglePvpFlags), FUN_1403b5ef0 (/pvp)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TogglePvpFlags {
    /// `1` to flag for PvP (or cancel pending unflag cooldown), `0` to begin unflagging (`+0x00`)
    pub enable_pvp: bool,
}

impl Wire for TogglePvpFlags {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.enable_pvp);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_enable_pvp = r.read_bool()?;
        Ok(Self { enable_pvp: f_enable_pvp })
    }
}

impl Message for TogglePvpFlags {
    const OPCODE: u16 = 0x0173;
    const NAME: &'static str = "TogglePvpFlags";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0178 PlayAlertSound (S2C).
///
/// Spec: `spec/protocol/0x0178-PlayAlertSound.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1403c9b30 (world dispatcher case 0x1403ed299)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayAlertSound {
}

impl Wire for PlayAlertSound {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for PlayAlertSound {
    const OPCODE: u16 = 0x0178;
    const NAME: &'static str = "PlayAlertSound";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x017A ActivateToggledSpell (C2S).
///
/// Spec: `spec/protocol/0x017A-ActivateToggledSpell.md` (status derived).
///
/// Client functions: write `FUN_14008a680`; sender `FUN_140748190 (ActivateSpell)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActivateToggledSpell {
    /// 18-bit spell ID returned by `FUN_1400f26a0` (`+0x00`, `uVar1 & 0x3ffff`)
    /// Wire: 18 bits.
    pub spell_or_slot_id: u32,
    /// `1` to activate (requires `FUN_1403bb040` and resource check), `0` to deactivate (requires `FUN_1403bb170`)
    pub activate: bool,
}

impl Wire for ActivateToggledSpell {
    const MIN_BITS: usize = 18 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell_or_slot_id as u64, 18, "ActivateToggledSpell.spell_or_slot_id")?;
        w.write_bool(self.activate);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell_or_slot_id = r.read_bits(18)? as u32;
        let f_activate = r.read_bool()?;
        Ok(Self { spell_or_slot_id: f_spell_or_slot_id, activate: f_activate })
    }
}

impl Message for ActivateToggledSpell {
    const OPCODE: u16 = 0x017A;
    const NAME: &'static str = "ActivateToggledSpell";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x017E Sprint (C2S).
///
/// Spec: `spec/protocol/0x017E-Sprint.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; sender `FUN_1403980a0 (sprint starts), FUN_1403981c0 (sprint stops)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sprint {
    /// `1` when the sprint starts, `0` when it stops (`+0x00`, written as `value != 0`)
    pub sprinting: bool,
}

impl Wire for Sprint {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.sprinting);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_sprinting = r.read_bool()?;
        Ok(Self { sprinting: f_sprinting })
    }
}

impl Message for Sprint {
    const OPCODE: u16 = 0x017E;
    const NAME: &'static str = "Sprint";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0183 UnitTaggedByMe (S2C).
///
/// Spec: `spec/protocol/0x0183-UnitTaggedByMe.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `FUN_1403df570 (world dispatcher case 0x1403f1005)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitTaggedByMe {
    /// target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// `1` = unit is personally tagged/owned by the recipient (`*(u32 *)(unit + 0x130) = 1`), `0` = clear personal override (`+0x04`)
    pub tagged_by_me: bool,
}

impl Wire for UnitTaggedByMe {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.tagged_by_me);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_tagged_by_me = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, tagged_by_me: f_tagged_by_me })
    }
}

impl Message for UnitTaggedByMe {
    const OPCODE: u16 = 0x0183;
    const NAME: &'static str = "UnitTaggedByMe";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01A4 ElderPointsGained (S2C).
///
/// Spec: `spec/protocol/0x01A4-ElderPointsGained.md` (status derived).
///
/// Client functions: read `FUN_1400819b0`; handler `FUN_1403c9070 (world dispatcher case 0x1403eca3d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ElderPointsGained {
    /// total Elder Points gained this tick (`+0x00`; base gain `iVar1 = total_ep_gained - rested_ep_gained - bonus_ep_gained`)
    /// Wire: 32 bits.
    pub total_ep_gained: u32,
    /// updated Elder Point progress toward the next Elder Gem (`+0x04`, stored at `world + 0x168c`, read by `GetElderPoints` `FUN_14050ccb0`)
    /// Wire: 32 bits.
    pub current_elder_points: u32,
    /// updated weekly Elder Point progress toward the periodic cap (`+0x08`, stored at `world + 0x1690`, read by `GetPeriodicElderPoints` `FUN_14050cce0`)
    /// Wire: 32 bits.
    pub periodic_elder_points: u32,
    /// rested Elder Points portion (`+0x0c`, passed as 2nd arg `nRested` of `ElderPointsGained` and shown as floater type `5` via `FUN_1404283d0`)
    /// Wire: 32 bits.
    pub rested_ep_gained: u32,
    /// bonus/signature Elder Points portion (`+0x10`, subtracted from `total_ep_gained` for base EP and shown when nonzero as floater type `7` via `FUN_1404283d0`)
    /// Wire: 32 bits.
    pub bonus_ep_gained: u32,
}

impl Wire for ElderPointsGained {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.total_ep_gained as u64, 32);
        w.put(self.current_elder_points as u64, 32);
        w.put(self.periodic_elder_points as u64, 32);
        w.put(self.rested_ep_gained as u64, 32);
        w.put(self.bonus_ep_gained as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_total_ep_gained = r.read_bits(32)? as u32;
        let f_current_elder_points = r.read_bits(32)? as u32;
        let f_periodic_elder_points = r.read_bits(32)? as u32;
        let f_rested_ep_gained = r.read_bits(32)? as u32;
        let f_bonus_ep_gained = r.read_bits(32)? as u32;
        Ok(Self { total_ep_gained: f_total_ep_gained, current_elder_points: f_current_elder_points, periodic_elder_points: f_periodic_elder_points, rested_ep_gained: f_rested_ep_gained, bonus_ep_gained: f_bonus_ep_gained })
    }
}

impl Message for ElderPointsGained {
    const OPCODE: u16 = 0x01A4;
    const NAME: &'static str = "ElderPointsGained";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01AE VanityPetUnlocked (S2C).
///
/// Spec: `spec/protocol/0x01AE-VanityPetUnlocked.md` (status derived).
///
/// Client functions: read `FUN_140080d30`; handler `FUN_1403a9510 (world dispatcher case 0x1403f0ed8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VanityPetUnlocked {
    /// `Spell4.tbl` row ID of the unlocked vanity pet (`+0x00`, resolved via `FUN_1407a0fd0(DAT_140c65b70, id)` and passed to `VanityPetUnlocked`)
    /// Wire: 18 bits.
    pub spell4_id: u32,
}

impl Wire for VanityPetUnlocked {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.spell4_id as u64, 18, "VanityPetUnlocked.spell4_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spell4_id = r.read_bits(18)? as u32;
        Ok(Self { spell4_id: f_spell4_id })
    }
}

impl Message for VanityPetUnlocked {
    const OPCODE: u16 = 0x01AE;
    const NAME: &'static str = "VanityPetUnlocked";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01B2 PlayerPrimeLevels (S2C).
///
/// Spec: `spec/protocol/0x01B2-PlayerPrimeLevels.md` (status derived).
///
/// Client functions: read `FUN_14008ffb0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerPrimeLevels {
    /// `count` [GroupMemberPrimeLevel](_STRUCTS.md#groupmemberprimelevel) records (`*(+0x08)`, read inline by `FUN_14008ffb0` with the same layout as `FUN_1400ad150`): `15`-bit `world_id` (`World.tbl` ID) then `16`-bit `prime_level`
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<GroupPrimeLevel>,
}

impl Wire for PlayerPrimeLevels {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entries.len(), 32, "PlayerPrimeLevels.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <GroupPrimeLevel as Wire>::MIN_BITS, "PlayerPrimeLevels.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(GroupPrimeLevel::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for PlayerPrimeLevels {
    const OPCODE: u16 = 0x01B2;
    const NAME: &'static str = "PlayerPrimeLevels";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x01BA ChatChannelJoinRequest (C2S).
///
/// Spec: `spec/protocol/0x01BA-ChatChannelJoinRequest.md` (status derived).
///
/// Client functions: write `FUN_1400866f0`; sender `FUN_140406040 (/chjoin), FUN_140730c30 (ChatSystemLib.JoinChannel)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelJoinRequest {
    /// `ChatChannel.tbl` ID (`+0x00`; both `/chjoin` and `ChatSystemLib.JoinChannel` write `18` = `Custom`)
    /// Wire: 14 bits.
    pub channel_type: u16,
    /// target custom channel name (`+0x08`)
    /// Wire: a wide string.
    pub channel_name: WString,
    /// optional channel password, or empty string (`+0x10`)
    /// Wire: a wide string.
    pub password: WString,
    /// optional boolean flag from Lua arg 3 (`FUN_140056d60`, `0` or `1`; `/chjoin` sends `0`) (`+0x18`)
    /// Wire: 32 bits.
    pub options: u32,
}

impl Wire for ChatChannelJoinRequest {
    const MIN_BITS: usize = 14 + 8 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.channel_type as u64, 14, "ChatChannelJoinRequest.channel_type")?;
        w.write_wstring(&self.channel_name, "ChatChannelJoinRequest.channel_name")?;
        w.write_wstring(&self.password, "ChatChannelJoinRequest.password")?;
        w.put(self.options as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_type = r.read_bits(14)? as u16;
        let f_channel_name = r.read_wstring("ChatChannelJoinRequest.channel_name")?;
        let f_password = r.read_wstring("ChatChannelJoinRequest.password")?;
        let f_options = r.read_bits(32)? as u32;
        Ok(Self { channel_type: f_channel_type, channel_name: f_channel_name, password: f_password, options: f_options })
    }
}

impl Message for ChatChannelJoinRequest {
    const OPCODE: u16 = 0x01BA;
    const NAME: &'static str = "ChatChannelJoinRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01BD ChatChannelKick (C2S).
///
/// Spec: `spec/protocol/0x01BD-ChatChannelKick.md` (status derived).
///
/// Client functions: write `FUN_140086850`; sender `FUN_140406ad0 (/chkick), FUN_140692c40 (ChatChannel:Kick)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelKick {
    /// target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub channel: ChatChannelId,
    /// character name to kick from the channel (`+0x10`)
    /// Wire: a wide string.
    pub target_name: WString,
}

impl Wire for ChatChannelKick {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_wstring(&self.target_name, "ChatChannelKick.target_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_target_name = r.read_wstring("ChatChannelKick.target_name")?;
        Ok(Self { channel: f_channel, target_name: f_target_name })
    }
}

impl Message for ChatChannelKick {
    const OPCODE: u16 = 0x01BD;
    const NAME: &'static str = "ChatChannelKick";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01BE ChatChannelLeave (C2S).
///
/// Spec: `spec/protocol/0x01BE-ChatChannelLeave.md` (status derived).
///
/// Client functions: write `FUN_1400867f0`; sender `FUN_140406390 (/chleave), FUN_140692bc0 (ChatChannel:Leave)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelLeave {
    /// channel `(type, id)` to leave (`+0x00..+0x0f`, `FUN_140085170`)
    pub channel: ChatChannelId,
}

impl Wire for ChatChannelLeave {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        Ok(Self { channel: f_channel })
    }
}

impl Message for ChatChannelLeave {
    const OPCODE: u16 = 0x01BE;
    const NAME: &'static str = "ChatChannelLeave";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01CD ChatChannelSetModerator (C2S).
///
/// Spec: `spec/protocol/0x01CD-ChatChannelSetModerator.md` (status derived).
///
/// Client functions: write `FUN_1400868d0`; sender `FUN_140406e70 (/chmoderate), FUN_1406921c0 (ChatChannel:SetModerator)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelSetModerator {
    /// target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub channel: ChatChannelId,
    /// member character name (`+0x10`)
    /// Wire: a wide string.
    pub target_name: WString,
    /// `1` to grant moderator, `0` to revoke (`+0x18`)
    pub moderator: bool,
}

impl Wire for ChatChannelSetModerator {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 8 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_wstring(&self.target_name, "ChatChannelSetModerator.target_name")?;
        w.write_bool(self.moderator);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_target_name = r.read_wstring("ChatChannelSetModerator.target_name")?;
        let f_moderator = r.read_bool()?;
        Ok(Self { channel: f_channel, target_name: f_target_name, moderator: f_moderator })
    }
}

impl Message for ChatChannelSetModerator {
    const OPCODE: u16 = 0x01CD;
    const NAME: &'static str = "ChatChannelSetModerator";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01CE ChatChannelSetMute (C2S).
///
/// Spec: `spec/protocol/0x01CE-ChatChannelSetMute.md` (status derived).
///
/// Client functions: write `FUN_1400868d0`; sender `FUN_140407090 (/chmute), FUN_1404072b0 (/chmutechannel), FUN_140692930 (ChatChannel:SetMute)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelSetMute {
    /// target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub channel: ChatChannelId,
    /// member character name, or empty string to toggle channel-wide mute (`FUN_1404072b0`) (`+0x10`)
    /// Wire: a wide string.
    pub target_name: WString,
    /// `1` to mute, `0` to unmute (`+0x18`)
    pub mute: bool,
}

impl Wire for ChatChannelSetMute {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 8 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_wstring(&self.target_name, "ChatChannelSetMute.target_name")?;
        w.write_bool(self.mute);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_target_name = r.read_wstring("ChatChannelSetMute.target_name")?;
        let f_mute = r.read_bool()?;
        Ok(Self { channel: f_channel, target_name: f_target_name, mute: f_mute })
    }
}

impl Message for ChatChannelSetMute {
    const OPCODE: u16 = 0x01CE;
    const NAME: &'static str = "ChatChannelSetMute";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01CF ChatChannelPassOwner (C2S).
///
/// Spec: `spec/protocol/0x01CF-ChatChannelPassOwner.md` (status derived).
///
/// Client functions: write `FUN_140086850`; sender `FUN_140406ca0 (/chowner), FUN_140692a60 (ChatChannel:PassOwner)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelPassOwner {
    /// target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub channel: ChatChannelId,
    /// character name of the new channel owner (`+0x10`)
    /// Wire: a wide string.
    pub target_name: WString,
}

impl Wire for ChatChannelPassOwner {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_wstring(&self.target_name, "ChatChannelPassOwner.target_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_target_name = r.read_wstring("ChatChannelPassOwner.target_name")?;
        Ok(Self { channel: f_channel, target_name: f_target_name })
    }
}

impl Message for ChatChannelPassOwner {
    const OPCODE: u16 = 0x01CF;
    const NAME: &'static str = "ChatChannelPassOwner";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01D0 ChatChannelSetPassword (C2S).
///
/// Spec: `spec/protocol/0x01D0-ChatChannelSetPassword.md` (status derived).
///
/// Client functions: write `FUN_140086850`; sender `FUN_140406850 (/chpassword), FUN_140692d20 (ChatChannel:SetPassword)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelSetPassword {
    /// target channel `(type, id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub channel: ChatChannelId,
    /// new channel password, or empty string to clear (`+0x10`)
    /// Wire: a wide string.
    pub password: WString,
}

impl Wire for ChatChannelSetPassword {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        w.write_wstring(&self.password, "ChatChannelSetPassword.password")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        let f_password = r.read_wstring("ChatChannelSetPassword.password")?;
        Ok(Self { channel: f_channel, password: f_password })
    }
}

impl Message for ChatChannelSetPassword {
    const OPCODE: u16 = 0x01D0;
    const NAME: &'static str = "ChatChannelSetPassword";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x01D2 ChatChannelRequestMembers (C2S).
///
/// Spec: `spec/protocol/0x01D2-ChatChannelRequestMembers.md` (status derived).
///
/// Client functions: write `FUN_1400867f0`; sender `FUN_1404065f0 (/chlist), FUN_1406928b0 (ChatChannel:RequestMembers)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatChannelRequestMembers {
    /// channel `(type, id)` whose member list is requested (`+0x00..+0x0f`, `FUN_140085170`)
    pub channel: ChatChannelId,
}

impl Wire for ChatChannelRequestMembers {
    const MIN_BITS: usize = <ChatChannelId as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.channel.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel = ChatChannelId::decode(r)?;
        Ok(Self { channel: f_channel })
    }
}

impl Message for ChatChannelRequestMembers {
    const OPCODE: u16 = 0x01D2;
    const NAME: &'static str = "ChatChannelRequestMembers";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x023B PetFlairCleared (S2C).
///
/// Spec: `spec/protocol/0x023B-PetFlairCleared.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1403a96e0 (world dispatcher case 0x1403f0e88)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetFlairCleared {
}

impl Wire for PetFlairCleared {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for PetFlairCleared {
    const OPCODE: u16 = 0x023B;
    const NAME: &'static str = "PetFlairCleared";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x023C ClientEventTelemetry (C2S).
///
/// Spec: `spec/protocol/0x023C-ClientEventTelemetry.md` (status derived).
///
/// Client functions: write `FUN_1400a5060`; sender `FUN_1405ef190`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientEventTelemetry {
    /// 64-bit value (`+0x00`, `FUN_1400a7160`)
    /// Wire: 64 bits.
    pub unknown_00: u64,
    /// 64-bit value (`+0x08`, `FUN_1400a7160`)
    /// Wire: 64 bits.
    pub unknown_08: u64,
    /// 32-bit signed integer (`+0x10`, `MOVSXD` in `FUN_1400a5060`)
    /// Wire: 32 bits.
    pub unknown_10: i32,
    /// float X coordinate (`+0x14`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub pos_x: f32,
    /// float Y coordinate (`+0x18`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub pos_y: f32,
    /// float Z coordinate (`+0x1c`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub pos_z: f32,
    /// 32-bit unsigned value (`+0x20`)
    /// Wire: 32 bits.
    pub unknown_20: u32,
}

impl Wire for ClientEventTelemetry {
    const MIN_BITS: usize = 64 + 64 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_00, 64);
        w.put(self.unknown_08, 64);
        w.write_int(self.unknown_10 as i64, 32, "ClientEventTelemetry.unknown_10")?;
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_f32(self.pos_z);
        w.put(self.unknown_20 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_00 = r.read_bits(64)?;
        let f_unknown_08 = r.read_bits(64)?;
        let f_unknown_10 = r.read_int(32)? as i32;
        let f_pos_x = r.read_f32()?;
        let f_pos_y = r.read_f32()?;
        let f_pos_z = r.read_f32()?;
        let f_unknown_20 = r.read_bits(32)? as u32;
        Ok(Self { unknown_00: f_unknown_00, unknown_08: f_unknown_08, unknown_10: f_unknown_10, pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, unknown_20: f_unknown_20 })
    }
}

impl Message for ClientEventTelemetry {
    const OPCODE: u16 = 0x023C;
    const NAME: &'static str = "ClientEventTelemetry";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x023D ClientDiagnosticReport (C2S).
///
/// Spec: `spec/protocol/0x023D-ClientDiagnosticReport.md` (status derived).
///
/// Client functions: write `FUN_1400821d0`; sender `FUN_1403fa810`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientDiagnosticReport {
    /// 6-bit diagnostic category (`+0x00`)
    /// Wire: 6 bits.
    pub category: u8,
    /// 10-bit diagnostic code (`+0x04`)
    /// Wire: 10 bits.
    pub subcategory: u16,
    /// 64-bit value (`+0x08`, `FUN_1400a7160`)
    /// Wire: 64 bits.
    pub value_08: u64,
    /// 64-bit value (`+0x10`, `FUN_1400a7160`)
    /// Wire: 64 bits.
    pub value_10: u64,
    /// 64-bit value (`+0x18`, `FUN_1400a7160`)
    /// Wire: 64 bits.
    pub value_18: u64,
    /// 64-bit value (`+0x20`, `FUN_1400a7160`)
    /// Wire: 64 bits.
    pub value_20: u64,
    /// 64-bit value (`+0x28`, `FUN_1400a7160`)
    /// Wire: 64 bits.
    pub value_28: u64,
    /// 64-bit value (`+0x30`, `FUN_1400a7160`)
    /// Wire: 64 bits.
    pub value_30: u64,
    /// UTF-16 diagnostic text (`+0x38`, `FUN_140336040`)
    /// Wire: a wide string.
    pub message: WString,
}

impl Wire for ClientDiagnosticReport {
    const MIN_BITS: usize = 6 + 10 + 64 + 64 + 64 + 64 + 64 + 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.category as u64, 6, "ClientDiagnosticReport.category")?;
        w.write_uint(self.subcategory as u64, 10, "ClientDiagnosticReport.subcategory")?;
        w.put(self.value_08, 64);
        w.put(self.value_10, 64);
        w.put(self.value_18, 64);
        w.put(self.value_20, 64);
        w.put(self.value_28, 64);
        w.put(self.value_30, 64);
        w.write_wstring(&self.message, "ClientDiagnosticReport.message")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_category = r.read_bits(6)? as u8;
        let f_subcategory = r.read_bits(10)? as u16;
        let f_value_08 = r.read_bits(64)?;
        let f_value_10 = r.read_bits(64)?;
        let f_value_18 = r.read_bits(64)?;
        let f_value_20 = r.read_bits(64)?;
        let f_value_28 = r.read_bits(64)?;
        let f_value_30 = r.read_bits(64)?;
        let f_message = r.read_wstring("ClientDiagnosticReport.message")?;
        Ok(Self { category: f_category, subcategory: f_subcategory, value_08: f_value_08, value_10: f_value_10, value_18: f_value_18, value_20: f_value_20, value_28: f_value_28, value_30: f_value_30, message: f_message })
    }
}

impl Message for ClientDiagnosticReport {
    const OPCODE: u16 = 0x023D;
    const NAME: &'static str = "ClientDiagnosticReport";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x023E ClientRenderProfilerStats (C2S).
///
/// Spec: `spec/protocol/0x023E-ClientRenderProfilerStats.md` (status derived).
///
/// Client functions: write `FUN_14007d3f0`; sender `FUN_140539b50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientRenderProfilerStats {
    /// eight 32-bit float timing samples (`+0x00..+0x1f`, written via eight `FUN_14006bd80` calls)
    /// Wire: 8 32-bit values.
    pub metrics: [f32; 8],
}

impl Wire for ClientRenderProfilerStats {
    const MIN_BITS: usize = 8 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.metrics.iter() {
            w.write_f32(*e);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_metrics = [r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?, r.read_f32()?];
        Ok(Self { metrics: f_metrics })
    }
}

impl Message for ClientRenderProfilerStats {
    const OPCODE: u16 = 0x023E;
    const NAME: &'static str = "ClientRenderProfilerStats";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x023F NetworkBandwidthStats (C2S).
///
/// Spec: `spec/protocol/0x023F-NetworkBandwidthStats.md` (status derived).
///
/// Client functions: write `FUN_14007d4a0`; sender `FUN_14053a000`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NetworkBandwidthStats {
    /// current connection ping (`+0x00`, `FUN_1403e7d10(world)`)
    /// Wire: 32 bits.
    pub latency_ms: u32,
    /// outbound byte rate over the elapsed window (`+0x04`)
    /// Wire: 32 bits.
    pub bytes_sent_per_min: u32,
    /// inbound byte rate over the elapsed window (`+0x08`)
    /// Wire: 32 bits.
    pub bytes_recv_per_min: u32,
    /// reserved/zero (`+0x0c`, initialized to `0` in `FUN_14053a000`)
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for NetworkBandwidthStats {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.latency_ms as u64, 32);
        w.put(self.bytes_sent_per_min as u64, 32);
        w.put(self.bytes_recv_per_min as u64, 32);
        w.put(self.flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_latency_ms = r.read_bits(32)? as u32;
        let f_bytes_sent_per_min = r.read_bits(32)? as u32;
        let f_bytes_recv_per_min = r.read_bits(32)? as u32;
        let f_flags = r.read_bits(32)? as u32;
        Ok(Self { latency_ms: f_latency_ms, bytes_sent_per_min: f_bytes_sent_per_min, bytes_recv_per_min: f_bytes_recv_per_min, flags: f_flags })
    }
}

impl Message for NetworkBandwidthStats {
    const OPCODE: u16 = 0x023F;
    const NAME: &'static str = "NetworkBandwidthStats";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0240 ClientFramePerformanceStats (C2S).
///
/// Spec: `spec/protocol/0x0240-ClientFramePerformanceStats.md` (status derived).
///
/// Client functions: write `FUN_14007d230`; sender `FUN_140539860`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClientFramePerformanceStats {
    /// truncated integer frame metric over the sample window (`+0x00`)
    /// Wire: 32 bits.
    pub window_avg_metric: u32,
    /// truncated integer peak/min frame metric (`+0x04`)
    /// Wire: 32 bits.
    pub window_peak_metric: u32,
    /// local player X coordinate (`+0x08`, `player_unit + 0xf70`)
    /// Wire: 32 bits.
    pub pos_x: f32,
    /// local player Y coordinate (`+0x0c`, `player_unit + 0xf74`)
    /// Wire: 32 bits.
    pub pos_y: f32,
    /// local player Z coordinate (`+0x10`, `player_unit + 0xf78`)
    /// Wire: 32 bits.
    pub pos_z: f32,
    /// local player yaw or auxiliary float (`+0x14`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub facing_yaw: f32,
    /// cumulative session integer frame metric (`+0x18`)
    /// Wire: 32 bits.
    pub session_avg_metric: u32,
}

impl Wire for ClientFramePerformanceStats {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.window_avg_metric as u64, 32);
        w.put(self.window_peak_metric as u64, 32);
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_f32(self.pos_z);
        w.write_f32(self.facing_yaw);
        w.put(self.session_avg_metric as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_window_avg_metric = r.read_bits(32)? as u32;
        let f_window_peak_metric = r.read_bits(32)? as u32;
        let f_pos_x = r.read_f32()?;
        let f_pos_y = r.read_f32()?;
        let f_pos_z = r.read_f32()?;
        let f_facing_yaw = r.read_f32()?;
        let f_session_avg_metric = r.read_bits(32)? as u32;
        Ok(Self { window_avg_metric: f_window_avg_metric, window_peak_metric: f_window_peak_metric, pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, facing_yaw: f_facing_yaw, session_avg_metric: f_session_avg_metric })
    }
}

impl Message for ClientFramePerformanceStats {
    const OPCODE: u16 = 0x0240;
    const NAME: &'static str = "ClientFramePerformanceStats";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0248 SetClientOptionFlags (C2S).
///
/// Spec: `spec/protocol/0x0248-SetClientOptionFlags.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_1403f7640`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetClientOptionFlags {
    /// updated `world+0x7ba4` bitmask (`bit 0` toggled by `FUN_1403f7640`)
    /// Wire: 32 bits.
    pub option_flags: u32,
}

impl Wire for SetClientOptionFlags {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.option_flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_option_flags = r.read_bits(32)? as u32;
        Ok(Self { option_flags: f_option_flags })
    }
}

impl Message for SetClientOptionFlags {
    const OPCODE: u16 = 0x0248;
    const NAME: &'static str = "SetClientOptionFlags";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0249 SetCombatLogDisableFlags (C2S).
///
/// Spec: `spec/protocol/0x0249-SetCombatLogDisableFlags.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_1403f76b0..FUN_1403f7cc0 (14 bit-setters)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetCombatLogDisableFlags {
    /// bitmask of disabled combat-log categories (`world+0x7ba8`, bits `0..13`)
    /// Wire: 32 bits.
    pub combat_log_disable_flags: u32,
}

impl Wire for SetCombatLogDisableFlags {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.combat_log_disable_flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_combat_log_disable_flags = r.read_bits(32)? as u32;
        Ok(Self { combat_log_disable_flags: f_combat_log_disable_flags })
    }
}

impl Message for SetCombatLogDisableFlags {
    const OPCODE: u16 = 0x0249;
    const NAME: &'static str = "SetCombatLogDisableFlags";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x024A CommodityOrderFilledPartial (S2C).
///
/// Spec: `spec/protocol/0x024A-CommodityOrderFilledPartial.md` (status derived).
///
/// Client functions: read `FUN_14009aee0`; handler `world dispatcher inline case 0x1403f0c74 (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommodityOrderFilledPartial {
    /// updated `CommodityOrderRecord` (`+0x00..+0x37`, `FUN_140099bb0`, wrapped as `Game.CommodityOrder`)
    pub order: CommodityOrderRecord,
    /// quantity filled in this match (`+0x38`, 2nd arg `nFilledCount` to `CommodityAuctionFilledPartial`)
    /// Wire: 32 bits.
    pub filled_count: u32,
}

impl Wire for CommodityOrderFilledPartial {
    const MIN_BITS: usize = <CommodityOrderRecord as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.order.encode(w)?;
        w.put(self.filled_count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_order = CommodityOrderRecord::decode(r)?;
        let f_filled_count = r.read_bits(32)? as u32;
        Ok(Self { order: f_order, filled_count: f_filled_count })
    }
}

impl Message for CommodityOrderFilledPartial {
    const OPCODE: u16 = 0x024A;
    const NAME: &'static str = "CommodityOrderFilledPartial";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x024B CommodityOrderRemoved (S2C).
///
/// Spec: `spec/protocol/0x024B-CommodityOrderRemoved.md` (status derived).
///
/// Client functions: read `FUN_14009aee0`; handler `world dispatcher inline case 0x1403f0c43 (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommodityOrderRemoved {
    /// removed `CommodityOrderRecord` (`+0x00..+0x37`, `FUN_140099bb0`, passed 2nd as `orderRemoved`)
    pub order: CommodityOrderRecord,
    /// `MarketplaceLib.AuctionEventType` (`+0x38`, passed 1st as `eAuctionEventType`: `0..2` post/bid/fill, `3` `Expire`, `4` `Cancel`)
    /// Wire: 32 bits.
    pub event_type: u32,
}

impl Wire for CommodityOrderRemoved {
    const MIN_BITS: usize = <CommodityOrderRecord as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.order.encode(w)?;
        w.put(self.event_type as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_order = CommodityOrderRecord::decode(r)?;
        let f_event_type = r.read_bits(32)? as u32;
        Ok(Self { order: f_order, event_type: f_event_type })
    }
}

impl Message for CommodityOrderRemoved {
    const OPCODE: u16 = 0x024B;
    const NAME: &'static str = "CommodityOrderRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x024C CommodityInfoResults (S2C).
///
/// Spec: `spec/protocol/0x024C-CommodityInfoResults.md` (status derived).
///
/// Client functions: read `FUN_14009ada0`; handler `FUN_14042a7b0 (world dispatcher case 0x1403f0bec)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommodityInfoResults {
    /// `Item2.tbl` commodity item ID (`+0x00`, 1st arg `nItemId`)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// total open buy-order unit volume (`+0x04`, Lua `tStats.nBuyOrderCount`)
    /// Wire: 32 bits.
    pub buy_order_count: u32,
    /// 24 raw bytes (`+0x08..+0x1f`, `FUN_140337160`) = `u64[3]` average/best buy prices in Credits for tier counts `{1, 10, 50}` (`0x140afc8c0`, Lua `tStats.arBuyOrderPrices[1..3].monPrice`)
    /// Wire: 24 raw bytes, unaligned.
    pub top_buy_prices_raw: [u8; 24],
    /// total open sell-order unit volume (`+0x20`, Lua `tStats.nSellOrderCount`)
    /// Wire: 32 bits.
    pub sell_order_count: u32,
    /// 24 raw bytes (`+0x28..+0x3f`, `FUN_140337160`) = `u64[3]` average/best sell prices in Credits for tier counts `{1, 10, 50}` (`0x140afc8c0`, Lua `tStats.arSellOrderPrices[1..3].monPrice`)
    /// Wire: 24 raw bytes, unaligned.
    pub top_sell_prices_raw: [u8; 24],
    /// order-book / player orders (`*(+0x48)`, `FUN_140099bb0`, 3rd arg `arOrders`)
    /// Wire: a 32-bit count (`order_count`), then the elements.
    pub orders: Vec<CommodityOrderRecord>,
}

impl Wire for CommodityInfoResults {
    const MIN_BITS: usize = 18 + 32 + 192 + 32 + 192 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "CommodityInfoResults.item_id")?;
        w.put(self.buy_order_count as u64, 32);
        w.write_bytes(&self.top_buy_prices_raw);
        w.put(self.sell_order_count as u64, 32);
        w.write_bytes(&self.top_sell_prices_raw);
        w.write_count(self.orders.len(), 32, "CommodityInfoResults.order_count")?;
        for e in self.orders.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        let f_buy_order_count = r.read_bits(32)? as u32;
        let mut f_top_buy_prices_raw = [0u8; 24];
        r.read_bytes_into(&mut f_top_buy_prices_raw)?;
        let f_sell_order_count = r.read_bits(32)? as u32;
        let mut f_top_sell_prices_raw = [0u8; 24];
        r.read_bytes_into(&mut f_top_sell_prices_raw)?;
        let n_order_count = r.read_count(32, <CommodityOrderRecord as Wire>::MIN_BITS, "CommodityInfoResults.order_count")?;
        let mut f_orders = Vec::with_capacity(n_order_count);
        for _ in 0..n_order_count { f_orders.push(CommodityOrderRecord::decode(r)?); }
        Ok(Self { item_id: f_item_id, buy_order_count: f_buy_order_count, top_buy_prices_raw: f_top_buy_prices_raw, sell_order_count: f_sell_order_count, top_sell_prices_raw: f_top_sell_prices_raw, orders: f_orders })
    }
}

impl Message for CommodityInfoResults {
    const OPCODE: u16 = 0x024C;
    const NAME: &'static str = "CommodityInfoResults";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x024D CommunityRenameResult (S2C).
///
/// Spec: `spec/protocol/0x024D-CommunityRenameResult.md` (status derived).
///
/// Client functions: read `FUN_14009f030`; handler `FUN_1404bbfc0 (world dispatcher case 0x1403effa8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommunityRenameResult {
    /// target `(realm_id, guild_id)` of the type-7 Community (`+0x00..+0x0f`; unread by `FUN_1404bbfc0`)
    pub community: GuildIdentity,
    /// 7-bit rename outcome code (`+0x10`; `FUN_1404bbfc0` fires `CommunityRenameResult` when `result_code` is `0`, `1`, `14`, `47`, `56`, or `65`)
    /// Wire: 7 bits.
    pub result_code: u8,
}

impl Wire for CommunityRenameResult {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 7;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.community.encode(w)?;
        w.write_uint(self.result_code as u64, 7, "CommunityRenameResult.result_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_community = GuildIdentity::decode(r)?;
        let f_result_code = r.read_bits(7)? as u8;
        Ok(Self { community: f_community, result_code: f_result_code })
    }
}

impl Message for CommunityRenameResult {
    const OPCODE: u16 = 0x024D;
    const NAME: &'static str = "CommunityRenameResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0252 ContractGoodQualityChanged (S2C).
///
/// Spec: `spec/protocol/0x0252-ContractGoodQualityChanged.md` (status derived).
///
/// Client functions: read `FUN_14008fc90`; handler `FUN_14048a460 (world dispatcher case 0x1403f10f7)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ContractGoodQualityChanged {
    /// slot `[0]` (`ContractsLib.ContractType.None = 0`) stored at `DAT_140c65930 + 0x120` (`+0x00`; read in a 12-byte `FUN_140337160` block, unread by `GetPeriodicContracts`)
    /// Wire: 32 bits.
    pub none_contract_id: u32,
    /// active `ContractQuality.Good` (`1`) PvP contract `Quest2.tbl` ID (`ContractsLib.ContractType.Pvp = 1`, `+0x04` -> `DAT_140c65930 + 0x124`, 1st `Game.Contract` arg of `ContractGoodQualityChanged`)
    /// Wire: 32 bits.
    pub pvp_contract_id: u32,
    /// active `ContractQuality.Good` (`1`) PvE contract `Quest2.tbl` ID (`ContractsLib.ContractType.Pve = 2`, `+0x08` -> `DAT_140c65930 + 0x128`, 2nd `Game.Contract` arg of `ContractGoodQualityChanged`)
    /// Wire: 32 bits.
    pub pve_contract_id: u32,
}

impl Wire for ContractGoodQualityChanged {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.none_contract_id as u64, 32);
        w.put(self.pvp_contract_id as u64, 32);
        w.put(self.pve_contract_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_none_contract_id = r.read_bits(32)? as u32;
        let f_pvp_contract_id = r.read_bits(32)? as u32;
        let f_pve_contract_id = r.read_bits(32)? as u32;
        Ok(Self { none_contract_id: f_none_contract_id, pvp_contract_id: f_pvp_contract_id, pve_contract_id: f_pve_contract_id })
    }
}

impl Message for ContractGoodQualityChanged {
    const OPCODE: u16 = 0x0252;
    const NAME: &'static str = "ContractGoodQualityChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0258 CostumeItemUnlockBatchResult (S2C).
///
/// Spec: `spec/protocol/0x0258-CostumeItemUnlockBatchResult.md` (status derived).
///
/// Client functions: read `FUN_14007a550`; handler `FUN_1403cc000 (world dispatcher case 0x1403edd9c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostumeItemUnlockBatchResult {
    /// outcome enum (`+0x00`): `0` = unlock success (`CostumeUnlockResult`), `1, 2, 3, 6, 7` = unlock failure (`CostumeUnlockResult`), `4` = forget success (`CostumeForgetResult`), `5, 8, 9` = forget failure (`CostumeForgetResult`)
    /// Wire: 32 bits.
    pub result: u32,
    /// raw block of `count x 4` bytes (`*(+0x08)`, `FUN_140337160`): `Item2.tbl` row IDs
    /// Wire: a 32-bit count (`count`), then the elements.
    pub item_ids: Vec<u32>,
}

impl Wire for CostumeItemUnlockBatchResult {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.result as u64, 32);
        w.write_count(self.item_ids.len(), 32, "CostumeItemUnlockBatchResult.count")?;
        for e in self.item_ids.iter() {
            w.write_uint(*e as u64, 32, "CostumeItemUnlockBatchResult.item_ids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(32)? as u32;
        let n_count = r.read_count(32, 32, "CostumeItemUnlockBatchResult.count")?;
        let mut f_item_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_item_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { result: f_result, item_ids: f_item_ids })
    }
}

impl Message for CostumeItemUnlockBatchResult {
    const OPCODE: u16 = 0x0258;
    const NAME: &'static str = "CostumeItemUnlockBatchResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0261 UnitVisualEffects (S2C).
///
/// Spec: `spec/protocol/0x0261-UnitVisualEffects.md` (status verified).
///
/// Client functions: read `FUN_140095a80`; handler `FUN_140577920 (world dispatcher case 0x1403ee54d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitVisualEffects {
    /// the effects (`*(+0x08)`, `0x24` bytes each, `FUN_1400959c0`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub effects: Vec<VisualEffectInstance>,
}

impl Wire for UnitVisualEffects {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.effects.len(), 32, "UnitVisualEffects.count")?;
        for e in self.effects.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <VisualEffectInstance as Wire>::MIN_BITS, "UnitVisualEffects.count")?;
        let mut f_effects = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_effects.push(VisualEffectInstance::decode(r)?); }
        Ok(Self { effects: f_effects })
    }
}

impl Message for UnitVisualEffects {
    const OPCODE: u16 = 0x0261;
    const NAME: &'static str = "UnitVisualEffects";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0263 UnitVisualEffect (S2C).
///
/// Spec: `spec/protocol/0x0263-UnitVisualEffect.md` (status derived).
///
/// Client functions: read `FUN_1400959c0`; handler `FUN_140577660 (world dispatcher case 0x1403ee51f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitVisualEffect {
    /// the effect (`+0x00..+0x24`, `FUN_1400959c0`)
    pub effect: VisualEffectInstance,
}

impl Wire for UnitVisualEffect {
    const MIN_BITS: usize = <VisualEffectInstance as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.effect.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_effect = VisualEffectInstance::decode(r)?;
        Ok(Self { effect: f_effect })
    }
}

impl Message for UnitVisualEffect {
    const OPCODE: u16 = 0x0263;
    const NAME: &'static str = "UnitVisualEffect";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0264 UnitVisualGroup (S2C).
///
/// Spec: `spec/protocol/0x0264-UnitVisualGroup.md` (status derived).
///
/// Client functions: read `FUN_140095b40`; handler `FUN_140577d20 (world dispatcher case 0x1403ee57a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitVisualGroup {
    /// the unit (`+0x00`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// `Spell4VisualGroup.tbl` row (`+0x04`, `FUN_14023d840`) ``
    /// Wire: 16 bits.
    pub spell4_visual_group_id: u16,
    /// goes where an entry of 0x0261 has its `unknown_14` (`+0x08`)
    /// Wire: 32 bits.
    pub unknown_08: u32,
    /// the effects' ids, in the order of the group's visuals (`*(+0x10)`, `FUN_140337160`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub instance_ids: Vec<u32>,
}

impl Wire for UnitVisualGroup {
    const MIN_BITS: usize = 32 + 16 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.spell4_visual_group_id as u64, 16);
        w.put(self.unknown_08 as u64, 32);
        w.write_count(self.instance_ids.len(), 32, "UnitVisualGroup.count")?;
        for e in self.instance_ids.iter() {
            w.write_uint(*e as u64, 32, "UnitVisualGroup.instance_ids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_spell4_visual_group_id = r.read_bits(16)? as u16;
        let f_unknown_08 = r.read_bits(32)? as u32;
        let n_count = r.read_count(32, 32, "UnitVisualGroup.count")?;
        let mut f_instance_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_instance_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { unit_id: f_unit_id, spell4_visual_group_id: f_spell4_visual_group_id, unknown_08: f_unknown_08, instance_ids: f_instance_ids })
    }
}

impl Message for UnitVisualGroup {
    const OPCODE: u16 = 0x0264;
    const NAME: &'static str = "UnitVisualGroup";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0267 CancelCREDDOrder (C2S).
///
/// Spec: `spec/protocol/0x0267-CancelCREDDOrder.md` (status derived).
///
/// Client functions: write `FUN_1400919b0`; sender `FUN_140712400 (CREDDExchangeLib.CancelOrder)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CancelCREDDOrder {
    /// `+0x00`, written by `FUN_140085170` with the next field; `CancelOrder` always sends 0. The same `(14, 64)` pair codec carries `ChatChannelId` and the character identity (`realm_id`, `character_id`) elsewhere `[unproven]`
    /// Wire: 14 bits.
    pub unknown_0: u16,
    /// `+0x08`; `CancelOrder` always sends 0 `[unproven]`
    /// Wire: 64 bits.
    pub unknown_8: u64,
    /// `+0x10`: the order's 64-bit id, `*(u64 *)(order + 8)` of the `Game.CREDDExchangeOrder` userdata's object
    /// Wire: 64 bits.
    pub order_id: u64,
}

impl Wire for CancelCREDDOrder {
    const MIN_BITS: usize = 14 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.unknown_0 as u64, 14, "CancelCREDDOrder.unknown_0")?;
        w.put(self.unknown_8, 64);
        w.put(self.order_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(14)? as u16;
        let f_unknown_8 = r.read_bits(64)?;
        let f_order_id = r.read_bits(64)?;
        Ok(Self { unknown_0: f_unknown_0, unknown_8: f_unknown_8, order_id: f_order_id })
    }
}

impl Message for CancelCREDDOrder {
    const OPCODE: u16 = 0x0267;
    const NAME: &'static str = "CancelCREDDOrder";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0269 RequestCREDDExchangeInfo (C2S).
///
/// Spec: `spec/protocol/0x0269-RequestCREDDExchangeInfo.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_1407123c0 (CREDDExchangeLib.RequestExchangeInfo)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestCREDDExchangeInfo {
}

impl Wire for RequestCREDDExchangeInfo {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for RequestCREDDExchangeInfo {
    const OPCODE: u16 = 0x0269;
    const NAME: &'static str = "RequestCREDDExchangeInfo";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x033E CustomerSurveyRequest (S2C).
///
/// Spec: `spec/protocol/0x033E-CustomerSurveyRequest.md` (status derived).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_1404b40b0 (world dispatcher case 0x1403f0e55)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CustomerSurveyRequest {
    /// `CustomerSurvey.tbl` `ID` (`+0x00`): `Game.CustomerSurvey:GetSurveyId` (`FUN_14073d150`) returns it and `GetSurveyType` (`FUN_14073d1c0`) looks up its row's `customerSurveyTypeEnum`
    /// Wire: 14 bits.
    pub survey_id: u16,
    /// the surveyed object's id (`+0x04`): `Game.CustomerSurvey:GetObjectId` (`FUN_14073d0e0`) returns it; what it names per survey type is
    /// Wire: 32 bits.
    pub object_id: u32,
}

impl Wire for CustomerSurveyRequest {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.survey_id as u64, 14, "CustomerSurveyRequest.survey_id")?;
        w.put(self.object_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_survey_id = r.read_bits(14)? as u16;
        let f_object_id = r.read_bits(32)? as u32;
        Ok(Self { survey_id: f_survey_id, object_id: f_object_id })
    }
}

impl Message for CustomerSurveyRequest {
    const OPCODE: u16 = 0x033E;
    const NAME: &'static str = "CustomerSurveyRequest";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x033F CustomerSurveySendResult (C2S).
///
/// Spec: `spec/protocol/0x033F-CustomerSurveySendResult.md` (status derived).
///
/// Client functions: write `FUN_1400a6830`; sender `FUN_1404b41c0 (CustomerSurvey:SendResult)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CustomerSurveySendResult {
    /// 14-bit survey type (`+0x00`, matched against `DAT_140c659e0`)
    /// Wire: 14 bits.
    pub survey_type: u16,
    /// 32-bit survey ID (`+0x04`, matched against `DAT_140c659e0`)
    /// Wire: 32 bits.
    pub survey_id: u32,
    /// four 1-byte rating scores (`+0x08..+0x0b`, written via `FUN_1403360d0`)
    /// Wire: 4 raw bytes, unaligned.
    pub ratings: [u8; 4],
    /// player's free-text survey comment (`+0x10`, `FUN_140336040`)
    /// Wire: a wide string.
    pub comment: WString,
}

impl Wire for CustomerSurveySendResult {
    const MIN_BITS: usize = 14 + 32 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.survey_type as u64, 14, "CustomerSurveySendResult.survey_type")?;
        w.put(self.survey_id as u64, 32);
        w.write_bytes(&self.ratings);
        w.write_wstring(&self.comment, "CustomerSurveySendResult.comment")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_survey_type = r.read_bits(14)? as u16;
        let f_survey_id = r.read_bits(32)? as u32;
        let mut f_ratings = [0u8; 4];
        r.read_bytes_into(&mut f_ratings)?;
        let f_comment = r.read_wstring("CustomerSurveySendResult.comment")?;
        Ok(Self { survey_type: f_survey_type, survey_id: f_survey_id, ratings: f_ratings, comment: f_comment })
    }
}

impl Message for CustomerSurveySendResult {
    const OPCODE: u16 = 0x033F;
    const NAME: &'static str = "CustomerSurveySendResult";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0397 FriendshipAccountAddByEmail (C2S).
///
/// Spec: `spec/protocol/0x0397-FriendshipAccountAddByEmail.md` (status derived).
///
/// Client functions: write `FUN_14007e4b0`; sender `FUN_1405ded30 <- FUN_14070ea70 (FriendshipLib.AccountAddByEmail)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountAddByEmail {
    /// target account email address (`+0x00`, validated to contain `'@'` in `FUN_1405ded30`)
    /// Wire: a wide string.
    pub email: WString,
    /// optional invitation message/note (`+0x08`)
    /// Wire: a wide string.
    pub note: WString,
}

impl Wire for FriendshipAccountAddByEmail {
    const MIN_BITS: usize = 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.email, "FriendshipAccountAddByEmail.email")?;
        w.write_wstring(&self.note, "FriendshipAccountAddByEmail.note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_email = r.read_wstring("FriendshipAccountAddByEmail.email")?;
        let f_note = r.read_wstring("FriendshipAccountAddByEmail.note")?;
        Ok(Self { email: f_email, note: f_note })
    }
}

impl Message for FriendshipAccountAddByEmail {
    const OPCODE: u16 = 0x0397;
    const NAME: &'static str = "FriendshipAccountAddByEmail";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0398 FriendshipAccountAddByUpgrade (C2S).
///
/// Spec: `spec/protocol/0x0398-FriendshipAccountAddByUpgrade.md` (status derived).
///
/// Client functions: write `FUN_140086850`; sender `FUN_1405dee20 <- FUN_14070eb50 (FriendshipLib.AccountAddByUpgrade)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountAddByUpgrade {
    /// existing character friend's `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub target: ItemCharacterIdentity,
    /// optional account-friend invite note (`+0x10`)
    /// Wire: a wide string.
    pub note: WString,
}

impl Wire for FriendshipAccountAddByUpgrade {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.target.encode(w)?;
        w.write_wstring(&self.note, "FriendshipAccountAddByUpgrade.note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target = ItemCharacterIdentity::decode(r)?;
        let f_note = r.read_wstring("FriendshipAccountAddByUpgrade.note")?;
        Ok(Self { target: f_target, note: f_note })
    }
}

impl Message for FriendshipAccountAddByUpgrade {
    const OPCODE: u16 = 0x0398;
    const NAME: &'static str = "FriendshipAccountAddByUpgrade";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0399 FriendshipAccountCharacterOnlineUpdate (S2C).
///
/// Spec: `spec/protocol/0x0399-FriendshipAccountCharacterOnlineUpdate.md` (status derived).
///
/// Client functions: read `FUN_14009c830`; handler `FUN_1405e1080 (world dispatcher case 0x1403f0a41)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountCharacterOnlineUpdate {
    /// 32-bit account friend key matching `AccountFriendEntry.account_key` (`+0x00`)
    /// Wire: 32 bits.
    pub account_key: u32,
    /// `FriendshipLib.AccountPresenceState_*` (`+0x04`, `0..3`)
    /// Wire: 3 bits.
    pub presence_state: u8,
    /// online character records (`*(+0x10)`, `FUN_14009c460`)
    /// Wire: a 32-bit count (`character_count`), then the elements.
    pub characters: Vec<AccountFriendCharacter>,
}

impl Wire for FriendshipAccountCharacterOnlineUpdate {
    const MIN_BITS: usize = 32 + 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.account_key as u64, 32);
        w.write_uint(self.presence_state as u64, 3, "FriendshipAccountCharacterOnlineUpdate.presence_state")?;
        w.write_count(self.characters.len(), 32, "FriendshipAccountCharacterOnlineUpdate.character_count")?;
        for e in self.characters.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_key = r.read_bits(32)? as u32;
        let f_presence_state = r.read_bits(3)? as u8;
        let n_character_count = r.read_count(32, <AccountFriendCharacter as Wire>::MIN_BITS, "FriendshipAccountCharacterOnlineUpdate.character_count")?;
        let mut f_characters = Vec::with_capacity(n_character_count);
        for _ in 0..n_character_count { f_characters.push(AccountFriendCharacter::decode(r)?); }
        Ok(Self { account_key: f_account_key, presence_state: f_presence_state, characters: f_characters })
    }
}

impl Message for FriendshipAccountCharacterOnlineUpdate {
    const OPCODE: u16 = 0x0399;
    const NAME: &'static str = "FriendshipAccountCharacterOnlineUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x039A FriendshipAccountCharacterOffline (S2C).
///
/// Spec: `spec/protocol/0x039A-FriendshipAccountCharacterOffline.md` (status derived).
///
/// Client functions: read `FUN_14009c920`; handler `FUN_1405e1140 (world dispatcher case 0x1403f0a57)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountCharacterOffline {
    /// 32-bit account friend key matching `AccountFriendEntry.account_key` (`+0x00`)
    /// Wire: 32 bits.
    pub account_key: u32,
    /// offline character `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_1400852f0`)
    pub character: ItemCharacterIdentity,
}

impl Wire for FriendshipAccountCharacterOffline {
    const MIN_BITS: usize = 32 + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.account_key as u64, 32);
        self.character.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_key = r.read_bits(32)? as u32;
        let f_character = ItemCharacterIdentity::decode(r)?;
        Ok(Self { account_key: f_account_key, character: f_character })
    }
}

impl Message for FriendshipAccountCharacterOffline {
    const OPCODE: u16 = 0x039A;
    const NAME: &'static str = "FriendshipAccountCharacterOffline";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x039B FriendshipSetPublicDisplayName (C2S).
///
/// Spec: `spec/protocol/0x039B-FriendshipSetPublicDisplayName.md` (status derived).
///
/// Client functions: write `FUN_14007ae80`; sender `FUN_1405df280 <- FUN_14070ef30 (FriendshipLib.SetPublicDisplayName)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSetPublicDisplayName {
    /// new public account display name (`+0x00`)
    /// Wire: a wide string.
    pub display_name: WString,
}

impl Wire for FriendshipSetPublicDisplayName {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.display_name, "FriendshipSetPublicDisplayName.display_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_display_name = r.read_wstring("FriendshipSetPublicDisplayName.display_name")?;
        Ok(Self { display_name: f_display_name })
    }
}

impl Message for FriendshipSetPublicDisplayName {
    const OPCODE: u16 = 0x039B;
    const NAME: &'static str = "FriendshipSetPublicDisplayName";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x039C FriendshipAccountDisplayNameUpdate (S2C).
///
/// Spec: `spec/protocol/0x039C-FriendshipAccountDisplayNameUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400980f0`; handler `FUN_1405e13a0 (world dispatcher case 0x1403f0a83)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountDisplayNameUpdate {
    /// `0` (or local account key) for personal status, else `AccountFriendEntry.account_key` (`+0x00`)
    /// Wire: 32 bits.
    pub account_key: u32,
    /// updated public account display name (`+0x08`)
    /// Wire: a wide string.
    pub display_name: WString,
}

impl Wire for FriendshipAccountDisplayNameUpdate {
    const MIN_BITS: usize = 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.account_key as u64, 32);
        w.write_wstring(&self.display_name, "FriendshipAccountDisplayNameUpdate.display_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_key = r.read_bits(32)? as u32;
        let f_display_name = r.read_wstring("FriendshipAccountDisplayNameUpdate.display_name")?;
        Ok(Self { account_key: f_account_key, display_name: f_display_name })
    }
}

impl Message for FriendshipAccountDisplayNameUpdate {
    const OPCODE: u16 = 0x039C;
    const NAME: &'static str = "FriendshipAccountDisplayNameUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x039D FriendshipAccountSetPrivateData (C2S).
///
/// Spec: `spec/protocol/0x039D-FriendshipAccountSetPrivateData.md` (status derived).
///
/// Client functions: write `FUN_14009bc00`; sender `FUN_1405df990 <- FUN_14070ef80 (FriendshipLib.SetFriendPrivateData)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountSetPrivateData {
    /// 64-bit account friendship ID (`+0x00`, `AccountFriendEntry.friend_uuid`)
    /// Wire: 64 bits.
    pub friend_uuid: u64,
    /// private field selector (`+0x08`; `FUN_1405df990` always writes `2`)
    /// Wire: 32 bits.
    pub data_type: u32,
    /// private note text (`+0x10`)
    /// Wire: a wide string.
    pub private_note: WString,
}

impl Wire for FriendshipAccountSetPrivateData {
    const MIN_BITS: usize = 64 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friend_uuid, 64);
        w.put(self.data_type as u64, 32);
        w.write_wstring(&self.private_note, "FriendshipAccountSetPrivateData.private_note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friend_uuid = r.read_bits(64)?;
        let f_data_type = r.read_bits(32)? as u32;
        let f_private_note = r.read_wstring("FriendshipAccountSetPrivateData.private_note")?;
        Ok(Self { friend_uuid: f_friend_uuid, data_type: f_data_type, private_note: f_private_note })
    }
}

impl Message for FriendshipAccountSetPrivateData {
    const OPCODE: u16 = 0x039D;
    const NAME: &'static str = "FriendshipAccountSetPrivateData";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x039E FriendshipSetIgnoreStrangerInvites (C2S).
///
/// Spec: `spec/protocol/0x039E-FriendshipSetIgnoreStrangerInvites.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; sender `FUN_14070e5d0 (FriendshipLib.SetPersonalIgnoreStrangersState)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSetIgnoreStrangerInvites {
    /// `1` to block/ignore stranger account invites, `0` to allow (`+0x00`)
    pub ignore_strangers: bool,
}

impl Wire for FriendshipSetIgnoreStrangerInvites {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.ignore_strangers);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_ignore_strangers = r.read_bool()?;
        Ok(Self { ignore_strangers: f_ignore_strangers })
    }
}

impl Message for FriendshipSetIgnoreStrangerInvites {
    const OPCODE: u16 = 0x039E;
    const NAME: &'static str = "FriendshipSetIgnoreStrangerInvites";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x039F FriendshipAccountInvitesSnapshot (S2C).
///
/// Spec: `spec/protocol/0x039F-FriendshipAccountInvitesSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14009c390`; handler `FUN_1405e1c10 (world dispatcher case 0x1403f09e9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountInvitesSnapshot {
    /// 32-bit header word (`+0x00`, not read by `FUN_1405e1c10`)
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// incoming account friend invitations (`*(+0x08)`, `FUN_14009c2e0`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub invites: Vec<AccountFriendInvite>,
}

impl Wire for FriendshipAccountInvitesSnapshot {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.write_count(self.invites.len(), 32, "FriendshipAccountInvitesSnapshot.count")?;
        for e in self.invites.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let n_count = r.read_count(32, <AccountFriendInvite as Wire>::MIN_BITS, "FriendshipAccountInvitesSnapshot.count")?;
        let mut f_invites = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_invites.push(AccountFriendInvite::decode(r)?); }
        Ok(Self { unknown_0: f_unknown_0, invites: f_invites })
    }
}

impl Message for FriendshipAccountInvitesSnapshot {
    const OPCODE: u16 = 0x039F;
    const NAME: &'static str = "FriendshipAccountInvitesSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03A0 FriendshipAccountInviteRemoved (S2C).
///
/// Spec: `spec/protocol/0x03A0-FriendshipAccountInviteRemoved.md` (status derived).
///
/// Client functions: read `FUN_140098280`; handler `FUN_1405e1f20 (world dispatcher case 0x1403f09ff)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountInviteRemoved {
    /// 32-bit word (`+0x00`, not read by `FUN_1405e1f20`)
    /// Wire: 32 bits.
    pub reason_or_unused: u32,
    /// 64-bit account invite ID to remove (`+0x08`)
    /// Wire: 64 bits.
    pub invite_uuid: u64,
}

impl Wire for FriendshipAccountInviteRemoved {
    const MIN_BITS: usize = 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.reason_or_unused as u64, 32);
        w.put(self.invite_uuid, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reason_or_unused = r.read_bits(32)? as u32;
        let f_invite_uuid = r.read_bits(64)?;
        Ok(Self { reason_or_unused: f_reason_or_unused, invite_uuid: f_invite_uuid })
    }
}

impl Message for FriendshipAccountInviteRemoved {
    const OPCODE: u16 = 0x03A0;
    const NAME: &'static str = "FriendshipAccountInviteRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03A1 FriendshipAccountInviteRespond (C2S).
///
/// Spec: `spec/protocol/0x03A1-FriendshipAccountInviteRespond.md` (status derived).
///
/// Client functions: write `FUN_140082c10`; sender `FUN_1405df0e0 (FriendshipLib.AccountInviteRespond), FUN_1405e3a70 (/friendAccountInviteAccept), FUN_1405e3c10 (/friendAccountInviteDecline)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountInviteRespond {
    /// 64-bit account invite ID (`+0x00`)
    /// Wire: 64 bits.
    pub invite_uuid: u64,
    /// `1` to accept the account-friend invite, `0` to decline/reject (`+0x08`)
    pub accept: bool,
}

impl Wire for FriendshipAccountInviteRespond {
    const MIN_BITS: usize = 64 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.invite_uuid, 64);
        w.write_bool(self.accept);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_invite_uuid = r.read_bits(64)?;
        let f_accept = r.read_bool()?;
        Ok(Self { invite_uuid: f_invite_uuid, accept: f_accept })
    }
}

impl Message for FriendshipAccountInviteRespond {
    const OPCODE: u16 = 0x03A1;
    const NAME: &'static str = "FriendshipAccountInviteRespond";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03A2 FriendshipAccountInviteMarkSeen (C2S).
///
/// Spec: `spec/protocol/0x03A2-FriendshipAccountInviteMarkSeen.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_1405df020 <- FUN_14070ec10 (FriendshipLib.AccountInviteMarkSeen)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountInviteMarkSeen {
    /// 64-bit account invite ID (`+0x00`)
    /// Wire: 64 bits.
    pub invite_uuid: u64,
}

impl Wire for FriendshipAccountInviteMarkSeen {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.invite_uuid, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_invite_uuid = r.read_bits(64)?;
        Ok(Self { invite_uuid: f_invite_uuid })
    }
}

impl Message for FriendshipAccountInviteMarkSeen {
    const OPCODE: u16 = 0x03A2;
    const NAME: &'static str = "FriendshipAccountInviteMarkSeen";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03A3 FriendshipAccountFriendsSnapshot (S2C).
///
/// Spec: `spec/protocol/0x03A3-FriendshipAccountFriendsSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14009c6e0`; handler `FUN_1405e0bd0 (world dispatcher case 0x1403f0a15)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountFriendsSnapshot {
    /// account friend entries (`*(+0x08)`, `FUN_14009c580`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub friends: Vec<AccountFriendEntry>,
}

impl Wire for FriendshipAccountFriendsSnapshot {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.friends.len(), 32, "FriendshipAccountFriendsSnapshot.count")?;
        for e in self.friends.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <AccountFriendEntry as Wire>::MIN_BITS, "FriendshipAccountFriendsSnapshot.count")?;
        let mut f_friends = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_friends.push(AccountFriendEntry::decode(r)?); }
        Ok(Self { friends: f_friends })
    }
}

impl Message for FriendshipAccountFriendsSnapshot {
    const OPCODE: u16 = 0x03A3;
    const NAME: &'static str = "FriendshipAccountFriendsSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03A4 FriendshipAccountLocationUpdate (S2C).
///
/// Spec: `spec/protocol/0x03A4-FriendshipAccountLocationUpdate.md` (status derived).
///
/// Client functions: read `FUN_14009cb30`; handler `FUN_1405e1b40 (world dispatcher case 0x1403f0b3a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountLocationUpdate {
    /// updated account-friend character zones (`*(+0x08)`, `FUN_14009ca90`)
    /// Wire: a 16-bit count (`count`), then the elements.
    pub locations: Vec<AccountFriendLocationEntry>,
}

impl Wire for FriendshipAccountLocationUpdate {
    const MIN_BITS: usize = 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.locations.len(), 16, "FriendshipAccountLocationUpdate.count")?;
        for e in self.locations.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(16, <AccountFriendLocationEntry as Wire>::MIN_BITS, "FriendshipAccountLocationUpdate.count")?;
        let mut f_locations = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_locations.push(AccountFriendLocationEntry::decode(r)?); }
        Ok(Self { locations: f_locations })
    }
}

impl Message for FriendshipAccountLocationUpdate {
    const OPCODE: u16 = 0x03A4;
    const NAME: &'static str = "FriendshipAccountLocationUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03A5 FriendshipAccountPersonalFlagsUpdate (S2C).
///
/// Spec: `spec/protocol/0x03A5-FriendshipAccountPersonalFlagsUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `inline in world dispatcher FUN_1403ec6a0 (case 0x1403f0ac5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountPersonalFlagsUpdate {
    /// account personal flags (`+0x00`; `(flags & 2) != 0` sets `bIgnoreStrangerInvites` at `world + 0x6ae0`)
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for FriendshipAccountPersonalFlagsUpdate {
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

impl Message for FriendshipAccountPersonalFlagsUpdate {
    const OPCODE: u16 = 0x03A5;
    const NAME: &'static str = "FriendshipAccountPersonalFlagsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03A6 FriendshipAccountPersonalStatusSnapshot (S2C).
///
/// Spec: `spec/protocol/0x03A6-FriendshipAccountPersonalStatusSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14009c7a0`; handler `FUN_1405e16c0 (world dispatcher case 0x1403f0aaf)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountPersonalStatusSnapshot {
    /// local player's public account note (`+0x00`, Lua `strPublicNote`)
    /// Wire: a wide string.
    pub public_note: WString,
    /// local player's public account display name (`+0x08`, Lua `strDisplayName`)
    /// Wire: a wide string.
    pub display_name: WString,
    /// `FriendshipLib.AccountPresenceState_*` (`+0x10`, `0..3`, Lua `nPresenceState`)
    /// Wire: 3 bits.
    pub presence_state: u8,
    /// `1` if ignoring stranger account invites (`+0x14`, Lua `bIgnoreStrangerInvites`)
    pub ignore_stranger_invites: bool,
}

impl Wire for FriendshipAccountPersonalStatusSnapshot {
    const MIN_BITS: usize = 8 + 8 + 3 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.public_note, "FriendshipAccountPersonalStatusSnapshot.public_note")?;
        w.write_wstring(&self.display_name, "FriendshipAccountPersonalStatusSnapshot.display_name")?;
        w.write_uint(self.presence_state as u64, 3, "FriendshipAccountPersonalStatusSnapshot.presence_state")?;
        w.write_bool(self.ignore_stranger_invites);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_note = r.read_wstring("FriendshipAccountPersonalStatusSnapshot.public_note")?;
        let f_display_name = r.read_wstring("FriendshipAccountPersonalStatusSnapshot.display_name")?;
        let f_presence_state = r.read_bits(3)? as u8;
        let f_ignore_stranger_invites = r.read_bool()?;
        Ok(Self { public_note: f_public_note, display_name: f_display_name, presence_state: f_presence_state, ignore_stranger_invites: f_ignore_stranger_invites })
    }
}

impl Message for FriendshipAccountPersonalStatusSnapshot {
    const OPCODE: u16 = 0x03A6;
    const NAME: &'static str = "FriendshipAccountPersonalStatusSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03A7 FriendshipSetAccountPresenceState (C2S).
///
/// Spec: `spec/protocol/0x03A7-FriendshipSetAccountPresenceState.md` (status derived).
///
/// Client functions: write `FUN_14007edf0`; sender `FUN_1405df720 <- FUN_1405df560 <- FUN_14070e4a0 (FriendshipLib.SetPersonalPresenceState), /afk, /dnd`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSetAccountPresenceState {
    /// `FriendshipLib.AccountPresenceState_*` (`+0x00`: `0` = `Available`, `1` = `Away`, `2` = `Busy`, `3` = `Invisible`)
    /// Wire: 3 bits.
    pub presence_state: u8,
}

impl Wire for FriendshipSetAccountPresenceState {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.presence_state as u64, 3, "FriendshipSetAccountPresenceState.presence_state")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_presence_state = r.read_bits(3)? as u8;
        Ok(Self { presence_state: f_presence_state })
    }
}

impl Message for FriendshipSetAccountPresenceState {
    const OPCODE: u16 = 0x03A7;
    const NAME: &'static str = "FriendshipSetAccountPresenceState";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03AA FriendshipAccountPresenceUpdate (S2C).
///
/// Spec: `spec/protocol/0x03AA-FriendshipAccountPresenceUpdate.md` (status derived).
///
/// Client functions: read `FUN_140098220`; handler `FUN_1405e1540 (world dispatcher case 0x1403f0a99)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountPresenceUpdate {
    /// `0` for local player personal presence, else `AccountFriendEntry.account_key` (`+0x00`)
    /// Wire: 32 bits.
    pub account_key: u32,
    /// `FriendshipLib.AccountPresenceState_*` (`+0x04`, `0..3`)
    /// Wire: 3 bits.
    pub presence_state: u8,
}

impl Wire for FriendshipAccountPresenceUpdate {
    const MIN_BITS: usize = 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.account_key as u64, 32);
        w.write_uint(self.presence_state as u64, 3, "FriendshipAccountPresenceUpdate.presence_state")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_key = r.read_bits(32)? as u32;
        let f_presence_state = r.read_bits(3)? as u8;
        Ok(Self { account_key: f_account_key, presence_state: f_presence_state })
    }
}

impl Message for FriendshipAccountPresenceUpdate {
    const OPCODE: u16 = 0x03AA;
    const NAME: &'static str = "FriendshipAccountPresenceUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03AC FriendshipSetPublicNote (C2S).
///
/// Spec: `spec/protocol/0x03AC-FriendshipSetPublicNote.md` (status derived).
///
/// Client functions: write `FUN_14007ae80`; sender `FUN_1405df1b0 <- FUN_14070eee0 (FriendshipLib.SetPublicNote)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSetPublicNote {
    /// new public account status note (`+0x00`)
    /// Wire: a wide string.
    pub public_note: WString,
}

impl Wire for FriendshipSetPublicNote {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.public_note, "FriendshipSetPublicNote.public_note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_note = r.read_wstring("FriendshipSetPublicNote.public_note")?;
        Ok(Self { public_note: f_public_note })
    }
}

impl Message for FriendshipSetPublicNote {
    const OPCODE: u16 = 0x03AC;
    const NAME: &'static str = "FriendshipSetPublicNote";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03AD FriendshipAccountPublicNoteUpdate (S2C).
///
/// Spec: `spec/protocol/0x03AD-FriendshipAccountPublicNoteUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400980f0`; handler `FUN_1405e1200 (world dispatcher case 0x1403f0a6d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountPublicNoteUpdate {
    /// `0` for local player personal note, else `AccountFriendEntry.account_key` (`+0x00`)
    /// Wire: 32 bits.
    pub account_key: u32,
    /// updated public account note (`+0x08`)
    /// Wire: a wide string.
    pub public_note: WString,
}

impl Wire for FriendshipAccountPublicNoteUpdate {
    const MIN_BITS: usize = 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.account_key as u64, 32);
        w.write_wstring(&self.public_note, "FriendshipAccountPublicNoteUpdate.public_note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_key = r.read_bits(32)? as u32;
        let f_public_note = r.read_wstring("FriendshipAccountPublicNoteUpdate.public_note")?;
        Ok(Self { account_key: f_account_key, public_note: f_public_note })
    }
}

impl Message for FriendshipAccountPublicNoteUpdate {
    const OPCODE: u16 = 0x03AD;
    const NAME: &'static str = "FriendshipAccountPublicNoteUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03AE FriendshipAccountPrivateNoteUpdate (S2C).
///
/// Spec: `spec/protocol/0x03AE-FriendshipAccountPrivateNoteUpdate.md` (status derived).
///
/// Client functions: read `FUN_14009bf70`; handler `FUN_1405e1940 (world dispatcher case 0x1403f0b0e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountPrivateNoteUpdate {
    /// 64-bit account friendship ID (`+0x00`)
    /// Wire: 64 bits.
    pub friend_uuid: u64,
    /// updated private note (`+0x08`, Lua `strPrivateNote`)
    /// Wire: a wide string.
    pub private_note: WString,
}

impl Wire for FriendshipAccountPrivateNoteUpdate {
    const MIN_BITS: usize = 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friend_uuid, 64);
        w.write_wstring(&self.private_note, "FriendshipAccountPrivateNoteUpdate.private_note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friend_uuid = r.read_bits(64)?;
        let f_private_note = r.read_wstring("FriendshipAccountPrivateNoteUpdate.private_note")?;
        Ok(Self { friend_uuid: f_friend_uuid, private_note: f_private_note })
    }
}

impl Message for FriendshipAccountPrivateNoteUpdate {
    const OPCODE: u16 = 0x03AE;
    const NAME: &'static str = "FriendshipAccountPrivateNoteUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03AF FriendshipAccountRemove (C2S).
///
/// Spec: `spec/protocol/0x03AF-FriendshipAccountRemove.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_1405def50 (FriendshipLib.AccountRemove), FUN_1405e3db0 (/unfriendAccount)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountRemove {
    /// 64-bit account friendship ID to remove (`+0x00`)
    /// Wire: 64 bits.
    pub friend_uuid: u64,
}

impl Wire for FriendshipAccountRemove {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friend_uuid, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friend_uuid = r.read_bits(64)?;
        Ok(Self { friend_uuid: f_friend_uuid })
    }
}

impl Message for FriendshipAccountRemove {
    const OPCODE: u16 = 0x03AF;
    const NAME: &'static str = "FriendshipAccountRemove";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03B0 FriendshipAccountRemoved (S2C).
///
/// Spec: `spec/protocol/0x03B0-FriendshipAccountRemoved.md` (status derived).
///
/// Client functions: read `FUN_1400806f0`; handler `FUN_1405e0f80 (world dispatcher case 0x1403f0a2b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountRemoved {
    /// 64-bit account friendship ID removed (`+0x00`)
    /// Wire: 64 bits.
    pub friend_uuid: u64,
}

impl Wire for FriendshipAccountRemoved {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friend_uuid, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friend_uuid = r.read_bits(64)?;
        Ok(Self { friend_uuid: f_friend_uuid })
    }
}

impl Message for FriendshipAccountRemoved {
    const OPCODE: u16 = 0x03B0;
    const NAME: &'static str = "FriendshipAccountRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03B1 FriendshipAccountLastOnlineUpdate (S2C).
///
/// Spec: `spec/protocol/0x03B1-FriendshipAccountLastOnlineUpdate.md` (status derived).
///
/// Client functions: read `FUN_14009c990`; handler `FUN_1405e1860 (world dispatcher case 0x1403f0af8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountLastOnlineUpdate {
    /// 32-bit account friend key matching `AccountFriendEntry.account_key` (`+0x00`)
    /// Wire: 32 bits.
    pub account_key: u32,
    /// elapsed days since last online (`+0x04`, `FUN_14006c1c0`, Lua `fLastOnline`)
    /// Wire: 32 bits.
    pub last_online_days: f32,
}

impl Wire for FriendshipAccountLastOnlineUpdate {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.account_key as u64, 32);
        w.write_f32(self.last_online_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_key = r.read_bits(32)? as u32;
        let f_last_online_days = r.read_f32()?;
        Ok(Self { account_key: f_account_key, last_online_days: f_last_online_days })
    }
}

impl Message for FriendshipAccountLastOnlineUpdate {
    const OPCODE: u16 = 0x03B1;
    const NAME: &'static str = "FriendshipAccountLastOnlineUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03B2 FriendshipAccountCharacterLevelUpdate (S2C).
///
/// Spec: `spec/protocol/0x03B2-FriendshipAccountCharacterLevelUpdate.md` (status derived).
///
/// Client functions: read `FUN_14009c9e0`; handler `FUN_1405e1a00 (world dispatcher case 0x1403f0b24)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipAccountCharacterLevelUpdate {
    /// 32-bit account friend key matching `AccountFriendEntry.account_key` (`+0x00`)
    /// Wire: 32 bits.
    pub account_key: u32,
    /// online character `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_1400852f0`)
    pub character: ItemCharacterIdentity,
    /// updated character level (`+0x18`, `FUN_14006be30`, Lua `nLevel`)
    /// Wire: 8 bits.
    pub level: u8,
}

impl Wire for FriendshipAccountCharacterLevelUpdate {
    const MIN_BITS: usize = 32 + <ItemCharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.account_key as u64, 32);
        self.character.encode(w)?;
        w.put(self.level as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_key = r.read_bits(32)? as u32;
        let f_character = ItemCharacterIdentity::decode(r)?;
        let f_level = r.read_bits(8)? as u8;
        Ok(Self { account_key: f_account_key, character: f_character, level: f_level })
    }
}

impl Message for FriendshipAccountCharacterLevelUpdate {
    const OPCODE: u16 = 0x03B2;
    const NAME: &'static str = "FriendshipAccountCharacterLevelUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03B7 FriendshipSetAutoResponseMessages (C2S).
///
/// Spec: `spec/protocol/0x03B7-FriendshipSetAutoResponseMessages.md` (status derived).
///
/// Client functions: write `FUN_14007e4b0`; sender `FUN_1405de2e0 / FUN_1405df560 <- SetAutoResponseMessages, SetAwayFromKeyboardMessage, SetDoNotDisturbMessage, /afk, /dnd`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSetAutoResponseMessages {
    /// AFK auto-response text (`+0x00`, stored at `world + 0x6ae8`)
    /// Wire: a wide string.
    pub away_message: WString,
    /// DND / Busy auto-response text (`+0x08`, stored at `world + 0x6af0`)
    /// Wire: a wide string.
    pub busy_message: WString,
}

impl Wire for FriendshipSetAutoResponseMessages {
    const MIN_BITS: usize = 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.away_message, "FriendshipSetAutoResponseMessages.away_message")?;
        w.write_wstring(&self.busy_message, "FriendshipSetAutoResponseMessages.busy_message")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_away_message = r.read_wstring("FriendshipSetAutoResponseMessages.away_message")?;
        let f_busy_message = r.read_wstring("FriendshipSetAutoResponseMessages.busy_message")?;
        Ok(Self { away_message: f_away_message, busy_message: f_busy_message })
    }
}

impl Message for FriendshipSetAutoResponseMessages {
    const OPCODE: u16 = 0x03B7;
    const NAME: &'static str = "FriendshipSetAutoResponseMessages";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03BF FriendshipGetLocationsRequest (C2S).
///
/// Spec: `spec/protocol/0x03BF-FriendshipGetLocationsRequest.md` (status derived).
///
/// Client functions: write `FUN_14009ba00`; sender `FUN_1405de9c0 <- FUN_14070d8c0 (FriendshipLib.GetLocations)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipGetLocationsRequest {
    /// online character friend `(realm_id, character_id)` pairs (`*(+0x08)`, `FUN_140085170`)
    /// Wire: a 8-bit count (`character_count`), then the elements.
    pub characters: Vec<ItemCharacterIdentity>,
    /// online account friend UUIDs (`*(+0x18)`, `FUN_1403360d0` over `account_count * 8` bytes)
    /// Wire: a 8-bit count (`account_count`), then the elements.
    pub account_friend_uuids: Vec<u64>,
}

impl Wire for FriendshipGetLocationsRequest {
    const MIN_BITS: usize = 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.characters.len(), 8, "FriendshipGetLocationsRequest.character_count")?;
        for e in self.characters.iter() {
            (*e).encode(w)?;
        }
        w.write_count(self.account_friend_uuids.len(), 8, "FriendshipGetLocationsRequest.account_count")?;
        for e in self.account_friend_uuids.iter() {
            w.write_uint(*e, 64, "FriendshipGetLocationsRequest.account_friend_uuids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_character_count = r.read_count(8, <ItemCharacterIdentity as Wire>::MIN_BITS, "FriendshipGetLocationsRequest.character_count")?;
        let mut f_characters = Vec::with_capacity(n_character_count);
        for _ in 0..n_character_count { f_characters.push(ItemCharacterIdentity::decode(r)?); }
        let n_account_count = r.read_count(8, 64, "FriendshipGetLocationsRequest.account_count")?;
        let mut f_account_friend_uuids = Vec::with_capacity(n_account_count);
        for _ in 0..n_account_count { f_account_friend_uuids.push(r.read_bits(64)?); }
        Ok(Self { characters: f_characters, account_friend_uuids: f_account_friend_uuids })
    }
}

impl Message for FriendshipGetLocationsRequest {
    const OPCODE: u16 = 0x03BF;
    const NAME: &'static str = "FriendshipGetLocationsRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03C0 FriendshipLocationsResponse (S2C).
///
/// Spec: `spec/protocol/0x03C0-FriendshipLocationsResponse.md` (status derived).
///
/// Client functions: read `FUN_14009c1d0`; handler `FUN_1405e09e0 (world dispatcher case 0x1403f09d3)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipLocationsResponse {
    /// character-friend `friendship_uuid` values (`*(+0x08)`, `FUN_140337160` over `count * 8` bytes)
    /// Wire: the elements; their number is the 8-bit count `count`.
    pub friendship_uuids: Vec<u64>,
    /// parallel `WorldZone.tbl` IDs (`*(+0x10)`, `FUN_140337160` over `count * 4` bytes)
    /// Wire: the elements; their number is the 8-bit count `count`.
    pub world_zone_ids: Vec<u32>,
}

impl Wire for FriendshipLocationsResponse {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.friendship_uuids.len();
        if self.world_zone_ids.len() != n_count { return Err(EncodeError::CountMismatch { field: "FriendshipLocationsResponse.count", a: n_count, b: self.world_zone_ids.len() }); }
        w.write_count(n_count, 8, "FriendshipLocationsResponse.count")?;
        for e in self.friendship_uuids.iter() {
            w.write_uint(*e, 64, "FriendshipLocationsResponse.friendship_uuids")?;
        }
        for e in self.world_zone_ids.iter() {
            w.write_uint(*e as u64, 32, "FriendshipLocationsResponse.world_zone_ids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(8, (64) + (32), "FriendshipLocationsResponse.count")?;
        let mut f_friendship_uuids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_friendship_uuids.push(r.read_bits(64)?); }
        let mut f_world_zone_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_world_zone_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { friendship_uuids: f_friendship_uuids, world_zone_ids: f_world_zone_ids })
    }
}

impl Message for FriendshipLocationsResponse {
    const OPCODE: u16 = 0x03C0;
    const NAME: &'static str = "FriendshipLocationsResponse";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03C6 FriendshipCharacterLevelUpdate (S2C).
///
/// Spec: `spec/protocol/0x03C6-FriendshipCharacterLevelUpdate.md` (status derived).
///
/// Client functions: read `FUN_140086e70`; handler `FUN_1405e02a0 (world dispatcher case 0x1403f094d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipCharacterLevelUpdate {
    /// friend `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_1400852f0`)
    pub character: ItemCharacterIdentity,
    /// updated character level (`+0x10`, stored at `entry + 0xe8`, Lua `nLevel`)
    /// Wire: 32 bits.
    pub level: u32,
}

impl Wire for FriendshipCharacterLevelUpdate {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.character.encode(w)?;
        w.put(self.level as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character = ItemCharacterIdentity::decode(r)?;
        let f_level = r.read_bits(32)? as u32;
        Ok(Self { character: f_character, level: f_level })
    }
}

impl Message for FriendshipCharacterLevelUpdate {
    const OPCODE: u16 = 0x03C6;
    const NAME: &'static str = "FriendshipCharacterLevelUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03C7 FriendshipSetNoteByIdentity (C2S).
///
/// Spec: `spec/protocol/0x03C7-FriendshipSetNoteByIdentity.md` (status derived).
///
/// Client functions: write `FUN_140086850`; sender `FUN_1405de700 <- FUN_14070dad0 (FriendshipLib.SetNote)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSetNoteByIdentity {
    /// target character `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub target: ItemCharacterIdentity,
    /// new note text (`+0x10`)
    /// Wire: a wide string.
    pub note: WString,
}

impl Wire for FriendshipSetNoteByIdentity {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.target.encode(w)?;
        w.write_wstring(&self.note, "FriendshipSetNoteByIdentity.note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target = ItemCharacterIdentity::decode(r)?;
        let f_note = r.read_wstring("FriendshipSetNoteByIdentity.note")?;
        Ok(Self { target: f_target, note: f_note })
    }
}

impl Message for FriendshipSetNoteByIdentity {
    const OPCODE: u16 = 0x03C7;
    const NAME: &'static str = "FriendshipSetNoteByIdentity";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03C8 FriendshipSetNoteByName (C2S).
///
/// Spec: `spec/protocol/0x03C8-FriendshipSetNoteByName.md` (status derived).
///
/// Client functions: write `FUN_14009b700`; sender `FUN_1405de650 <- FUN_1405e3940 (/friendNote)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipSetNoteByName {
    /// target character name (`+0x00`)
    /// Wire: a wide string.
    pub character_name: WString,
    /// target realm name, or empty string for local realm (`+0x08`)
    /// Wire: a wide string.
    pub realm_name: WString,
    /// new note text (`+0x10`)
    /// Wire: a wide string.
    pub note: WString,
}

impl Wire for FriendshipSetNoteByName {
    const MIN_BITS: usize = 8 + 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.character_name, "FriendshipSetNoteByName.character_name")?;
        w.write_wstring(&self.realm_name, "FriendshipSetNoteByName.realm_name")?;
        w.write_wstring(&self.note, "FriendshipSetNoteByName.note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_name = r.read_wstring("FriendshipSetNoteByName.character_name")?;
        let f_realm_name = r.read_wstring("FriendshipSetNoteByName.realm_name")?;
        let f_note = r.read_wstring("FriendshipSetNoteByName.note")?;
        Ok(Self { character_name: f_character_name, realm_name: f_realm_name, note: f_note })
    }
}

impl Message for FriendshipSetNoteByName {
    const OPCODE: u16 = 0x03C8;
    const NAME: &'static str = "FriendshipSetNoteByName";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03C9 FriendshipNoteUpdated (S2C).
///
/// Spec: `spec/protocol/0x03C9-FriendshipNoteUpdated.md` (status derived).
///
/// Client functions: read `FUN_14009bf70`; handler `FUN_1405e0360 (world dispatcher case 0x1403f0921)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipNoteUpdated {
    /// 64-bit character social entry ID (`+0x00`)
    /// Wire: 64 bits.
    pub friendship_uuid: u64,
    /// updated note text (`+0x08`, stored at `entry + 0xd8`, Lua `strNote`)
    /// Wire: a wide string.
    pub note: WString,
}

impl Wire for FriendshipNoteUpdated {
    const MIN_BITS: usize = 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friendship_uuid, 64);
        w.write_wstring(&self.note, "FriendshipNoteUpdated.note")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friendship_uuid = r.read_bits(64)?;
        let f_note = r.read_wstring("FriendshipNoteUpdated.note")?;
        Ok(Self { friendship_uuid: f_friendship_uuid, note: f_note })
    }
}

impl Message for FriendshipNoteUpdated {
    const OPCODE: u16 = 0x03C9;
    const NAME: &'static str = "FriendshipNoteUpdated";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03CB FriendshipTypeUpdated (S2C).
///
/// Spec: `spec/protocol/0x03CB-FriendshipTypeUpdated.md` (status derived).
///
/// Client functions: read `FUN_140084570`; handler `FUN_1405e0080 (world dispatcher case 0x1403f090b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FriendshipTypeUpdated {
    /// 64-bit character social entry ID (`+0x00`)
    /// Wire: 64 bits.
    pub friendship_uuid: u64,
    /// updated `CharacterFriendshipType` (`+0x08`: `0` = Friend, `1` = Ignore, `3` = Rival, `4` = Friend+Rival)
    /// Wire: 4 bits.
    pub friendship_type: u8,
}

impl Wire for FriendshipTypeUpdated {
    const MIN_BITS: usize = 64 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friendship_uuid, 64);
        w.write_uint(self.friendship_type as u64, 4, "FriendshipTypeUpdated.friendship_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friendship_uuid = r.read_bits(64)?;
        let f_friendship_type = r.read_bits(4)? as u8;
        Ok(Self { friendship_uuid: f_friendship_uuid, friendship_type: f_friendship_type })
    }
}

impl Message for FriendshipTypeUpdated {
    const OPCODE: u16 = 0x03CB;
    const NAME: &'static str = "FriendshipTypeUpdated";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x03E0 ServerConsoleCommand (C2S).
///
/// Spec: `spec/protocol/0x03E0-ServerConsoleCommand.md` (status derived).
///
/// Client functions: write `FUN_14007ae80`; sender `FUN_14063fb10 (/c and /cc)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerConsoleCommand {
    /// raw UTF-16 command string after `/c` or `/cc` (`*(param_1 + 8)`, `FUN_140336040`)
    /// Wire: a wide string.
    pub command: WString,
}

impl Wire for ServerConsoleCommand {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.command, "ServerConsoleCommand.command")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_command = r.read_wstring("ServerConsoleCommand.command")?;
        Ok(Self { command: f_command })
    }
}

impl Message for ServerConsoleCommand {
    const OPCODE: u16 = 0x03E0;
    const NAME: &'static str = "ServerConsoleCommand";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03E6 RequestCommodityInfo (C2S).
///
/// Spec: `spec/protocol/0x03E6-RequestCommodityInfo.md` (status derived).
///
/// Client functions: write `FUN_140085420`; sender `FUN_14075f0d0 (MarketplaceLib.RequestCommodityInfo)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestCommodityInfo {
    /// `Item2.tbl` commodity item ID (`+0x00`)
    /// Wire: 18 bits.
    pub item_id: u32,
}

impl Wire for RequestCommodityInfo {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "RequestCommodityInfo.item_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        Ok(Self { item_id: f_item_id })
    }
}

impl Message for RequestCommodityInfo {
    const OPCODE: u16 = 0x03E6;
    const NAME: &'static str = "RequestCommodityInfo";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03E7 RequestCREDDHistory (C2S).
///
/// Spec: `spec/protocol/0x03E7-RequestCREDDHistory.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_140712490 (CREDDExchangeLib.GetCREDDHistory)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestCREDDHistory {
}

impl Wire for RequestCREDDHistory {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for RequestCREDDHistory {
    const OPCODE: u16 = 0x03E7;
    const NAME: &'static str = "RequestCREDDHistory";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03EC RequestOwnedCommodityOrders (C2S).
///
/// Spec: `spec/protocol/0x03EC-RequestOwnedCommodityOrders.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_14075f110 (MarketplaceLib.RequestOwnedCommodityOrders)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestOwnedCommodityOrders {
}

impl Wire for RequestOwnedCommodityOrders {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for RequestOwnedCommodityOrders {
    const OPCODE: u16 = 0x03EC;
    const NAME: &'static str = "RequestOwnedCommodityOrders";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03ED RequestOwnedItemAuctions (C2S).
///
/// Spec: `spec/protocol/0x03ED-RequestOwnedItemAuctions.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_1407607f0 (MarketplaceLib.RequestOwnedItemAuctions)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestOwnedItemAuctions {
}

impl Wire for RequestOwnedItemAuctions {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for RequestOwnedItemAuctions {
    const OPCODE: u16 = 0x03ED;
    const NAME: &'static str = "RequestOwnedItemAuctions";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03F1 GiftPendingItemGroupToAccount (C2S).
///
/// Spec: `spec/protocol/0x03F1-GiftPendingItemGroupToAccount.md` (status derived).
///
/// Client functions: write `FUN_1400a0550`; sender `FUN_140006e50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GiftPendingItemGroupToAccount {
    /// `AccountPendingItemRecord.group_id` (`+0x00`, `FUN_140336040`)
    /// Wire: a wide string.
    pub group_id: WString,
    /// target account friend ID (`+0x08`)
    /// Wire: 64 bits.
    pub friend_account_id: u64,
    /// `0` (`+0x10`, zeroed in `FUN_140006e50`)
    /// Wire: 32 bits.
    pub reserved_zero: u32,
    /// `{14-bit realm_id, u64 character_id}` of the active character (`+0x18..+0x27`, `FUN_140085170`; `{0, 0}` in pregame)
    pub sender: ItemCharacterIdentity,
}

impl Wire for GiftPendingItemGroupToAccount {
    const MIN_BITS: usize = 8 + 64 + 32 + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.group_id, "GiftPendingItemGroupToAccount.group_id")?;
        w.put(self.friend_account_id, 64);
        w.put(self.reserved_zero as u64, 32);
        self.sender.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_wstring("GiftPendingItemGroupToAccount.group_id")?;
        let f_friend_account_id = r.read_bits(64)?;
        let f_reserved_zero = r.read_bits(32)? as u32;
        let f_sender = ItemCharacterIdentity::decode(r)?;
        Ok(Self { group_id: f_group_id, friend_account_id: f_friend_account_id, reserved_zero: f_reserved_zero, sender: f_sender })
    }
}

impl Message for GiftPendingItemGroupToAccount {
    const OPCODE: u16 = 0x03F1;
    const NAME: &'static str = "GiftPendingItemGroupToAccount";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x03F2 GiftPendingItemGroupToCharacter (C2S).
///
/// Spec: `spec/protocol/0x03F2-GiftPendingItemGroupToCharacter.md` (status derived).
///
/// Client functions: write `FUN_140080990`; sender `FUN_140006d60`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GiftPendingItemGroupToCharacter {
    /// `AccountPendingItemRecord.group_id` (`+0x00`, `FUN_140336040`)
    /// Wire: a wide string.
    pub group_id: WString,
    /// `{14-bit realm_id, u64 character_id}` of the target character friend (`+0x08..+0x17`, `FUN_140085170`)
    pub friend_character: ItemCharacterIdentity,
}

impl Wire for GiftPendingItemGroupToCharacter {
    const MIN_BITS: usize = 8 + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.group_id, "GiftPendingItemGroupToCharacter.group_id")?;
        self.friend_character.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_wstring("GiftPendingItemGroupToCharacter.group_id")?;
        let f_friend_character = ItemCharacterIdentity::decode(r)?;
        Ok(Self { group_id: f_group_id, friend_character: f_friend_character })
    }
}

impl Message for GiftPendingItemGroupToCharacter {
    const OPCODE: u16 = 0x03F2;
    const NAME: &'static str = "GiftPendingItemGroupToCharacter";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0400 ConfirmPartialUnlockRequest (C2S).
///
/// Spec: `spec/protocol/0x0400-ConfirmPartialUnlockRequest.md` (status derived).
///
/// Client functions: write `FUN_140088d70`; sender `FUN_1404528b0 (GameLib.ConfirmPartialUnlock)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfirmPartialUnlockRequest {
    /// 9-bit `location` + 32-bit `slot` (`41` bits via `FUN_1400a8c80`, taken from `item + 0x20` of the pending item `*(mgr + 0x18)`)
    pub item_location: ItemLocation,
}

impl Wire for ConfirmPartialUnlockRequest {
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

impl Message for ConfirmPartialUnlockRequest {
    const OPCODE: u16 = 0x0400;
    const NAME: &'static str = "ConfirmPartialUnlockRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0411 GroupGotoInstance (C2S).
///
/// Spec: `spec/protocol/0x0411-GroupGotoInstance.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_140744610 (GroupLib.GotoGroupInstance)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupGotoInstance {
    /// active primary group ID (`+0x00`, loaded from `*(primary_group + 0x48)`)
    /// Wire: 64 bits.
    pub group_id: u64,
}

impl Wire for GroupGotoInstance {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        Ok(Self { group_id: f_group_id })
    }
}

impl Message for GroupGotoInstance {
    const OPCODE: u16 = 0x0411;
    const NAME: &'static str = "GroupGotoInstance";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0414 GroupInstanceDifficultyChanged (S2C).
///
/// Spec: `spec/protocol/0x0414-GroupInstanceDifficultyChanged.md` (status derived).
///
/// Client functions: read `FUN_140083b40`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupInstanceDifficultyChanged {
    /// target 64-bit group ID (`+0x00`, matched against `*(primary_group + 0x48)`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// 32-bit unsigned value (`+0x08`, unpacked by `FUN_140083b40` and unread by the inline world handler at `0x1403f06a7`; `[candidate]` sub-group / world / result code) `[unproven]`
    /// Wire: 32 bits.
    pub unknown_08: u32,
    /// `GroupLib.Difficulty` (`+0x10`, `0 = Normal`, `1 = Veteran`, stored at `primary_group + 0x24`)
    /// Wire: 2 bits.
    pub difficulty: u8,
}

impl Wire for GroupInstanceDifficultyChanged {
    const MIN_BITS: usize = 64 + 32 + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        w.put(self.unknown_08 as u64, 32);
        w.write_uint(self.difficulty as u64, 2, "GroupInstanceDifficultyChanged.difficulty")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_unknown_08 = r.read_bits(32)? as u32;
        let f_difficulty = r.read_bits(2)? as u8;
        Ok(Self { group_id: f_group_id, unknown_08: f_unknown_08, difficulty: f_difficulty })
    }
}

impl Message for GroupInstanceDifficultyChanged {
    const OPCODE: u16 = 0x0414;
    const NAME: &'static str = "GroupInstanceDifficultyChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0422 GroupJoinRequest (C2S).
///
/// Spec: `spec/protocol/0x0422-GroupJoinRequest.md` (status derived).
///
/// Client functions: write `FUN_14007e4b0`; sender `FUN_1407427b0 (GroupLib.Join), FUN_14063bdc0 (/join)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupJoinRequest {
    /// target character name (`+0x00`; nothing is sent if empty)
    /// Wire: a wide string.
    pub name: WString,
    /// target realm name, or empty string (`+0x08`)
    /// Wire: a wide string.
    pub realm: WString,
}

impl Wire for GroupJoinRequest {
    const MIN_BITS: usize = 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.name, "GroupJoinRequest.name")?;
        w.write_wstring(&self.realm, "GroupJoinRequest.realm")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_name = r.read_wstring("GroupJoinRequest.name")?;
        let f_realm = r.read_wstring("GroupJoinRequest.realm")?;
        Ok(Self { name: f_name, realm: f_realm })
    }
}

impl Message for GroupJoinRequest {
    const OPCODE: u16 = 0x0422;
    const NAME: &'static str = "GroupJoinRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0424 GroupJoinRequested (S2C).
///
/// Spec: `spec/protocol/0x0424-GroupJoinRequested.md` (status derived).
///
/// Client functions: read `FUN_1400843f0`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403f051e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupJoinRequested {
    /// group ID stored at `world + 0x6c30` (`+0x00`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// requester profile (`+0x08..+0xcf`, `FUN_1400828a0`; `requester.info.name` at `+0x20` is stored at `world + 0x6c40` and passed to `Group_JoinRequest`)
    pub requester: GroupMember,
}

impl Wire for GroupJoinRequested {
    const MIN_BITS: usize = 64 + <GroupMember as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        self.requester.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_requester = GroupMember::decode(r)?;
        Ok(Self { group_id: f_group_id, requester: f_requester })
    }
}

impl Message for GroupJoinRequested {
    const OPCODE: u16 = 0x0424;
    const NAME: &'static str = "GroupJoinRequested";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x042A GroupLeaderPhaseChanged (S2C).
///
/// Spec: `spec/protocol/0x042A-GroupLeaderPhaseChanged.md` (status derived).
///
/// Client functions: read `FUN_14007ea30`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupLeaderPhaseChanged {
    /// first 32-bit phase value (`+0x00`, passed as 2nd Lua argument `[RSP + 0x20]`)
    /// Wire: 32 bits.
    pub phase_a: u32,
    /// second 32-bit phase value (`+0x04`, passed as 3rd Lua argument `[RSP + 0x28]`)
    /// Wire: 32 bits.
    pub phase_b: u32,
    /// 1-bit flag (`+0x08`, passed as 1st Lua argument `R9D`)
    pub is_in_other_phase: bool,
}

impl Wire for GroupLeaderPhaseChanged {
    const MIN_BITS: usize = 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.phase_a as u64, 32);
        w.put(self.phase_b as u64, 32);
        w.write_bool(self.is_in_other_phase);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_phase_a = r.read_bits(32)? as u32;
        let f_phase_b = r.read_bits(32)? as u32;
        let f_is_in_other_phase = r.read_bool()?;
        Ok(Self { phase_a: f_phase_a, phase_b: f_phase_b, is_in_other_phase: f_is_in_other_phase })
    }
}

impl Message for GroupLeaderPhaseChanged {
    const OPCODE: u16 = 0x042A;
    const NAME: &'static str = "GroupLeaderPhaseChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0436 GroupMemberMatchPenalties (S2C).
///
/// Spec: `spec/protocol/0x0436-GroupMemberMatchPenalties.md` (status derived).
///
/// Client functions: read `FUN_140099530`; handler `FUN_1406029b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberMatchPenalties {
    /// target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// 32-bit unsigned value (`+0x08`, unpacked by `FUN_140099530` and unread by `FUN_1406029b0`) `[unproven]`
    /// Wire: 32 bits.
    pub unknown_08: u32,
    /// target party member (`+0x10` 14-bit `realm_id`, `+0x18` 64-bit `character_id`)
    pub member: ItemCharacterIdentity,
    /// 16 raw 32-bit remaining cooldown durations in milliseconds (`+0x20..+0x5f`, `0x40` bytes via `FUN_140337160`), indexed by `MatchMakingLib.MatchType` `0..15` (`member + 0x134 + matchType * 4`)
    /// Wire: 16 32-bit values.
    pub penalties_ms: [u32; 16],
}

impl Wire for GroupMemberMatchPenalties {
    const MIN_BITS: usize = 64 + 32 + <ItemCharacterIdentity as Wire>::MIN_BITS + 16 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        w.put(self.unknown_08 as u64, 32);
        self.member.encode(w)?;
        for e in self.penalties_ms.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_unknown_08 = r.read_bits(32)? as u32;
        let f_member = ItemCharacterIdentity::decode(r)?;
        let f_penalties_ms = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { group_id: f_group_id, unknown_08: f_unknown_08, member: f_member, penalties_ms: f_penalties_ms })
    }
}

impl Message for GroupMemberMatchPenalties {
    const OPCODE: u16 = 0x0436;
    const NAME: &'static str = "GroupMemberMatchPenalties";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0439 GroupMentorAreaDialogClosed (C2S).
///
/// Spec: `spec/protocol/0x0439-GroupMentorAreaDialogClosed.md` (status derived).
///
/// Client functions: write `FUN_140083320`; sender `FUN_140743010 (GroupLib.CloseMentoringAOIDialog) -> FUN_1406052d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMentorAreaDialogClosed {
    /// active primary group ID (`+0x00`, `group + 0x48`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// the player (`+0x08..+0x17`, copied from `mgr + 0x50` / `+0x58`, the self identity 0x0427 stores)
    pub self_identity: ItemCharacterIdentity,
}

impl Wire for GroupMentorAreaDialogClosed {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        self.self_identity.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_self_identity = ItemCharacterIdentity::decode(r)?;
        Ok(Self { group_id: f_group_id, self_identity: f_self_identity })
    }
}

impl Message for GroupMentorAreaDialogClosed {
    const OPCODE: u16 = 0x0439;
    const NAME: &'static str = "GroupMentorAreaDialogClosed";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x043B GroupCancelMentoring (C2S).
///
/// Spec: `spec/protocol/0x043B-GroupCancelMentoring.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_140742fa0 (GroupLib.CancelMentoring) -> FUN_140605210`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupCancelMentoring {
    /// active primary group ID (`+0x00`, `group + 0x48`)
    /// Wire: 64 bits.
    pub group_id: u64,
}

impl Wire for GroupCancelMentoring {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        Ok(Self { group_id: f_group_id })
    }
}

impl Message for GroupCancelMentoring {
    const OPCODE: u16 = 0x043B;
    const NAME: &'static str = "GroupCancelMentoring";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x043E GroupAcceptMentoring (C2S).
///
/// Spec: `spec/protocol/0x043E-GroupAcceptMentoring.md` (status derived).
///
/// Client functions: write `FUN_140083320`; sender `FUN_140742f20 (GroupLib.AcceptMentoring) -> FUN_1406050e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupAcceptMentoring {
    /// active primary group ID (`+0x00`, `group + 0x48`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// the member to mentor `(realm_id, character_id)` (`+0x08..+0x17`, the unit's `+0x1A0`)
    pub target: ItemCharacterIdentity,
}

impl Wire for GroupAcceptMentoring {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        self.target.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_target = ItemCharacterIdentity::decode(r)?;
        Ok(Self { group_id: f_group_id, target: f_target })
    }
}

impl Message for GroupAcceptMentoring {
    const OPCODE: u16 = 0x043E;
    const NAME: &'static str = "GroupAcceptMentoring";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x044F GroupReferral (S2C).
///
/// Spec: `spec/protocol/0x044F-GroupReferral.md` (status derived).
///
/// Client functions: read `FUN_140084450`; handler `FUN_1406022c0 (world dispatcher case 0x1403f0554)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupReferral {
    /// target group ID (`+0x00`, matched against `group + 0x48` and stored at `world + 0x6c30`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// referring group member `(realm_id, character_id)` (`+0x08..+0x17`), resolved by `FUN_140605420` to the 0-based `nMemberIdx`
    pub referrer: ItemCharacterIdentity,
    /// referred character name (`+0x18`, stored at `world + 0x6c40`, Lua `strName`)
    /// Wire: a wide string.
    pub name: WString,
}

impl Wire for GroupReferral {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        self.referrer.encode(w)?;
        w.write_wstring(&self.name, "GroupReferral.name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_referrer = ItemCharacterIdentity::decode(r)?;
        let f_name = r.read_wstring("GroupReferral.name")?;
        Ok(Self { group_id: f_group_id, referrer: f_referrer, name: f_name })
    }
}

impl Message for GroupReferral {
    const OPCODE: u16 = 0x044F;
    const NAME: &'static str = "GroupReferral";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0453 GroupRequestResponse (C2S).
///
/// Spec: `spec/protocol/0x0453-GroupRequestResponse.md` (status derived).
///
/// Client functions: write `FUN_140084a10`; sender `FUN_140742e10 (GroupLib.AcceptRequest), FUN_140742ea0 (GroupLib.DenyRequest)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupRequestResponse {
    /// pending request's group ID (`+0x00`, from `0x0424` or `0x044F`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// `1` to accept, `0` to deny (`+0x08`)
    pub accept: bool,
    /// requester or referred player name (`+0x10`)
    /// Wire: a wide string.
    pub name: WString,
    /// `1` when answering [0x0424 GroupJoinRequested](0x0424-GroupJoinRequested.md), `0` when answering [0x044F GroupReferral](0x044F-GroupReferral.md) (`+0x18`)
    pub is_join_request: bool,
}

impl Wire for GroupRequestResponse {
    const MIN_BITS: usize = 64 + 1 + 8 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        w.write_bool(self.accept);
        w.write_wstring(&self.name, "GroupRequestResponse.name")?;
        w.write_bool(self.is_join_request);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_accept = r.read_bool()?;
        let f_name = r.read_wstring("GroupRequestResponse.name")?;
        let f_is_join_request = r.read_bool()?;
        Ok(Self { group_id: f_group_id, accept: f_accept, name: f_name, is_join_request: f_is_join_request })
    }
}

impl Message for GroupRequestResponse {
    const OPCODE: u16 = 0x0453;
    const NAME: &'static str = "GroupRequestResponse";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0456 GroupRequestResult (S2C).
///
/// Spec: `spec/protocol/0x0456-GroupRequestResult.md` (status derived).
///
/// Client functions: read `FUN_140084640`; handler `FUN_140602240 (world dispatcher case 0x1403f0508)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupRequestResult {
    /// group ID (`+0x00`; unread by `FUN_140602240`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// subject character name (`+0x08`, Lua `strName`)
    /// Wire: a wide string.
    pub name: WString,
    /// `GroupLib.Result` enum (`+0x10`, Lua `eResult`; value `10` clears `world + 0x6c30..+0x6c48`)
    /// Wire: 5 bits.
    pub result: u8,
    /// `1` for join request, `0` for referral (`+0x14`, Lua `bIsJoin`)
    pub is_join: bool,
}

impl Wire for GroupRequestResult {
    const MIN_BITS: usize = 64 + 8 + 5 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        w.write_wstring(&self.name, "GroupRequestResult.name")?;
        w.write_uint(self.result as u64, 5, "GroupRequestResult.result")?;
        w.write_bool(self.is_join);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_name = r.read_wstring("GroupRequestResult.name")?;
        let f_result = r.read_bits(5)? as u8;
        let f_is_join = r.read_bool()?;
        Ok(Self { group_id: f_group_id, name: f_name, result: f_result, is_join: f_is_join })
    }
}

impl Message for GroupRequestResult {
    const OPCODE: u16 = 0x0456;
    const NAME: &'static str = "GroupRequestResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x045C GroupSetMemberOrder (C2S).
///
/// Spec: `spec/protocol/0x045C-GroupSetMemberOrder.md` (status derived).
///
/// Client functions: write `FUN_140083190`; sender `FUN_140744550 (GroupLib.SetOrder) -> FUN_140601f00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupSetMemberOrder {
    /// active primary group ID (`+0x00`, `group + 0x48`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// the member (`+0x08..+0x17`, member `+0x10` / `+0x18`)
    pub target: ItemCharacterIdentity,
    /// the Lua `nOrder` argument as given (`+0x18`)
    /// Wire: 32 bits.
    pub order: u32,
}

impl Wire for GroupSetMemberOrder {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        self.target.encode(w)?;
        w.put(self.order as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_target = ItemCharacterIdentity::decode(r)?;
        let f_order = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, target: f_target, order: f_order })
    }
}

impl Message for GroupSetMemberOrder {
    const OPCODE: u16 = 0x045C;
    const NAME: &'static str = "GroupSetMemberOrder";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0462 GroupMaxSizeChanged (S2C).
///
/// Spec: `spec/protocol/0x0462-GroupMaxSizeChanged.md` (status derived).
///
/// Client functions: read `FUN_140083850`; handler `FUN_140602c30 (world dispatcher case 0x1403f05d8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMaxSizeChanged {
    /// target group ID (`+0x00`, matched against `group + 0x48`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// unread by `FUN_140602c30` (`+0x08`, shared Group notification header slot)
    /// Wire: 32 bits.
    pub unknown_8: u32,
    /// new maximum member count (`+0x0c`, stored at `group + 0x50` via `FUN_14079ef10`)
    /// Wire: 32 bits.
    pub max_size: u32,
}

impl Wire for GroupMaxSizeChanged {
    const MIN_BITS: usize = 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        w.put(self.unknown_8 as u64, 32);
        w.put(self.max_size as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_unknown_8 = r.read_bits(32)? as u32;
        let f_max_size = r.read_bits(32)? as u32;
        Ok(Self { group_id: f_group_id, unknown_8: f_unknown_8, max_size: f_max_size })
    }
}

impl Message for GroupMaxSizeChanged {
    const OPCODE: u16 = 0x0462;
    const NAME: &'static str = "GroupMaxSizeChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0463 GroupSwapMemberOrder (C2S).
///
/// Spec: `spec/protocol/0x0463-GroupSwapMemberOrder.md` (status derived).
///
/// Client functions: write `FUN_1400830a0`; sender `FUN_1407444e0 (GroupLib.SwapOrder) -> FUN_140601df0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupSwapMemberOrder {
    /// active primary group ID (`+0x00`, `group + 0x48`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// the first member (`+0x08..+0x17`)
    pub first: ItemCharacterIdentity,
    /// the second member (`+0x18..+0x27`)
    pub second: ItemCharacterIdentity,
}

impl Wire for GroupSwapMemberOrder {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        self.first.encode(w)?;
        self.second.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_first = ItemCharacterIdentity::decode(r)?;
        let f_second = ItemCharacterIdentity::decode(r)?;
        Ok(Self { group_id: f_group_id, first: f_first, second: f_second })
    }
}

impl Message for GroupSwapMemberOrder {
    const OPCODE: u16 = 0x0463;
    const NAME: &'static str = "GroupSwapMemberOrder";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0468 GroupMemberPrimeLevels (S2C).
///
/// Spec: `spec/protocol/0x0468-GroupMemberPrimeLevels.md` (status derived).
///
/// Client functions: read `FUN_140084280 (nested FUN_1400ad150)`; handler `FUN_140604b70`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupMemberPrimeLevels {
    /// target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`)
    /// Wire: 64 bits.
    pub group_id: u64,
    /// target party member (`+0x08` 14-bit `realm_id`, `+0x10` 64-bit `character_id`)
    pub member: ItemCharacterIdentity,
    /// `count` [GroupMemberPrimeLevel](_STRUCTS.md#groupmemberprimelevel) records (`*(+0x20)`, `FUN_1400ad150`, 8-byte in-memory stride): `15`-bit `world_id` (`+0x00` `u32`, `World.tbl` ID) followed by `16`-bit `prime_level` (`+0x04` `u16`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<GroupPrimeLevel>,
}

impl Wire for GroupMemberPrimeLevels {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.group_id, 64);
        self.member.encode(w)?;
        w.write_count(self.entries.len(), 32, "GroupMemberPrimeLevels.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_bits(64)?;
        let f_member = ItemCharacterIdentity::decode(r)?;
        let n_count = r.read_count(32, <GroupPrimeLevel as Wire>::MIN_BITS, "GroupMemberPrimeLevels.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(GroupPrimeLevel::decode(r)?); }
        Ok(Self { group_id: f_group_id, member: f_member, entries: f_entries })
    }
}

impl Message for GroupMemberPrimeLevels {
    const OPCODE: u16 = 0x0468;
    const NAME: &'static str = "GroupMemberPrimeLevels";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x046F GuildBankItemAdded (S2C).
///
/// Spec: `spec/protocol/0x046F-GuildBankItemAdded.md` (status derived).
///
/// Client functions: read `FUN_140092580`; handler `FUN_14057d190 (via FUN_1405845f0, world dispatcher case 0x1403f0203)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankItemAdded {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// full item instance (`+0x10..+0xb7`, `FUN_14008c0d0`; `item.location.location` is `100 + tab_idx` for Guild or `200 + tab_idx` for Warparty)
    pub item: ItemRecord,
}

impl Wire for GuildBankItemAdded {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <ItemRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.item.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_item = ItemRecord::decode(r)?;
        Ok(Self { guild: f_guild, item: f_item })
    }
}

impl Message for GuildBankItemAdded {
    const OPCODE: u16 = 0x046F;
    const NAME: &'static str = "GuildBankItemAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0470 GuildBankItemRemoved (S2C).
///
/// Spec: `spec/protocol/0x0470-GuildBankItemRemoved.md` (status derived).
///
/// Client functions: read `FUN_140092600`; handler `FUN_14057d370 (via FUN_1405845f0, world dispatcher case 0x1403f024b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankItemRemoved {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// 64-bit item instance GUID to remove from `guild + 0x298` (`+0x10`)
    /// Wire: 64 bits.
    pub item_guid: u64,
}

impl Wire for GuildBankItemRemoved {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.item_guid, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_item_guid = r.read_bits(64)?;
        Ok(Self { guild: f_guild, item_guid: f_item_guid })
    }
}

impl Message for GuildBankItemRemoved {
    const OPCODE: u16 = 0x0470;
    const NAME: &'static str = "GuildBankItemRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0471 GuildBankMoveItem (C2S).
///
/// Spec: `spec/protocol/0x0471-GuildBankMoveItem.md` (status derived).
///
/// Client functions: write `FUN_140091980`; sender `FUN_14057f0b0 (via Game.Guild:EndBankItemTransfer FUN_140699230 -> FUN_14057f730)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankMoveItem {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub guild: GuildIdentity,
    /// GUID of the bank item being moved (`+0x10`)
    /// Wire: 64 bits.
    pub source_item_guid: u64,
    /// GUID of any item currently in `dest_location`, or `0` if empty (`+0x18`)
    /// Wire: 64 bits.
    pub dest_item_guid: u64,
    /// origin bank `(location, slot)` (`+0x20..+0x27`, `FUN_1400a8c80`: `100 + tab_idx` Guild, `200 + tab_idx` Warparty)
    pub source_location: ItemLocation,
    /// destination bank `(location, slot)` (`+0x28..+0x2f`, `FUN_1400a8c80`)
    pub dest_location: ItemLocation,
    /// quantity to move (`+0x30`; `0` moves the entire stack)
    /// Wire: 32 bits.
    pub stack_count: u32,
}

impl Wire for GuildBankMoveItem {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 64 + 64 + <ItemLocation as Wire>::MIN_BITS + <ItemLocation as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.source_item_guid, 64);
        w.put(self.dest_item_guid, 64);
        self.source_location.encode(w)?;
        self.dest_location.encode(w)?;
        w.put(self.stack_count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_source_item_guid = r.read_bits(64)?;
        let f_dest_item_guid = r.read_bits(64)?;
        let f_source_location = ItemLocation::decode(r)?;
        let f_dest_location = ItemLocation::decode(r)?;
        let f_stack_count = r.read_bits(32)? as u32;
        Ok(Self { guild: f_guild, source_item_guid: f_source_item_guid, dest_item_guid: f_dest_item_guid, source_location: f_source_location, dest_location: f_dest_location, stack_count: f_stack_count })
    }
}

impl Message for GuildBankMoveItem {
    const OPCODE: u16 = 0x0471;
    const NAME: &'static str = "GuildBankMoveItem";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0473 GuildBankTransferItem (C2S).
///
/// Spec: `spec/protocol/0x0473-GuildBankTransferItem.md` (status derived).
///
/// Client functions: write `FUN_140091840`; sender `FUN_14057f0b0 (via EndBankItemTransfer FUN_140699230, MoveBankItemToInventory FUN_1406992d0, right-click deposit FUN_1406d34c0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankTransferItem {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub guild: GuildIdentity,
    /// **always** the GUID of the item in the Guild/Warparty Bank slot (`+0x10`; `0` when depositing into an empty slot or with `auto_place = 1`)
    /// Wire: 64 bits.
    pub bank_item_guid: u64,
    /// **always** the GUID of the item in character inventory (`+0x18`; `0` when withdrawing into an empty bag slot or with `auto_place = 1`)
    /// Wire: 64 bits.
    pub inventory_item_guid: u64,
    /// **always** the `Item2.tbl` ID of the item in the bank slot (`+0x20`; `0` when `bank_item_guid == 0`)
    /// Wire: 18 bits.
    pub bank_item_id: u32,
    /// **destination** `(location, slot)` (`+0x24..+0x2b`, `FUN_1400a8c80`: `{1, slot}` on withdraw, `{100+tab or 200+tab, slot}` on deposit; `slot = 0` when `auto_place = 1`)
    pub dest_location: ItemLocation,
    /// **source** `(location, slot)` (`+0x2c..+0x33`, `FUN_1400a8c80`: `{100+tab or 200+tab, slot}` on withdraw, `{1, slot}` on deposit)
    pub source_location: ItemLocation,
    /// `1` for right-click auto-placement (`MoveBankItemToInventory` / bag right-click), `0` for explicit `dest_location.slot` (`+0x34`)
    pub auto_place: bool,
    /// quantity to transfer (`+0x38`; `0` transfers the entire stack)
    /// Wire: 32 bits.
    pub stack_count: u32,
}

impl Wire for GuildBankTransferItem {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 64 + 64 + 18 + <ItemLocation as Wire>::MIN_BITS + <ItemLocation as Wire>::MIN_BITS + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.bank_item_guid, 64);
        w.put(self.inventory_item_guid, 64);
        w.write_uint(self.bank_item_id as u64, 18, "GuildBankTransferItem.bank_item_id")?;
        self.dest_location.encode(w)?;
        self.source_location.encode(w)?;
        w.write_bool(self.auto_place);
        w.put(self.stack_count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_bank_item_guid = r.read_bits(64)?;
        let f_inventory_item_guid = r.read_bits(64)?;
        let f_bank_item_id = r.read_bits(18)? as u32;
        let f_dest_location = ItemLocation::decode(r)?;
        let f_source_location = ItemLocation::decode(r)?;
        let f_auto_place = r.read_bool()?;
        let f_stack_count = r.read_bits(32)? as u32;
        Ok(Self { guild: f_guild, bank_item_guid: f_bank_item_guid, inventory_item_guid: f_inventory_item_guid, bank_item_id: f_bank_item_id, dest_location: f_dest_location, source_location: f_source_location, auto_place: f_auto_place, stack_count: f_stack_count })
    }
}

impl Message for GuildBankTransferItem {
    const OPCODE: u16 = 0x0473;
    const NAME: &'static str = "GuildBankTransferItem";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0476 GuildBankItemStackUpdate (S2C).
///
/// Spec: `spec/protocol/0x0476-GuildBankItemStackUpdate.md` (status derived).
///
/// Client functions: read `FUN_140092660`; handler `FUN_14057d530 (via FUN_1405845f0, world dispatcher case 0x1403f026f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankItemStackUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// 64-bit item instance GUID in `guild + 0x298` (`+0x10`)
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// updated stack quantity stored at `item + 0x78` (`+0x18`)
    /// Wire: 32 bits.
    pub stack_count: u32,
}

impl Wire for GuildBankItemStackUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.item_guid, 64);
        w.put(self.stack_count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_item_guid = r.read_bits(64)?;
        let f_stack_count = r.read_bits(32)? as u32;
        Ok(Self { guild: f_guild, item_guid: f_item_guid, stack_count: f_stack_count })
    }
}

impl Message for GuildBankItemStackUpdate {
    const OPCODE: u16 = 0x0476;
    const NAME: &'static str = "GuildBankItemStackUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0477 GuildBankOpenTab (C2S).
///
/// Spec: `spec/protocol/0x0477-GuildBankOpenTab.md` (status derived).
///
/// Client functions: write `FUN_140091750`; sender `FUN_14057ee50 (via Game.Guild:OpenBankTab FUN_1406993a0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankOpenTab {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub guild: GuildIdentity,
    /// 9-bit container ID (`+0x10`: `100 + tab_zero_based` for `Guild`, `200 + tab_zero_based` for `WarParty`)
    /// Wire: 9 bits.
    pub tab_location: u16,
}

impl Wire for GuildBankOpenTab {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 9;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_uint(self.tab_location as u64, 9, "GuildBankOpenTab.tab_location")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_tab_location = r.read_bits(9)? as u16;
        Ok(Self { guild: f_guild, tab_location: f_tab_location })
    }
}

impl Message for GuildBankOpenTab {
    const OPCODE: u16 = 0x0477;
    const NAME: &'static str = "GuildBankOpenTab";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0478 GuildBankTabCountUpdate (S2C).
///
/// Spec: `spec/protocol/0x0478-GuildBankTabCountUpdate.md` (status derived).
///
/// Client functions: read `FUN_140086e70`; handler `FUN_14057d6e0 (via FUN_1405845f0, world dispatcher case 0x1403f02b7)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankTabCountUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// new unlocked bank tab count (`+0x10`, `0..10`, `Game.Guild:GetBankTabCount`)
    /// Wire: 32 bits.
    pub tab_count: u32,
}

impl Wire for GuildBankTabCountUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.tab_count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_tab_count = r.read_bits(32)? as u32;
        Ok(Self { guild: f_guild, tab_count: f_tab_count })
    }
}

impl Message for GuildBankTabCountUpdate {
    const OPCODE: u16 = 0x0478;
    const NAME: &'static str = "GuildBankTabCountUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0479 GuildBankTabNamesUpdate (S2C).
///
/// Spec: `spec/protocol/0x0479-GuildBankTabNamesUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400926e0`; handler `FUN_14057d5b0 (via FUN_1405845f0, world dispatcher case 0x1403f0293)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankTabNamesUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// 10 UTF-16LE bank tab names (`+0x10..+0x5f`, `FUN_140336a40`, copied into `tab[0..9] + 0x18`, `Game.Guild:GetBankTabName`)
    /// Wire: 10 wide strings.
    pub tab_names: [WString; 10],
}

impl Wire for GuildBankTabNamesUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 10 * (8);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        for e in self.tab_names.iter() {
            w.write_wstring(e, "GuildBankTabNamesUpdate.tab_names")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_tab_names = [r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?, r.read_wstring("GuildBankTabNamesUpdate.tab_names")?];
        Ok(Self { guild: f_guild, tab_names: f_tab_names })
    }
}

impl Message for GuildBankTabNamesUpdate {
    const OPCODE: u16 = 0x0479;
    const NAME: &'static str = "GuildBankTabNamesUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x047A GuildBankTabSnapshot (S2C).
///
/// Spec: `spec/protocol/0x047A-GuildBankTabSnapshot.md` (status derived).
///
/// Client functions: read `FUN_140092470`; handler `FUN_14057cdc0 (via FUN_1405845f0, world dispatcher case 0x1403f015f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankTabSnapshot {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// 9-bit container ID (`+0x10`: `100 + tab_zero_based` Guild, `200 + tab_zero_based` Warparty)
    /// Wire: 9 bits.
    pub tab_location: u16,
    /// populated bank slot items (`*(+0x18)`, `FUN_14008c0d0`)
    /// Wire: a 32-bit count (`item_count`), then the elements.
    pub items: Vec<ItemRecord>,
}

impl Wire for GuildBankTabSnapshot {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 9 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_uint(self.tab_location as u64, 9, "GuildBankTabSnapshot.tab_location")?;
        w.write_count(self.items.len(), 32, "GuildBankTabSnapshot.item_count")?;
        for e in self.items.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_tab_location = r.read_bits(9)? as u16;
        let n_item_count = r.read_count(32, <ItemRecord as Wire>::MIN_BITS, "GuildBankTabSnapshot.item_count")?;
        let mut f_items = Vec::with_capacity(n_item_count);
        for _ in 0..n_item_count { f_items.push(ItemRecord::decode(r)?); }
        Ok(Self { guild: f_guild, tab_location: f_tab_location, items: f_items })
    }
}

impl Message for GuildBankTabSnapshot {
    const OPCODE: u16 = 0x047A;
    const NAME: &'static str = "GuildBankTabSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0480 GuildClassificationUpdate (S2C).
///
/// Spec: `spec/protocol/0x0480-GuildClassificationUpdate.md` (status derived).
///
/// Client functions: read `FUN_140092920`; handler `FUN_1405828a0 (world dispatcher case 0x1403f044c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildClassificationUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// 3-bit `GuildLib.GuildClassification` value (`+0x10` -> `guild + 0x368`, read by `Game.Guild:GetGuildClassification` `FUN_14069d070`)
    /// Wire: 3 bits.
    pub classification: u8,
}

impl Wire for GuildClassificationUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_uint(self.classification as u64, 3, "GuildClassificationUpdate.classification")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_classification = r.read_bits(3)? as u8;
        Ok(Self { guild: f_guild, classification: f_classification })
    }
}

impl Message for GuildClassificationUpdate {
    const OPCODE: u16 = 0x0480;
    const NAME: &'static str = "GuildClassificationUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0481 GuildCreate (C2S).
///
/// Spec: `spec/protocol/0x0481-GuildCreate.md` (status derived).
///
/// Client functions: write `FUN_140091630`; sender `FUN_140584490 / FUN_140584360 (via GuildLib.Create FUN_14075b6a0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildCreate {
    /// Registrar NPC world `unit_id` (`+0x00`, from `DAT_140c7de30` in `FUN_140584360`; `0` for `Circle`, `ArenaTeam_*`, and `Community` in `FUN_140584490`)
    /// Wire: 32 bits.
    pub registrar_unit_id: u32,
    /// organization type, name, initial 3 rank names, `GuildStandard`, and `use_alternate_cost` (`+0x08..+0x67`, `FUN_140090e80`)
    pub charter: GuildCharterData,
}

impl Wire for GuildCreate {
    const MIN_BITS: usize = 32 + <GuildCharterData as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.registrar_unit_id as u64, 32);
        self.charter.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_registrar_unit_id = r.read_bits(32)? as u32;
        let f_charter = GuildCharterData::decode(r)?;
        Ok(Self { registrar_unit_id: f_registrar_unit_id, charter: f_charter })
    }
}

impl Message for GuildCreate {
    const OPCODE: u16 = 0x0481;
    const NAME: &'static str = "GuildCreate";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0487 GuildEventLogAdded (S2C).
///
/// Spec: `spec/protocol/0x0487-GuildEventLogAdded.md` (status derived).
///
/// Client functions: read `FUN_140092bb0`; handler `FUN_14057e3c0 (via FUN_1405845f0, world dispatcher case 0x1403f03d7)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildEventLogAdded {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// new event log record (`+0x10..+0x47`, `FUN_140091140`)
    pub entry: GuildEventLogEntry,
}

impl Wire for GuildEventLogAdded {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <GuildEventLogEntry as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.entry.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_entry = GuildEventLogEntry::decode(r)?;
        Ok(Self { guild: f_guild, entry: f_entry })
    }
}

impl Message for GuildEventLogAdded {
    const OPCODE: u16 = 0x0487;
    const NAME: &'static str = "GuildEventLogAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0489 GuildEventLogList (S2C).
///
/// Spec: `spec/protocol/0x0489-GuildEventLogList.md` (status derived).
///
/// Client functions: read `FUN_140092ab0`; handler `FUN_14057dbd0 (via FUN_1405845f0, world dispatcher case 0x1403f03ad)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildEventLogList {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// `0` to replace `guild + 0x338` and fire `GuildEventLogChange(guild)`; `1` to build a Lua log table (`uMoneyDeposit`, `uMoneyWithdraw`, `uRepairWithdraw`, `uItemDeposit`, `uItemWithdraw`) and fire `GuildBankLog(guild, arLogs)` (`+0x10`)
    pub is_bank_log: bool,
    /// log records (`*(+0x18)`, `FUN_140091140`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<GuildEventLogEntry>,
}

impl Wire for GuildEventLogList {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 1 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_bool(self.is_bank_log);
        w.write_count(self.entries.len(), 32, "GuildEventLogList.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_is_bank_log = r.read_bool()?;
        let n_count = r.read_count(32, <GuildEventLogEntry as Wire>::MIN_BITS, "GuildEventLogList.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(GuildEventLogEntry::decode(r)?); }
        Ok(Self { guild: f_guild, is_bank_log: f_is_bank_log, entries: f_entries })
    }
}

impl Message for GuildEventLogList {
    const OPCODE: u16 = 0x0489;
    const NAME: &'static str = "GuildEventLogList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x048A GuildEventLogRemoved (S2C).
///
/// Spec: `spec/protocol/0x048A-GuildEventLogRemoved.md` (status derived).
///
/// Client functions: read `FUN_140092600`; handler `FUN_140582790 (world dispatcher case 0x1403f03fb)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildEventLogRemoved {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// 64-bit `GuildEventLogEntry.event_id` to remove from `guild + 0x338` (`+0x10`)
    /// Wire: 64 bits.
    pub event_id: u64,
}

impl Wire for GuildEventLogRemoved {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.event_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_event_id = r.read_bits(64)?;
        Ok(Self { guild: f_guild, event_id: f_event_id })
    }
}

impl Message for GuildEventLogRemoved {
    const OPCODE: u16 = 0x048A;
    const NAME: &'static str = "GuildEventLogRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x048B GuildFlagsUpdate (S2C).
///
/// Spec: `spec/protocol/0x048B-GuildFlagsUpdate.md` (status derived).
///
/// Client functions: read `FUN_140086e70`; handler `FUN_1405825e0 (world dispatcher case 0x1403f003b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildFlagsUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// updated guild flags bitmask (`+0x10` -> `guild + 0x14`, read by `Game.Guild:GetFlags` `FUN_140698310`)
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for GuildFlagsUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_flags = r.read_bits(32)? as u32;
        Ok(Self { guild: f_guild, flags: f_flags })
    }
}

impl Message for GuildFlagsUpdate {
    const OPCODE: u16 = 0x048B;
    const NAME: &'static str = "GuildFlagsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x048D GuildCurrencyAndInfluenceUpdate (S2C).
///
/// Spec: `spec/protocol/0x048D-GuildCurrencyAndInfluenceUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400923d0`; handler `FUN_14057cce0 (via FUN_1405845f0, world dispatcher case 0x1403f0227)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildCurrencyAndInfluenceUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// new guild influence total (`+0x10` -> `guild + 0x1e8`, `Game.Guild:GetInfluence`)
    /// Wire: 32 bits.
    pub influence: u32,
    /// new remaining weekly bonus influence (`+0x14` -> `guild + 0x1ec`, `Game.Guild:GetBonusInfluenceRemaining`)
    /// Wire: 32 bits.
    pub bonus_influence_remaining: u32,
    /// new guild bank Credits balance (`+0x18` -> `guild + 0x1f0`, `Game.Guild:GetMoney`)
    /// Wire: 64 bits.
    pub bank_money: u64,
    /// new Warparty War Coins balance (`+0x20` -> `guild + 0x1f8`, `Game.Guild:GetWarCoins`)
    /// Wire: 32 bits.
    pub war_coins: u32,
}

impl Wire for GuildCurrencyAndInfluenceUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32 + 32 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.influence as u64, 32);
        w.put(self.bonus_influence_remaining as u64, 32);
        w.put(self.bank_money, 64);
        w.put(self.war_coins as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_influence = r.read_bits(32)? as u32;
        let f_bonus_influence_remaining = r.read_bits(32)? as u32;
        let f_bank_money = r.read_bits(64)?;
        let f_war_coins = r.read_bits(32)? as u32;
        Ok(Self { guild: f_guild, influence: f_influence, bonus_influence_remaining: f_bonus_influence_remaining, bank_money: f_bank_money, war_coins: f_war_coins })
    }
}

impl Message for GuildCurrencyAndInfluenceUpdate {
    const OPCODE: u16 = 0x048D;
    const NAME: &'static str = "GuildCurrencyAndInfluenceUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x048F GuildInfoMessageUpdate (S2C).
///
/// Spec: `spec/protocol/0x048F-GuildInfoMessageUpdate.md` (status derived).
///
/// Client functions: read `FUN_140091ef0`; handler `FUN_14057dae0 (via FUN_1405845f0, world dispatcher case 0x1403f0389)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildInfoMessageUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// updated guild info text (`+0x10` -> `guild + 0x228`, `FUN_140336a40`)
    /// Wire: a wide string.
    pub info_message: WString,
}

impl Wire for GuildInfoMessageUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_wstring(&self.info_message, "GuildInfoMessageUpdate.info_message")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_info_message = r.read_wstring("GuildInfoMessageUpdate.info_message")?;
        Ok(Self { guild: f_guild, info_message: f_info_message })
    }
}

impl Message for GuildInfoMessageUpdate {
    const OPCODE: u16 = 0x048F;
    const NAME: &'static str = "GuildInfoMessageUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0490 GuildInviteRespond (C2S).
///
/// Spec: `spec/protocol/0x0490-GuildInviteRespond.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; sender `FUN_140584ba0 / FUN_14075bcc0 (GuildLib.Accept), FUN_140584bd0 / FUN_14075bcf0 (GuildLib.Decline)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildInviteRespond {
    /// `1` to accept the pending guild invitation, `0` to decline (`+0x00`)
    pub accepted: bool,
}

impl Wire for GuildInviteRespond {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.accepted);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_accepted = r.read_bool()?;
        Ok(Self { accepted: f_accepted })
    }
}

impl Message for GuildInviteRespond {
    const OPCODE: u16 = 0x0490;
    const NAME: &'static str = "GuildInviteRespond";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0491 GuildInviteNotify (S2C).
///
/// Spec: `spec/protocol/0x0491-GuildInviteNotify.md` (status derived).
///
/// Client functions: read `FUN_1400922d0`; handler `FUN_140583a20 (world dispatcher case 0x1403f004a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildInviteNotify {
    /// inviter's character name (`+0x00`, `FUN_140336a40`, 2nd arg to `GuildInvite`; the name `GuildLib.PrepareInfractionReportInvite` reports)
    /// Wire: a wide string.
    pub inviter_name: WString,
    /// inviting organization's display name (`+0x08`, `FUN_140336a40`, 1st arg to `GuildInvite`; the report's text)
    /// Wire: a wide string.
    pub guild_name: WString,
    /// inviting guild's flags (`+0x10`), unpacked into the 4th `GuildInvite` arg `tFlags` by `FUN_1400fafe0(t, flags, 0x140c39558, 4)`: bit 0 `bTax`, 1 `bRecruiting`, 2 `bMercenary`, 3 `bRename`, each a boolean
    /// Wire: 32 bits.
    pub guild_flags: u32,
    /// `GuildLib.GuildType_*` (`+0x14`: `1` `Guild`, `2` `Circle`, `3` `WarParty`, `4..6` `ArenaTeam_*`, `7` `Community`; 3rd arg to `GuildInvite`)
    /// Wire: 4 bits.
    pub guild_type: u8,
    /// inviting organization's 64-bit ID (`+0x18`, stored at `DAT_140c7de48` as the pending invite)
    /// Wire: 64 bits.
    pub guild_id: u64,
}

impl Wire for GuildInviteNotify {
    const MIN_BITS: usize = 8 + 8 + 32 + 4 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.inviter_name, "GuildInviteNotify.inviter_name")?;
        w.write_wstring(&self.guild_name, "GuildInviteNotify.guild_name")?;
        w.put(self.guild_flags as u64, 32);
        w.write_uint(self.guild_type as u64, 4, "GuildInviteNotify.guild_type")?;
        w.put(self.guild_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_inviter_name = r.read_wstring("GuildInviteNotify.inviter_name")?;
        let f_guild_name = r.read_wstring("GuildInviteNotify.guild_name")?;
        let f_guild_flags = r.read_bits(32)? as u32;
        let f_guild_type = r.read_bits(4)? as u8;
        let f_guild_id = r.read_bits(64)?;
        Ok(Self { inviter_name: f_inviter_name, guild_name: f_guild_name, guild_flags: f_guild_flags, guild_type: f_guild_type, guild_id: f_guild_id })
    }
}

impl Message for GuildInviteNotify {
    const OPCODE: u16 = 0x0491;
    const NAME: &'static str = "GuildInviteNotify";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0493 GuildJoined (S2C).
///
/// Spec: `spec/protocol/0x0493-GuildJoined.md` (status derived).
///
/// Client functions: read `FUN_140091dc0`; handler `FUN_140584190 (world dispatcher case 0x1403f0116)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildJoined {
    /// full organization state (`+0x00..+0x297`, `FUN_140090840`)
    pub info: GuildInfo,
    /// local player's own member entry (`+0x298..+0x2e7`, `FUN_140090590`)
    pub self_member: GuildMemberEntry,
    /// local player's daily bank withdrawal counters (`+0x2e8..+0x31f`, `FUN_140090730`)
    pub withdraw_limits: GuildBankWithdrawLimits,
    /// `1` if this organization is currently displayed on the local player's nameplate (`+0x320` -> `guild + 0x300`, `Game.Guild:IsNameplate`)
    pub is_nameplate: bool,
}

impl Wire for GuildJoined {
    const MIN_BITS: usize = <GuildInfo as Wire>::MIN_BITS + <GuildMemberEntry as Wire>::MIN_BITS + <GuildBankWithdrawLimits as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.info.encode(w)?;
        self.self_member.encode(w)?;
        self.withdraw_limits.encode(w)?;
        w.write_bool(self.is_nameplate);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_info = GuildInfo::decode(r)?;
        let f_self_member = GuildMemberEntry::decode(r)?;
        let f_withdraw_limits = GuildBankWithdrawLimits::decode(r)?;
        let f_is_nameplate = r.read_bool()?;
        Ok(Self { info: f_info, self_member: f_self_member, withdraw_limits: f_withdraw_limits, is_nameplate: f_is_nameplate })
    }
}

impl Message for GuildJoined {
    const OPCODE: u16 = 0x0493;
    const NAME: &'static str = "GuildJoined";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0495 GuildLeft (S2C).
///
/// Spec: `spec/protocol/0x0495-GuildLeft.md` (status derived).
///
/// Client functions: read `FUN_1400852f0`; handler `FUN_140584b00 (world dispatcher case 0x1403f0125 -> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildLeft {
    /// `(realm_id, guild_id)` to remove from `DAT_140c7de18` (`+0x00..+0x0f`, `FUN_1400852f0`)
    pub guild: GuildIdentity,
}

impl Wire for GuildLeft {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        Ok(Self { guild: f_guild })
    }
}

impl Message for GuildLeft {
    const OPCODE: u16 = 0x0495;
    const NAME: &'static str = "GuildLeft";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0497 GuildSnapshot (S2C).
///
/// Spec: `spec/protocol/0x0497-GuildSnapshot.md` (status derived).
///
/// Client functions: read `FUN_140091c10`; handler `FUN_140583ca0 (world dispatcher case 0x1403f00c5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildSnapshot {
    /// 0-based index in `guilds` displayed on the player's nameplate (`+0x04`; `>= guild_count` e.g. `0xFFFFFFFF` when none is selected)
    /// Wire: 32 bits.
    pub nameplate_index: u32,
    /// organization state snapshots (`*(+0x08)`, `FUN_140090840`)
    /// Wire: the elements; their number is the 32-bit count `guild_count`.
    pub guilds: Vec<GuildInfo>,
    /// local player's member record in each organization (`*(+0x10)`, `FUN_140090590`)
    /// Wire: the elements; their number is the 32-bit count `guild_count`.
    pub self_members: Vec<GuildMemberEntry>,
    /// local player's daily bank withdrawal counters in each organization (`*(+0x18)`, inline `FUN_140090730` layout)
    /// Wire: the elements; their number is the 32-bit count `guild_count`.
    pub withdraw_limits: Vec<GuildBankWithdrawLimits>,
}

impl Wire for GuildSnapshot {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_guild_count = self.guilds.len();
        if self.self_members.len() != n_guild_count { return Err(EncodeError::CountMismatch { field: "GuildSnapshot.guild_count", a: n_guild_count, b: self.self_members.len() }); }
        if self.withdraw_limits.len() != n_guild_count { return Err(EncodeError::CountMismatch { field: "GuildSnapshot.guild_count", a: n_guild_count, b: self.withdraw_limits.len() }); }
        w.write_count(n_guild_count, 32, "GuildSnapshot.guild_count")?;
        w.put(self.nameplate_index as u64, 32);
        for e in self.guilds.iter() {
            (*e).encode(w)?;
        }
        for e in self.self_members.iter() {
            (*e).encode(w)?;
        }
        for e in self.withdraw_limits.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_guild_count = r.read_count(32, (<GuildInfo as Wire>::MIN_BITS) + (<GuildMemberEntry as Wire>::MIN_BITS) + (<GuildBankWithdrawLimits as Wire>::MIN_BITS), "GuildSnapshot.guild_count")?;
        let f_nameplate_index = r.read_bits(32)? as u32;
        let mut f_guilds = Vec::with_capacity(n_guild_count);
        for _ in 0..n_guild_count { f_guilds.push(GuildInfo::decode(r)?); }
        let mut f_self_members = Vec::with_capacity(n_guild_count);
        for _ in 0..n_guild_count { f_self_members.push(GuildMemberEntry::decode(r)?); }
        let mut f_withdraw_limits = Vec::with_capacity(n_guild_count);
        for _ in 0..n_guild_count { f_withdraw_limits.push(GuildBankWithdrawLimits::decode(r)?); }
        Ok(Self { nameplate_index: f_nameplate_index, guilds: f_guilds, self_members: f_self_members, withdraw_limits: f_withdraw_limits })
    }
}

impl Message for GuildSnapshot {
    const OPCODE: u16 = 0x0497;
    const NAME: &'static str = "GuildSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x049F GuildRecruitmentAvailabilityUpdate (S2C).
///
/// Spec: `spec/protocol/0x049F-GuildRecruitmentAvailabilityUpdate.md` (status derived).
///
/// Client functions: read `FUN_140092c10`; handler `world dispatcher inline case 0x1403f045b (via FUN_1405845f0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildRecruitmentAvailabilityUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// target member `(realm_id, character_id)` (`+0x10..+0x1f`, checked against `guild + 0x318/+0x320`)
    pub member: ItemCharacterIdentity,
    /// member flags word (`+0x20`; client stores `member_flags & 2` at `guild + 0x37c`)
    /// Wire: 32 bits.
    pub member_flags: u32,
}

impl Wire for GuildRecruitmentAvailabilityUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <ItemCharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.member.encode(w)?;
        w.put(self.member_flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_member = ItemCharacterIdentity::decode(r)?;
        let f_member_flags = r.read_bits(32)? as u32;
        Ok(Self { guild: f_guild, member: f_member, member_flags: f_member_flags })
    }
}

impl Message for GuildRecruitmentAvailabilityUpdate {
    const OPCODE: u16 = 0x049F;
    const NAME: &'static str = "GuildRecruitmentAvailabilityUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04A0 GuildRosterBatch (S2C).
///
/// Spec: `spec/protocol/0x04A0-GuildRosterBatch.md` (status derived).
///
/// Client functions: read `FUN_140091f70`; handler `FUN_14057c650 (via FUN_1405845f0, world dispatcher case 0x1403f0059)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildRosterBatch {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// roster chunk (`*(+0x18)`, `FUN_140090590`)
    /// Wire: a 32-bit count (`member_count`), then the elements.
    pub members: Vec<GuildMemberEntry>,
    /// `1` on the final chunk to mark `guild + 0x2fc = 1` and fire `GuildRoster(guild, arRoster)`; `0` on intermediate chunks (`+0x20`)
    pub is_final_batch: bool,
}

impl Wire for GuildRosterBatch {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_count(self.members.len(), 32, "GuildRosterBatch.member_count")?;
        for e in self.members.iter() {
            (*e).encode(w)?;
        }
        w.write_bool(self.is_final_batch);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let n_member_count = r.read_count(32, <GuildMemberEntry as Wire>::MIN_BITS, "GuildRosterBatch.member_count")?;
        let mut f_members = Vec::with_capacity(n_member_count);
        for _ in 0..n_member_count { f_members.push(GuildMemberEntry::decode(r)?); }
        let f_is_final_batch = r.read_bool()?;
        Ok(Self { guild: f_guild, members: f_members, is_final_batch: f_is_final_batch })
    }
}

impl Message for GuildRosterBatch {
    const OPCODE: u16 = 0x04A0;
    const NAME: &'static str = "GuildRosterBatch";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04A1 GuildBankWithdrawUpdate (S2C).
///
/// Spec: `spec/protocol/0x04A1-GuildBankWithdrawUpdate.md` (status derived).
///
/// Client functions: read `FUN_140092100`; handler `FUN_14057d880 (via FUN_1405845f0, world dispatcher case 0x1403f02db)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankWithdrawUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// updated daily money, per-tab item, and repair withdrawal totals (`+0x10..+0x47`, `FUN_140090730`)
    pub withdraw_limits: GuildBankWithdrawLimits,
}

impl Wire for GuildBankWithdrawUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <GuildBankWithdrawLimits as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.withdraw_limits.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_withdraw_limits = GuildBankWithdrawLimits::decode(r)?;
        Ok(Self { guild: f_guild, withdraw_limits: f_withdraw_limits })
    }
}

impl Message for GuildBankWithdrawUpdate {
    const OPCODE: u16 = 0x04A1;
    const NAME: &'static str = "GuildBankWithdrawUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04A2 GuildMemberRemoved (S2C).
///
/// Spec: `spec/protocol/0x04A2-GuildMemberRemoved.md` (status derived).
///
/// Client functions: read `FUN_140092160`; handler `FUN_140582630 (world dispatcher case 0x1403f00f8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildMemberRemoved {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// departed member `(realm_id, character_id)` (`+0x10..+0x1f`, removed via `FUN_140581160`)
    pub member: ItemCharacterIdentity,
    /// updated total roster count (`+0x20` -> `guild + 0x1d8`, `FUN_14006bf60`)
    /// Wire: 16 bits.
    pub member_count: u16,
    /// updated online roster count (`+0x22` -> `guild + 0x1e0`, `FUN_14006bf60`)
    /// Wire: 16 bits.
    pub online_member_count: u16,
}

impl Wire for GuildMemberRemoved {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <ItemCharacterIdentity as Wire>::MIN_BITS + 16 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.member.encode(w)?;
        w.put(self.member_count as u64, 16);
        w.put(self.online_member_count as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_member = ItemCharacterIdentity::decode(r)?;
        let f_member_count = r.read_bits(16)? as u16;
        let f_online_member_count = r.read_bits(16)? as u16;
        Ok(Self { guild: f_guild, member: f_member, member_count: f_member_count, online_member_count: f_online_member_count })
    }
}

impl Message for GuildMemberRemoved {
    const OPCODE: u16 = 0x04A2;
    const NAME: &'static str = "GuildMemberRemoved";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04A3 GuildMemberUpdated (S2C).
///
/// Spec: `spec/protocol/0x04A3-GuildMemberUpdated.md` (status derived).
///
/// Client functions: read `FUN_140092060`; handler `FUN_14057cc70 (via FUN_1405845f0, world dispatcher case 0x1403f00d4)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildMemberUpdated {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// updated or newly added member record (`+0x10..+0x5f`, `FUN_140090590`)
    pub member: GuildMemberEntry,
    /// updated total roster count (`+0x60` -> `guild + 0x1d8`, `FUN_14006bf60`, `Game.Guild:GetMemberCount`)
    /// Wire: 16 bits.
    pub member_count: u16,
    /// updated online roster count (`+0x62` -> `guild + 0x1e0`, `FUN_14006bf60`, `Game.Guild:GetOnlineMemberCount`)
    /// Wire: 16 bits.
    pub online_member_count: u16,
}

impl Wire for GuildMemberUpdated {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <GuildMemberEntry as Wire>::MIN_BITS + 16 + 16;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.member.encode(w)?;
        w.put(self.member_count as u64, 16);
        w.put(self.online_member_count as u64, 16);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_member = GuildMemberEntry::decode(r)?;
        let f_member_count = r.read_bits(16)? as u16;
        let f_online_member_count = r.read_bits(16)? as u16;
        Ok(Self { guild: f_guild, member: f_member, member_count: f_member_count, online_member_count: f_online_member_count })
    }
}

impl Message for GuildMemberUpdated {
    const OPCODE: u16 = 0x04A3;
    const NAME: &'static str = "GuildMemberUpdated";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04A5 GuildMessageOfTheDayUpdate (S2C).
///
/// Spec: `spec/protocol/0x04A5-GuildMessageOfTheDayUpdate.md` (status derived).
///
/// Client functions: read `FUN_140091ef0`; handler `FUN_14057d9f0 (via FUN_1405845f0, world dispatcher case 0x1403f0365)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildMessageOfTheDayUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// updated Message of the Day text (`+0x10` -> `guild + 0x220`, `FUN_140336a40`)
    /// Wire: a wide string.
    pub message_of_the_day: WString,
}

impl Wire for GuildMessageOfTheDayUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_wstring(&self.message_of_the_day, "GuildMessageOfTheDayUpdate.message_of_the_day")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_message_of_the_day = r.read_wstring("GuildMessageOfTheDayUpdate.message_of_the_day")?;
        Ok(Self { guild: f_guild, message_of_the_day: f_message_of_the_day })
    }
}

impl Message for GuildMessageOfTheDayUpdate {
    const OPCODE: u16 = 0x04A5;
    const NAME: &'static str = "GuildMessageOfTheDayUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04A6 GuildModifyStandard (C2S).
///
/// Spec: `spec/protocol/0x04A6-GuildModifyStandard.md` (status derived).
///
/// Client functions: write `FUN_140091700`; sender `FUN_14057e670 (via Game.Guild:Modify FUN_140696a00)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildModifyStandard {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub guild: GuildIdentity,
    /// requested 3-layer banner/holomark (`+0x10..+0x3f`, `3 x FUN_140090230`)
    pub standard: GuildStandard,
}

impl Wire for GuildModifyStandard {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <GuildStandard as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.standard.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_standard = GuildStandard::decode(r)?;
        Ok(Self { guild: f_guild, standard: f_standard })
    }
}

impl Message for GuildModifyStandard {
    const OPCODE: u16 = 0x04A6;
    const NAME: &'static str = "GuildModifyStandard";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04A8 GuildBankTransferMoney (C2S).
///
/// Spec: `spec/protocol/0x04A8-GuildBankTransferMoney.md` (status derived).
///
/// Client functions: write `FUN_1400919b0`; sender `FUN_14057fb20 (via DepositMoney FUN_14069a980, WithdrawMoney FUN_14069aa30, slash FUN_140587f10 / FUN_14058e950)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankTransferMoney {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub guild: GuildIdentity,
    /// two's-complement signed 64-bit Credits transfer from the player's perspective (`+0x10`): **negative** (`-amount`) = deposit from character into guild bank; **positive** (`+amount`) = withdraw from guild bank to character
    /// Wire: 64 bits.
    pub money_delta: u64,
}

impl Wire for GuildBankTransferMoney {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.money_delta, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_money_delta = r.read_bits(64)?;
        Ok(Self { guild: f_guild, money_delta: f_money_delta })
    }
}

impl Message for GuildBankTransferMoney {
    const OPCODE: u16 = 0x04A8;
    const NAME: &'static str = "GuildBankTransferMoney";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04AC GuildNameplateChange (S2C).
///
/// Spec: `spec/protocol/0x04AC-GuildNameplateChange.md` (status derived).
///
/// Client functions: read `FUN_1400852f0`; handler `FUN_1405842c0 (world dispatcher case 0x1403f0141)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildNameplateChange {
    /// active nameplate `(realm_id, guild_id)` (`+0x00..+0x0f`; `guild_id = 0` clears nameplate affiliation across all `CGuild` entries)
    pub guild: GuildIdentity,
}

impl Wire for GuildNameplateChange {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        Ok(Self { guild: f_guild })
    }
}

impl Message for GuildNameplateChange {
    const OPCODE: u16 = 0x04AC;
    const NAME: &'static str = "GuildNameplateChange";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04AE UnitGuildNameplateChanged (S2C).
///
/// Spec: `spec/protocol/0x04AE-UnitGuildNameplateChanged.md` (status derived).
///
/// Client functions: read `FUN_140093050`; handler `FUN_14045b940 (world dispatcher case 0x1403effb7 -> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitGuildNameplateChanged {
    /// world `unit_id` resolved via `FUN_1403d90d0` (`+0x00`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// displayed guild/circle/warparty name (`+0x08` -> `unit + 0x90`, `FUN_140336a40`; empty string clears tag)
    /// Wire: a wide string.
    pub guild_name: WString,
    /// `GuildLib.GuildType_*` (`+0x10` -> `unit + 0x98`, `Unit:GetGuildType`)
    /// Wire: 4 bits.
    pub guild_type: u8,
}

impl Wire for UnitGuildNameplateChanged {
    const MIN_BITS: usize = 32 + 8 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_wstring(&self.guild_name, "UnitGuildNameplateChanged.guild_name")?;
        w.write_uint(self.guild_type as u64, 4, "UnitGuildNameplateChanged.guild_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_guild_name = r.read_wstring("UnitGuildNameplateChanged.guild_name")?;
        let f_guild_type = r.read_bits(4)? as u8;
        Ok(Self { unit_id: f_unit_id, guild_name: f_guild_name, guild_type: f_guild_type })
    }
}

impl Message for UnitGuildNameplateChanged {
    const OPCODE: u16 = 0x04AE;
    const NAME: &'static str = "UnitGuildNameplateChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04AF GuildRenamed (S2C).
///
/// Spec: `spec/protocol/0x04AF-GuildRenamed.md` (status derived).
///
/// Client functions: read `FUN_140091ef0`; handler `FUN_14057c6e0 (via FUN_1405845f0, world dispatcher case 0x1403f0017)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildRenamed {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// new organization display name (`+0x10` -> `guild + 0x08`, `FUN_140336a40`)
    /// Wire: a wide string.
    pub new_name: WString,
}

impl Wire for GuildRenamed {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_wstring(&self.new_name, "GuildRenamed.new_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_new_name = r.read_wstring("GuildRenamed.new_name")?;
        Ok(Self { guild: f_guild, new_name: f_new_name })
    }
}

impl Message for GuildRenamed {
    const OPCODE: u16 = 0x04AF;
    const NAME: &'static str = "GuildRenamed";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04B1 GuildOperation (C2S).
///
/// Spec: `spec/protocol/0x04B1-GuildOperation.md` (status derived).
///
/// Client functions: write `FUN_1400915f0`; sender `FUN_14057e730, FUN_14057e7b0, FUN_14057e830, FUN_14057e8d0, FUN_14057e950, FUN_14057e9d0, FUN_14057ea50, FUN_14057ead0, FUN_14057eb50, FUN_14057ebd0, FUN_14057ec50, FUN_14057ecd0, FUN_14057ed50, FUN_14057edd0, FUN_14057efa0, FUN_14057f020, FUN_14057f8a0, FUN_14057f9a0, FUN_14057fa20, FUN_14057faa0, FUN_14057fb80, FUN_14057fc80, FUN_14057fd00, FUN_14057fd80, FUN_14057fe00, FUN_14057fe90, FUN_14057ff10, FUN_140588950, FUN_14058b030, FUN_14058ec50, FUN_14069b740, FUN_14069c7a0, FUN_14069c8a0, FUN_14069cf90, FUN_14069d0f0, FUN_14069d250`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildOperation {
    /// Target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`; `realm_id` loaded from `DAT_140c635f0 + 0x1680`)
    pub guild: GuildIdentity,
    /// 32-bit operation argument (`+0x10`, `FUN_140090b40`: 0-based `rank_index`, recruitment demand word, or `0`)
    /// Wire: 32 bits.
    pub arg_u32: u32,
    /// 64-bit operation argument (`+0x18`, `FUN_140090b40`: permission mask, bank limit, perk ID, log filter, flags, plot index, or `0`)
    /// Wire: 64 bits.
    pub arg_u64: u64,
    /// UTF-16 string argument (`+0x20`, `FUN_140336040`: member name, rank name, MOTD, note, info, rename, or empty)
    /// Wire: a wide string.
    pub arg_str: WString,
    /// 6-bit operation selector (`+0x28`, `FUN_140090b40`)
    /// Wire: 6 bits.
    pub op: u8,
}

impl Wire for GuildOperation {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32 + 64 + 8 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.arg_u32 as u64, 32);
        w.put(self.arg_u64, 64);
        w.write_wstring(&self.arg_str, "GuildOperation.arg_str")?;
        w.write_uint(self.op as u64, 6, "GuildOperation.op")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_arg_u32 = r.read_bits(32)? as u32;
        let f_arg_u64 = r.read_bits(64)?;
        let f_arg_str = r.read_wstring("GuildOperation.arg_str")?;
        let f_op = r.read_bits(6)? as u8;
        Ok(Self { guild: f_guild, arg_u32: f_arg_u32, arg_u64: f_arg_u64, arg_str: f_arg_str, op: f_op })
    }
}

impl Message for GuildOperation {
    const OPCODE: u16 = 0x04B1;
    const NAME: &'static str = "GuildOperation";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04B2 GuildActivatePerk (C2S).
///
/// Spec: `spec/protocol/0x04B2-GuildActivatePerk.md` (status derived).
///
/// Client functions: write `FUN_1400915f0`; sender `FUN_14057fc00 (via Game.Guild:ActivatePerk FUN_14069b590 and slash FUN_1405885b0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildActivatePerk {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub guild: GuildIdentity,
    /// always `0` in `FUN_14057fc00` (`+0x10`)
    /// Wire: 32 bits.
    pub reserved_10: u32,
    /// `GuildPerk.tbl` row ID to activate (`+0x18`, zero-extended `u32`, `maxid = 38`)
    /// Wire: 64 bits.
    pub perk_id: u64,
    /// always empty string in `FUN_14057fc00` (`+0x20`, `FUN_140336040`)
    /// Wire: a wide string.
    pub reserved_20: WString,
    /// always `0x1a` (`26`) in `FUN_14057fc00` (`+0x28`)
    /// Wire: 6 bits.
    pub operation: u8,
}

impl Wire for GuildActivatePerk {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32 + 64 + 8 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.reserved_10 as u64, 32);
        w.put(self.perk_id, 64);
        w.write_wstring(&self.reserved_20, "GuildActivatePerk.reserved_20")?;
        w.write_uint(self.operation as u64, 6, "GuildActivatePerk.operation")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_reserved_10 = r.read_bits(32)? as u32;
        let f_perk_id = r.read_bits(64)?;
        let f_reserved_20 = r.read_wstring("GuildActivatePerk.reserved_20")?;
        let f_operation = r.read_bits(6)? as u8;
        Ok(Self { guild: f_guild, reserved_10: f_reserved_10, perk_id: f_perk_id, reserved_20: f_reserved_20, operation: f_operation })
    }
}

impl Message for GuildActivatePerk {
    const OPCODE: u16 = 0x04B2;
    const NAME: &'static str = "GuildActivatePerk";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04B3 GuildRenameBankTab (C2S).
///
/// Spec: `spec/protocol/0x04B3-GuildRenameBankTab.md` (status derived).
///
/// Client functions: write `FUN_1400915f0`; sender `FUN_14057f920 (via Game.Guild:RenameBankTab FUN_1406999c0 and slash FUN_140587210 / FUN_14058df30)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildRenameBankTab {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub guild: GuildIdentity,
    /// always `0` in `FUN_14057f920` (`+0x10`)
    /// Wire: 32 bits.
    pub reserved_10: u32,
    /// bank tab container ID (`+0x18`: `100 + tab_zero_based` for `Guild`, `200 + tab_zero_based` for `WarParty`)
    /// Wire: 64 bits.
    pub tab_location: u64,
    /// proposed bank tab name (`+0x20`, `FUN_140336040`)
    /// Wire: a wide string.
    pub new_name: WString,
    /// always `0x16` (`22`) in `FUN_14057f920` (`+0x28`)
    /// Wire: 6 bits.
    pub operation: u8,
}

impl Wire for GuildRenameBankTab {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32 + 64 + 8 + 6;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.reserved_10 as u64, 32);
        w.put(self.tab_location, 64);
        w.write_wstring(&self.new_name, "GuildRenameBankTab.new_name")?;
        w.write_uint(self.operation as u64, 6, "GuildRenameBankTab.operation")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_reserved_10 = r.read_bits(32)? as u32;
        let f_tab_location = r.read_bits(64)?;
        let f_new_name = r.read_wstring("GuildRenameBankTab.new_name")?;
        let f_operation = r.read_bits(6)? as u8;
        Ok(Self { guild: f_guild, reserved_10: f_reserved_10, tab_location: f_tab_location, new_name: f_new_name, operation: f_operation })
    }
}

impl Message for GuildRenameBankTab {
    const OPCODE: u16 = 0x04B3;
    const NAME: &'static str = "GuildRenameBankTab";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04B6 GuildPerkActivated (S2C).
///
/// Spec: `spec/protocol/0x04B6-GuildPerkActivated.md` (status derived).
///
/// Client functions: read `FUN_1400928a0`; handler `FUN_14057d970 (via FUN_1405845f0, world dispatcher case 0x1403f0332)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildPerkActivated {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// `GuildPerk.tbl` row ID (`+0x10`, `maxid = 38`)
    /// Wire: 14 bits.
    pub perk_id: u16,
    /// remaining active duration in days (`+0x14`, `FUN_14006c1c0`; converted via `FUN_1401e82f0` to a `FILETIME` deadline in `guild + 0x240`)
    /// Wire: 32 bits.
    pub remaining_days: f32,
}

impl Wire for GuildPerkActivated {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_uint(self.perk_id as u64, 14, "GuildPerkActivated.perk_id")?;
        w.write_f32(self.remaining_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_perk_id = r.read_bits(14)? as u16;
        let f_remaining_days = r.read_f32()?;
        Ok(Self { guild: f_guild, perk_id: f_perk_id, remaining_days: f_remaining_days })
    }
}

impl Message for GuildPerkActivated {
    const OPCODE: u16 = 0x04B6;
    const NAME: &'static str = "GuildPerkActivated";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04BA GuildPerkDeactivated (S2C).
///
/// Spec: `spec/protocol/0x04BA-GuildPerkDeactivated.md` (status derived).
///
/// Client functions: read `FUN_140092830`; handler `FUN_140582720 (world dispatcher case 0x1403f0356)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildPerkDeactivated {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// expired `GuildPerk.tbl` row ID (`+0x10`, `maxid = 38`)
    /// Wire: 14 bits.
    pub perk_id: u16,
}

impl Wire for GuildPerkDeactivated {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_uint(self.perk_id as u64, 14, "GuildPerkDeactivated.perk_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_perk_id = r.read_bits(14)? as u16;
        Ok(Self { guild: f_guild, perk_id: f_perk_id })
    }
}

impl Message for GuildPerkDeactivated {
    const OPCODE: u16 = 0x04BA;
    const NAME: &'static str = "GuildPerkDeactivated";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04BD GuildPerkUnlocked (S2C).
///
/// Spec: `spec/protocol/0x04BD-GuildPerkUnlocked.md` (status derived).
///
/// Client functions: read `FUN_140092830`; handler `FUN_14057d900 (via FUN_1405845f0, world dispatcher case 0x1403f030e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildPerkUnlocked {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// unlocked `GuildPerk.tbl` row ID (`+0x10`, `0..127`, `maxid = 38`)
    /// Wire: 14 bits.
    pub perk_id: u16,
}

impl Wire for GuildPerkUnlocked {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_uint(self.perk_id as u64, 14, "GuildPerkUnlocked.perk_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_perk_id = r.read_bits(14)? as u16;
        Ok(Self { guild: f_guild, perk_id: f_perk_id })
    }
}

impl Message for GuildPerkUnlocked {
    const OPCODE: u16 = 0x04BD;
    const NAME: &'static str = "GuildPerkUnlocked";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04C1 GuildPvpStatsUpdate (S2C).
///
/// Spec: `spec/protocol/0x04C1-GuildPvpStatsUpdate.md` (status derived).
///
/// Client functions: read `FUN_140092780`; handler `FUN_1405826b0 (world dispatcher case 0x1403f02ff)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildPvpStatsUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// updated team wins (`+0x10` -> `guild + 0x200`, Lua `nWins`)
    /// Wire: 32 bits.
    pub wins: u32,
    /// updated team losses (`+0x14` -> `guild + 0x1fc`, Lua `nLosses`)
    /// Wire: 32 bits.
    pub losses: u32,
    /// updated team draws (`+0x18` -> `guild + 0x204`, Lua `nDraws`)
    /// Wire: 32 bits.
    pub draws: u32,
    /// updated team PvP rating (`+0x1c` -> `guild + 0x208`, Lua `nRating`)
    /// Wire: 32 bits.
    pub rating: u32,
}

impl Wire for GuildPvpStatsUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.wins as u64, 32);
        w.put(self.losses as u64, 32);
        w.put(self.draws as u64, 32);
        w.put(self.rating as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_wins = r.read_bits(32)? as u32;
        let f_losses = r.read_bits(32)? as u32;
        let f_draws = r.read_bits(32)? as u32;
        let f_rating = r.read_bits(32)? as u32;
        Ok(Self { guild: f_guild, wins: f_wins, losses: f_losses, draws: f_draws, rating: f_rating })
    }
}

impl Message for GuildPvpStatsUpdate {
    const OPCODE: u16 = 0x04C1;
    const NAME: &'static str = "GuildPvpStatsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04C3 GuildQueueStateChanged (S2C).
///
/// Spec: `spec/protocol/0x04C3-GuildQueueStateChanged.md` (status derived).
///
/// Client functions: read `FUN_140092920`; handler `FUN_14057c970 (via FUN_1405845f0, world dispatcher case 0x1403f00a1)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildQueueStateChanged {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// `GuildLib.GuildQueueState_*` (`+0x10` -> `guild + 0x230`: `0` `Normal` `0x6a6fc`, `1` queuing `0x6a6f5`, `2` `Queuing` `0x6a6f7`, `4` `CanLock` `0x6a6f9`, `5` `Locked` `0x6a6fa`, `6` `InBattle` `0x6a6fb`)
    /// Wire: 3 bits.
    pub queue_state: u8,
}

impl Wire for GuildQueueStateChanged {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_uint(self.queue_state as u64, 3, "GuildQueueStateChanged.queue_state")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_queue_state = r.read_bits(3)? as u8;
        Ok(Self { guild: f_guild, queue_state: f_queue_state })
    }
}

impl Message for GuildQueueStateChanged {
    const OPCODE: u16 = 0x04C3;
    const NAME: &'static str = "GuildQueueStateChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04C5 GuildRanksUpdate (S2C).
///
/// Spec: `spec/protocol/0x04C5-GuildRanksUpdate.md` (status derived).
///
/// Client functions: read `FUN_140092230`; handler `FUN_14057c830 (via FUN_1405845f0, world dispatcher case 0x1403f007d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildRanksUpdate {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// 10 rank definitions (`+0x10..+0x19f`, `FUN_1400901b0`)
    /// Wire: 10 `GuildRankData`.
    pub ranks: [GuildRankData; 10],
}

impl Wire for GuildRanksUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 10 * (<GuildRankData as Wire>::MIN_BITS);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        for e in self.ranks.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_ranks = [GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?];
        Ok(Self { guild: f_guild, ranks: f_ranks })
    }
}

impl Message for GuildRanksUpdate {
    const OPCODE: u16 = 0x04C5;
    const NAME: &'static str = "GuildRanksUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04C9 GuildResult (S2C).
///
/// Spec: `spec/protocol/0x04C9-GuildResult.md` (status derived).
///
/// Client functions: read `FUN_140091e50`; handler `FUN_140582560 (world dispatcher case 0x1403f0008)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildResult {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`; `guild_id = 0` passes `nil` `guild` userdata e.g. on failed creation)
    pub guild: GuildIdentity,
    /// rank index or auxiliary integer passed as 3rd arg `nRank` to `GuildResult` (`+0x10`)
    /// Wire: 32 bits.
    pub rank_or_arg: u32,
    /// subject guild or character name passed as 2nd arg `strName` to `GuildResult` (`+0x18`, `FUN_140336a40`)
    /// Wire: a wide string.
    pub target_name: WString,
    /// `GuildLib.GuildResult_*` outcome enum passed as 4th arg `eResult` to `GuildResult` (`+0x20`)
    /// Wire: 8 bits.
    pub result_code: u8,
}

impl Wire for GuildResult {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32 + 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.rank_or_arg as u64, 32);
        w.write_wstring(&self.target_name, "GuildResult.target_name")?;
        w.put(self.result_code as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_rank_or_arg = r.read_bits(32)? as u32;
        let f_target_name = r.read_wstring("GuildResult.target_name")?;
        let f_result_code = r.read_bits(8)? as u8;
        Ok(Self { guild: f_guild, rank_or_arg: f_rank_or_arg, target_name: f_target_name, result_code: f_result_code })
    }
}

impl Message for GuildResult {
    const OPCODE: u16 = 0x04C9;
    const NAME: &'static str = "GuildResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04CA GuildBankResult (S2C).
///
/// Spec: `spec/protocol/0x04CA-GuildBankResult.md` (status derived).
///
/// Client functions: read `FUN_140091e50`; handler `FUN_140582560 (world dispatcher case 0x1403efff9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankResult {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`; `0` passes `nil` `guild` userdata)
    pub guild: GuildIdentity,
    /// rank or tab integer passed as 3rd arg to `GuildResult` (`+0x10`)
    /// Wire: 32 bits.
    pub rank_or_arg: u32,
    /// subject name passed as 2nd arg to `GuildResult` (`+0x18`, `FUN_140336a40`)
    /// Wire: a wide string.
    pub target_name: WString,
    /// `GuildLib.GuildResult_*` outcome enum passed as 4th arg `eResult` to `GuildResult` (`+0x20`)
    /// Wire: 8 bits.
    pub result_code: u8,
}

impl Wire for GuildBankResult {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32 + 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.put(self.rank_or_arg as u64, 32);
        w.write_wstring(&self.target_name, "GuildBankResult.target_name")?;
        w.put(self.result_code as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_rank_or_arg = r.read_bits(32)? as u32;
        let f_target_name = r.read_wstring("GuildBankResult.target_name")?;
        let f_result_code = r.read_bits(8)? as u8;
        Ok(Self { guild: f_guild, rank_or_arg: f_rank_or_arg, target_name: f_target_name, result_code: f_result_code })
    }
}

impl Message for GuildBankResult {
    const OPCODE: u16 = 0x04CA;
    const NAME: &'static str = "GuildBankResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04CF GuildSetStandard (C2S).
///
/// Spec: `spec/protocol/0x04CF-GuildSetStandard.md` (status derived).
///
/// Client functions: write `FUN_140091700`; sender `FUN_140698880 (Game.Guild:SetStandard)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildSetStandard {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`)
    pub guild: GuildIdentity,
    /// requested 3-layer banner/holomark (`+0x10..+0x3f`, `3 x FUN_140090230`)
    pub standard: GuildStandard,
}

impl Wire for GuildSetStandard {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <GuildStandard as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.standard.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_standard = GuildStandard::decode(r)?;
        Ok(Self { guild: f_guild, standard: f_standard })
    }
}

impl Message for GuildSetStandard {
    const OPCODE: u16 = 0x04CF;
    const NAME: &'static str = "GuildSetStandard";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x04D0 GuildStandardChanged (S2C).
///
/// Spec: `spec/protocol/0x04D0-GuildStandardChanged.md` (status derived).
///
/// Client functions: read `FUN_140092370`; handler `FUN_140590a90 (world dispatcher case 0x1403f0107)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildStandardChanged {
    /// target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// updated 3-layer banner/holomark (`+0x10..+0x3f`, `FUN_140090530`)
    pub standard: GuildStandard,
}

impl Wire for GuildStandardChanged {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + <GuildStandard as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        self.standard.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let f_standard = GuildStandard::decode(r)?;
        Ok(Self { guild: f_guild, standard: f_standard })
    }
}

impl Message for GuildStandardChanged {
    const OPCODE: u16 = 0x04D0;
    const NAME: &'static str = "GuildStandardChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x04D4 UnitGuildMembershipsUpdate (S2C).
///
/// Spec: `spec/protocol/0x04D4-UnitGuildMembershipsUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400930d0`; handler `FUN_140584240 (world dispatcher case 0x1403f0150)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitGuildMembershipsUpdate {
    /// world `unit_id` resolved via `FUN_1403d90d0` (`+0x00`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// `count` 64-bit guild IDs (`*(+0x08)`, read as `count * 8` raw bytes via `FUN_140337160` -> `unit + 0xa0`)
    /// Wire: a 8-bit count (`count`), then the elements.
    pub guilds: Vec<GuildIdEntry>,
}

impl Wire for UnitGuildMembershipsUpdate {
    const MIN_BITS: usize = 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_count(self.guilds.len(), 8, "UnitGuildMembershipsUpdate.count")?;
        for e in self.guilds.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let n_count = r.read_count(8, <GuildIdEntry as Wire>::MIN_BITS, "UnitGuildMembershipsUpdate.count")?;
        let mut f_guilds = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_guilds.push(GuildIdEntry::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, guilds: f_guilds })
    }
}

impl Message for UnitGuildMembershipsUpdate {
    const OPCODE: u16 = 0x04D4;
    const NAME: &'static str = "UnitGuildMembershipsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0546 ICCommJoinChannelRequest (C2S).
///
/// Spec: `spec/protocol/0x0546-ICCommJoinChannelRequest.md` (status derived).
///
/// Client functions: write `FUN_1400877a0`; sender `FUN_140631010 <- FUN_140764050 (ICCommLib.JoinChannel)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommJoinChannelRequest {
    /// `ICCommLib.CodeEnumICCommChannelType` (`+0x00`: `1` = `Global`, `2` = `Group`, `3` = `Guild` from `0x140c33c80`)
    /// Wire: 3 bits.
    pub channel_type: u8,
    /// 64-bit guild ID when `channel_type == 3` (`Guild`), else `0` (`+0x08`)
    /// Wire: 64 bits.
    pub guild_id: u64,
    /// addon channel name (`+0x10`)
    /// Wire: a wide string.
    pub channel_name: WString,
}

impl Wire for ICCommJoinChannelRequest {
    const MIN_BITS: usize = 3 + 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.channel_type as u64, 3, "ICCommJoinChannelRequest.channel_type")?;
        w.put(self.guild_id, 64);
        w.write_wstring(&self.channel_name, "ICCommJoinChannelRequest.channel_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_type = r.read_bits(3)? as u8;
        let f_guild_id = r.read_bits(64)?;
        let f_channel_name = r.read_wstring("ICCommJoinChannelRequest.channel_name")?;
        Ok(Self { channel_type: f_channel_type, guild_id: f_guild_id, channel_name: f_channel_name })
    }
}

impl Message for ICCommJoinChannelRequest {
    const OPCODE: u16 = 0x0546;
    const NAME: &'static str = "ICCommJoinChannelRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0547 ICCommJoinResult (S2C).
///
/// Spec: `spec/protocol/0x0547-ICCommJoinResult.md` (status derived).
///
/// Client functions: read `FUN_140087a10`; handler `FUN_140630cd0 (world dispatcher case 0x1403efe48)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommJoinResult {
    /// `ICCommLib.CodeEnumICCommChannelType` (`+0x00`: `1` Global, `2` Group, `3` Guild)
    /// Wire: 3 bits.
    pub channel_type: u8,
    /// `ICCommLib.CodeEnumICCommJoinResult` (`+0x04`: `1` TooManyChannels, `2` NoGuild, `3` NoGroup, `4` BadName, `5` Join, `6` Left, `7` MissingEntitlement from `0x140c334c0`)
    /// Wire: 4 bits.
    pub join_result: u8,
    /// addon channel name (`+0x08`)
    /// Wire: a wide string.
    pub channel_name: WString,
}

impl Wire for ICCommJoinResult {
    const MIN_BITS: usize = 3 + 4 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.channel_type as u64, 3, "ICCommJoinResult.channel_type")?;
        w.write_uint(self.join_result as u64, 4, "ICCommJoinResult.join_result")?;
        w.write_wstring(&self.channel_name, "ICCommJoinResult.channel_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_type = r.read_bits(3)? as u8;
        let f_join_result = r.read_bits(4)? as u8;
        let f_channel_name = r.read_wstring("ICCommJoinResult.channel_name")?;
        Ok(Self { channel_type: f_channel_type, join_result: f_join_result, channel_name: f_channel_name })
    }
}

impl Message for ICCommJoinResult {
    const OPCODE: u16 = 0x0547;
    const NAME: &'static str = "ICCommJoinResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0548 ICCommChannelJoined (S2C).
///
/// Spec: `spec/protocol/0x0548-ICCommChannelJoined.md` (status derived).
///
/// Client functions: read `FUN_140087990`; handler `FUN_140630930 (world dispatcher case 0x1403efe2a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommChannelJoined {
    /// `ICCommLib.CodeEnumICCommChannelType` (`+0x00`: `1` Global, `2` Group, `3` Guild)
    /// Wire: 3 bits.
    pub channel_type: u8,
    /// server-assigned 64-bit `ICComm` channel instance ID (`+0x08`)
    /// Wire: 64 bits.
    pub channel_id: u64,
    /// addon channel name (`+0x10`)
    /// Wire: a wide string.
    pub channel_name: WString,
}

impl Wire for ICCommChannelJoined {
    const MIN_BITS: usize = 3 + 64 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.channel_type as u64, 3, "ICCommChannelJoined.channel_type")?;
        w.put(self.channel_id, 64);
        w.write_wstring(&self.channel_name, "ICCommChannelJoined.channel_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_type = r.read_bits(3)? as u8;
        let f_channel_id = r.read_bits(64)?;
        let f_channel_name = r.read_wstring("ICCommChannelJoined.channel_name")?;
        Ok(Self { channel_type: f_channel_type, channel_id: f_channel_id, channel_name: f_channel_name })
    }
}

impl Message for ICCommChannelJoined {
    const OPCODE: u16 = 0x0548;
    const NAME: &'static str = "ICCommChannelJoined";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0549 ICCommLeaveChannel (C2S).
///
/// Spec: `spec/protocol/0x0549-ICCommLeaveChannel.md` (status derived).
///
/// Client functions: write `FUN_14007d840`; sender `FUN_140630340 (ICComm teardown), FUN_140630850 / FUN_140630e50 / FUN_140630f30 (unknown channel auto-leave)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommLeaveChannel {
    /// 64-bit `ICComm` channel instance ID to leave (`+0x00`)
    /// Wire: 64 bits.
    pub channel_id: u64,
}

impl Wire for ICCommLeaveChannel {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.channel_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_id = r.read_bits(64)?;
        Ok(Self { channel_id: f_channel_id })
    }
}

impl Message for ICCommLeaveChannel {
    const OPCODE: u16 = 0x0549;
    const NAME: &'static str = "ICCommLeaveChannel";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x054A ICCommChannelLeft (S2C).
///
/// Spec: `spec/protocol/0x054A-ICCommChannelLeft.md` (status derived).
///
/// Client functions: read `FUN_1400806f0`; handler `FUN_140630b70 (world dispatcher case 0x1403efe39)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommChannelLeft {
    /// 64-bit `ICComm` channel instance ID (`+0x00`)
    /// Wire: 64 bits.
    pub channel_id: u64,
}

impl Wire for ICCommChannelLeft {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.channel_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_id = r.read_bits(64)?;
        Ok(Self { channel_id: f_channel_id })
    }
}

impl Message for ICCommChannelLeft {
    const OPCODE: u16 = 0x054A;
    const NAME: &'static str = "ICCommChannelLeft";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x054B ICCommSendMessage (C2S).
///
/// Spec: `spec/protocol/0x054B-ICCommSendMessage.md` (status derived).
///
/// Client functions: write `FUN_1400875e0`; sender `FUN_140630580 <- FUN_140631240 <- FUN_1406a47d0 (ICComm:SendMessage) / FUN_1406a48d0 (ICComm:SendPrivateMessage)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommSendMessage {
    /// 64-bit `ICComm` channel instance ID (`+0x00`)
    /// Wire: 64 bits.
    pub channel_id: u64,
    /// client-allocated monotonic message tracking ID returned to Lua by `SendMessage`/`SendPrivateMessage` (`+0x08`)
    /// Wire: 32 bits.
    pub message_id: u32,
    /// narrow 8-bit addon message payload (`+0x10`)
    pub message_text: AsciiString,
    /// target character name for `SendPrivateMessage`, or empty string for channel broadcast (`+0x18`)
    /// Wire: a wide string.
    pub recipient_name: WString,
}

impl Wire for ICCommSendMessage {
    const MIN_BITS: usize = 64 + 32 + <AsciiString as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.channel_id, 64);
        w.put(self.message_id as u64, 32);
        self.message_text.encode(w)?;
        w.write_wstring(&self.recipient_name, "ICCommSendMessage.recipient_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_id = r.read_bits(64)?;
        let f_message_id = r.read_bits(32)? as u32;
        let f_message_text = AsciiString::decode(r)?;
        let f_recipient_name = r.read_wstring("ICCommSendMessage.recipient_name")?;
        Ok(Self { channel_id: f_channel_id, message_id: f_message_id, message_text: f_message_text, recipient_name: f_recipient_name })
    }
}

impl Message for ICCommSendMessage {
    const OPCODE: u16 = 0x054B;
    const NAME: &'static str = "ICCommSendMessage";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x054C ICCommSendMessageResult (S2C).
///
/// Spec: `spec/protocol/0x054C-ICCommSendMessageResult.md` (status derived).
///
/// Client functions: read `FUN_140087a90`; handler `FUN_140630e50 (world dispatcher case 0x1403efe57)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommSendMessageResult {
    /// 64-bit `ICComm` channel instance ID (`+0x00`; if unknown, client sends `0x0549`)
    /// Wire: 64 bits.
    pub channel_id: u64,
    /// echoed client `message_id` from `0x054B` (`+0x08`)
    /// Wire: 32 bits.
    pub message_id: u32,
    /// `ICCommLib.CodeEnumICCommMessageResult` (`+0x0c`: `1` Sent, `2` Throttled, `3` NotInChannel, `7` InvalidText, `8` MissingEntitlement from `0x140c2d510`)
    /// Wire: 4 bits.
    pub message_result: u8,
}

impl Wire for ICCommSendMessageResult {
    const MIN_BITS: usize = 64 + 32 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.channel_id, 64);
        w.put(self.message_id as u64, 32);
        w.write_uint(self.message_result as u64, 4, "ICCommSendMessageResult.message_result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_id = r.read_bits(64)?;
        let f_message_id = r.read_bits(32)? as u32;
        let f_message_result = r.read_bits(4)? as u8;
        Ok(Self { channel_id: f_channel_id, message_id: f_message_id, message_result: f_message_result })
    }
}

impl Message for ICCommSendMessageResult {
    const OPCODE: u16 = 0x054C;
    const NAME: &'static str = "ICCommSendMessageResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x054D ICCommThrottledNotify (S2C).
///
/// Spec: `spec/protocol/0x054D-ICCommThrottledNotify.md` (status derived).
///
/// Client functions: read `FUN_140087b00`; handler `FUN_140630f30 (world dispatcher case 0x1403efe66)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommThrottledNotify {
    /// 64-bit `ICComm` channel instance ID (`+0x00`)
    /// Wire: 64 bits.
    pub channel_id: u64,
    /// 32-bit integer passed as 3rd callback arg (`+0x08`)
    /// Wire: 32 bits.
    pub throttle_or_message_id: u32,
    /// character name passed as 2nd callback arg (`+0x10`)
    /// Wire: a wide string.
    pub sender_name: WString,
}

impl Wire for ICCommThrottledNotify {
    const MIN_BITS: usize = 64 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.channel_id, 64);
        w.put(self.throttle_or_message_id as u64, 32);
        w.write_wstring(&self.sender_name, "ICCommThrottledNotify.sender_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_id = r.read_bits(64)?;
        let f_throttle_or_message_id = r.read_bits(32)? as u32;
        let f_sender_name = r.read_wstring("ICCommThrottledNotify.sender_name")?;
        Ok(Self { channel_id: f_channel_id, throttle_or_message_id: f_throttle_or_message_id, sender_name: f_sender_name })
    }
}

impl Message for ICCommThrottledNotify {
    const OPCODE: u16 = 0x054D;
    const NAME: &'static str = "ICCommThrottledNotify";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x054E ICCommChannelMessage (S2C).
///
/// Spec: `spec/protocol/0x054E-ICCommChannelMessage.md` (status derived).
///
/// Client functions: read `FUN_140087920`; handler `FUN_140630850 (world dispatcher case 0x1403efe1b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ICCommChannelMessage {
    /// 64-bit `ICComm` channel instance ID (`+0x00`; if unknown, client sends `0x0549`)
    /// Wire: 64 bits.
    pub channel_id: u64,
    /// narrow 8-bit addon payload (`+0x08`, `FUN_140336980`)
    pub message_text: AsciiString,
    /// sending character's name (`+0x10`, `FUN_140336a40`)
    /// Wire: a wide string.
    pub sender_name: WString,
}

impl Wire for ICCommChannelMessage {
    const MIN_BITS: usize = 64 + <AsciiString as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.channel_id, 64);
        self.message_text.encode(w)?;
        w.write_wstring(&self.sender_name, "ICCommChannelMessage.sender_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_channel_id = r.read_bits(64)?;
        let f_message_text = AsciiString::decode(r)?;
        let f_sender_name = r.read_wstring("ICCommChannelMessage.sender_name")?;
        Ok(Self { channel_id: f_channel_id, message_text: f_message_text, sender_name: f_sender_name })
    }
}

impl Message for ICCommChannelMessage {
    const OPCODE: u16 = 0x054E;
    const NAME: &'static str = "ICCommChannelMessage";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0555 InstanceSetBusy (S2C).
///
/// Spec: `spec/protocol/0x0555-InstanceSetBusy.md` (status derived).
///
/// Client functions: read `FUN_1400807f0`; handler `0x1403f1065 (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InstanceSetBusy {
    /// `1` = instance encounter is busy, `0` = not busy (`+0x00`, stored at `world + 0x1b84`)
    pub is_busy: bool,
}

impl Wire for InstanceSetBusy {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.is_busy);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_is_busy = r.read_bool()?;
        Ok(Self { is_busy: f_is_busy })
    }
}

impl Message for InstanceSetBusy {
    const OPCODE: u16 = 0x0555;
    const NAME: &'static str = "InstanceSetBusy";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x055E PlaceItemAuctionBid (C2S).
///
/// Spec: `spec/protocol/0x055E-PlaceItemAuctionBid.md` (status derived).
///
/// Client functions: write `FUN_140099e90`; sender `FUN_1406a0740 (ActionConfirmButton AuctionBuyOrder)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaceItemAuctionBid {
    /// `Item2.tbl` item ID of the auction (`+0x00`, `auction->item_id`)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// target `ItemAuctionRecord.auction_id` (`+0x08`)
    /// Wire: 64 bits.
    pub auction_id: u64,
    /// bid amount in Credits (`+0x10`; equals `auction->buyout_price` when executing an immediate buyout)
    /// Wire: 64 bits.
    pub bid_amount: u64,
}

impl Wire for PlaceItemAuctionBid {
    const MIN_BITS: usize = 18 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "PlaceItemAuctionBid.item_id")?;
        w.put(self.auction_id, 64);
        w.put(self.bid_amount, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        let f_auction_id = r.read_bits(64)?;
        let f_bid_amount = r.read_bits(64)?;
        Ok(Self { item_id: f_item_id, auction_id: f_auction_id, bid_amount: f_bid_amount })
    }
}

impl Message for PlaceItemAuctionBid {
    const OPCODE: u16 = 0x055E;
    const NAME: &'static str = "PlaceItemAuctionBid";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x055F ItemAuctionBidPosted (S2C).
///
/// Spec: `spec/protocol/0x055F-ItemAuctionBidPosted.md` (status derived).
///
/// Client functions: read `FUN_14009b0e0`; handler `world dispatcher inline case 0x1403f0d09 (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAuctionBidPosted {
    /// updated `ItemAuctionRecord` (`+0x00..+0x6f`, `FUN_14009b0e0` -> `FUN_140099c90`, wrapped as `Game.ItemAuction`)
    pub auction: ItemAuctionRecord,
}

impl Wire for ItemAuctionBidPosted {
    const MIN_BITS: usize = <ItemAuctionRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.auction.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_auction = ItemAuctionRecord::decode(r)?;
        Ok(Self { auction: f_auction })
    }
}

impl Message for ItemAuctionBidPosted {
    const OPCODE: u16 = 0x055F;
    const NAME: &'static str = "ItemAuctionBidPosted";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0560 ItemAuctionBidResult (S2C).
///
/// Spec: `spec/protocol/0x0560-ItemAuctionBidResult.md` (status derived).
///
/// Client functions: read `FUN_14009b1a0`; handler `world dispatcher inline case 0x1403f0d55 (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAuctionBidResult {
    /// `MarketplaceLib.AuctionPostResult` (`+0x00`: `0` `Ok`, `5` `DbFailure`, `6` `Item_BadId`, `19` `NotEnoughToFillQuantity`, `20` `NotEnoughCash`, `89` `NotReady`, `90` `CannotFillOrder`, `94` `TooManyOrders`, `95` `OrderTooBig`, `96` `NotFound`, `97` `BidTooLow`, `98` `OwnItem`, `99` `BidTooHigh`, `100` `AlreadyHasBid`, `123` `ItemAuctionDisabled`, `146` `TooManyBids`)
    /// Wire: 8 bits.
    pub result_code: u8,
    /// target `ItemAuctionRecord` (`+0x08..+0x77`, `FUN_140099c90`, 2nd arg `aucCurr`)
    pub auction: ItemAuctionRecord,
}

impl Wire for ItemAuctionBidResult {
    const MIN_BITS: usize = 8 + <ItemAuctionRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.result_code as u64, 8);
        self.auction.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result_code = r.read_bits(8)? as u8;
        let f_auction = ItemAuctionRecord::decode(r)?;
        Ok(Self { result_code: f_result_code, auction: f_auction })
    }
}

impl Message for ItemAuctionBidResult {
    const OPCODE: u16 = 0x0560;
    const NAME: &'static str = "ItemAuctionBidResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0561 ItemAuctionExpired (S2C).
///
/// Spec: `spec/protocol/0x0561-ItemAuctionExpired.md` (status derived).
///
/// Client functions: read `FUN_14009b0e0`; handler `world dispatcher inline case 0x1403f0cf3 (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAuctionExpired {
    /// expired `ItemAuctionRecord` (`+0x00..+0x6f`, `FUN_14009b0e0` -> `FUN_140099c90`, wrapped as `Game.ItemAuction`)
    pub auction: ItemAuctionRecord,
}

impl Wire for ItemAuctionExpired {
    const MIN_BITS: usize = <ItemAuctionRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.auction.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_auction = ItemAuctionRecord::decode(r)?;
        Ok(Self { auction: f_auction })
    }
}

impl Message for ItemAuctionExpired {
    const OPCODE: u16 = 0x0561;
    const NAME: &'static str = "ItemAuctionExpired";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0562 ItemAuctionOutbid (S2C).
///
/// Spec: `spec/protocol/0x0562-ItemAuctionOutbid.md` (status derived).
///
/// Client functions: read `FUN_14009b0e0`; handler `world dispatcher inline case 0x1403f0cc7 (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAuctionOutbid {
    /// outbid `ItemAuctionRecord` (`+0x00..+0x6f`, `FUN_14009b0e0` -> `FUN_140099c90`, wrapped as `Game.ItemAuction`)
    pub auction: ItemAuctionRecord,
}

impl Wire for ItemAuctionOutbid {
    const MIN_BITS: usize = <ItemAuctionRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.auction.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_auction = ItemAuctionRecord::decode(r)?;
        Ok(Self { auction: f_auction })
    }
}

impl Message for ItemAuctionOutbid {
    const OPCODE: u16 = 0x0562;
    const NAME: &'static str = "ItemAuctionOutbid";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0563 ItemAuctionSearchResults (S2C).
///
/// Spec: `spec/protocol/0x0563-ItemAuctionSearchResults.md` (status derived).
///
/// Client functions: read `FUN_14009aff0`; handler `FUN_14042b880 (world dispatcher case 0x1403f0caa)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAuctionSearchResults {
    /// total matching auctions across all pages (`+0x00`, passed **2nd** as `nTotalResults` to `ItemAuctionSearchResults`)
    /// Wire: 32 bits.
    pub total_results: u32,
    /// 0-based page index (`+0x04`, passed **1st** as `nPage` to `ItemAuctionSearchResults`)
    /// Wire: 32 bits.
    pub page: u32,
    /// matching auction records (`*(+0x10)`, `FUN_140099c90`, passed 3rd as `arAuctions`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub auctions: Vec<ItemAuctionRecord>,
}

impl Wire for ItemAuctionSearchResults {
    const MIN_BITS: usize = 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.total_results as u64, 32);
        w.put(self.page as u64, 32);
        w.write_count(self.auctions.len(), 32, "ItemAuctionSearchResults.count")?;
        for e in self.auctions.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_total_results = r.read_bits(32)? as u32;
        let f_page = r.read_bits(32)? as u32;
        let n_count = r.read_count(32, <ItemAuctionRecord as Wire>::MIN_BITS, "ItemAuctionSearchResults.count")?;
        let mut f_auctions = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_auctions.push(ItemAuctionRecord::decode(r)?); }
        Ok(Self { total_results: f_total_results, page: f_page, auctions: f_auctions })
    }
}

impl Message for ItemAuctionSearchResults {
    const OPCODE: u16 = 0x0563;
    const NAME: &'static str = "ItemAuctionSearchResults";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0564 ItemAuctionWon (S2C).
///
/// Spec: `spec/protocol/0x0564-ItemAuctionWon.md` (status derived).
///
/// Client functions: read `FUN_14009b0e0`; handler `world dispatcher inline case 0x1403f0cdd (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAuctionWon {
    /// won `ItemAuctionRecord` (`+0x00..+0x6f`, `FUN_14009b0e0` -> `FUN_140099c90`, wrapped as `Game.ItemAuction`)
    pub auction: ItemAuctionRecord,
}

impl Wire for ItemAuctionWon {
    const MIN_BITS: usize = <ItemAuctionRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.auction.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_auction = ItemAuctionRecord::decode(r)?;
        Ok(Self { auction: f_auction })
    }
}

impl Message for ItemAuctionWon {
    const OPCODE: u16 = 0x0564;
    const NAME: &'static str = "ItemAuctionWon";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0565 ItemAuctionCancelResult (S2C).
///
/// Spec: `spec/protocol/0x0565-ItemAuctionCancelResult.md` (status derived).
///
/// Client functions: read `FUN_14009b0f0`; handler `world dispatcher inline case 0x1403f0d1f (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAuctionCancelResult {
    /// target `ItemAuctionRecord` (`+0x00..+0x6f`, `FUN_140099c90`, passed 2nd as `aucCurr`; note `auction` precedes `result_code` on the wire, opposite `0x0560`/`0x06DD`)
    pub auction: ItemAuctionRecord,
    /// `MarketplaceLib.AuctionPostResult` (`+0x70`, passed 1st as `eAuctionPostResult`: `0` `Ok`, `100` `AlreadyHasBid`, etc.)
    /// Wire: 8 bits.
    pub result_code: u8,
}

impl Wire for ItemAuctionCancelResult {
    const MIN_BITS: usize = <ItemAuctionRecord as Wire>::MIN_BITS + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.auction.encode(w)?;
        w.put(self.result_code as u64, 8);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_auction = ItemAuctionRecord::decode(r)?;
        let f_result_code = r.read_bits(8)? as u8;
        Ok(Self { auction: f_auction, result_code: f_result_code })
    }
}

impl Message for ItemAuctionCancelResult {
    const OPCODE: u16 = 0x0565;
    const NAME: &'static str = "ItemAuctionCancelResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0566 MailItemDeprecationAlert (S2C).
///
/// Spec: `spec/protocol/0x0566-MailItemDeprecationAlert.md` (status derived).
///
/// Client functions: read `FUN_14008e790`; handler `FUN_14062a3d0 (calls FUN_140430aa0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailItemDeprecationAlert {
    /// raw byte block of `count` little-endian 64-bit mail IDs (`*(+0x08)`, read via `FUN_140337160` over `count * 8` bytes)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub mail_ids: Vec<u64>,
}

impl Wire for MailItemDeprecationAlert {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.mail_ids.len(), 32, "MailItemDeprecationAlert.count")?;
        for e in self.mail_ids.iter() {
            w.write_uint(*e, 64, "MailItemDeprecationAlert.mail_ids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, 64, "MailItemDeprecationAlert.count")?;
        let mut f_mail_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_mail_ids.push(r.read_bits(64)?); }
        Ok(Self { mail_ids: f_mail_ids })
    }
}

impl Message for MailItemDeprecationAlert {
    const OPCODE: u16 = 0x0566;
    const NAME: &'static str = "MailItemDeprecationAlert";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x056F KeyBindingSetData (S2C).
///
/// Spec: `spec/protocol/0x056F-KeyBindingSetData.md` (status derived).
///
/// Client functions: read `FUN_14008cd00`; handler `FUN_1404d7090 (world dispatcher case 0x1403f0b86)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyBindingSetData {
    /// modified/non-default action bindings (`*(+0x08)`, `398` bits each via `FUN_14008c9d0` / `FUN_14008c6f0`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<KeyBindingEntry>,
    /// `0` for account-scope keyset (`world+0x7590 == 3`); active `character_id` (`*(DAT_140c635f0 + 0x16a0)`) for character-scope keyset (`world+0x7590 == 4`)
    /// Wire: 64 bits.
    pub key_set_owner_id: u64,
}

impl Wire for KeyBindingSetData {
    const MIN_BITS: usize = 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entries.len(), 32, "KeyBindingSetData.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        w.put(self.key_set_owner_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <KeyBindingEntry as Wire>::MIN_BITS, "KeyBindingSetData.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(KeyBindingEntry::decode(r)?); }
        let f_key_set_owner_id = r.read_bits(64)?;
        Ok(Self { entries: f_entries, key_set_owner_id: f_key_set_owner_id })
    }
}

impl Message for KeyBindingSetData {
    const OPCODE: u16 = 0x056F;
    const NAME: &'static str = "KeyBindingSetData";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0571 SetCurrentInputKeySet (C2S).
///
/// Spec: `spec/protocol/0x0571-SetCurrentInputKeySet.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_1406f5fe0 (GameLib.SetCurrInputKeySet)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetCurrentInputKeySet {
    /// active `CodeEnumInputSets` value (`+0x00`): the value `FUN_1406f5fe0` has just stored at `world+0x7590`, unchecked, sent whether or not the keyset was complete (`spec/rules/key-bindings.md` §5)
    /// Wire: 32 bits.
    pub key_set: u32,
}

impl Wire for SetCurrentInputKeySet {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.key_set as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_key_set = r.read_bits(32)? as u32;
        Ok(Self { key_set: f_key_set })
    }
}

impl Message for SetCurrentInputKeySet {
    const OPCODE: u16 = 0x0571;
    const NAME: &'static str = "SetCurrentInputKeySet";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0579 PveLeaderboardData (S2C).
///
/// Spec: `spec/protocol/0x0579-PveLeaderboardData.md` (status derived).
///
/// Client functions: read `FUN_1400a3480`; handler `FUN_1404d3cd0 (world dispatcher case 0x1403f12a4)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PveLeaderboardData {
    /// `LeaderboardLib.CodeEnumLeaderboardType` (`7` `PveDungeon`, `8` `PveExpeditionGroup`, `9` `PveExpeditionSolo`; `+0x00`, `> 9` rejected with `0x80070057`)
    /// Wire: 4 bits.
    pub leaderboard_type: u8,
    /// `MatchingGameMap.tbl` row ID (`+0x04`, passed to `vtable + 0x10` cache slot lookup)
    /// Wire: 32 bits.
    pub matching_map_id: u32,
    /// Prime difficulty tier (`+0x08`, or `0` for all-tiers query, passed to `vtable + 0x10`)
    /// Wire: 32 bits.
    pub prime_level: u32,
    /// UTC Windows `FILETIME` when the leaderboard snapshot was generated (`+0x10`; `GetNextUpdate` adds `36000000000` ticks = 1 hour)
    /// Wire: 64 bits.
    pub generated_filetime: u64,
    /// ranked PvE leaderboard rows (`*(+0x20)`, copied by `FUN_1404d4510`)
    /// Wire: a 32-bit count (`entry_count`), then the elements.
    pub entries: Vec<PveLeaderboardEntry>,
}

impl Wire for PveLeaderboardData {
    const MIN_BITS: usize = 4 + 32 + 32 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.leaderboard_type as u64, 4, "PveLeaderboardData.leaderboard_type")?;
        w.put(self.matching_map_id as u64, 32);
        w.put(self.prime_level as u64, 32);
        w.put(self.generated_filetime, 64);
        w.write_count(self.entries.len(), 32, "PveLeaderboardData.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_leaderboard_type = r.read_bits(4)? as u8;
        let f_matching_map_id = r.read_bits(32)? as u32;
        let f_prime_level = r.read_bits(32)? as u32;
        let f_generated_filetime = r.read_bits(64)?;
        let n_entry_count = r.read_count(32, <PveLeaderboardEntry as Wire>::MIN_BITS, "PveLeaderboardData.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(PveLeaderboardEntry::decode(r)?); }
        Ok(Self { leaderboard_type: f_leaderboard_type, matching_map_id: f_matching_map_id, prime_level: f_prime_level, generated_filetime: f_generated_filetime, entries: f_entries })
    }
}

impl Message for PveLeaderboardData {
    const OPCODE: u16 = 0x0579;
    const NAME: &'static str = "PveLeaderboardData";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x057A PvpLeaderboardData (S2C).
///
/// Spec: `spec/protocol/0x057A-PvpLeaderboardData.md` (status derived).
///
/// Client functions: read `FUN_1400a31f0`; handler `FUN_1404d3c50 (world dispatcher case 0x1403f1298)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpLeaderboardData {
    /// `LeaderboardLib.CodeEnumLeaderboardType` (`0` `Arena3v3`, `1` `BattlegroundWarrior`, `2` `BattlegroundEngineer`, `3` `BattlegroundEsper`, `4` `BattlegroundMedic`, `5` `BattlegroundStalker`, `6` `BattlegroundSpellslinger`; `+0x00`, `> 9` rejected with `0x80070057`)
    /// Wire: 4 bits.
    pub leaderboard_type: u8,
    /// UTC Windows `FILETIME` when the leaderboard snapshot was generated (`+0x08`; `GetNextUpdate` adds `36000000000` ticks = 1 hour)
    /// Wire: 64 bits.
    pub generated_filetime: u64,
    /// ranked PvP leaderboard rows (`*(+0x18)`, copied by `FUN_1404d4400`)
    /// Wire: a 32-bit count (`entry_count`), then the elements.
    pub entries: Vec<PvpLeaderboardEntry>,
}

impl Wire for PvpLeaderboardData {
    const MIN_BITS: usize = 4 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.leaderboard_type as u64, 4, "PvpLeaderboardData.leaderboard_type")?;
        w.put(self.generated_filetime, 64);
        w.write_count(self.entries.len(), 32, "PvpLeaderboardData.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_leaderboard_type = r.read_bits(4)? as u8;
        let f_generated_filetime = r.read_bits(64)?;
        let n_entry_count = r.read_count(32, <PvpLeaderboardEntry as Wire>::MIN_BITS, "PvpLeaderboardData.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(PvpLeaderboardEntry::decode(r)?); }
        Ok(Self { leaderboard_type: f_leaderboard_type, generated_filetime: f_generated_filetime, entries: f_entries })
    }
}

impl Message for PvpLeaderboardData {
    const OPCODE: u16 = 0x057A;
    const NAME: &'static str = "PvpLeaderboardData";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x059F EldanForgeRequest (C2S).
///
/// Spec: `spec/protocol/0x059F-EldanForgeRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a5220`; sender `FUN_1403c1580 (ActionConfirmButton FUN_140515fe0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EldanForgeRequest {
    /// four `(9-bit location, u32 slot)` item locations (`+0x00..+0x1f`, `4 x 41 = 164` bits; each validated `< 300`, `slot != 0xffffffff`, and `FUN_1403d3800` valid)
    /// Wire: 4 `ItemLocation`.
    pub locations: [ItemLocation; 4],
}

impl Wire for EldanForgeRequest {
    const MIN_BITS: usize = 4 * (<ItemLocation as Wire>::MIN_BITS);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.locations.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_locations = [ItemLocation::decode(r)?, ItemLocation::decode(r)?, ItemLocation::decode(r)?, ItemLocation::decode(r)?];
        Ok(Self { locations: f_locations })
    }
}

impl Message for EldanForgeRequest {
    const OPCODE: u16 = 0x059F;
    const NAME: &'static str = "EldanForgeRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05B0 MatchingRatedPvpState (S2C).
///
/// Spec: `spec/protocol/0x05B0-MatchingRatedPvpState.md` (status derived).
///
/// Client functions: read `FUN_1400807f0`; handler `world dispatcher case 0x1403f12bf`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchingRatedPvpState {
    /// stored at `DAT_140c65b98 + 0x1b0`; `1` lets `MatchType` `10` / `12` be queued solo or by a short group, `0` blocks that
    pub enabled: bool,
}

impl Wire for MatchingRatedPvpState {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.enabled);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_enabled = r.read_bool()?;
        Ok(Self { enabled: f_enabled })
    }
}

impl Message for MatchingRatedPvpState {
    const OPCODE: u16 = 0x05B0;
    const NAME: &'static str = "MatchingRatedPvpState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05B8 MatchingEligibilityUpdate (S2C).
///
/// Spec: `spec/protocol/0x05B8-MatchingEligibilityUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1405c41c0 (world dispatcher case 0x1403efc63)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchingEligibilityUpdate {
    /// `MatchingMapPrerequisite.tbl` `matchingEligibilityFlagEnum` bitmask (`+0x00`, stored at `DAT_140c65b98 + 0xa0` and on the local player's `GroupMember` row at `+0x98`) ``
    /// Wire: 32 bits.
    pub eligibility_flags: u32,
}

impl Wire for MatchingEligibilityUpdate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.eligibility_flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_eligibility_flags = r.read_bits(32)? as u32;
        Ok(Self { eligibility_flags: f_eligibility_flags })
    }
}

impl Message for MatchingEligibilityUpdate {
    const OPCODE: u16 = 0x05B8;
    const NAME: &'static str = "MatchingEligibilityUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05D1 MatchVoteKickInitiate (C2S).
///
/// Spec: `spec/protocol/0x05D1-MatchVoteKickInitiate.md` (status derived).
///
/// Client functions: write `FUN_1400867f0`; sender `FUN_14076a6e0 (MatchingGameLib.InitiateVoteToKick), FUN_14063d070 (/votekick) -> FUN_1405c13d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteKickInitiate {
    /// member `(realm_id, character_id)` to vote-kick (`+0x00..+0x0f`, `FUN_140085170`)
    pub target: ItemCharacterIdentity,
}

impl Wire for MatchVoteKickInitiate {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.target.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target = ItemCharacterIdentity::decode(r)?;
        Ok(Self { target: f_target })
    }
}

impl Message for MatchVoteKickInitiate {
    const OPCODE: u16 = 0x05D1;
    const NAME: &'static str = "MatchVoteKickInitiate";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05D3 MatchVoteSurrenderInitiate (C2S).
///
/// Spec: `spec/protocol/0x05D3-MatchVoteSurrenderInitiate.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_14076a7a0 (MatchingGameLib.InitiateVoteToSurrender) -> FUN_1405c1480`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteSurrenderInitiate {
}

impl Wire for MatchVoteSurrenderInitiate {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for MatchVoteSurrenderInitiate {
    const OPCODE: u16 = 0x05D3;
    const NAME: &'static str = "MatchVoteSurrenderInitiate";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x05D9 MatchingPenaltyUpdate (S2C).
///
/// Spec: `spec/protocol/0x05D9-MatchingPenaltyUpdate.md` (status derived).
///
/// Client functions: read `FUN_140099920`; handler `FUN_1405c0ad0 (world dispatcher case 0x1403ef8d0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchingPenaltyUpdate {
    /// remaining penalty duration in ms per `MatchMakingLib.MatchType` slot `0..15` (`+0x00..+0x3f`, read via `FUN_140337160` 64 bytes; copied verbatim by `FUN_1405c0ad0` into `DAT_140c65b98 + 0x60..+0x9c` and scaled `* 0.001f` in `MatchMakingLib.GetPenalizedPartyMembers` `FUN_14076bd30`—no client tick subtraction, so the server must send `0` when the penalty expires)
    /// Wire: 16 32-bit values.
    pub penalty_durations_ms: [u32; 16],
}

impl Wire for MatchingPenaltyUpdate {
    const MIN_BITS: usize = 16 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.penalty_durations_ms.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_penalty_durations_ms = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { penalty_durations_ms: f_penalty_durations_ms })
    }
}

impl Message for MatchingPenaltyUpdate {
    const OPCODE: u16 = 0x05D9;
    const NAME: &'static str = "MatchingPenaltyUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05E5 PvpDeathmatchPoolUpdate (S2C).
///
/// Spec: `spec/protocol/0x05E5-PvpDeathmatchPoolUpdate.md` (status derived).
///
/// Client functions: read `FUN_140099270`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403efa1f)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpDeathmatchPoolUpdate {
    /// remaining lives for `Team1` (`+0x00`, stored at `DAT_140c65b98 + 0x158`, Lua `tLivesRemaining[1]`)
    /// Wire: 32 bits.
    pub team1_lives_remaining: u32,
    /// remaining lives for `Team2` (`+0x04`, stored at `DAT_140c65b98 + 0x15c`, Lua `tLivesRemaining[2]`)
    /// Wire: 32 bits.
    pub team2_lives_remaining: u32,
}

impl Wire for PvpDeathmatchPoolUpdate {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.team1_lives_remaining as u64, 32);
        w.put(self.team2_lives_remaining as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_team1_lives_remaining = r.read_bits(32)? as u32;
        let f_team2_lives_remaining = r.read_bits(32)? as u32;
        Ok(Self { team1_lives_remaining: f_team1_lives_remaining, team2_lives_remaining: f_team2_lives_remaining })
    }
}

impl Message for PvpDeathmatchPoolUpdate {
    const OPCODE: u16 = 0x05E5;
    const NAME: &'static str = "PvpDeathmatchPoolUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05E6 MatchingPvpInactivityAlert (S2C).
///
/// Spec: `spec/protocol/0x05E6-MatchingPvpInactivityAlert.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef8ac)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchingPvpInactivityAlert {
    /// milliseconds remaining before AFK kick (`+0x00`, passed as format `"i"` to `MatchingPvpInactivityAlert`)
    /// Wire: 32 bits.
    pub remaining_time_ms: u32,
}

impl Wire for MatchingPvpInactivityAlert {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.remaining_time_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_remaining_time_ms = r.read_bits(32)? as u32;
        Ok(Self { remaining_time_ms: f_remaining_time_ms })
    }
}

impl Message for MatchingPvpInactivityAlert {
    const OPCODE: u16 = 0x05E6;
    const NAME: &'static str = "MatchingPvpInactivityAlert";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05E7 PvpKillNotification (S2C).
///
/// Spec: `spec/protocol/0x05E7-PvpKillNotification.md` (status derived).
///
/// Client functions: read `FUN_140099440`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403efb0e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpKillNotification {
    /// killer tagged union (`+0x00..+0x1f`: `0` `PvpKillPlayer`, `1` `PvpKillCreature`, `2` `PvpKillEnvironment`; sets `eKillerClass` from `killer.player.class_id`, else `23`)
    pub killer: PvpKillParticipant,
    /// victim tagged union (`+0x20..+0x3f`: `0` `PvpKillPlayer`, `1` `PvpKillCreature`, `2` `PvpKillEnvironment`)
    pub victim: PvpKillParticipant,
    /// `MatchingGameLib.Team` (`+0x40`: `0` = `Team1`, `1` = `Team2`; Lua `eVictimTeam`)
    /// Wire: 2 bits.
    pub victim_team: u8,
    /// `MatchingGameLib.PvpDeathReason` (`+0x44`: `0` = `KilledByPlayer`, `1` = `KilledByCreature`, `2` = `Falling`, `3` = `Drowning`; Lua `eReason`)
    /// Wire: 3 bits.
    pub death_reason: u8,
}

impl Wire for PvpKillNotification {
    const MIN_BITS: usize = <PvpKillParticipant as Wire>::MIN_BITS + <PvpKillParticipant as Wire>::MIN_BITS + 2 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.killer.encode(w)?;
        self.victim.encode(w)?;
        w.write_uint(self.victim_team as u64, 2, "PvpKillNotification.victim_team")?;
        w.write_uint(self.death_reason as u64, 3, "PvpKillNotification.death_reason")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_killer = PvpKillParticipant::decode(r)?;
        let f_victim = PvpKillParticipant::decode(r)?;
        let f_victim_team = r.read_bits(2)? as u8;
        let f_death_reason = r.read_bits(3)? as u8;
        Ok(Self { killer: f_killer, victim: f_victim, victim_team: f_victim_team, death_reason: f_death_reason })
    }
}

impl Message for PvpKillNotification {
    const OPCODE: u16 = 0x05E7;
    const NAME: &'static str = "PvpKillNotification";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05E8 PvpMatchStateInit (S2C).
///
/// Spec: `spec/protocol/0x05E8-PvpMatchStateInit.md` (status derived).
///
/// Client functions: read `FUN_140099190`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef9df) -> FUN_1405c18d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpMatchStateInit {
    /// `MatchingGameLib.Team` (`+0x00`: `0` = `Team1`, `1` = `Team2`; stored at `DAT_140c65b98 + 0x118`, Lua `eMyTeam`)
    /// Wire: 2 bits.
    pub my_team: u8,
    /// `MatchingGameLib.PVPGameState` (`+0x04`, via `FUN_140099130`: `0` = `Initialized`, `1` = `Preparation`, `2` = `InProgress`, `3` = `Finished`; stored at `DAT_140c65b98 + 0x114`, Lua `eState`)
    /// Wire: 3 bits.
    pub state: u8,
    /// milliseconds already elapsed in `state` (`+0x08`, via `FUN_140099130`; `FUN_1405c18d0` stores `phase_start_tick = DAT_140c636a8 - elapsed_ms` at `DAT_140c65b98 + 0x11c`)
    /// Wire: 32 bits.
    pub elapsed_ms: u32,
}

impl Wire for PvpMatchStateInit {
    const MIN_BITS: usize = 2 + 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.my_team as u64, 2, "PvpMatchStateInit.my_team")?;
        w.write_uint(self.state as u64, 3, "PvpMatchStateInit.state")?;
        w.put(self.elapsed_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_my_team = r.read_bits(2)? as u8;
        let f_state = r.read_bits(3)? as u8;
        let f_elapsed_ms = r.read_bits(32)? as u32;
        Ok(Self { my_team: f_my_team, state: f_state, elapsed_ms: f_elapsed_ms })
    }
}

impl Message for PvpMatchStateInit {
    const OPCODE: u16 = 0x05E8;
    const NAME: &'static str = "PvpMatchStateInit";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05E9 PvpMatchFinished (S2C).
///
/// Spec: `spec/protocol/0x05E9-PvpMatchFinished.md` (status derived).
///
/// Client functions: read `FUN_140099200`; handler `FUN_1405c1a30 (world dispatcher case 0x1403efa91)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpMatchFinished {
    /// `MatchingGameLib.Winner` (`+0x00`: `0` = `Team1`, `1` = `Team2`, `2` = `Draw`; Lua `eWinner`)
    /// Wire: 2 bits.
    pub winner: u8,
    /// `MatchingGameLib.MatchEndReason` (`+0x04`: `0` = `Completed`, `1` = `Forfeit`, `2` = `TimeExpired`, `3` = `Canceled`; Lua `eReason`)
    /// Wire: 3 bits.
    pub end_reason: u8,
    /// signed rating delta for `Team1` (`+0x08`, read via `FUN_140337160` 8 bytes; stored at `team[0] + 0x24`, Lua `nDeltaTeam1`)
    /// Wire: 32 bits.
    pub team1_rating_delta: i32,
    /// signed rating delta for `Team2` (`+0x0c`, read via `FUN_140337160` 8 bytes; stored at `team[1] + 0x24`, Lua `nDeltaTeam2`)
    /// Wire: 32 bits.
    pub team2_rating_delta: i32,
}

impl Wire for PvpMatchFinished {
    const MIN_BITS: usize = 2 + 3 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.winner as u64, 2, "PvpMatchFinished.winner")?;
        w.write_uint(self.end_reason as u64, 3, "PvpMatchFinished.end_reason")?;
        w.write_int(self.team1_rating_delta as i64, 32, "PvpMatchFinished.team1_rating_delta")?;
        w.write_int(self.team2_rating_delta as i64, 32, "PvpMatchFinished.team2_rating_delta")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_winner = r.read_bits(2)? as u8;
        let f_end_reason = r.read_bits(3)? as u8;
        let f_team1_rating_delta = r.read_int(32)? as i32;
        let f_team2_rating_delta = r.read_int(32)? as i32;
        Ok(Self { winner: f_winner, end_reason: f_end_reason, team1_rating_delta: f_team1_rating_delta, team2_rating_delta: f_team2_rating_delta })
    }
}

impl Message for PvpMatchFinished {
    const OPCODE: u16 = 0x05E9;
    const NAME: &'static str = "PvpMatchFinished";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05EA PvpMatchStateUpdate (S2C).
///
/// Spec: `spec/protocol/0x05EA-PvpMatchStateUpdate.md` (status derived).
///
/// Client functions: read `FUN_140099130`; handler `FUN_1405c18d0 (world dispatcher case 0x1403efa02)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpMatchStateUpdate {
    /// `MatchingGameLib.PVPGameState` (`+0x00`: `0` = `Initialized`, `1` = `Preparation`, `2` = `InProgress`, `3` = `Finished`; Lua `eState`)
    /// Wire: 3 bits.
    pub state: u8,
    /// milliseconds already elapsed in `state` (`+0x04`; `FUN_1405c18d0` stores `DAT_140c636a8 - elapsed_ms` at `DAT_140c65b98 + 0x11c`)
    /// Wire: 32 bits.
    pub elapsed_ms: u32,
}

impl Wire for PvpMatchStateUpdate {
    const MIN_BITS: usize = 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.state as u64, 3, "PvpMatchStateUpdate.state")?;
        w.put(self.elapsed_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_state = r.read_bits(3)? as u8;
        let f_elapsed_ms = r.read_bits(32)? as u32;
        Ok(Self { state: f_state, elapsed_ms: f_elapsed_ms })
    }
}

impl Message for PvpMatchStateUpdate {
    const OPCODE: u16 = 0x05EA;
    const NAME: &'static str = "PvpMatchStateUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05ED PvpRatingUpdate (S2C).
///
/// Spec: `spec/protocol/0x05ED-PvpRatingUpdate.md` (status derived).
///
/// Client functions: read `FUN_140099330`; handler `FUN_1405c11c0 (world dispatcher case 0x1403efaf8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpRatingUpdate {
    /// updated personal PvP rating (`+0x00`, node `+0x28`, Lua `nRating`)
    /// Wire: 32 bits.
    pub rating: u32,
    /// updated wins count (`+0x04`, node `+0x2c`, Lua `nWins`)
    /// Wire: 32 bits.
    pub wins: u32,
    /// updated losses count (`+0x08`, node `+0x30`, Lua `nLosses`)
    /// Wire: 32 bits.
    pub losses: u32,
    /// updated draws count (`+0x0c`, node `+0x34`, Lua `nDraws`)
    /// Wire: 32 bits.
    pub draws: u32,
    /// `MatchMakingLib.RatingType` (`0` `Arena2v2`, `1` `Arena3v3`, `2` `Arena5v5`, `3` `RatedBattleground`, `4` `Warplot`; `+0x10`, passed to `PvpRatingUpdated`)
    /// Wire: 3 bits.
    pub rating_type: u8,
}

impl Wire for PvpRatingUpdate {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.rating as u64, 32);
        w.put(self.wins as u64, 32);
        w.put(self.losses as u64, 32);
        w.put(self.draws as u64, 32);
        w.write_uint(self.rating_type as u64, 3, "PvpRatingUpdate.rating_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_rating = r.read_bits(32)? as u32;
        let f_wins = r.read_bits(32)? as u32;
        let f_losses = r.read_bits(32)? as u32;
        let f_draws = r.read_bits(32)? as u32;
        let f_rating_type = r.read_bits(3)? as u8;
        Ok(Self { rating: f_rating, wins: f_wins, losses: f_losses, draws: f_draws, rating_type: f_rating_type })
    }
}

impl Message for PvpRatingUpdate {
    const OPCODE: u16 = 0x05ED;
    const NAME: &'static str = "PvpRatingUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x05EE PvpMatchTeamInfo (S2C).
///
/// Spec: `spec/protocol/0x05EE-PvpMatchTeamInfo.md` (status derived).
///
/// Client functions: read `FUN_140099290`; handler `FUN_1405c1950 (world dispatcher case 0x1403efa74)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpMatchTeamInfo {
    /// `Team1` and `Team2` names (`+0x00..+0x0f`, loop of 2 `FUN_140336a40` calls; stored at `team[0..1] + 0x00`)
    /// Wire: 2 wide strings.
    pub team_names: [WString; 2],
    /// `Team1` and `Team2` ratings (`+0x10..+0x17`, read via `FUN_140337160` 8 bytes; stored at `team[0..1] + 0x20`, Lua `tTeams[1..2].nRating`)
    /// Wire: 2 32-bit values.
    pub team_ratings: [u32; 2],
}

impl Wire for PvpMatchTeamInfo {
    const MIN_BITS: usize = 2 * (8) + 2 * (32);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.team_names.iter() {
            w.write_wstring(e, "PvpMatchTeamInfo.team_names")?;
        }
        for e in self.team_ratings.iter() {
            w.put(*e as u64, 32);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_team_names = [r.read_wstring("PvpMatchTeamInfo.team_names")?, r.read_wstring("PvpMatchTeamInfo.team_names")?];
        let f_team_ratings = [r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        Ok(Self { team_names: f_team_names, team_ratings: f_team_ratings })
    }
}

impl Message for PvpMatchTeamInfo {
    const OPCODE: u16 = 0x05EE;
    const NAME: &'static str = "PvpMatchTeamInfo";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0600 MatchRoleCheckMemberNotice (S2C).
///
/// Spec: `spec/protocol/0x0600-MatchRoleCheckMemberNotice.md` (status derived).
///
/// Client functions: read `FUN_140086e70`; handler `FUN_1405c0f00 (world dispatcher case 0x1403efada)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchRoleCheckMemberNotice {
    /// party member `(realm_id, character_id)` (`+0x00..+0x0f`, looked up in `world + 0x6c50` via `FUN_14079ee60`)
    pub member: ItemCharacterIdentity,
    /// selected role bitmask (`+0x10`: `0` = declined/none `0x4b787`; bit `0` = `Tank`, bit `1` = `Healer`, bit `2` = `DPS`, formatted via `0x4b788` `'$1n has selected: $2n'` and `0x72a62..0x72a68`)
    /// Wire: 32 bits.
    pub role_mask: u32,
}

impl Wire for MatchRoleCheckMemberNotice {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.member.encode(w)?;
        w.put(self.role_mask as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_member = ItemCharacterIdentity::decode(r)?;
        let f_role_mask = r.read_bits(32)? as u32;
        Ok(Self { member: f_member, role_mask: f_role_mask })
    }
}

impl Message for MatchRoleCheckMemberNotice {
    const OPCODE: u16 = 0x0600;
    const NAME: &'static str = "MatchRoleCheckMemberNotice";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x060A MatchQueueDebugDump (S2C).
///
/// Spec: `spec/protocol/0x060A-MatchQueueDebugDump.md` (status derived).
///
/// Client functions: read `FUN_140099770`; handler `FUN_1405c3f50 (world dispatcher case 0x1403efae9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchQueueDebugDump {
    /// `MatchingGameMap.tbl` / queue map ID (`+0x00`, printed in header)
    /// Wire: 32 bits.
    pub map_id: u32,
    /// queued player records (`*(+0x08)`, `FUN_140098500`, `0x60` bytes each)
    /// Wire: a 32-bit count (`entry_count`), then the elements.
    pub entries: Vec<MatchQueueDebugEntry>,
}

impl Wire for MatchQueueDebugDump {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.map_id as u64, 32);
        w.write_count(self.entries.len(), 32, "MatchQueueDebugDump.entry_count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_map_id = r.read_bits(32)? as u32;
        let n_entry_count = r.read_count(32, <MatchQueueDebugEntry as Wire>::MIN_BITS, "MatchQueueDebugDump.entry_count")?;
        let mut f_entries = Vec::with_capacity(n_entry_count);
        for _ in 0..n_entry_count { f_entries.push(MatchQueueDebugEntry::decode(r)?); }
        Ok(Self { map_id: f_map_id, entries: f_entries })
    }
}

impl Message for MatchQueueDebugDump {
    const OPCODE: u16 = 0x060A;
    const NAME: &'static str = "MatchQueueDebugDump";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x060D MatchVoteKickCanceled (S2C).
///
/// Spec: `spec/protocol/0x060D-MatchVoteKickCanceled.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1405c1ea0 (world dispatcher case 0x1403efb81)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteKickCanceled {
}

impl Wire for MatchVoteKickCanceled {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for MatchVoteKickCanceled {
    const OPCODE: u16 = 0x060D;
    const NAME: &'static str = "MatchVoteKickCanceled";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0612 MatchVoteKickFailed (S2C).
///
/// Spec: `spec/protocol/0x0612-MatchVoteKickFailed.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1405c1f00 (world dispatcher case 0x1403efb9b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteKickFailed {
}

impl Wire for MatchVoteKickFailed {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for MatchVoteKickFailed {
    const OPCODE: u16 = 0x0612;
    const NAME: &'static str = "MatchVoteKickFailed";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0614 MatchVoteKickBegin (S2C).
///
/// Spec: `spec/protocol/0x0614-MatchVoteKickBegin.md` (status derived).
///
/// Client functions: read `FUN_140099840`; handler `FUN_1405c1cb0 (world dispatcher case 0x1403efb64)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteKickBegin {
    /// member `(realm_id, character_id)` who started the vote (`+0x00..+0x0f`; if equal to `playerUnit`, `MatchVoteKickBegin` is suppressed because initiator already voted yes)
    pub initiator: ItemCharacterIdentity,
    /// member `(realm_id, character_id)` nominated for removal (`+0x10..+0x1f`, stored at `DAT_140c65b98 + 0x138/+0x140` and passed as format `"y"` to `MatchVoteKickBegin`)
    pub target: ItemCharacterIdentity,
}

impl Wire for MatchVoteKickBegin {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + <ItemCharacterIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.initiator.encode(w)?;
        self.target.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_initiator = ItemCharacterIdentity::decode(r)?;
        let f_target = ItemCharacterIdentity::decode(r)?;
        Ok(Self { initiator: f_initiator, target: f_target })
    }
}

impl Message for MatchVoteKickBegin {
    const OPCODE: u16 = 0x0614;
    const NAME: &'static str = "MatchVoteKickBegin";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0616 MatchVoteKickResult (S2C).
///
/// Spec: `spec/protocol/0x0616-MatchVoteKickResult.md` (status derived).
///
/// Client functions: read `FUN_14007fcf0`; handler `FUN_1405c1ab0 (world dispatcher case 0x1403efb47)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteKickResult {
    /// `MatchMakingLib.MatchQueueResult` (`+0x00`; codes `20`/`21` format `cooldown_ms` via `0x634f9` `'You must wait $1t until you can initiate another vote kick.'` / `0x66d3a` `'You must wait $1t before you can kick that player.'`, other codes map via `FUN_1405c42c0`)
    /// Wire: 6 bits.
    pub result_code: u8,
    /// remaining vote-kick cooldown in milliseconds when `result_code` is a cooldown code (`+0x04`)
    /// Wire: 32 bits.
    pub cooldown_ms: u32,
}

impl Wire for MatchVoteKickResult {
    const MIN_BITS: usize = 6 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result_code as u64, 6, "MatchVoteKickResult.result_code")?;
        w.put(self.cooldown_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result_code = r.read_bits(6)? as u8;
        let f_cooldown_ms = r.read_bits(32)? as u32;
        Ok(Self { result_code: f_result_code, cooldown_ms: f_cooldown_ms })
    }
}

impl Message for MatchVoteKickResult {
    const OPCODE: u16 = 0x0616;
    const NAME: &'static str = "MatchVoteKickResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0617 MatchCastVoteKick (C2S).
///
/// Spec: `spec/protocol/0x0617-MatchCastVoteKick.md` (status derived).
///
/// Client functions: write `FUN_140099030`; sender `FUN_140769500 (MatchingGameLib.CastVoteKick)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchCastVoteKick {
    /// nominated member `(realm_id, character_id)` (`+0x00..+0x0f`, copied from `DAT_140c65b98 + 0x138/+0x140`)
    pub target: ItemCharacterIdentity,
    /// `1` to kick, `0` against kicking (`+0x10`)
    pub vote_yes: bool,
}

impl Wire for MatchCastVoteKick {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.target.encode(w)?;
        w.write_bool(self.vote_yes);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target = ItemCharacterIdentity::decode(r)?;
        let f_vote_yes = r.read_bool()?;
        Ok(Self { target: f_target, vote_yes: f_vote_yes })
    }
}

impl Message for MatchCastVoteKick {
    const OPCODE: u16 = 0x0617;
    const NAME: &'static str = "MatchCastVoteKick";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x061A MatchVoteKickSucceeded (S2C).
///
/// Spec: `spec/protocol/0x061A-MatchVoteKickSucceeded.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1405c1f60 (world dispatcher case 0x1403efbb5)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteKickSucceeded {
}

impl Wire for MatchVoteKickSucceeded {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for MatchVoteKickSucceeded {
    const OPCODE: u16 = 0x061A;
    const NAME: &'static str = "MatchVoteKickSucceeded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x061F MatchVoteSurrenderEnd (S2C).
///
/// Spec: `spec/protocol/0x061F-MatchVoteSurrenderEnd.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1405c2310 (world dispatcher case 0x1403efc06)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteSurrenderEnd {
}

impl Wire for MatchVoteSurrenderEnd {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for MatchVoteSurrenderEnd {
    const OPCODE: u16 = 0x061F;
    const NAME: &'static str = "MatchVoteSurrenderEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0621 MatchVoteSurrenderBegin (S2C).
///
/// Spec: `spec/protocol/0x0621-MatchVoteSurrenderBegin.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_1405c21d0 (world dispatcher case 0x1403efbec)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteSurrenderBegin {
}

impl Wire for MatchVoteSurrenderBegin {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for MatchVoteSurrenderBegin {
    const OPCODE: u16 = 0x0621;
    const NAME: &'static str = "MatchVoteSurrenderBegin";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0623 MatchVoteSurrenderResult (S2C).
///
/// Spec: `spec/protocol/0x0623-MatchVoteSurrenderResult.md` (status derived).
///
/// Client functions: read `FUN_14007fcf0`; handler `FUN_1405c1fc0 (world dispatcher case 0x1403efbcf)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchVoteSurrenderResult {
    /// `MatchMakingLib.MatchQueueResult` (`+0x00`; codes `30`/`31` store cooldown at `match + 0x20..+0x28` and format `cooldown_ms`, other codes map via `FUN_1405c42c0`)
    /// Wire: 6 bits.
    pub result_code: u8,
    /// remaining surrender-vote cooldown in milliseconds (`+0x04`, stored at `match + 0x28`)
    /// Wire: 32 bits.
    pub cooldown_ms: u32,
}

impl Wire for MatchVoteSurrenderResult {
    const MIN_BITS: usize = 6 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result_code as u64, 6, "MatchVoteSurrenderResult.result_code")?;
        w.put(self.cooldown_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result_code = r.read_bits(6)? as u8;
        let f_cooldown_ms = r.read_bits(32)? as u32;
        Ok(Self { result_code: f_result_code, cooldown_ms: f_cooldown_ms })
    }
}

impl Message for MatchVoteSurrenderResult {
    const OPCODE: u16 = 0x0623;
    const NAME: &'static str = "MatchVoteSurrenderResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0624 MatchCastVoteSurrender (C2S).
///
/// Spec: `spec/protocol/0x0624-MatchCastVoteSurrender.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; sender `FUN_1407695b0 (MatchingGameLib.CastVoteSurrender)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchCastVoteSurrender {
    /// `1` to surrender/disband, `0` to continue playing (`+0x00`)
    pub vote_yes: bool,
}

impl Wire for MatchCastVoteSurrender {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.vote_yes);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_vote_yes = r.read_bool()?;
        Ok(Self { vote_yes: f_vote_yes })
    }
}

impl Message for MatchCastVoteSurrender {
    const OPCODE: u16 = 0x0624;
    const NAME: &'static str = "MatchCastVoteSurrender";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0628 MatchingAverageWaitTimeUpdate (S2C).
///
/// Spec: `spec/protocol/0x0628-MatchingAverageWaitTimeUpdate.md` (status derived).
///
/// Client functions: read `FUN_140081f00`; handler `FUN_1405c0e00 (world dispatcher case 0x1403efaae)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchingAverageWaitTimeUpdate {
    /// `MatchMakingLib.MatchType` (`+0x00`, `0..15`; `FUN_1405c0e00` ignores `>= 16`)
    /// Wire: 5 bits.
    pub match_type: u8,
    /// average wait time in milliseconds (`+0x04`, stored at `DAT_140c65b98 + match_type * 4 + 0x20`; `FUN_14073a9c0` multiplies by `0.001` to return seconds)
    /// Wire: 32 bits.
    pub wait_time_ms: u32,
}

impl Wire for MatchingAverageWaitTimeUpdate {
    const MIN_BITS: usize = 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.match_type as u64, 5, "MatchingAverageWaitTimeUpdate.match_type")?;
        w.put(self.wait_time_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_match_type = r.read_bits(5)? as u8;
        let f_wait_time_ms = r.read_bits(32)? as u32;
        Ok(Self { match_type: f_match_type, wait_time_ms: f_wait_time_ms })
    }
}

impl Message for MatchingAverageWaitTimeUpdate {
    const OPCODE: u16 = 0x0628;
    const NAME: &'static str = "MatchingAverageWaitTimeUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x064C OwnedCommodityOrders (S2C).
///
/// Spec: `spec/protocol/0x064C-OwnedCommodityOrders.md` (status derived).
///
/// Client functions: read `FUN_14009acf0`; handler `FUN_14042b610 (world dispatcher case 0x1403f0c09)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OwnedCommodityOrders {
    /// owned commodity buy/sell orders (`*(+0x08)`, `FUN_140099bb0`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub orders: Vec<CommodityOrderRecord>,
}

impl Wire for OwnedCommodityOrders {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.orders.len(), 32, "OwnedCommodityOrders.count")?;
        for e in self.orders.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <CommodityOrderRecord as Wire>::MIN_BITS, "OwnedCommodityOrders.count")?;
        let mut f_orders = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_orders.push(CommodityOrderRecord::decode(r)?); }
        Ok(Self { orders: f_orders })
    }
}

impl Message for OwnedCommodityOrders {
    const OPCODE: u16 = 0x064C;
    const NAME: &'static str = "OwnedCommodityOrders";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x064D OwnedItemAuctions (S2C).
///
/// Spec: `spec/protocol/0x064D-OwnedItemAuctions.md` (status derived).
///
/// Client functions: read `FUN_14009af30`; handler `FUN_14042b770 (world dispatcher case 0x1403f0c8d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OwnedItemAuctions {
    /// owned/bid item auctions (`*(+0x08)`, `FUN_140099c90`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub auctions: Vec<ItemAuctionRecord>,
}

impl Wire for OwnedItemAuctions {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.auctions.len(), 32, "OwnedItemAuctions.count")?;
        for e in self.auctions.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <ItemAuctionRecord as Wire>::MIN_BITS, "OwnedItemAuctions.count")?;
        let mut f_auctions = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_auctions.push(ItemAuctionRecord::decode(r)?); }
        Ok(Self { auctions: f_auctions })
    }
}

impl Message for OwnedItemAuctions {
    const OPCODE: u16 = 0x064D;
    const NAME: &'static str = "OwnedItemAuctions";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x068B PetCustomizationFailed (S2C).
///
/// Spec: `spec/protocol/0x068B-PetCustomizationFailed.md` (status derived).
///
/// Client functions: read `FUN_14008f830`; handler `FUN_14042a1a0 (world dispatcher case 0x1403f0ea9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PetCustomizationFailed {
    /// 4-bit failure code (`+0x00`, passed as arg 1 of `PetCustomizationFailed`)
    /// Wire: 4 bits.
    pub result: u8,
    /// `PetCustomizationLib.PetType` (`+0x04`, Lua key `ePetType`, `FUN_1406f3de0`): `0` = `Scanbot`, `1` = `GroundMount`, `2` = `HoverBoard`
    /// Wire: 2 bits.
    pub pet_type: u8,
    /// `PathScientistScanBotProfile.tbl` ID (`pet_type == 0`) or tier-1 `Spell4.tbl` ID (`pet_type` `1` or `2`) (`+0x08`, Lua key `idPet`) ``
    /// Wire: 32 bits.
    pub pet_id: u32,
    /// flair slot index (`+0x0c`, `FUN_14006bf60`, Lua key `nFlairSlotIndex`)
    /// Wire: 16 bits.
    pub flair_slot_index: u16,
    /// `PetFlair.tbl` row ID (`+0x10`, `maxid = 1340`; wrapped as `Game.PetFlair` userdata under Lua key `pcFlair` when non-zero)
    /// Wire: 14 bits.
    pub flair_id: u16,
}

impl Wire for PetCustomizationFailed {
    const MIN_BITS: usize = 4 + 2 + 32 + 16 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result as u64, 4, "PetCustomizationFailed.result")?;
        w.write_uint(self.pet_type as u64, 2, "PetCustomizationFailed.pet_type")?;
        w.put(self.pet_id as u64, 32);
        w.put(self.flair_slot_index as u64, 16);
        w.write_uint(self.flair_id as u64, 14, "PetCustomizationFailed.flair_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result = r.read_bits(4)? as u8;
        let f_pet_type = r.read_bits(2)? as u8;
        let f_pet_id = r.read_bits(32)? as u32;
        let f_flair_slot_index = r.read_bits(16)? as u16;
        let f_flair_id = r.read_bits(14)? as u16;
        Ok(Self { result: f_result, pet_type: f_pet_type, pet_id: f_pet_id, flair_slot_index: f_flair_slot_index, flair_id: f_flair_id })
    }
}

impl Message for PetCustomizationFailed {
    const OPCODE: u16 = 0x068B;
    const NAME: &'static str = "PetCustomizationFailed";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06C5 ReportPlayerSpamOrAbuse (C2S).
///
/// Spec: `spec/protocol/0x06C5-ReportPlayerSpamOrAbuse.md` (status derived).
///
/// Client functions: write `FUN_14009fd30`; sender `FUN_14073e640 (ActionConfirmButton FUN_14051c9d0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReportPlayerSpamOrAbuse {
    /// target `(14-bit realm_id, u64 character_id)` (`+0x00..+0x0f`, `78` bits via `FUN_140085170`, copied from `report + 0x38..+0x47`)
    pub reported_player: ItemCharacterIdentity,
    /// the report's reason, `IncidentReportLib.CodeEnumReportPlayerReason` (`+0x10`, `*(report + 0x48)`: the field `GetReason` `FUN_14073ed30` reads, nil above 3)
    /// Wire: 3 bits.
    pub report_reason: u8,
    /// where the report was made, `CodeEnumReportPlayerSource` 0..12 (`+0x14`, `*(report + 0x4c)`: the field `GetSource` `FUN_14073ecb0` reads, nil above 11)
    /// Wire: 4 bits.
    pub report_source: u8,
    /// player-entered report comment or captured chat excerpt (`+0x18`, `FUN_140336040`, `*(report + 0x30)`)
    /// Wire: a wide string.
    pub comment: WString,
    /// 64-bit context/chat-line/mail identifier (`+0x20`, `FUN_1400a7160`, `*(report + 0x50)`)
    /// Wire: 64 bits.
    pub context_id: u64,
    /// 32-bit float computed from `*(report + 0x58)` via `FUN_1401e83a0` (`+0x28`, written via `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub context_timestamp_or_value: f32,
    /// also ignore the player (`+0x2c`, `*(report + 0x64) != 0`, set by `SetPermanentIgnore` `FUN_14073f1c0`; written via `FUN_1400a7250`)
    pub permanent_ignore: bool,
}

impl Wire for ReportPlayerSpamOrAbuse {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 3 + 4 + 8 + 64 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.reported_player.encode(w)?;
        w.write_uint(self.report_reason as u64, 3, "ReportPlayerSpamOrAbuse.report_reason")?;
        w.write_uint(self.report_source as u64, 4, "ReportPlayerSpamOrAbuse.report_source")?;
        w.write_wstring(&self.comment, "ReportPlayerSpamOrAbuse.comment")?;
        w.put(self.context_id, 64);
        w.write_f32(self.context_timestamp_or_value);
        w.write_bool(self.permanent_ignore);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_reported_player = ItemCharacterIdentity::decode(r)?;
        let f_report_reason = r.read_bits(3)? as u8;
        let f_report_source = r.read_bits(4)? as u8;
        let f_comment = r.read_wstring("ReportPlayerSpamOrAbuse.comment")?;
        let f_context_id = r.read_bits(64)?;
        let f_context_timestamp_or_value = r.read_f32()?;
        let f_permanent_ignore = r.read_bool()?;
        Ok(Self { reported_player: f_reported_player, report_reason: f_report_reason, report_source: f_report_source, comment: f_comment, context_id: f_context_id, context_timestamp_or_value: f_context_timestamp_or_value, permanent_ignore: f_permanent_ignore })
    }
}

impl Message for ReportPlayerSpamOrAbuse {
    const OPCODE: u16 = 0x06C5;
    const NAME: &'static str = "ReportPlayerSpamOrAbuse";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06D1 SubmitSupportTicket (C2S).
///
/// Spec: `spec/protocol/0x06D1-SubmitSupportTicket.md` (status derived).
///
/// Client functions: write `FUN_14007cc20`; sender `FUN_14051d2e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubmitSupportTicket {
    /// 16-bit ticket category (`+0x00`, `*(param_1 + 0x10)`, must not be `-1`; sign-extended via `MOVSX`)
    /// Wire: 16 bits.
    pub category_id: u16,
    /// 16-bit ticket subcategory (`+0x02`, `*(param_1 + 0x14)`, must not be `-1`; sign-extended via `MOVSX`)
    /// Wire: 16 bits.
    pub subcategory_id: u16,
    /// local player X coordinate (`+0x04`, `player_unit + 0xf70`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub pos_x: f32,
    /// local player Y coordinate (`+0x08`, `player_unit + 0xf74`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub pos_y: f32,
    /// local player Z coordinate (`+0x0c`, `player_unit + 0xf78`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub pos_z: f32,
    /// ticket subject/summary (`+0x10`, `*(param_1 + 0x20)`, `FUN_140336040`)
    /// Wire: a wide string.
    pub subject: WString,
    /// ticket body text (`+0x18`, `*(param_1 + 0x40)`, `FUN_140336040`)
    /// Wire: a wide string.
    pub body: WString,
    /// client `Language.tbl` ID (`+0x20`, `*(u32*)(DAT_140c7aac0 + 8)`, written via `FUN_1400a72a0`)
    /// Wire: 32 bits.
    pub language_id: i32,
}

impl Wire for SubmitSupportTicket {
    const MIN_BITS: usize = 16 + 16 + 32 + 32 + 32 + 8 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.category_id as u64, 16);
        w.put(self.subcategory_id as u64, 16);
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_f32(self.pos_z);
        w.write_wstring(&self.subject, "SubmitSupportTicket.subject")?;
        w.write_wstring(&self.body, "SubmitSupportTicket.body")?;
        w.write_int(self.language_id as i64, 32, "SubmitSupportTicket.language_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_category_id = r.read_bits(16)? as u16;
        let f_subcategory_id = r.read_bits(16)? as u16;
        let f_pos_x = r.read_f32()?;
        let f_pos_y = r.read_f32()?;
        let f_pos_z = r.read_f32()?;
        let f_subject = r.read_wstring("SubmitSupportTicket.subject")?;
        let f_body = r.read_wstring("SubmitSupportTicket.body")?;
        let f_language_id = r.read_int(32)? as i32;
        Ok(Self { category_id: f_category_id, subcategory_id: f_subcategory_id, pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, subject: f_subject, body: f_body, language_id: f_language_id })
    }
}

impl Message for SubmitSupportTicket {
    const OPCODE: u16 = 0x06D1;
    const NAME: &'static str = "SubmitSupportTicket";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06DA PostCommodityOrder (C2S).
///
/// Spec: `spec/protocol/0x06DA-PostCommodityOrder.md` (status derived).
///
/// Client functions: write `FUN_140099e70`; sender `FUN_1406a0570 (ActionConfirmButton SubmitCommodityOrder)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PostCommodityOrder {
    /// new commodity order (`+0x00..+0x37`, `FUN_140099e70` -> `FUN_140099940`; `order_id = 0` on submit)
    pub order: CommodityOrderRecord,
}

impl Wire for PostCommodityOrder {
    const MIN_BITS: usize = <CommodityOrderRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.order.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_order = CommodityOrderRecord::decode(r)?;
        Ok(Self { order: f_order })
    }
}

impl Message for PostCommodityOrder {
    const OPCODE: u16 = 0x06DA;
    const NAME: &'static str = "PostCommodityOrder";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06DB PostCommodityOrderResult (S2C).
///
/// Spec: `spec/protocol/0x06DB-PostCommodityOrderResult.md` (status derived).
///
/// Client functions: read `FUN_14009b140`; handler `FUN_14042b720 (world dispatcher case 0x1403f0c26)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PostCommodityOrderResult {
    /// `MarketplaceLib.AuctionPostResult` (`+0x00`: `0` `Ok`, `19` `NotEnoughToFillQuantity`, `20` `NotEnoughCash`, `90` `CannotFillOrder`, `94` `TooManyOrders`, `95` `OrderTooBig`, `124` `CommodityDisabled`, etc.)
    /// Wire: 8 bits.
    pub result_code: u8,
    /// submitted/created `CommodityOrderRecord` (`+0x08..+0x3f`, `FUN_140099bb0`, 2nd arg `orderSource`)
    pub order: CommodityOrderRecord,
    /// actual total Credits paid/earned or listing fee (`+0x40`, wrapped as Credits `Game.Money` 3rd arg `nActualCost`)
    /// Wire: 64 bits.
    pub actual_cost: u64,
}

impl Wire for PostCommodityOrderResult {
    const MIN_BITS: usize = 8 + <CommodityOrderRecord as Wire>::MIN_BITS + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.result_code as u64, 8);
        self.order.encode(w)?;
        w.put(self.actual_cost, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result_code = r.read_bits(8)? as u8;
        let f_order = CommodityOrderRecord::decode(r)?;
        let f_actual_cost = r.read_bits(64)?;
        Ok(Self { result_code: f_result_code, order: f_order, actual_cost: f_actual_cost })
    }
}

impl Message for PostCommodityOrderResult {
    const OPCODE: u16 = 0x06DB;
    const NAME: &'static str = "PostCommodityOrderResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06DC PostItemAuction (C2S).
///
/// Spec: `spec/protocol/0x06DC-PostItemAuction.md` (status derived).
///
/// Client functions: write `FUN_140088e60`; sender `FUN_140519a00 (ActionConfirmButton ItemAuctionSellOrderSubmitted, configured by FUN_140519ec0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PostItemAuction {
    /// 64-bit inventory item instance GUID (`+0x00`, verified in `world + 0xa0` via `FUN_1403acbb0`)
    /// Wire: 64 bits.
    pub item_guid: u64,
    /// starting minimum bid in Credits (`+0x08`, `>= 1`)
    /// Wire: 64 bits.
    pub min_bid: u64,
    /// optional buyout price in Credits (`+0x10`; `0` for bid-only, else `>= min_bid`)
    /// Wire: 64 bits.
    pub buyout_price: u64,
}

impl Wire for PostItemAuction {
    const MIN_BITS: usize = 64 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.item_guid, 64);
        w.put(self.min_bid, 64);
        w.put(self.buyout_price, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_guid = r.read_bits(64)?;
        let f_min_bid = r.read_bits(64)?;
        let f_buyout_price = r.read_bits(64)?;
        Ok(Self { item_guid: f_item_guid, min_bid: f_min_bid, buyout_price: f_buyout_price })
    }
}

impl Message for PostItemAuction {
    const OPCODE: u16 = 0x06DC;
    const NAME: &'static str = "PostItemAuction";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06DD PostItemAuctionResult (S2C).
///
/// Spec: `spec/protocol/0x06DD-PostItemAuctionResult.md` (status derived).
///
/// Client functions: read `FUN_14009b1a0`; handler `world dispatcher inline case 0x1403f0d36 (-> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PostItemAuctionResult {
    /// `MarketplaceLib.AuctionPostResult` (`+0x00`: `0` `Ok`, `5` `DbFailure`, `6` `Item_BadId`, `20` `NotEnoughCash`, `94` `TooManyOrders`, `123` `ItemAuctionDisabled`, etc.)
    /// Wire: 8 bits.
    pub result_code: u8,
    /// newly created `ItemAuctionRecord` (`+0x08..+0x77`, `FUN_140099c90`, 2nd arg `aucCurr`)
    pub auction: ItemAuctionRecord,
}

impl Wire for PostItemAuctionResult {
    const MIN_BITS: usize = 8 + <ItemAuctionRecord as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.result_code as u64, 8);
        self.auction.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result_code = r.read_bits(8)? as u8;
        let f_auction = ItemAuctionRecord::decode(r)?;
        Ok(Self { result_code: f_result_code, auction: f_auction })
    }
}

impl Message for PostItemAuctionResult {
    const OPCODE: u16 = 0x06DD;
    const NAME: &'static str = "PostItemAuctionResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06DF PrimalMatrixStateUpdate (S2C).
///
/// Spec: `spec/protocol/0x06DF-PrimalMatrixStateUpdate.md` (status derived).
///
/// Client functions: read `FUN_140090090`; handler `FUN_1404d6af0 (world dispatcher case 0x1403f0fb0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrimalMatrixStateUpdate {
    /// raw `count * 4` byte array (`*(+0x08)`, `FUN_140337160`) of `PrimalMatrixNode.tbl` row IDs (`max = 136`, looked up in `DAT_140c65a50`)
    /// Wire: the elements; their number is the 32-bit count `count`.
    pub node_ids: Vec<u32>,
    /// raw `count`-byte array (`*(+0x10)`, `FUN_140337160`) of allocated point counts stored at `node + 0x40` corresponding 1-to-1 with `node_ids`
    /// Wire: the elements; their number is the 32-bit count `count`.
    pub allocations: Vec<u8>,
    /// Primal Matrix unlocked AMP power bonus (`+0x18`, stored at `world + 0x6e68` and summed into `world + 0x6e60` by `FUN_1403cdbf0`)
    /// Wire: 32 bits.
    pub bonus_amp_power: u32,
}

impl Wire for PrimalMatrixStateUpdate {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let n_count = self.node_ids.len();
        if self.allocations.len() != n_count { return Err(EncodeError::CountMismatch { field: "PrimalMatrixStateUpdate.count", a: n_count, b: self.allocations.len() }); }
        w.write_count(n_count, 32, "PrimalMatrixStateUpdate.count")?;
        for e in self.node_ids.iter() {
            w.write_uint(*e as u64, 32, "PrimalMatrixStateUpdate.node_ids")?;
        }
        for e in self.allocations.iter() {
            w.write_uint(*e as u64, 8, "PrimalMatrixStateUpdate.allocations")?;
        }
        w.put(self.bonus_amp_power as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, (32) + (8), "PrimalMatrixStateUpdate.count")?;
        let mut f_node_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_node_ids.push(r.read_bits(32)? as u32); }
        let mut f_allocations = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_allocations.push(r.read_bits(8)? as u8); }
        let f_bonus_amp_power = r.read_bits(32)? as u32;
        Ok(Self { node_ids: f_node_ids, allocations: f_allocations, bonus_amp_power: f_bonus_amp_power })
    }
}

impl Message for PrimalMatrixStateUpdate {
    const OPCODE: u16 = 0x06DF;
    const NAME: &'static str = "PrimalMatrixStateUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06E8 InitiatePTRCharacterCopyInWorld (C2S).
///
/// Spec: `spec/protocol/0x06E8-InitiatePTRCharacterCopyInWorld.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_140707d80 (GameLib.InitiatePTRCharacterCopy), FUN_14063f540 (/ptrcopy)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InitiatePTRCharacterCopyInWorld {
}

impl Wire for InitiatePTRCharacterCopyInWorld {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for InitiatePTRCharacterCopyInWorld {
    const OPCODE: u16 = 0x06E8;
    const NAME: &'static str = "InitiatePTRCharacterCopyInWorld";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x06F5 PublicEventBombDropped (S2C).
///
/// Spec: `spec/protocol/0x06F5-PublicEventBombDropped.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `0x1403ef5f6 (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventBombDropped {
    /// 32-bit ID passed as arg 1 (`'i'`) to `PublicEventBombDropped` (`+0x00`)
    /// Wire: 32 bits.
    pub bomb_or_unit_id: u32,
    /// 1-bit boolean passed as arg 2 (`'b'`) to `PublicEventBombDropped` (`+0x04`)
    pub flag: bool,
}

impl Wire for PublicEventBombDropped {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.bomb_or_unit_id as u64, 32);
        w.write_bool(self.flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_bomb_or_unit_id = r.read_bits(32)? as u32;
        let f_flag = r.read_bool()?;
        Ok(Self { bomb_or_unit_id: f_bomb_or_unit_id, flag: f_flag })
    }
}

impl Message for PublicEventBombDropped {
    const OPCODE: u16 = 0x06F5;
    const NAME: &'static str = "PublicEventBombDropped";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06F6 PublicEventBombStatus (S2C).
///
/// Spec: `spec/protocol/0x06F6-PublicEventBombStatus.md` (status derived).
///
/// Client functions: read `FUN_14007bb10`; handler `0x1403ef5da (inline in FUN_1403ec6a0 -> 0x1403ef22a -> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventBombStatus {
    /// 14-bit ID passed as arg 3 (`'i'`, `[RSP + 0x28]`) to `PublicEventBombStatus` (`+0x00`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// unit ID passed as arg 2 (`'U'`, `[RSP + 0x20]`) to `PublicEventBombStatus` (`+0x04`)
    /// Wire: 32 bits.
    pub carrier_unit_id: u32,
    /// status integer passed as arg 1 (`'i'`, `R9D`) to `PublicEventBombStatus` (`+0x08`)
    /// Wire: 32 bits.
    pub status: u32,
}

impl Wire for PublicEventBombStatus {
    const MIN_BITS: usize = 14 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventBombStatus.public_event_id")?;
        w.put(self.carrier_unit_id as u64, 32);
        w.put(self.status as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_carrier_unit_id = r.read_bits(32)? as u32;
        let f_status = r.read_bits(32)? as u32;
        Ok(Self { public_event_id: f_public_event_id, carrier_unit_id: f_carrier_unit_id, status: f_status })
    }
}

impl Message for PublicEventBombStatus {
    const OPCODE: u16 = 0x06F6;
    const NAME: &'static str = "PublicEventBombStatus";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06F9 PublicEventObjectiveStartNotify (S2C).
///
/// Spec: `spec/protocol/0x06F9-PublicEventObjectiveStartNotify.md` (status derived).
///
/// Client functions: read `FUN_14007c3a0`; handler `FUN_1405f5610 (world dispatcher case 0x1403ef613)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventObjectiveStartNotify {
    /// `PublicEventObjective.tbl` row ID (`+0x00`, `maxid = 5150`, looked up via `mgr->vtable + 0x30`)
    /// Wire: 15 bits.
    pub objective_id: u16,
}

impl Wire for PublicEventObjectiveStartNotify {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.objective_id as u64, 15, "PublicEventObjectiveStartNotify.objective_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_objective_id = r.read_bits(15)? as u16;
        Ok(Self { objective_id: f_objective_id })
    }
}

impl Message for PublicEventObjectiveStartNotify {
    const OPCODE: u16 = 0x06F9;
    const NAME: &'static str = "PublicEventObjectiveStartNotify";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x06FA PublicEventRequestScoreboard (C2S).
///
/// Spec: `spec/protocol/0x06FA-PublicEventRequestScoreboard.md` (status derived).
///
/// Client functions: write `FUN_14007c620`; sender `FUN_140689580 (PublicEvent:RequestScoreboard)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventRequestScoreboard {
    /// `PublicEvent.tbl` row ID (`+0x00`, `event->vtable + 0x10`)
    /// Wire: 14 bits.
    pub public_event_id: u16,
    /// `1` = start streaming `0x0130` scoreboard updates, `0` = stop (`+0x04`, cached at `event + 0x1d8`)
    pub enable: bool,
}

impl Wire for PublicEventRequestScoreboard {
    const MIN_BITS: usize = 14 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.public_event_id as u64, 14, "PublicEventRequestScoreboard.public_event_id")?;
        w.write_bool(self.enable);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(14)? as u16;
        let f_enable = r.read_bool()?;
        Ok(Self { public_event_id: f_public_event_id, enable: f_enable })
    }
}

impl Message for PublicEventRequestScoreboard {
    const OPCODE: u16 = 0x06FA;
    const NAME: &'static str = "PublicEventRequestScoreboard";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0700 ActivePublicEventState (S2C).
///
/// Spec: `spec/protocol/0x0700-ActivePublicEventState.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `FUN_140496b10 (world dispatcher case 0x1403ec8db)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActivePublicEventState {
    /// `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`)
    /// Wire: 32 bits.
    pub public_event_id: u32,
    /// `1` = insert into `DAT_140c65988 + 0xd0` and fire `PublicEventStart(pe)`; `0` = remove and fire `PublicEventCleared(pe)` (`+0x04`)
    pub active: bool,
}

impl Wire for ActivePublicEventState {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.public_event_id as u64, 32);
        w.write_bool(self.active);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_public_event_id = r.read_bits(32)? as u32;
        let f_active = r.read_bool()?;
        Ok(Self { public_event_id: f_public_event_id, active: f_active })
    }
}

impl Message for ActivePublicEventState {
    const OPCODE: u16 = 0x0700;
    const NAME: &'static str = "ActivePublicEventState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0719 RaidInfoRequest (C2S).
///
/// Spec: `spec/protocol/0x0719-RaidInfoRequest.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_14063d040 (/raidinfo)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RaidInfoRequest {
}

impl Wire for RaidInfoRequest {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for RaidInfoRequest {
    const OPCODE: u16 = 0x0719;
    const NAME: &'static str = "RaidInfoRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x071A RaidInfoResponse (S2C).
///
/// Spec: `spec/protocol/0x071A-RaidInfoResponse.md` (status derived).
///
/// Client functions: read `FUN_14008c010`; handler `FUN_1406042b0 (world dispatcher case 0x1403eee79)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RaidInfoResponse {
    /// active raid lockout entries (`*(+0x08)`, unpacked into `arRaidInfo` for `RaidInfoResponse`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub lockouts: Vec<RaidLockoutEntry>,
}

impl Wire for RaidInfoResponse {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.lockouts.len(), 32, "RaidInfoResponse.count")?;
        for e in self.lockouts.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <RaidLockoutEntry as Wire>::MIN_BITS, "RaidInfoResponse.count")?;
        let mut f_lockouts = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_lockouts.push(RaidLockoutEntry::decode(r)?); }
        Ok(Self { lockouts: f_lockouts })
    }
}

impl Message for RaidInfoResponse {
    const OPCODE: u16 = 0x071A;
    const NAME: &'static str = "RaidInfoResponse";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0737 GenericMapNodeState (S2C).
///
/// Spec: `spec/protocol/0x0737-GenericMapNodeState.md` (status derived).
///
/// Client functions: read `FUN_1400812e0`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ee75a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenericMapNodeState {
    /// `GenericMapNode.tbl` row ID (`+0x00`, passed as format `"R"` to `FUN_1400ea3e0`)
    /// Wire: 14 bits.
    pub node_id: u16,
    /// `1` fires `GenericMapNodeEnabled`, `0` fires `GenericMapNodeDisabled` (`+0x04`)
    pub enabled: bool,
}

impl Wire for GenericMapNodeState {
    const MIN_BITS: usize = 14 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.node_id as u64, 14, "GenericMapNodeState.node_id")?;
        w.write_bool(self.enabled);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_node_id = r.read_bits(14)? as u16;
        let f_enabled = r.read_bool()?;
        Ok(Self { node_id: f_node_id, enabled: f_enabled })
    }
}

impl Message for GenericMapNodeState {
    const OPCODE: u16 = 0x0737;
    const NAME: &'static str = "GenericMapNodeState";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0754 GenericMapNodeSelect (C2S).
///
/// Spec: `spec/protocol/0x0754-GenericMapNodeSelect.md` (status derived).
///
/// Client functions: write `FUN_14007a610`; sender `FUN_14051cec0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenericMapNodeSelect {
    /// `GenericMapNode.tbl` row ID (`+0x00`, `*(control + 0x10)`, nonzero; `maxid = 171`)
    /// Wire: 14 bits.
    pub node_id: u16,
}

impl Wire for GenericMapNodeSelect {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.node_id as u64, 14, "GenericMapNodeSelect.node_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_node_id = r.read_bits(14)? as u16;
        Ok(Self { node_id: f_node_id })
    }
}

impl Message for GenericMapNodeSelect {
    const OPCODE: u16 = 0x0754;
    const NAME: &'static str = "GenericMapNodeSelect";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0758 GenericMapShow (S2C).
///
/// Spec: `spec/protocol/0x0758-GenericMapShow.md` (status derived).
///
/// Client functions: read `FUN_140081340`; handler `FUN_1404315c0 (world dispatcher case 0x1403ee73d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenericMapShow {
    /// `GenericMap.tbl` row ID (`+0x00`, `maxid = 17`, looked up via `FUN_140200660`)
    /// Wire: 14 bits.
    pub generic_map_id: u16,
    /// map node IDs and enabled states (`*(+0x08)`, `15` bits each via `FUN_1400812e0`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub nodes: Vec<GenericMapNodeEntry>,
}

impl Wire for GenericMapShow {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.generic_map_id as u64, 14, "GenericMapShow.generic_map_id")?;
        w.write_count(self.nodes.len(), 32, "GenericMapShow.count")?;
        for e in self.nodes.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_generic_map_id = r.read_bits(14)? as u16;
        let n_count = r.read_count(32, <GenericMapNodeEntry as Wire>::MIN_BITS, "GenericMapShow.count")?;
        let mut f_nodes = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_nodes.push(GenericMapNodeEntry::decode(r)?); }
        Ok(Self { generic_map_id: f_generic_map_id, nodes: f_nodes })
    }
}

impl Message for GenericMapShow {
    const OPCODE: u16 = 0x0758;
    const NAME: &'static str = "GenericMapShow";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0759 StoryPanelDialogHide (S2C).
///
/// Spec: `spec/protocol/0x0759-StoryPanelDialogHide.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `0x1403ee72a (inline in FUN_1403ec6a0 -> FUN_1400ea3e0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoryPanelDialogHide {
}

impl Wire for StoryPanelDialogHide {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for StoryPanelDialogHide {
    const OPCODE: u16 = 0x0759;
    const NAME: &'static str = "StoryPanelDialogHide";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x075F RealmFirstAchievementAnnounce (S2C).
///
/// Spec: `spec/protocol/0x075F-RealmFirstAchievementAnnounce.md` (status derived).
///
/// Client functions: read `FUN_14008c670`; handler `FUN_1403f38b0 (world dispatcher case 0x1403ec781)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmFirstAchievementAnnounce {
    /// `Achievement.tbl` row ID (`+0x00`, resolved via `FUN_140643e20`)
    /// Wire: 15 bits.
    pub achievement_id: u16,
    /// selects localized template `0x8361e` (`0`, player) vs `0x8361f` (`1`, guild) and passed as arg 2 (`"ibSS"`) (`+0x04`)
    pub is_guild: bool,
    /// player or guild name (`+0x08`, `FUN_140336a40`; falls back to `LocalizedText` `0x6c` if empty)
    /// Wire: a wide string.
    pub achiever_name: WString,
}

impl Wire for RealmFirstAchievementAnnounce {
    const MIN_BITS: usize = 15 + 1 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.achievement_id as u64, 15, "RealmFirstAchievementAnnounce.achievement_id")?;
        w.write_bool(self.is_guild);
        w.write_wstring(&self.achiever_name, "RealmFirstAchievementAnnounce.achiever_name")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_achievement_id = r.read_bits(15)? as u16;
        let f_is_guild = r.read_bool()?;
        let f_achiever_name = r.read_wstring("RealmFirstAchievementAnnounce.achiever_name")?;
        Ok(Self { achievement_id: f_achievement_id, is_guild: f_is_guild, achiever_name: f_achiever_name })
    }
}

impl Message for RealmFirstAchievementAnnounce {
    const OPCODE: u16 = 0x075F;
    const NAME: &'static str = "RealmFirstAchievementAnnounce";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0763 RealmMessages (S2C).
///
/// Spec: `spec/protocol/0x0763-RealmMessages.md` (status derived).
///
/// Client functions: read `FUN_1400a2050 (nested FUN_1400ac590)`; handler `FUN_140014f10 (at 0x1400156f4, before the screen's own handler)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RealmMessages {
    /// the messages, each in every language (`*(+0x08)`, stride `0x10`, `FUN_1400ac590`; see [RealmMessageGroup](_STRUCTS.md#realmmessagegroup))
    /// Wire: a 32-bit count (`count`), then the elements.
    pub messages: Vec<RealmMessageGroup>,
}

impl Wire for RealmMessages {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.messages.len(), 32, "RealmMessages.count")?;
        for e in self.messages.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <RealmMessageGroup as Wire>::MIN_BITS, "RealmMessages.count")?;
        let mut f_messages = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_messages.push(RealmMessageGroup::decode(r)?); }
        Ok(Self { messages: f_messages })
    }
}

impl Message for RealmMessages {
    const OPCODE: u16 = 0x0763;
    const NAME: &'static str = "RealmMessages";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0770 RedeemCREDD (C2S).
///
/// Spec: `spec/protocol/0x0770-RedeemCREDD.md` (status derived).
///
/// Client functions: write `FUN_140001ba0`; sender `FUN_140006f80`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RedeemCREDD {
}

impl Wire for RedeemCREDD {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for RedeemCREDD {
    const OPCODE: u16 = 0x0770;
    const NAME: &'static str = "RedeemCREDD";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x077E VisualEffectsEnd (S2C).
///
/// Spec: `spec/protocol/0x077E-VisualEffectsEnd.md` (status derived).
///
/// Client functions: read `FUN_14008eaa0`; handler `FUN_1405781d0 (world dispatcher case 0x1403ee55c)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisualEffectsEnd {
    /// the effects' ids (`*(+0x08)`, `FUN_140337160`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub instance_ids: Vec<u32>,
}

impl Wire for VisualEffectsEnd {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.instance_ids.len(), 32, "VisualEffectsEnd.count")?;
        for e in self.instance_ids.iter() {
            w.write_uint(*e as u64, 32, "VisualEffectsEnd.instance_ids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, 32, "VisualEffectsEnd.count")?;
        let mut f_instance_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_instance_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { instance_ids: f_instance_ids })
    }
}

impl Message for VisualEffectsEnd {
    const OPCODE: u16 = 0x077E;
    const NAME: &'static str = "VisualEffectsEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0784 VisualEffectEnd (S2C).
///
/// Spec: `spec/protocol/0x0784-VisualEffectEnd.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_140578050 (world dispatcher case 0x1403ee535)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisualEffectEnd {
    /// the effect's id (`+0x00`)
    /// Wire: 32 bits.
    pub instance_id: u32,
}

impl Wire for VisualEffectEnd {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.instance_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_instance_id = r.read_bits(32)? as u32;
        Ok(Self { instance_id: f_instance_id })
    }
}

impl Message for VisualEffectEnd {
    const OPCODE: u16 = 0x0784;
    const NAME: &'static str = "VisualEffectEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0785 UnitVisualEffectsEnd (S2C).
///
/// Spec: `spec/protocol/0x0785-UnitVisualEffectsEnd.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_140578350 (world dispatcher case 0x1403ee56b)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitVisualEffectsEnd {
    /// the unit (`+0x00`)
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for UnitVisualEffectsEnd {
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

impl Message for UnitVisualEffectsEnd {
    const OPCODE: u16 = 0x0785;
    const NAME: &'static str = "UnitVisualEffectsEnd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0788 RenameCommunity (C2S).
///
/// Spec: `spec/protocol/0x0788-RenameCommunity.md` (status verified).
///
/// Client functions: write `FUN_1400868d0`; sender `FUN_1404b87b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenameCommunity {
    /// Community `(realm_id, guild_id)` (`+0x00..+0x0F`, `FUN_140085170`: 14-bit `realm_id` from `DAT_140c635f0+0x1680` + 64-bit `guild_id` from the loaded type-7 record; see [GuildIdentity](_STRUCTS.md#guildidentity))
    pub community: GuildIdentity,
    /// Proposed community name (`+0x10`, `FUN_140336040`)
    /// Wire: a wide string.
    pub name: WString,
    /// Nonzero when paying the Service Token cost (`GameFormula.tbl` row `1159` / `0x487` in `FUN_140524340`) instead of Credits (`+0x18`) ``
    pub use_alternate_cost: bool,
}

impl Wire for RenameCommunity {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 8 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.community.encode(w)?;
        w.write_wstring(&self.name, "RenameCommunity.name")?;
        w.write_bool(self.use_alternate_cost);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_community = GuildIdentity::decode(r)?;
        let f_name = r.read_wstring("RenameCommunity.name")?;
        let f_use_alternate_cost = r.read_bool()?;
        Ok(Self { community: f_community, name: f_name, use_alternate_cost: f_use_alternate_cost })
    }
}

impl Message for RenameCommunity {
    const OPCODE: u16 = 0x0788;
    const NAME: &'static str = "RenameCommunity";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0799 PvpLeaderboardRequest (C2S).
///
/// Spec: `spec/protocol/0x0799-PvpLeaderboardRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a2be0`; sender `FUN_1404d3b40 (via FUN_140016010, LeaderboardLib.GetLeaderboard FUN_14076dc20)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpLeaderboardRequest {
    /// `LeaderboardLib.CodeEnumLeaderboardType` (`0` `Arena3v3`, `1..6` `BattlegroundWarrior..Spellslinger`; `+0x00`)
    /// Wire: 4 bits.
    pub leaderboard_type: u8,
}

impl Wire for PvpLeaderboardRequest {
    const MIN_BITS: usize = 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.leaderboard_type as u64, 4, "PvpLeaderboardRequest.leaderboard_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_leaderboard_type = r.read_bits(4)? as u8;
        Ok(Self { leaderboard_type: f_leaderboard_type })
    }
}

impl Message for PvpLeaderboardRequest {
    const OPCODE: u16 = 0x0799;
    const NAME: &'static str = "PvpLeaderboardRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x079A PveLeaderboardRequest (C2S).
///
/// Spec: `spec/protocol/0x079A-PveLeaderboardRequest.md` (status derived).
///
/// Client functions: write `FUN_1400a2ca0`; sender `FUN_1404d3b40 (via FUN_140016010, LeaderboardLib.GetLeaderboard FUN_14076dc20)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PveLeaderboardRequest {
    /// `LeaderboardLib.CodeEnumLeaderboardType` (`7` `PveDungeon`, `8` `PveExpeditionGroup`, `9` `PveExpeditionSolo`; `+0x00`)
    /// Wire: 4 bits.
    pub leaderboard_type: u8,
    /// `MatchingGameMap.tbl` row ID (`+0x04`)
    /// Wire: 32 bits.
    pub matching_map_id: u32,
    /// Prime difficulty tier, or `0` when omitted/all-tiers (`+0x08`)
    /// Wire: 32 bits.
    pub prime_level: u32,
}

impl Wire for PveLeaderboardRequest {
    const MIN_BITS: usize = 4 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.leaderboard_type as u64, 4, "PveLeaderboardRequest.leaderboard_type")?;
        w.put(self.matching_map_id as u64, 32);
        w.put(self.prime_level as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_leaderboard_type = r.read_bits(4)? as u8;
        let f_matching_map_id = r.read_bits(32)? as u32;
        let f_prime_level = r.read_bits(32)? as u32;
        Ok(Self { leaderboard_type: f_leaderboard_type, matching_map_id: f_matching_map_id, prime_level: f_prime_level })
    }
}

impl Message for PveLeaderboardRequest {
    const OPCODE: u16 = 0x079A;
    const NAME: &'static str = "PveLeaderboardRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07A5 PlayerLevelUpBroadcastRequest (C2S).
///
/// Spec: `spec/protocol/0x07A5-PlayerLevelUpBroadcastRequest.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_1403c9df0 (queued by FUN_1403c9e60 from PlayerLevelChange FUN_14045edd0 and GameLib.ReplayLevelUp FUN_140703b30)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerLevelUpBroadcastRequest {
    /// character level being celebrated/replayed (`+0x00`, `<= local_player_level` at `player + 0x38`)
    /// Wire: 32 bits.
    pub level: u32,
}

impl Wire for PlayerLevelUpBroadcastRequest {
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

impl Message for PlayerLevelUpBroadcastRequest {
    const OPCODE: u16 = 0x07A5;
    const NAME: &'static str = "PlayerLevelUpBroadcastRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07C6 ReturnPendingGift (C2S).
///
/// Spec: `spec/protocol/0x07C6-ReturnPendingGift.md` (status derived).
///
/// Client functions: write `FUN_14007ae80`; sender `FUN_140006c50`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReturnPendingGift {
    /// `AccountPendingItemRecord.group_id` (`+0x00`, `FUN_140336040`)
    /// Wire: a wide string.
    pub group_id: WString,
}

impl Wire for ReturnPendingGift {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.group_id, "ReturnPendingGift.group_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_group_id = r.read_wstring("ReturnPendingGift.group_id")?;
        Ok(Self { group_id: f_group_id })
    }
}

impl Message for ReturnPendingGift {
    const OPCODE: u16 = 0x07C6;
    const NAME: &'static str = "ReturnPendingGift";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07C7 RewardRotationGrantRemove (S2C).
///
/// Spec: `spec/protocol/0x07C7-RewardRotationGrantRemove.md` (status derived).
///
/// Client functions: read `FUN_1400a2040`; handler `FUN_140636ac0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardRotationGrantRemove {
    /// (`FUN_1400a1ee0`; `granted_flags` is not read by the handler)
    pub grant: RewardRotationGrant,
}

impl Wire for RewardRotationGrantRemove {
    const MIN_BITS: usize = <RewardRotationGrant as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.grant.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_grant = RewardRotationGrant::decode(r)?;
        Ok(Self { grant: f_grant })
    }
}

impl Message for RewardRotationGrantRemove {
    const OPCODE: u16 = 0x07C7;
    const NAME: &'static str = "RewardRotationGrantRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07C8 RewardRotationGrantsSnapshot (S2C).
///
/// Spec: `spec/protocol/0x07C8-RewardRotationGrantsSnapshot.md` (status derived).
///
/// Client functions: read `FUN_1400a1f80`; handler `FUN_140636840`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardRotationGrantsSnapshot {
    /// (`*(+0x08)`, `FUN_1400a1ee0`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub grants: Vec<RewardRotationGrant>,
}

impl Wire for RewardRotationGrantsSnapshot {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.grants.len(), 32, "RewardRotationGrantsSnapshot.count")?;
        for e in self.grants.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <RewardRotationGrant as Wire>::MIN_BITS, "RewardRotationGrantsSnapshot.count")?;
        let mut f_grants = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_grants.push(RewardRotationGrant::decode(r)?); }
        Ok(Self { grants: f_grants })
    }
}

impl Message for RewardRotationGrantsSnapshot {
    const OPCODE: u16 = 0x07C8;
    const NAME: &'static str = "RewardRotationGrantsSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07C9 RewardRotationGrantUpdate (S2C).
///
/// Spec: `spec/protocol/0x07C9-RewardRotationGrantUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400a2040`; handler `FUN_1406369c0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardRotationGrantUpdate {
    /// (`FUN_1400a1ee0`)
    pub grant: RewardRotationGrant,
}

impl Wire for RewardRotationGrantUpdate {
    const MIN_BITS: usize = <RewardRotationGrant as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.grant.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_grant = RewardRotationGrant::decode(r)?;
        Ok(Self { grant: f_grant })
    }
}

impl Message for RewardRotationGrantUpdate {
    const OPCODE: u16 = 0x07C9;
    const NAME: &'static str = "RewardRotationGrantUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07CA RewardRotationsUpdate (S2C).
///
/// Spec: `spec/protocol/0x07CA-RewardRotationsUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400a1e20`; handler `FUN_140636280`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardRotationsUpdate {
    /// (`*(+0x08)`, `FUN_1400a1d90`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<RewardRotationEntry>,
}

impl Wire for RewardRotationsUpdate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entries.len(), 32, "RewardRotationsUpdate.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <RewardRotationEntry as Wire>::MIN_BITS, "RewardRotationsUpdate.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(RewardRotationEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for RewardRotationsUpdate {
    const OPCODE: u16 = 0x07CA;
    const NAME: &'static str = "RewardRotationsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07CB RewardRotationGrantAdd (S2C).
///
/// Spec: `spec/protocol/0x07CB-RewardRotationGrantAdd.md` (status derived).
///
/// Client functions: read `FUN_1400a2040`; handler `FUN_1406368d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardRotationGrantAdd {
    /// (`FUN_1400a1ee0`)
    pub grant: RewardRotationGrant,
}

impl Wire for RewardRotationGrantAdd {
    const MIN_BITS: usize = <RewardRotationGrant as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.grant.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_grant = RewardRotationGrant::decode(r)?;
        Ok(Self { grant: f_grant })
    }
}

impl Message for RewardRotationGrantAdd {
    const OPCODE: u16 = 0x07CB;
    const NAME: &'static str = "RewardRotationGrantAdd";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x07CC RequestRewardRotationUpdate (C2S).
///
/// Spec: `spec/protocol/0x07CC-RequestRewardRotationUpdate.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_140636ba0 (GameLib.RequestRewardUpdate FUN_1407091e0, GetRewardRotation FUN_140709210, GetRewardRotations FUN_140709370)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestRewardRotationUpdate {
    /// `RewardRotationContent.contentTypeEnum` (`+0x00`, validated `< 7` in `FUN_140636ba0`)
    /// Wire: 32 bits.
    pub content_type: u32,
}

impl Wire for RequestRewardRotationUpdate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.content_type as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_content_type = r.read_bits(32)? as u32;
        Ok(Self { content_type: f_content_type })
    }
}

impl Message for RequestRewardRotationUpdate {
    const OPCODE: u16 = 0x07CC;
    const NAME: &'static str = "RequestRewardRotationUpdate";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07DC RequestItemAuctions (C2S).
///
/// Spec: `spec/protocol/0x07DC-RequestItemAuctions.md` (status derived).
///
/// Client functions: write `FUN_14009a7d0`; sender `FUN_14075fd90 (via RequestItemAuctionsByFamily FUN_140760340, ByCategory FUN_1407603a0, ByType FUN_140760400, ByItems FUN_140760460)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RequestItemAuctions {
    /// `ItemFamily.tbl` ID when called via `RequestItemAuctionsByFamily`, else `0` (`+0x00`)
    /// Wire: 14 bits.
    pub family_id: u16,
    /// `ItemCategory.tbl` ID when called via `RequestItemAuctionsByCategory`, else `0` (`+0x04`)
    /// Wire: 14 bits.
    pub category_id: u16,
    /// `ItemType.tbl` ID when called via `RequestItemAuctionsByType`, else `0` (`+0x08`)
    /// Wire: 14 bits.
    pub type_id: u16,
    /// raw `item_id_count * 4` byte array of `Item2.tbl` IDs (`*(+0x10)`, `FUN_1403360d0`)
    /// Wire: a 32-bit count (`item_id_count`), then the elements.
    pub item_ids: Vec<u32>,
    /// typed search filter predicates (`*(+0x20)`, `FUN_14009a620`)
    /// Wire: a 32-bit count (`filter_count`), then the elements.
    pub filters: Vec<AuctionSearchFilter>,
    /// search option bitmask (`+0x28`): bit `0` (`0x01`) = `bReverseSort` (Lua arg 4); bit `1` (`0x02`) = optional Lua bool arg 6; bit `2` (`0x04`) = optional Lua bool arg 7
    /// Wire: 32 bits.
    pub search_flags: u32,
    /// `MarketplaceLib.AuctionSort` (`+0x2c`, Lua arg 3: `0` `MinBid`, `1` `Buyout`, `2` `TimeLeft`, `3` `Property`)
    /// Wire: 3 bits.
    pub sort_type: u8,
    /// unit/item stat property ID (`+0x30`, `0..0xC4`, written via 8-bit `FUN_1400a7480`; required when `sort_type == 3`, else `0`)
    /// Wire: 8 bits.
    pub sort_property: u8,
    /// 0-based result page index (`+0x34`, Lua arg 2 `nPage`)
    /// Wire: 32 bits.
    pub page: u32,
}

impl Wire for RequestItemAuctions {
    const MIN_BITS: usize = 14 + 14 + 14 + 32 + 32 + 32 + 3 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.family_id as u64, 14, "RequestItemAuctions.family_id")?;
        w.write_uint(self.category_id as u64, 14, "RequestItemAuctions.category_id")?;
        w.write_uint(self.type_id as u64, 14, "RequestItemAuctions.type_id")?;
        w.write_count(self.item_ids.len(), 32, "RequestItemAuctions.item_id_count")?;
        for e in self.item_ids.iter() {
            w.write_uint(*e as u64, 32, "RequestItemAuctions.item_ids")?;
        }
        w.write_count(self.filters.len(), 32, "RequestItemAuctions.filter_count")?;
        for e in self.filters.iter() {
            (*e).encode(w)?;
        }
        w.put(self.search_flags as u64, 32);
        w.write_uint(self.sort_type as u64, 3, "RequestItemAuctions.sort_type")?;
        w.put(self.sort_property as u64, 8);
        w.put(self.page as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_family_id = r.read_bits(14)? as u16;
        let f_category_id = r.read_bits(14)? as u16;
        let f_type_id = r.read_bits(14)? as u16;
        let n_item_id_count = r.read_count(32, 32, "RequestItemAuctions.item_id_count")?;
        let mut f_item_ids = Vec::with_capacity(n_item_id_count);
        for _ in 0..n_item_id_count { f_item_ids.push(r.read_bits(32)? as u32); }
        let n_filter_count = r.read_count(32, <AuctionSearchFilter as Wire>::MIN_BITS, "RequestItemAuctions.filter_count")?;
        let mut f_filters = Vec::with_capacity(n_filter_count);
        for _ in 0..n_filter_count { f_filters.push(AuctionSearchFilter::decode(r)?); }
        let f_search_flags = r.read_bits(32)? as u32;
        let f_sort_type = r.read_bits(3)? as u8;
        let f_sort_property = r.read_bits(8)? as u8;
        let f_page = r.read_bits(32)? as u32;
        Ok(Self { family_id: f_family_id, category_id: f_category_id, type_id: f_type_id, item_ids: f_item_ids, filters: f_filters, search_flags: f_search_flags, sort_type: f_sort_type, sort_property: f_sort_property, page: f_page })
    }
}

impl Message for RequestItemAuctions {
    const OPCODE: u16 = 0x07DC;
    const NAME: &'static str = "RequestItemAuctions";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x07E5 DestinationArrowUpdate (S2C).
///
/// Spec: `spec/protocol/0x07E5-DestinationArrowUpdate.md` (status derived).
///
/// Client functions: read `FUN_14008f650`; handler `0x1403ee7a5 -> FUN_1403aa3a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DestinationArrowUpdate {
    /// target world X coordinate (`+0x00`, unpacked into `world + 0x7f00`)
    /// Wire: 32 bits.
    pub pos_x: f32,
    /// target world Y coordinate (`+0x04`, unpacked into `world + 0x7f04`)
    /// Wire: 32 bits.
    pub pos_y: f32,
    /// target world Z coordinate (`+0x08`, unpacked into `world + 0x7f08`)
    /// Wire: 32 bits.
    pub pos_z: f32,
    /// float parameter stored at `world + 0x7f10` and tested by `FUN_1404860d0` to select `Explorer_Arrow_01_BLU.m3` (`0`) vs `Destination_Arrow_01_BLU.m3` (`!= 0`) (`+0x0c`)
    /// Wire: 32 bits.
    pub distance_param: f32,
}

impl Wire for DestinationArrowUpdate {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_f32(self.pos_z);
        w.write_f32(self.distance_param);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pos_x = r.read_f32()?;
        let f_pos_y = r.read_f32()?;
        let f_pos_z = r.read_f32()?;
        let f_distance_param = r.read_f32()?;
        Ok(Self { pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, distance_param: f_distance_param })
    }
}

impl Message for DestinationArrowUpdate {
    const OPCODE: u16 = 0x07E5;
    const NAME: &'static str = "DestinationArrowUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0805 SpellInteractionResult (C2S).
///
/// Spec: `spec/protocol/0x0805-SpellInteractionResult.md` (status verified).
///
/// Client functions: write `FUN_1400943d0`; sender `FUN_1405465a0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellInteractionResult {
    /// Server-assigned cast ID (`*(uint32_t *)(cast + 0x5c)`), bound from S2C [0x07FD](0x07FD-SpellStartOwn.md) or [0x07FF](0x07FF-SpellStart.md) `casting_id` (not the client's `client_cast_id` at `cast + 0x60`)
    /// Wire: 32 bits.
    pub casting_id: u32,
    /// Unsigned 3-bit CSI callback state (`+0x04`): `3` started (non-terminal), `1` succeeded (terminal), `0` failed/aborted after start or destructor cleanup (terminal), `2` cancelled/aborted before start (terminal); `4..7` never sent
    /// Wire: 3 bits.
    pub interaction_result: u8,
    /// `(Spell4Base.ID + 1) mod 2^32` (`+0x08`), computed in `FUN_1405465a0` (`0x1405465cf..0x1405465db`) as `*(uint32_t *)(*(cast + 0x138)->+0x70 + 0x04) + 1`, where `descriptor + 0x04` is the raw `Spell4Base.ID` (`Spell4.spell4BaseIdBaseSpell`, i.e. the unincremented `spell4_base_id` key of [0x01A0 AbilityBook](0x01A0-AbilityBook.md))
    /// Wire: 32 bits.
    pub spell4_base_id_plus_one: u32,
}

impl Wire for SpellInteractionResult {
    const MIN_BITS: usize = 32 + 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.casting_id as u64, 32);
        w.write_uint(self.interaction_result as u64, 3, "SpellInteractionResult.interaction_result")?;
        w.put(self.spell4_base_id_plus_one as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_casting_id = r.read_bits(32)? as u32;
        let f_interaction_result = r.read_bits(3)? as u8;
        let f_spell4_base_id_plus_one = r.read_bits(32)? as u32;
        Ok(Self { casting_id: f_casting_id, interaction_result: f_interaction_result, spell4_base_id_plus_one: f_spell4_base_id_plus_one })
    }
}

impl Message for SpellInteractionResult {
    const OPCODE: u16 = 0x0805;
    const NAME: &'static str = "SpellInteractionResult";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x081A SplineCreate (S2C).
///
/// Spec: `spec/protocol/0x081A-SplineCreate.md` (status derived).
///
/// Client functions: read `FUN_1400afce0 (nested FUN_1400afa80, FUN_1400a8a30, FUN_14008f650)`; handler `FUN_140633d80 (world dispatcher case 0x1403f0e16)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineCreate {
    /// dynamic spline ID (`+0x00`; must satisfy `spline_id >= *(u32 *)(world + 0x7ab0)`, where `world + 0x7ab0` is initialized in `FUN_140633380` to `1 + max(Spline2.ID)` loaded for the active world — global Build 16042 `max(Spline2.ID)` across `13,304` rows is `22927`, so `>= 22928` is safe in every world — else rejected with `0x80004005`; an already-existing dynamic ID returns `0` without overwriting) ``
    /// Wire: 32 bits.
    pub spline_id: u32,
    /// `World.tbl` ID (`+0x04` -> `spline + 0x08` via `FUN_1407a2bb0`) ``
    /// Wire: 15 bits.
    pub world_id: u16,
    /// 2-bit curve type (`+0x08` -> `spline + 0x0c` via `FUN_1407a2bb0`; `Spline2.tbl` uses `{0, 1}`) ``
    /// Wire: 2 bits.
    pub spline_type: u8,
    /// ordered control points (`*(+0x10)`, stride `0x28`, `320` bits each via `FUN_1400afa80` / `FUN_1400af9b0`; see [SplineNodeInfo](_STRUCTS.md#splinenodeinfo))
    /// Wire: a 32-bit count (`node_count`), then the elements.
    pub nodes: Vec<SplineNodeInfo>,
}

impl Wire for SplineCreate {
    const MIN_BITS: usize = 32 + 15 + 2 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.spline_id as u64, 32);
        w.write_uint(self.world_id as u64, 15, "SplineCreate.world_id")?;
        w.write_uint(self.spline_type as u64, 2, "SplineCreate.spline_type")?;
        w.write_count(self.nodes.len(), 32, "SplineCreate.node_count")?;
        for e in self.nodes.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spline_id = r.read_bits(32)? as u32;
        let f_world_id = r.read_bits(15)? as u16;
        let f_spline_type = r.read_bits(2)? as u8;
        let n_node_count = r.read_count(32, <SplineNodeInfo as Wire>::MIN_BITS, "SplineCreate.node_count")?;
        let mut f_nodes = Vec::with_capacity(n_node_count);
        for _ in 0..n_node_count { f_nodes.push(SplineNodeInfo::decode(r)?); }
        Ok(Self { spline_id: f_spline_id, world_id: f_world_id, spline_type: f_spline_type, nodes: f_nodes })
    }
}

impl Message for SplineCreate {
    const OPCODE: u16 = 0x081A;
    const NAME: &'static str = "SplineCreate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x081B SplineCloneOffset (S2C).
///
/// Spec: `spec/protocol/0x081B-SplineCloneOffset.md` (status derived).
///
/// Client functions: read `FUN_1400affc0 (nested FUN_1400a8a30)`; handler `FUN_140633fe0 (world dispatcher case 0x1403f0e28)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineCloneOffset {
    /// existing static (`< *(u32 *)(world + 0x7ab0)`) or dynamic (`>= *(u32 *)(world + 0x7ab0)`) spline ID to copy (`+0x00`; unknown ID returns `0x80004005`)
    /// Wire: 32 bits.
    pub source_spline_id: u32,
    /// dynamic spline ID to register (`+0x04`; `< *(u32 *)(world + 0x7ab0)` returns `0x80004005`; already-existing dynamic ID returns `0` without overwriting)
    /// Wire: 32 bits.
    pub new_spline_id: u32,
    /// world translation (`+0x08..+0x13`, `FUN_1400a8a30`): `offset.x` (`+0x08`) and `offset.z` (`+0x10`) are added to each node's `x` and `z`; `offset.y` (`+0x0c`) is unread
    pub offset: Vector3,
    /// raw block of `node_count * 4` bytes (`FUN_140337160` / `FUN_1403360d0`, `+0x18`): replacement world height `Y` for cloned node `0..node_count - 1`
    /// Wire: a 32-bit count (`node_count`), then the elements.
    pub node_heights: Vec<f32>,
}

impl Wire for SplineCloneOffset {
    const MIN_BITS: usize = 32 + 32 + <Vector3 as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.source_spline_id as u64, 32);
        w.put(self.new_spline_id as u64, 32);
        self.offset.encode(w)?;
        w.write_count(self.node_heights.len(), 32, "SplineCloneOffset.node_count")?;
        for e in self.node_heights.iter() {
            w.write_f32(*e);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_source_spline_id = r.read_bits(32)? as u32;
        let f_new_spline_id = r.read_bits(32)? as u32;
        let f_offset = Vector3::decode(r)?;
        let n_node_count = r.read_count(32, 32, "SplineCloneOffset.node_count")?;
        let mut f_node_heights = Vec::with_capacity(n_node_count);
        for _ in 0..n_node_count { f_node_heights.push(r.read_f32()?); }
        Ok(Self { source_spline_id: f_source_spline_id, new_spline_id: f_new_spline_id, offset: f_offset, node_heights: f_node_heights })
    }
}

impl Message for SplineCloneOffset {
    const OPCODE: u16 = 0x081B;
    const NAME: &'static str = "SplineCloneOffset";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x081C SplineDestroy (S2C).
///
/// Spec: `spec/protocol/0x081C-SplineDestroy.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1406342a0 (world dispatcher case 0x1403f0e3a)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineDestroy {
    /// dynamic spline ID to remove (`+0x00`; `< *(u32 *)(world + 0x7ab0)` or not found in `world + 0x7ac0` returns `0x80004005`)
    /// Wire: 32 bits.
    pub spline_id: u32,
}

impl Wire for SplineDestroy {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.spline_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spline_id = r.read_bits(32)? as u32;
        Ok(Self { spline_id: f_spline_id })
    }
}

impl Message for SplineDestroy {
    const OPCODE: u16 = 0x081C;
    const NAME: &'static str = "SplineDestroy";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x081D SplineKeepAliveQuery (C2S).
///
/// Spec: `spec/protocol/0x081D-SplineKeepAliveQuery.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_140634390 (periodic 600,000 ms timer at world + 0x7ad8; initialized in FUN_140633380)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineKeepAliveQuery {
    /// dynamic spline ID whose age `(FUN_14018cdf0() - entry->created_tick_ms) > 899,999` ms (`+0x00`)
    /// Wire: 32 bits.
    pub spline_id: u32,
}

impl Wire for SplineKeepAliveQuery {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.spline_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_spline_id = r.read_bits(32)? as u32;
        Ok(Self { spline_id: f_spline_id })
    }
}

impl Message for SplineKeepAliveQuery {
    const OPCODE: u16 = 0x081D;
    const NAME: &'static str = "SplineKeepAliveQuery";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0823 SteamAuthSessionTicket (C2S).
///
/// Spec: `spec/protocol/0x0823-SteamAuthSessionTicket.md` (status derived).
///
/// Client functions: write `FUN_1400a1c20`; sender `FUN_140055a40 (via FUN_1400161d0 selector 19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SteamAuthSessionTicket {
    /// Steam AppID (`+0x00`, returned by `SteamUtils()->GetAppID()`)
    /// Wire: 32 bits.
    pub app_id: u32,
    /// raw byte array (`+0x08`, `FUN_1403360d0`): uppercase hex encoding (`"%02X"`) of the raw Steam session ticket plus NUL
    /// Wire: a 32-bit count (`length`), then the elements.
    pub ticket_hex: Vec<u8>,
}

impl Wire for SteamAuthSessionTicket {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.app_id as u64, 32);
        w.write_count(self.ticket_hex.len(), 32, "SteamAuthSessionTicket.length")?;
        for e in self.ticket_hex.iter() {
            w.write_uint(*e as u64, 8, "SteamAuthSessionTicket.ticket_hex")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_app_id = r.read_bits(32)? as u32;
        let n_length = r.read_count(32, 8, "SteamAuthSessionTicket.length")?;
        let mut f_ticket_hex = Vec::with_capacity(n_length);
        for _ in 0..n_length { f_ticket_hex.push(r.read_bits(8)? as u8); }
        Ok(Self { app_id: f_app_id, ticket_hex: f_ticket_hex })
    }
}

impl Message for SteamAuthSessionTicket {
    const OPCODE: u16 = 0x0823;
    const NAME: &'static str = "SteamAuthSessionTicket";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0825 StorefrontCompleteOrderVirtualCurrencyPackage (C2S).
///
/// Spec: `spec/protocol/0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md` (status derived).
///
/// Client functions: write `FUN_1400a1a80`; sender `FUN_140450970`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorefrontCompleteOrderVirtualCurrencyPackage {
    /// client active timezone bias in minutes (`+0x00`, `FUN_1400a72a0`, computed from `GetTimeZoneInformation`)
    /// Wire: 32 bits.
    pub active_tz_offset_minutes: i32,
    /// client standard-time bias in minutes (`+0x04`, `FUN_1400a72a0`)
    /// Wire: 32 bits.
    pub standard_tz_offset_minutes: i32,
    /// client daylight-time bias in minutes (`+0x08`, `FUN_1400a72a0`)
    /// Wire: 32 bits.
    pub daylight_tz_offset_minutes: i32,
    /// cached `order_token` from `mgr+0x1c8` set by [0x0991](0x0991-StorePurchaseVirtualCurrencyPackageResult.md) (`+0x10`, `FUN_140336040`)
    /// Wire: a wide string.
    pub order_token: WString,
    /// client locale tag (`+0x18`, `FUN_140336040`, from `*(wchar_t**)(DAT_140c7aac0 + 0x18)` e.g. `L"en-US"`)
    /// Wire: a wide string.
    pub locale_tag: WString,
}

impl Wire for StorefrontCompleteOrderVirtualCurrencyPackage {
    const MIN_BITS: usize = 32 + 32 + 32 + 8 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_int(self.active_tz_offset_minutes as i64, 32, "StorefrontCompleteOrderVirtualCurrencyPackage.active_tz_offset_minutes")?;
        w.write_int(self.standard_tz_offset_minutes as i64, 32, "StorefrontCompleteOrderVirtualCurrencyPackage.standard_tz_offset_minutes")?;
        w.write_int(self.daylight_tz_offset_minutes as i64, 32, "StorefrontCompleteOrderVirtualCurrencyPackage.daylight_tz_offset_minutes")?;
        w.write_wstring(&self.order_token, "StorefrontCompleteOrderVirtualCurrencyPackage.order_token")?;
        w.write_wstring(&self.locale_tag, "StorefrontCompleteOrderVirtualCurrencyPackage.locale_tag")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_active_tz_offset_minutes = r.read_int(32)? as i32;
        let f_standard_tz_offset_minutes = r.read_int(32)? as i32;
        let f_daylight_tz_offset_minutes = r.read_int(32)? as i32;
        let f_order_token = r.read_wstring("StorefrontCompleteOrderVirtualCurrencyPackage.order_token")?;
        let f_locale_tag = r.read_wstring("StorefrontCompleteOrderVirtualCurrencyPackage.locale_tag")?;
        Ok(Self { active_tz_offset_minutes: f_active_tz_offset_minutes, standard_tz_offset_minutes: f_standard_tz_offset_minutes, daylight_tz_offset_minutes: f_daylight_tz_offset_minutes, order_token: f_order_token, locale_tag: f_locale_tag })
    }
}

impl Message for StorefrontCompleteOrderVirtualCurrencyPackage {
    const OPCODE: u16 = 0x0825;
    const NAME: &'static str = "StorefrontCompleteOrderVirtualCurrencyPackage";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x082C StorefrontPurchaseVirtualCurrencyPackage (C2S).
///
/// Spec: `spec/protocol/0x082C-StorefrontPurchaseVirtualCurrencyPackage.md` (status derived).
///
/// Client functions: write `FUN_1400a1840`; sender `FUN_1404508e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorefrontPurchaseVirtualCurrencyPackage {
    /// `StoreVirtualCurrencyPackage.package_id` (`+0x00`)
    /// Wire: 32 bits.
    pub package_id: u32,
    /// `StorefrontLib.CodeEnumRealCurrency` (`+0x04`, from `mgr+0x30`: `0` = `USD`, `1` = `GBP`, `2` = `EUR`)
    /// Wire: 3 bits.
    pub real_currency: u8,
    /// client's expected `StoreVirtualCurrencyPackage.real_price` (`+0x08`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub real_price: f32,
    /// client locale tag (`+0x10`, `FUN_140336040`, from `*(wchar_t**)(DAT_140c7aac0 + 0x18)` e.g. `L"en-US"`)
    /// Wire: a wide string.
    pub locale_tag: WString,
    /// active character ID (`+0x18`, `FUN_1400a7160`; `0` in pregame)
    /// Wire: 64 bits.
    pub character_id: u64,
    /// payment method selector (`+0x20`, `FUN_1400a7110`; `1` default in `FUN_1404f1470`)
    /// Wire: 32 bits.
    pub payment_type: u32,
}

impl Wire for StorefrontPurchaseVirtualCurrencyPackage {
    const MIN_BITS: usize = 32 + 3 + 32 + 8 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.package_id as u64, 32);
        w.write_uint(self.real_currency as u64, 3, "StorefrontPurchaseVirtualCurrencyPackage.real_currency")?;
        w.write_f32(self.real_price);
        w.write_wstring(&self.locale_tag, "StorefrontPurchaseVirtualCurrencyPackage.locale_tag")?;
        w.put(self.character_id, 64);
        w.put(self.payment_type as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_package_id = r.read_bits(32)? as u32;
        let f_real_currency = r.read_bits(3)? as u8;
        let f_real_price = r.read_f32()?;
        let f_locale_tag = r.read_wstring("StorefrontPurchaseVirtualCurrencyPackage.locale_tag")?;
        let f_character_id = r.read_bits(64)?;
        let f_payment_type = r.read_bits(32)? as u32;
        Ok(Self { package_id: f_package_id, real_currency: f_real_currency, real_price: f_real_price, locale_tag: f_locale_tag, character_id: f_character_id, payment_type: f_payment_type })
    }
}

impl Message for StorefrontPurchaseVirtualCurrencyPackage {
    const OPCODE: u16 = 0x082C;
    const NAME: &'static str = "StorefrontPurchaseVirtualCurrencyPackage";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x082F SummonVanityPet (C2S).
///
/// Spec: `spec/protocol/0x082F-SummonVanityPet.md` (status derived).
///
/// Client functions: write `FUN_140085420`; sender `FUN_140705f90 (GameLib.SummonVanityPet)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SummonVanityPet {
    /// 18-bit `Spell4Base.tbl` ID of the vanity pet (`+0x00`, Lua `nId`; tier-1 `Spell4` resolved via `FUN_1407a1440` and verified known in `world + 0xaa8` via `FUN_1403bacc0`)
    /// Wire: 18 bits.
    pub pet_spell4_base_id: u32,
}

impl Wire for SummonVanityPet {
    const MIN_BITS: usize = 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.pet_spell4_base_id as u64, 18, "SummonVanityPet.pet_spell4_base_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pet_spell4_base_id = r.read_bits(18)? as u32;
        Ok(Self { pet_spell4_base_id: f_pet_spell4_base_id })
    }
}

impl Message for SummonVanityPet {
    const OPCODE: u16 = 0x082F;
    const NAME: &'static str = "SummonVanityPet";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0833 SubmitSuggestion (C2S).
///
/// Spec: `spec/protocol/0x0833-SubmitSuggestion.md` (status derived).
///
/// Client functions: write `FUN_14007ae80`; sender `FUN_14063b9f0 (/suggest)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubmitSuggestion {
    /// UTF-16 feedback text (`*(param_1 + 8)`, `FUN_140336040`)
    /// Wire: a wide string.
    pub suggestion: WString,
}

impl Wire for SubmitSuggestion {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.suggestion, "SubmitSuggestion.suggestion")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_suggestion = r.read_wstring("SubmitSuggestion.suggestion")?;
        Ok(Self { suggestion: f_suggestion })
    }
}

impl Message for SubmitSuggestion {
    const OPCODE: u16 = 0x0833;
    const NAME: &'static str = "SubmitSuggestion";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x083C WorldSessionResetTrigger (S2C).
///
/// Spec: `spec/protocol/0x083C-WorldSessionResetTrigger.md` (status derived).
///
/// Client functions: read `FUN_14007d8e0`; handler `FUN_14043e580 (world dispatcher case 0x1403efdc0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldSessionResetTrigger {
}

impl Wire for WorldSessionResetTrigger {
    const MIN_BITS: usize = 0;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        let _ = w;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let _ = r;
        Ok(Self {  })
    }
}

impl Message for WorldSessionResetTrigger {
    const OPCODE: u16 = 0x083C;
    const NAME: &'static str = "WorldSessionResetTrigger";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0848 MapTrackedUnitDisable (S2C).
///
/// Spec: `spec/protocol/0x0848-MapTrackedUnitDisable.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1403f4200 (world dispatcher case 0x1403f0bb9)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapTrackedUnitDisable {
    /// world unit ID to stop tracking (`+0x00`, erased from `world + 0x7f30` and passed to `MapTrackedUnitDisable`)
    /// Wire: 32 bits.
    pub unit_id: u32,
}

impl Wire for MapTrackedUnitDisable {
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

impl Message for MapTrackedUnitDisable {
    const OPCODE: u16 = 0x0848;
    const NAME: &'static str = "MapTrackedUnitDisable";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0849 MapTrackedUnitUpdate (S2C).
///
/// Spec: `spec/protocol/0x0849-MapTrackedUnitUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400a6c10`; handler `FUN_1403f4170 (world dispatcher case 0x1403f0ba7)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapTrackedUnitUpdate {
    /// tracked world unit ID (`+0x00`, key in `world + 0x7f30`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// world X coordinate (`+0x04`, `FUN_14006c1c0`)
    /// Wire: 32 bits.
    pub pos_x: f32,
    /// world Y coordinate (`+0x08`, `FUN_14006c1c0`)
    /// Wire: 32 bits.
    pub pos_y: f32,
    /// world Z coordinate (`+0x0c`, `FUN_14006c1c0`)
    /// Wire: 32 bits.
    pub pos_z: f32,
    /// `TrackingSlot.tbl` row ID (`+0x10`, `maxid = 12`; supplies `label` and `iconPath` in `FUN_140511c80`)
    /// Wire: 15 bits.
    pub tracking_slot_id: u16,
}

impl Wire for MapTrackedUnitUpdate {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_f32(self.pos_x);
        w.write_f32(self.pos_y);
        w.write_f32(self.pos_z);
        w.write_uint(self.tracking_slot_id as u64, 15, "MapTrackedUnitUpdate.tracking_slot_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_pos_x = r.read_f32()?;
        let f_pos_y = r.read_f32()?;
        let f_pos_z = r.read_f32()?;
        let f_tracking_slot_id = r.read_bits(15)? as u16;
        Ok(Self { unit_id: f_unit_id, pos_x: f_pos_x, pos_y: f_pos_y, pos_z: f_pos_z, tracking_slot_id: f_tracking_slot_id })
    }
}

impl Message for MapTrackedUnitUpdate {
    const OPCODE: u16 = 0x0849;
    const NAME: &'static str = "MapTrackedUnitUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0881 UnitTetherAnchor (S2C).
///
/// Spec: `spec/protocol/0x0881-UnitTetherAnchor.md` (status derived).
///
/// Client functions: read `0x14007ab50`; handler `world dispatcher case 0x1403ed870`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitTetherAnchor {
    /// world `unit_id` of the tether anchor (`+0x00`), stored at `*(u32 *)(*(u64 *)(world + 0x6490) + 0x50c)`; `0` clears the anchor
    /// Wire: 32 bits.
    pub anchor_unit_id: u32,
}

impl Wire for UnitTetherAnchor {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.anchor_unit_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_anchor_unit_id = r.read_bits(32)? as u32;
        Ok(Self { anchor_unit_id: f_anchor_unit_id })
    }
}

impl Message for UnitTetherAnchor {
    const OPCODE: u16 = 0x0881;
    const NAME: &'static str = "UnitTetherAnchor";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0885 PlayerModifierRemove (S2C).
///
/// Spec: `spec/protocol/0x0885-PlayerModifierRemove.md` (status derived).
///
/// Client functions: read `FUN_14007ad00`; handler `FUN_1403cb770 (world dispatcher case 0x1403ee6bd)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerModifierRemove {
    /// target unit ID (`+0x00`; applied only when `unit == *(world + 0x78)`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 14-bit table key removed from `world+0x1bb0` via `FUN_1405da6d0` (`+0x04`)
    /// Wire: 14 bits.
    pub key_id: u16,
}

impl Wire for PlayerModifierRemove {
    const MIN_BITS: usize = 32 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.key_id as u64, 14, "PlayerModifierRemove.key_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_key_id = r.read_bits(14)? as u16;
        Ok(Self { unit_id: f_unit_id, key_id: f_key_id })
    }
}

impl Message for PlayerModifierRemove {
    const OPCODE: u16 = 0x0885;
    const NAME: &'static str = "PlayerModifierRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x088A UnitMiniMapMarkerChanged (S2C).
///
/// Spec: `spec/protocol/0x088A-UnitMiniMapMarkerChanged.md` (status verified).
///
/// Client functions: read `FUN_14007ad00`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitMiniMapMarkerChanged {
    /// ID of an existing world unit (`+0x00`, resolved via `FUN_1403d90d0`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// Explicit `MiniMapMarker.tbl` row ID; `0` clears the override (`+0x04` -> `unit+0x360C`) ``
    /// Wire: 14 bits.
    pub minimap_marker_id: u16,
}

impl Wire for UnitMiniMapMarkerChanged {
    const MIN_BITS: usize = 32 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.minimap_marker_id as u64, 14, "UnitMiniMapMarkerChanged.minimap_marker_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_minimap_marker_id = r.read_bits(14)? as u16;
        Ok(Self { unit_id: f_unit_id, minimap_marker_id: f_minimap_marker_id })
    }
}

impl Message for UnitMiniMapMarkerChanged {
    const OPCODE: u16 = 0x088A;
    const NAME: &'static str = "UnitMiniMapMarkerChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x089F LootItemLootable (S2C).
///
/// Spec: `spec/protocol/0x089F-LootItemLootable.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_1403db4a0 (world dispatcher case 0x1403ef6cc)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootItemLootable {
    /// loot drop ID in `*(world + 0x7d90) + 0x28` (`+0x00`)
    /// Wire: 32 bits.
    pub loot_id: u32,
}

impl Wire for LootItemLootable {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.loot_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_loot_id = r.read_bits(32)? as u32;
        Ok(Self { loot_id: f_loot_id })
    }
}

impl Message for LootItemLootable {
    const OPCODE: u16 = 0x089F;
    const NAME: &'static str = "LootItemLootable";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08AC UnitVisibility (S2C).
///
/// Spec: `spec/protocol/0x08AC-UnitVisibility.md` (status derived).
///
/// Client functions: read `FUN_14007c340`; handler `world dispatcher case 0x1403edece`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitVisibility {
    /// target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// stored at `*(u32 *)(unit + 0x214)` (`+0x04`): `1` = hidden (`opacity = 0.0f` in `FUN_140459330`); `0` = normal visibility
    pub hidden: bool,
}

impl Wire for UnitVisibility {
    const MIN_BITS: usize = 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_bool(self.hidden);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_hidden = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, hidden: f_hidden })
    }
}

impl Message for UnitVisibility {
    const OPCODE: u16 = 0x08AC;
    const NAME: &'static str = "UnitVisibility";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08BB PublicEventUnitSnapshot (S2C).
///
/// Spec: `spec/protocol/0x08BB-PublicEventUnitSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14007bfb0`; handler `0x1403edc6b (inline in FUN_1403ec6a0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventUnitSnapshot {
    /// target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// event (`ref_type == 0` -> `FUN_14047e7e0`) and objective (`ref_type == 2` -> `FUN_14047e920`) bindings (`*(+0x08)`, `35` bits each)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub refs: Vec<PublicEventUnitRef>,
}

impl Wire for PublicEventUnitSnapshot {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_count(self.refs.len(), 32, "PublicEventUnitSnapshot.count")?;
        for e in self.refs.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let n_count = r.read_count(32, <PublicEventUnitRef as Wire>::MIN_BITS, "PublicEventUnitSnapshot.count")?;
        let mut f_refs = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_refs.push(PublicEventUnitRef::decode(r)?); }
        Ok(Self { unit_id: f_unit_id, refs: f_refs })
    }
}

impl Message for PublicEventUnitSnapshot {
    const OPCODE: u16 = 0x08BB;
    const NAME: &'static str = "PublicEventUnitSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08BC PublicEventUnitDelta (S2C).
///
/// Spec: `spec/protocol/0x08BC-PublicEventUnitDelta.md` (status derived).
///
/// Client functions: read `FUN_14007bf40`; handler `0x1403edd03 (inline in FUN_1403ec6a0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventUnitDelta {
    /// target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// `PublicEvent.tbl` ID (`op = 0, 1`) or `PublicEventObjective.tbl` ID (`op = 2, 3`) (`+0x04`)
    /// Wire: 32 bits.
    pub target_id: u32,
    /// `0` = add `PublicEvent` (`FUN_14047e7e0`), `1` = remove `PublicEvent` (`FUN_14047e880`), `2` = add `PublicEventObjective` (`FUN_14047e920`), `3` = remove `PublicEventObjective` (`FUN_14047e9c0`) (`+0x08`)
    /// Wire: 3 bits.
    pub op: u8,
}

impl Wire for PublicEventUnitDelta {
    const MIN_BITS: usize = 32 + 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.target_id as u64, 32);
        w.write_uint(self.op as u64, 3, "PublicEventUnitDelta.op")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_target_id = r.read_bits(32)? as u32;
        let f_op = r.read_bits(3)? as u8;
        Ok(Self { unit_id: f_unit_id, target_id: f_target_id, op: f_op })
    }
}

impl Message for PublicEventUnitDelta {
    const OPCODE: u16 = 0x08BC;
    const NAME: &'static str = "PublicEventUnitDelta";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08BD UnitPvpFlagsUpdate (S2C).
///
/// Spec: `spec/protocol/0x08BD-UnitPvpFlagsUpdate.md` (status derived).
///
/// Client functions: read `FUN_140098160`; handler `FUN_1403ddc60 (world dispatcher case 0x1403ed314)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitPvpFlagsUpdate {
    /// world unit ID (`+0x00`, resolved via `FUN_1403d90d0`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// unit PvP bitmask (`+0x04`, `FUN_14006be30`, stored at `unit + 0x15a8`: bit `0` = `bIsFlagged`, bit `1` = `bIsForced` in `GameLib.GetPvpFlagInfo` `FUN_140700cc0`)
    /// Wire: 3 bits.
    pub pvp_flags: u8,
}

impl Wire for UnitPvpFlagsUpdate {
    const MIN_BITS: usize = 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.pvp_flags as u64, 3, "UnitPvpFlagsUpdate.pvp_flags")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_pvp_flags = r.read_bits(3)? as u8;
        Ok(Self { unit_id: f_unit_id, pvp_flags: f_pvp_flags })
    }
}

impl Message for UnitPvpFlagsUpdate {
    const OPCODE: u16 = 0x08BD;
    const NAME: &'static str = "UnitPvpFlagsUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08CF UnitLinkTargetUpdate (S2C).
///
/// Spec: `spec/protocol/0x08CF-UnitLinkTargetUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007ea30`; handler `FUN_1403dc1e0 (world dispatcher case 0x1403edbf0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitLinkTargetUpdate {
    /// subject unit ID (`+0x00`, resolved via `FUN_1403d90d0`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// linked target unit ID (`+0x04`, `0` to unlink)
    /// Wire: 32 bits.
    pub target_unit_id: u32,
    /// 1-bit mode flag passed to `FUN_14047fc40` (`+0x08`)
    pub flag: bool,
}

impl Wire for UnitLinkTargetUpdate {
    const MIN_BITS: usize = 32 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.target_unit_id as u64, 32);
        w.write_bool(self.flag);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_target_unit_id = r.read_bits(32)? as u32;
        let f_flag = r.read_bool()?;
        Ok(Self { unit_id: f_unit_id, target_unit_id: f_target_unit_id, flag: f_flag })
    }
}

impl Message for UnitLinkTargetUpdate {
    const OPCODE: u16 = 0x08CF;
    const NAME: &'static str = "UnitLinkTargetUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x08D7 PlayerModifierSet (S2C).
///
/// Spec: `spec/protocol/0x08D7-PlayerModifierSet.md` (status derived).
///
/// Client functions: read `FUN_140097e70`; handler `FUN_1403cb6e0 (world dispatcher case 0x1403ee6a8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerModifierSet {
    /// target unit ID (`+0x00`; applied only when `unit == *(world + 0x78)`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 14-bit table key inserted/updated in `world+0x1bb0` (`+0x04`)
    /// Wire: 14 bits.
    pub key_id: u16,
    /// IEEE 754 float value (`+0x08`, read via `FUN_14006c1c0` and passed in `XMM2` to `FUN_1405da610`)
    /// Wire: 32 bits.
    pub value: f32,
}

impl Wire for PlayerModifierSet {
    const MIN_BITS: usize = 32 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.key_id as u64, 14, "PlayerModifierSet.key_id")?;
        w.write_f32(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_key_id = r.read_bits(14)? as u16;
        let f_value = r.read_f32()?;
        Ok(Self { unit_id: f_unit_id, key_id: f_key_id, value: f_value })
    }
}

impl Message for PlayerModifierSet {
    const OPCODE: u16 = 0x08D7;
    const NAME: &'static str = "PlayerModifierSet";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0918 CharacterEntitlementUpdate (S2C).
///
/// Spec: `spec/protocol/0x0918-CharacterEntitlementUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a220`; handler `FUN_1403d1e40`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterEntitlementUpdate {
    /// `Entitlement.tbl` ID (`+0x00`, `0..16383`; note 14 bits here and in `0x025E.records_500`, vs 32 bits in `0x0968` / `0x0973`)
    /// Wire: 14 bits.
    pub entitlement_id: u16,
    /// character-scoped entitlement count (`+0x04`; `0` = cleared)
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for CharacterEntitlementUpdate {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.entitlement_id as u64, 14, "CharacterEntitlementUpdate.entitlement_id")?;
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_entitlement_id = r.read_bits(14)? as u16;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { entitlement_id: f_entitlement_id, count: f_count })
    }
}

impl Message for CharacterEntitlementUpdate {
    const OPCODE: u16 = 0x0918;
    const NAME: &'static str = "CharacterEntitlementUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x091B UnitExperienceGainList (S2C).
///
/// Spec: `spec/protocol/0x091B-UnitExperienceGainList.md` (status derived).
///
/// Client functions: read `FUN_140096120`; handler `FUN_1403d9950 (world dispatcher case 0x1403ed3c6)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitExperienceGainList {
    /// progression gain entries (`*(+0x08)`, `85` bits each via `FUN_140095660`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<StatExperienceEntry>,
}

impl Wire for UnitExperienceGainList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entries.len(), 32, "UnitExperienceGainList.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <StatExperienceEntry as Wire>::MIN_BITS, "UnitExperienceGainList.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(StatExperienceEntry::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for UnitExperienceGainList {
    const OPCODE: u16 = 0x091B;
    const NAME: &'static str = "UnitExperienceGainList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0931 UnitIdListUpdate (S2C).
///
/// Spec: `spec/protocol/0x0931-UnitIdListUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a550`; handler `FUN_1403da5c0 (world dispatcher case 0x1403ed96d)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitIdListUpdate {
    /// target unit ID (`+0x00`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// raw block of `count x 4` bytes (`*(+0x08)`, `FUN_140337160`), copied into `unit + 0xd28` (same array initialized from `0x0262` player `bones` and `CharacterEntry.bones`). What each value is: [character-customization.md](../rules/character-customization.md) §4.1, §4.4
    /// Wire: a 32-bit count (`count`), then the elements.
    pub bones: Vec<f32>,
}

impl Wire for UnitIdListUpdate {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_count(self.bones.len(), 32, "UnitIdListUpdate.count")?;
        for e in self.bones.iter() {
            w.write_f32(*e);
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let n_count = r.read_count(32, 32, "UnitIdListUpdate.count")?;
        let mut f_bones = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_bones.push(r.read_f32()?); }
        Ok(Self { unit_id: f_unit_id, bones: f_bones })
    }
}

impl Message for UnitIdListUpdate {
    const OPCODE: u16 = 0x0931;
    const NAME: &'static str = "UnitIdListUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0936 UnitGroupChanged (S2C).
///
/// Spec: `spec/protocol/0x0936-UnitGroupChanged.md` (status derived).
///
/// Client functions: read `FUN_140098280`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed9d4)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitGroupChanged {
    /// target unit ID (`+0x00`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// 64-bit group ID stored at `unit + 0x18a0` (`+0x08`; `0` when leaving a group)
    /// Wire: 64 bits.
    pub group_id: u64,
}

impl Wire for UnitGroupChanged {
    const MIN_BITS: usize = 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.group_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_group_id = r.read_bits(64)?;
        Ok(Self { unit_id: f_unit_id, group_id: f_group_id })
    }
}

impl Message for UnitGroupChanged {
    const OPCODE: u16 = 0x0936;
    const NAME: &'static str = "UnitGroupChanged";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x093B UnitAuxiliaryValueUpdate (S2C).
///
/// Spec: `spec/protocol/0x093B-UnitAuxiliaryValueUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1403dc280 (world dispatcher case 0x1403edc19)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitAuxiliaryValueUpdate {
    /// target unit ID (`+0x00`; ignored if `unit_id` is the local player `world+0x6490`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// signed 32-bit index stored at `unit + 0x35f8` (`+0x04`; `-1` = none, `0..31` = objective/reward slot tested by `FUN_140655100`, `FUN_14048d610`, `FUN_1405f5860`, `FUN_140571850`, `FUN_140573dc0`, and `FUN_1405a8b30`)
    /// Wire: 32 bits.
    pub reward_state_index: i32,
}

impl Wire for UnitAuxiliaryValueUpdate {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_int(self.reward_state_index as i64, 32, "UnitAuxiliaryValueUpdate.reward_state_index")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_reward_state_index = r.read_int(32)? as i32;
        Ok(Self { unit_id: f_unit_id, reward_state_index: f_reward_state_index })
    }
}

impl Message for UnitAuxiliaryValueUpdate {
    const OPCODE: u16 = 0x093B;
    const NAME: &'static str = "UnitAuxiliaryValueUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x093E UnitTaggerUpdate (S2C).
///
/// Spec: `spec/protocol/0x093E-UnitTaggerUpdate.md` (status derived).
///
/// Client functions: read `FUN_140097f70`; handler `world dispatcher case 0x1403ed98f -> FUN_14045bcd0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitTaggerUpdate {
    /// target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs and the local player (`*(world + 0x78)`) are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// primary tagger world unit ID (`+0x04` -> `*(u32 *)(unit + 0x124)`; `0` = no individual unit tagger)
    /// Wire: 32 bits.
    pub tagger_unit_id: u32,
    /// primary tagger 64-bit party/raid group ID (`+0x08` -> `*(u64 *)(unit + 0x128)`, matched against `local_player + 0x18a0` from [0x0936 UnitGroupChanged](0x0936-UnitGroupChanged.md); `0` = ungrouped / no group tagger)
    /// Wire: 64 bits.
    pub tagger_group_id: u64,
}

impl Wire for UnitTaggerUpdate {
    const MIN_BITS: usize = 32 + 32 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.tagger_unit_id as u64, 32);
        w.put(self.tagger_group_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_tagger_unit_id = r.read_bits(32)? as u32;
        let f_tagger_group_id = r.read_bits(64)?;
        Ok(Self { unit_id: f_unit_id, tagger_unit_id: f_tagger_unit_id, tagger_group_id: f_tagger_group_id })
    }
}

impl Message for UnitTaggerUpdate {
    const OPCODE: u16 = 0x093E;
    const NAME: &'static str = "UnitTaggerUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x093F UnitHealthCeiling (S2C).
///
/// Spec: `spec/protocol/0x093F-UnitHealthCeiling.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `world dispatcher case 0x1403ed46e`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitHealthCeiling {
    /// target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// clamped maximum health stored at `*(u32 *)(unit + 0x248)` (`+0x04`); `0` clears the ceiling
    /// Wire: 32 bits.
    pub health_ceiling: u32,
}

impl Wire for UnitHealthCeiling {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.health_ceiling as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_health_ceiling = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, health_ceiling: f_health_ceiling })
    }
}

impl Message for UnitHealthCeiling {
    const OPCODE: u16 = 0x093F;
    const NAME: &'static str = "UnitHealthCeiling";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0940 UnitHealthFloor (S2C).
///
/// Spec: `spec/protocol/0x0940-UnitHealthFloor.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `world dispatcher case 0x1403ed4ae`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitHealthFloor {
    /// target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// clamped minimum health stored at `*(u32 *)(unit + 0x24c)` (`+0x04`); `0` clears the floor
    /// Wire: 32 bits.
    pub health_floor: u32,
}

impl Wire for UnitHealthFloor {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.put(self.health_floor as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_health_floor = r.read_bits(32)? as u32;
        Ok(Self { unit_id: f_unit_id, health_floor: f_health_floor })
    }
}

impl Message for UnitHealthFloor {
    const OPCODE: u16 = 0x0940;
    const NAME: &'static str = "UnitHealthFloor";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x094F SpellCastWithServiceToken (C2S).
///
/// Spec: `spec/protocol/0x094F-SpellCastWithServiceToken.md` (status derived).
///
/// Client functions: write `FUN_140091a80`; sender `FUN_1403991b0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpellCastWithServiceToken {
    /// 14-bit `realm_id` + 64-bit `character_id` (`+0x00..+0x0f`, `FUN_140085170`)
    pub character: ItemCharacterIdentity,
    /// `Spell4.tbl` ID (`+0x10`, `0x12` bits)
    /// Wire: 18 bits.
    pub spell_id: u32,
    /// 32-bit target unit or cast parameter (`+0x14`)
    /// Wire: 32 bits.
    pub target_or_context_id: u32,
}

impl Wire for SpellCastWithServiceToken {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.character.encode(w)?;
        w.write_uint(self.spell_id as u64, 18, "SpellCastWithServiceToken.spell_id")?;
        w.put(self.target_or_context_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character = ItemCharacterIdentity::decode(r)?;
        let f_spell_id = r.read_bits(18)? as u32;
        let f_target_or_context_id = r.read_bits(32)? as u32;
        Ok(Self { character: f_character, spell_id: f_spell_id, target_or_context_id: f_target_or_context_id })
    }
}

impl Message for SpellCastWithServiceToken {
    const OPCODE: u16 = 0x094F;
    const NAME: &'static str = "SpellCastWithServiceToken";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0951 WarPartyBossTokensUpdate (S2C).
///
/// Spec: `spec/protocol/0x0951-WarPartyBossTokensUpdate.md` (status derived).
///
/// Client functions: read `FUN_140092990`; handler `FUN_14057d0f0 (via FUN_1405845f0, world dispatcher case 0x1403f0183)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WarPartyBossTokensUpdate {
    /// target Warparty `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`)
    pub guild: GuildIdentity,
    /// owned Warplot Boss Token stacks (`*(+0x18)` -> `guild + 0x288`, read by `Game.Guild:GetBossTokens`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub tokens: Vec<WarPartyBossTokenEntry>,
}

impl Wire for WarPartyBossTokensUpdate {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        w.write_count(self.tokens.len(), 32, "WarPartyBossTokensUpdate.count")?;
        for e in self.tokens.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        let n_count = r.read_count(32, <WarPartyBossTokenEntry as Wire>::MIN_BITS, "WarPartyBossTokensUpdate.count")?;
        let mut f_tokens = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_tokens.push(WarPartyBossTokenEntry::decode(r)?); }
        Ok(Self { guild: f_guild, tokens: f_tokens })
    }
}

impl Message for WarPartyBossTokensUpdate {
    const OPCODE: u16 = 0x0951;
    const NAME: &'static str = "WarPartyBossTokensUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0954 WarPartyMatchResults (S2C).
///
/// Spec: `spec/protocol/0x0954-WarPartyMatchResults.md` (status derived).
///
/// Client functions: read `FUN_140093290`; handler `FUN_14042ff50 (world dispatcher case 0x1403f01e6)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WarPartyMatchResults {
    /// two 16-byte team result records (`+0x00..+0x1f`, pushed as 1-indexed Lua table `tWarplotResults[1..2]` in `WarPartyMatchResults`)
    /// Wire: 2 `WarPartyTeamMatchResult`.
    pub team_results: [WarPartyTeamMatchResult; 2],
}

impl Wire for WarPartyMatchResults {
    const MIN_BITS: usize = 2 * (<WarPartyTeamMatchResult as Wire>::MIN_BITS);

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        for e in self.team_results.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_team_results = [WarPartyTeamMatchResult::decode(r)?, WarPartyTeamMatchResult::decode(r)?];
        Ok(Self { team_results: f_team_results })
    }
}

impl Message for WarPartyMatchResults {
    const OPCODE: u16 = 0x0954;
    const NAME: &'static str = "WarPartyMatchResults";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0956 WarPartyListBossTokensRequest (C2S).
///
/// Spec: `spec/protocol/0x0956-WarPartyListBossTokensRequest.md` (status derived).
///
/// Client functions: write `FUN_1400867f0`; sender `FUN_14057ef20 (Game.Guild:ListBossTokens FUN_140699aa0)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WarPartyListBossTokensRequest {
    /// target Warparty `(realm_id, guild_id)` (`+0x00..+0x0f`, `thunk_FUN_140085170`, 78 bits)
    pub guild: GuildIdentity,
}

impl Wire for WarPartyListBossTokensRequest {
    const MIN_BITS: usize = <GuildIdentity as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.guild.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild = GuildIdentity::decode(r)?;
        Ok(Self { guild: f_guild })
    }
}

impl Message for WarPartyListBossTokensRequest {
    const OPCODE: u16 = 0x0956;
    const NAME: &'static str = "WarPartyListBossTokensRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x0958 WarplotBattleStateUpdate (S2C).
///
/// Spec: `spec/protocol/0x0958-WarplotBattleStateUpdate.md` (status derived).
///
/// Client functions: read `FUN_140093180`; handler `inline in FUN_1403ec6a0 (world dispatcher case 0x1403f01a7) -> FUN_1405c16d0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WarplotBattleStateUpdate {
    /// stored at `DAT_140c65b98 + 0x190` (`+0x00`; read by `FUN_14049ebf0`)
    /// Wire: 32 bits.
    pub unknown_0: u32,
    /// stored at `DAT_140c65b98 + 0x194` (`+0x04`, `FUN_14006bf60`)
    /// Wire: 16 bits.
    pub unknown_4: u16,
    /// stored at `DAT_140c65b98 + 0x198` (`+0x06`, `FUN_14006bf60`)
    /// Wire: 16 bits.
    pub unknown_6: u16,
    /// plug health and upgrade-tier updates (`*(+0x10)`, `FUN_1400911c0`, indexed by `plug_index` in `DAT_140c65b98 + 0x1a0`)
    /// Wire: a 8-bit count (`plug_count`), then the elements.
    pub plugs: Vec<WarplotPlugStateEntry>,
}

impl Wire for WarplotBattleStateUpdate {
    const MIN_BITS: usize = 32 + 16 + 16 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unknown_0 as u64, 32);
        w.put(self.unknown_4 as u64, 16);
        w.put(self.unknown_6 as u64, 16);
        w.write_count(self.plugs.len(), 8, "WarplotBattleStateUpdate.plug_count")?;
        for e in self.plugs.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unknown_0 = r.read_bits(32)? as u32;
        let f_unknown_4 = r.read_bits(16)? as u16;
        let f_unknown_6 = r.read_bits(16)? as u16;
        let n_plug_count = r.read_count(8, <WarplotPlugStateEntry as Wire>::MIN_BITS, "WarplotBattleStateUpdate.plug_count")?;
        let mut f_plugs = Vec::with_capacity(n_plug_count);
        for _ in 0..n_plug_count { f_plugs.push(WarplotPlugStateEntry::decode(r)?); }
        Ok(Self { unknown_0: f_unknown_0, unknown_4: f_unknown_4, unknown_6: f_unknown_6, plugs: f_plugs })
    }
}

impl Message for WarplotBattleStateUpdate {
    const OPCODE: u16 = 0x0958;
    const NAME: &'static str = "WarplotBattleStateUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0959 WhoRequest (C2S).
///
/// Spec: `spec/protocol/0x0959-WhoRequest.md` (status derived).
///
/// Client functions: write `FUN_14007f270`; sender `FUN_140409b60 (/who)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoRequest {
    /// search predicates in command order (`*(+0x08)`, `FUN_14007f0c0`)
    /// Wire: a 32-bit count (`filter_count`), then the elements.
    pub filters: Vec<WhoFilter>,
    /// 0-based indices in `filters` starting a new OR clause (`*(+0x18)`, `FUN_1403360d0` over `or_split_count * 4` bytes)
    /// Wire: a 32-bit count (`or_split_count`), then the elements.
    pub or_split_indices: Vec<u32>,
}

impl Wire for WhoRequest {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.filters.len(), 32, "WhoRequest.filter_count")?;
        for e in self.filters.iter() {
            (*e).encode(w)?;
        }
        w.write_count(self.or_split_indices.len(), 32, "WhoRequest.or_split_count")?;
        for e in self.or_split_indices.iter() {
            w.write_uint(*e as u64, 32, "WhoRequest.or_split_indices")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_filter_count = r.read_count(32, <WhoFilter as Wire>::MIN_BITS, "WhoRequest.filter_count")?;
        let mut f_filters = Vec::with_capacity(n_filter_count);
        for _ in 0..n_filter_count { f_filters.push(WhoFilter::decode(r)?); }
        let n_or_split_count = r.read_count(32, 32, "WhoRequest.or_split_count")?;
        let mut f_or_split_indices = Vec::with_capacity(n_or_split_count);
        for _ in 0..n_or_split_count { f_or_split_indices.push(r.read_bits(32)? as u32); }
        Ok(Self { filters: f_filters, or_split_indices: f_or_split_indices })
    }
}

impl Message for WhoRequest {
    const OPCODE: u16 = 0x0959;
    const NAME: &'static str = "WhoRequest";
    const DIRECTION: Direction = Direction::C2s;
}

/// 0x095A WhoResponse (S2C).
///
/// Spec: `spec/protocol/0x095A-WhoResponse.md` (status derived).
///
/// Client functions: read `FUN_14007f660`; handler `FUN_14042e720 (world dispatcher case 0x1403eee3e)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoResponse {
    /// matching player entries (`*(+0x08)`, `FUN_14007f410`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub results: Vec<WhoResponseEntry>,
    /// `GameLib.CodeEnumWhoResult` (`+0x10`: `0` = `OK`, `1` = `Partial`, `2` = `UnderCooldown` `[inferred]` enum mapping; passed as `eWhoResult`)
    /// Wire: 2 bits.
    pub result: u8,
}

impl Wire for WhoResponse {
    const MIN_BITS: usize = 32 + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.results.len(), 32, "WhoResponse.count")?;
        for e in self.results.iter() {
            (*e).encode(w)?;
        }
        w.write_uint(self.result as u64, 2, "WhoResponse.result")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <WhoResponseEntry as Wire>::MIN_BITS, "WhoResponse.count")?;
        let mut f_results = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_results.push(WhoResponseEntry::decode(r)?); }
        let f_result = r.read_bits(2)? as u8;
        Ok(Self { results: f_results, result: f_result })
    }
}

impl Message for WhoResponse {
    const OPCODE: u16 = 0x095A;
    const NAME: &'static str = "WhoResponse";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0965 ZoneMapUpdateHexGroup (S2C).
///
/// Spec: `spec/protocol/0x0965-ZoneMapUpdateHexGroup.md` (status derived).
///
/// Client functions: read `FUN_1400a4f60`; handler `FUN_1404b4400 (world dispatcher case 0x1403f0b98)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneMapUpdateHexGroup {
    /// 14-bit key in `DAT_140c659e8 + 0x08` (`+0x00`)
    /// Wire: 14 bits.
    pub overlay_id: u16,
    /// `MapZoneHexGroup.tbl` ID (`+0x04`, `maxid = 1712`)
    /// Wire: 21 bits.
    pub hex_group_id: u32,
    /// 32-bit display attribute stored at `entry + 0x08` (`+0x08`)
    /// Wire: 32 bits.
    pub style_or_color: u32,
    /// `1` = insert/replace entry in `DAT_140c659e8`; `0` = remove existing entry (`+0x0c`)
    pub active: bool,
}

impl Wire for ZoneMapUpdateHexGroup {
    const MIN_BITS: usize = 14 + 21 + 32 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.overlay_id as u64, 14, "ZoneMapUpdateHexGroup.overlay_id")?;
        w.write_uint(self.hex_group_id as u64, 21, "ZoneMapUpdateHexGroup.hex_group_id")?;
        w.put(self.style_or_color as u64, 32);
        w.write_bool(self.active);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_overlay_id = r.read_bits(14)? as u16;
        let f_hex_group_id = r.read_bits(21)? as u32;
        let f_style_or_color = r.read_bits(32)? as u32;
        let f_active = r.read_bool()?;
        Ok(Self { overlay_id: f_overlay_id, hex_group_id: f_hex_group_id, style_or_color: f_style_or_color, active: f_active })
    }
}

impl Message for ZoneMapUpdateHexGroup {
    const OPCODE: u16 = 0x0965;
    const NAME: &'static str = "ZoneMapUpdateHexGroup";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0968 AccountEntitlements (S2C).
///
/// Spec: `spec/protocol/0x0968-AccountEntitlements.md` (status derived).
///
/// Client functions: read `FUN_140080710`; handler `FUN_140003fb0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountEntitlements {
    /// array at `*(+0x08)`, 8 bytes per element `{u32 entitlement_id, u32 count}` (`FUN_140080710`; see [_STRUCTS.md](_STRUCTS.md#accountentitlement)); the IDs' named subset is `AccountItemLib.CodeEnumEntitlement`
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entries: Vec<AccountEntitlement>,
}

impl Wire for AccountEntitlements {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entries.len(), 32, "AccountEntitlements.count")?;
        for e in self.entries.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <AccountEntitlement as Wire>::MIN_BITS, "AccountEntitlements.count")?;
        let mut f_entries = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entries.push(AccountEntitlement::decode(r)?); }
        Ok(Self { entries: f_entries })
    }
}

impl Message for AccountEntitlements {
    const OPCODE: u16 = 0x0968;
    const NAME: &'static str = "AccountEntitlements";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0969 AccountItemCooldowns (S2C).
///
/// Spec: `spec/protocol/0x0969-AccountItemCooldowns.md` (status derived).
///
/// Client functions: read `FUN_140080710`; handler `FUN_1400051c0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountItemCooldowns {
    /// `{u32 cooldown_group_id, u32 remaining_seconds}` (`*(+0x08)`, `FUN_14007a040`; see [_STRUCTS.md](_STRUCTS.md#accountitemcooldown))
    /// Wire: a 32-bit count (`count`), then the elements.
    pub cooldowns: Vec<AccountItemCooldown>,
}

impl Wire for AccountItemCooldowns {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.cooldowns.len(), 32, "AccountItemCooldowns.count")?;
        for e in self.cooldowns.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, <AccountItemCooldown as Wire>::MIN_BITS, "AccountItemCooldowns.count")?;
        let mut f_cooldowns = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_cooldowns.push(AccountItemCooldown::decode(r)?); }
        Ok(Self { cooldowns: f_cooldowns })
    }
}

impl Message for AccountItemCooldowns {
    const OPCODE: u16 = 0x0969;
    const NAME: &'static str = "AccountItemCooldowns";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x096F AccountWeeklyOmnibits (S2C).
///
/// Spec: `spec/protocol/0x096F-AccountWeeklyOmnibits.md` (status verified).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_140003fb0 (case 0x140004325)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountWeeklyOmnibits {
    /// OmniBits earned this week (`+0x00` -> `mgr + 0x168`)
    /// Wire: 32 bits.
    pub earned: u32,
}

impl Wire for AccountWeeklyOmnibits {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.earned as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_earned = r.read_bits(32)? as u32;
        Ok(Self { earned: f_earned })
    }
}

impl Message for AccountWeeklyOmnibits {
    const OPCODE: u16 = 0x096F;
    const NAME: &'static str = "AccountWeeklyOmnibits";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0971 AccountPrivilegeRestrictionUpdate (S2C).
///
/// Spec: `spec/protocol/0x0971-AccountPrivilegeRestrictionUpdate.md` (status derived).
///
/// Client functions: read `FUN_1400808d0`; handler `FUN_140007180 (event check FUN_140007220)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountPrivilegeRestrictionUpdate {
    /// the privilege (`+0x00`); only 0..3 are kept: the handler ignores 4 and above
    /// Wire: 3 bits.
    pub privilege: u8,
    /// how long the restriction lasts, in days (`+0x04`, read with `FUN_14006c1c0`)
    /// Wire: 32 bits.
    pub days: f32,
}

impl Wire for AccountPrivilegeRestrictionUpdate {
    const MIN_BITS: usize = 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.privilege as u64, 3, "AccountPrivilegeRestrictionUpdate.privilege")?;
        w.write_f32(self.days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_privilege = r.read_bits(3)? as u8;
        let f_days = r.read_f32()?;
        Ok(Self { privilege: f_privilege, days: f_days })
    }
}

impl Message for AccountPrivilegeRestrictionUpdate {
    const OPCODE: u16 = 0x0971;
    const NAME: &'static str = "AccountPrivilegeRestrictionUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0972 AccountSupportTicketResult (S2C).
///
/// Spec: `spec/protocol/0x0972-AccountSupportTicketResult.md` (status derived).
///
/// Client functions: read `FUN_1400807f0`; handler `FUN_140402ec0 (world dispatcher case 0x1403efcf8)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountSupportTicketResult {
    /// 1-bit result passed to `AccountSupportTicketResult` (`+0x00`, `FUN_1400807f0`)
    pub success: bool,
}

impl Wire for AccountSupportTicketResult {
    const MIN_BITS: usize = 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.success);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_success = r.read_bool()?;
        Ok(Self { success: f_success })
    }
}

impl Message for AccountSupportTicketResult {
    const OPCODE: u16 = 0x0972;
    const NAME: &'static str = "AccountSupportTicketResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0974 AccountItemCooldownUpdate (S2C).
///
/// Spec: `spec/protocol/0x0974-AccountItemCooldownUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007a040`; handler `FUN_1400061e0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountItemCooldownUpdate {
    /// `AccountItemCooldownGroup.tbl` ID (`+0x00`)
    /// Wire: 32 bits.
    pub cooldown_group_id: u32,
    /// remaining seconds (`+0x04`; `0` removes the cooldown entry)
    /// Wire: 32 bits.
    pub remaining_seconds: u32,
}

impl Wire for AccountItemCooldownUpdate {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.cooldown_group_id as u64, 32);
        w.put(self.remaining_seconds as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_cooldown_group_id = r.read_bits(32)? as u32;
        let f_remaining_seconds = r.read_bits(32)? as u32;
        Ok(Self { cooldown_group_id: f_cooldown_group_id, remaining_seconds: f_remaining_seconds })
    }
}

impl Message for AccountItemCooldownUpdate {
    const OPCODE: u16 = 0x0974;
    const NAME: &'static str = "AccountItemCooldownUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x097E AccountPendingItemRemove (S2C).
///
/// Spec: `spec/protocol/0x097E-AccountPendingItemRemove.md` (status derived).
///
/// Client functions: read `FUN_14007fde0`; handler `FUN_140004650`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountPendingItemRemove {
    /// ungrouped `AccountPendingItemRecord.guid` (`+0x00`, `FUN_14006c120`)
    /// Wire: 64 bits.
    pub guid: u64,
    /// 1-bit flag (`+0x08`, `FUN_14006c090`); unread by `FUN_140004650`
    /// Wire: 1 bits.
    pub unknown_claimed_flag: u8,
}

impl Wire for AccountPendingItemRemove {
    const MIN_BITS: usize = 64 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.guid, 64);
        w.write_uint(self.unknown_claimed_flag as u64, 1, "AccountPendingItemRemove.unknown_claimed_flag")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guid = r.read_bits(64)?;
        let f_unknown_claimed_flag = r.read_bits(1)? as u8;
        Ok(Self { guid: f_guid, unknown_claimed_flag: f_unknown_claimed_flag })
    }
}

impl Message for AccountPendingItemRemove {
    const OPCODE: u16 = 0x097E;
    const NAME: &'static str = "AccountPendingItemRemove";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0980 AccountWalletUpdate (S2C).
///
/// Spec: `spec/protocol/0x0980-AccountWalletUpdate.md` (status derived).
///
/// Client functions: read `FUN_14007ab50`; handler `FUN_140003fb0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountWalletUpdate {
    /// 32-bit wallet value (`+0x00` -> `*(u32*)mgr`, `FUN_14007ab50`)
    /// Wire: 32 bits.
    pub wallet_balance: u32,
}

impl Wire for AccountWalletUpdate {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.wallet_balance as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_wallet_balance = r.read_bits(32)? as u32;
        Ok(Self { wallet_balance: f_wallet_balance })
    }
}

impl Message for AccountWalletUpdate {
    const OPCODE: u16 = 0x0980;
    const NAME: &'static str = "AccountWalletUpdate";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0981 CharacterGenericUnlockList (S2C).
///
/// Spec: `spec/protocol/0x0981-CharacterGenericUnlockList.md` (status derived).
///
/// Client functions: read `FUN_14008eaa0`; handler `FUN_140452d90 (via FUN_140014f10 -> FUN_140452670, pregame and world)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterGenericUnlockList {
    /// raw block of `count x 4` bytes (`FUN_140337160`): `GenericUnlockEntry.tbl` IDs marked unlocked at character scope (`node + 0x08 = 1`)
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entry_ids: Vec<u32>,
}

impl Wire for CharacterGenericUnlockList {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entry_ids.len(), 32, "CharacterGenericUnlockList.count")?;
        for e in self.entry_ids.iter() {
            w.write_uint(*e as u64, 32, "CharacterGenericUnlockList.entry_ids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, 32, "CharacterGenericUnlockList.count")?;
        let mut f_entry_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entry_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { entry_ids: f_entry_ids })
    }
}

impl Message for CharacterGenericUnlockList {
    const OPCODE: u16 = 0x0981;
    const NAME: &'static str = "CharacterGenericUnlockList";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0982 CharacterGenericUnlockAdded (S2C).
///
/// Spec: `spec/protocol/0x0982-CharacterGenericUnlockAdded.md` (status derived).
///
/// Client functions: read `FUN_14007a530`; handler `FUN_140452670 (via FUN_140014f10, pregame and world)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterGenericUnlockAdded {
    /// `GenericUnlockEntry.tbl` ID (`+0x00`, looked up via `FUN_140453180` and marked `node + 0x08 = 1`)
    /// Wire: 14 bits.
    pub entry_id: u16,
}

impl Wire for CharacterGenericUnlockAdded {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.entry_id as u64, 14, "CharacterGenericUnlockAdded.entry_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_entry_id = r.read_bits(14)? as u16;
        Ok(Self { entry_id: f_entry_id })
    }
}

impl Message for CharacterGenericUnlockAdded {
    const OPCODE: u16 = 0x0982;
    const NAME: &'static str = "CharacterGenericUnlockAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0983 AccountGenericUnlockAdded (S2C).
///
/// Spec: `spec/protocol/0x0983-AccountGenericUnlockAdded.md` (status derived).
///
/// Client functions: read `FUN_14008eaa0`; handler `FUN_140453040 (via FUN_140014f10 -> FUN_140452670, pregame and world)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountGenericUnlockAdded {
    /// raw block of `count x 4` bytes (`FUN_140337160`): `GenericUnlockEntry.tbl` IDs marked `node + 0x04 = 1`
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entry_ids: Vec<u32>,
}

impl Wire for AccountGenericUnlockAdded {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entry_ids.len(), 32, "AccountGenericUnlockAdded.count")?;
        for e in self.entry_ids.iter() {
            w.write_uint(*e as u64, 32, "AccountGenericUnlockAdded.entry_ids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, 32, "AccountGenericUnlockAdded.count")?;
        let mut f_entry_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entry_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { entry_ids: f_entry_ids })
    }
}

impl Message for AccountGenericUnlockAdded {
    const OPCODE: u16 = 0x0983;
    const NAME: &'static str = "AccountGenericUnlockAdded";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0984 AccountGenericUnlockSnapshot (S2C).
///
/// Spec: `spec/protocol/0x0984-AccountGenericUnlockSnapshot.md` (status derived).
///
/// Client functions: read `FUN_14008eaa0`; handler `FUN_140452e40 (via FUN_140014f10 -> FUN_140452670, pregame and world)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountGenericUnlockSnapshot {
    /// raw block of `count x 4` bytes (`FUN_140337160`): `GenericUnlockEntry.tbl` IDs set to `node + 0x04 = 1`
    /// Wire: a 32-bit count (`count`), then the elements.
    pub entry_ids: Vec<u32>,
}

impl Wire for AccountGenericUnlockSnapshot {
    const MIN_BITS: usize = 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_count(self.entry_ids.len(), 32, "AccountGenericUnlockSnapshot.count")?;
        for e in self.entry_ids.iter() {
            w.write_uint(*e as u64, 32, "AccountGenericUnlockSnapshot.entry_ids")?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let n_count = r.read_count(32, 32, "AccountGenericUnlockSnapshot.count")?;
        let mut f_entry_ids = Vec::with_capacity(n_count);
        for _ in 0..n_count { f_entry_ids.push(r.read_bits(32)? as u32); }
        Ok(Self { entry_ids: f_entry_ids })
    }
}

impl Message for AccountGenericUnlockSnapshot {
    const OPCODE: u16 = 0x0984;
    const NAME: &'static str = "AccountGenericUnlockSnapshot";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0985 GenericUnlockResult (S2C).
///
/// Spec: `spec/protocol/0x0985-GenericUnlockResult.md` (status derived).
///
/// Client functions: read `FUN_14007fdc0`; handler `FUN_140452a30 (via FUN_140014f10 -> FUN_140452670, pregame and world)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenericUnlockResult {
    /// `0` = `AlreadyAcquired` (`LocalizedText` `0xba77b` `"This unlock has already been acquired."`), `1` = `Granted` (`0xba787` `"Unlock Granted!"`), `2` = `Invalid` (`0xba77c` `"This unlock is invalid."`), `3..7` = no floater
    /// Wire: 3 bits.
    pub result_code: u8,
}

impl Wire for GenericUnlockResult {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.result_code as u64, 3, "GenericUnlockResult.result_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_result_code = r.read_bits(3)? as u8;
        Ok(Self { result_code: f_result_code })
    }
}

impl Message for GenericUnlockResult {
    const OPCODE: u16 = 0x0985;
    const NAME: &'static str = "GenericUnlockResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x098A StoreError (S2C).
///
/// Spec: `spec/protocol/0x098A-StoreError.md` (status derived).
///
/// Client functions: read `FUN_14007e950`; handler `FUN_14044cea0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreError {
    /// `StorefrontLib.CodeEnumStoreError` (`+0x00`, values `0..21`; `22..31` unmapped)
    /// Wire: 5 bits.
    pub error_code: u8,
}

impl Wire for StoreError {
    const MIN_BITS: usize = 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.error_code as u64, 5, "StoreError.error_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_error_code = r.read_bits(5)? as u8;
        Ok(Self { error_code: f_error_code })
    }
}

impl Message for StoreError {
    const OPCODE: u16 = 0x098A;
    const NAME: &'static str = "StoreError";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0990 StoreCompleteOrderVirtualCurrencyPackageResult (S2C).
///
/// Spec: `spec/protocol/0x0990-StoreCompleteOrderVirtualCurrencyPackageResult.md` (status derived).
///
/// Client functions: read `FUN_14007e8f0`; handler `FUN_14044cdf0`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StoreCompleteOrderVirtualCurrencyPackageResult {
    /// `1` on order completion (`+0x00`), `0` on failure
    /// Wire: 1 bits.
    pub success: u8,
    /// `StorefrontLib.CodeEnumStoreError` (`+0x04`, `0` on success; `6..15` `PgWs_*` for payment gateway errors)
    /// Wire: 5 bits.
    pub error_code: u8,
}

impl Wire for StoreCompleteOrderVirtualCurrencyPackageResult {
    const MIN_BITS: usize = 1 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.success as u64, 1, "StoreCompleteOrderVirtualCurrencyPackageResult.success")?;
        w.write_uint(self.error_code as u64, 5, "StoreCompleteOrderVirtualCurrencyPackageResult.error_code")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_success = r.read_bits(1)? as u8;
        let f_error_code = r.read_bits(5)? as u8;
        Ok(Self { success: f_success, error_code: f_error_code })
    }
}

impl Message for StoreCompleteOrderVirtualCurrencyPackageResult {
    const OPCODE: u16 = 0x0990;
    const NAME: &'static str = "StoreCompleteOrderVirtualCurrencyPackageResult";
    const DIRECTION: Direction = Direction::S2c;
}

/// 0x0991 StorePurchaseVirtualCurrencyPackageResult (S2C).
///
/// Spec: `spec/protocol/0x0991-StorePurchaseVirtualCurrencyPackageResult.md` (status derived).
///
/// Client functions: read `FUN_1400a1670`; handler `FUN_14044c840`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StorePurchaseVirtualCurrencyPackageResult {
    /// `1` if order quote succeeded (`+0x00`), `0` on error
    /// Wire: 1 bits.
    pub success: u8,
    /// `StorefrontLib.CodeEnumStoreError` (`+0x04`, `0` on success)
    /// Wire: 5 bits.
    pub error_code: u8,
    /// URL for `CodeEnumLegalLink.PrivacyPolicy` (`1`, `+0x08` -> `mgr+0x1d8`); literal `L"null"` sets `bHasPrivacyPolicy = false`
    /// Wire: a wide string.
    pub url_privacy_policy: WString,
    /// URL for `CodeEnumLegalLink.TermsOfService` (`0`, `+0x10` -> `mgr+0x1d0`); `L"null"` sets `bHasTermsOfService = false`
    /// Wire: a wide string.
    pub url_terms_of_service: WString,
    /// URL for `CodeEnumLegalLink.LegalNotice` (`2`, `+0x18` -> `mgr+0x1e0`); `L"null"` sets `bHasLegalNotice = false`
    /// Wire: a wide string.
    pub url_legal_notice: WString,
    /// URL for `CodeEnumLegalLink.CaliforniaPrivacyRights` (`3`, `+0x20` -> `mgr+0x1e8`); `L"null"` sets `bHasPrivacyRights = false`
    /// Wire: a wide string.
    pub url_privacy_rights: WString,
    /// URL for `CodeEnumLegalLink.Cookies` (`4`, `+0x28` -> `mgr+0x1f0`); `L"null"` sets `bHasCookies = false`
    /// Wire: a wide string.
    pub url_cookies: WString,
    /// payment type / currency label (`+0x30`, 1st `"S"` arg to Lua event)
    /// Wire: a wide string.
    pub payment_method_label: WString,
    /// masked card / account display string (`+0x38`, 2nd `"S"` arg to Lua event)
    /// Wire: a wide string.
    pub masked_card_or_account: WString,
    /// server order token (`+0x40` -> `mgr+0x1c8`, automatically sent back in C2S [0x0825](0x0825-StorefrontCompleteOrderVirtualCurrencyPackage.md))
    /// Wire: a wide string.
    pub order_token: WString,
    /// pre-tax subtotal (`+0x48`, `FUN_14006c1c0`)
    /// Wire: 32 bits.
    pub subtotal: f32,
    /// tax amount (`+0x4c`, `FUN_14006c1c0`)
    /// Wire: 32 bits.
    pub tax: f32,
    /// total charge (`+0x50`, `FUN_14006c1c0`)
    /// Wire: 32 bits.
    pub total: f32,
    /// optional external payment redirect URL (`+0x58`, 3rd `"S"` arg to Lua event; `L""` for in-game completion via `0x0825`)
    /// Wire: a wide string.
    pub redirect_url: WString,
}

impl Wire for StorePurchaseVirtualCurrencyPackageResult {
    const MIN_BITS: usize = 1 + 5 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 8 + 32 + 32 + 32 + 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.success as u64, 1, "StorePurchaseVirtualCurrencyPackageResult.success")?;
        w.write_uint(self.error_code as u64, 5, "StorePurchaseVirtualCurrencyPackageResult.error_code")?;
        w.write_wstring(&self.url_privacy_policy, "StorePurchaseVirtualCurrencyPackageResult.url_privacy_policy")?;
        w.write_wstring(&self.url_terms_of_service, "StorePurchaseVirtualCurrencyPackageResult.url_terms_of_service")?;
        w.write_wstring(&self.url_legal_notice, "StorePurchaseVirtualCurrencyPackageResult.url_legal_notice")?;
        w.write_wstring(&self.url_privacy_rights, "StorePurchaseVirtualCurrencyPackageResult.url_privacy_rights")?;
        w.write_wstring(&self.url_cookies, "StorePurchaseVirtualCurrencyPackageResult.url_cookies")?;
        w.write_wstring(&self.payment_method_label, "StorePurchaseVirtualCurrencyPackageResult.payment_method_label")?;
        w.write_wstring(&self.masked_card_or_account, "StorePurchaseVirtualCurrencyPackageResult.masked_card_or_account")?;
        w.write_wstring(&self.order_token, "StorePurchaseVirtualCurrencyPackageResult.order_token")?;
        w.write_f32(self.subtotal);
        w.write_f32(self.tax);
        w.write_f32(self.total);
        w.write_wstring(&self.redirect_url, "StorePurchaseVirtualCurrencyPackageResult.redirect_url")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_success = r.read_bits(1)? as u8;
        let f_error_code = r.read_bits(5)? as u8;
        let f_url_privacy_policy = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.url_privacy_policy")?;
        let f_url_terms_of_service = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.url_terms_of_service")?;
        let f_url_legal_notice = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.url_legal_notice")?;
        let f_url_privacy_rights = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.url_privacy_rights")?;
        let f_url_cookies = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.url_cookies")?;
        let f_payment_method_label = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.payment_method_label")?;
        let f_masked_card_or_account = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.masked_card_or_account")?;
        let f_order_token = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.order_token")?;
        let f_subtotal = r.read_f32()?;
        let f_tax = r.read_f32()?;
        let f_total = r.read_f32()?;
        let f_redirect_url = r.read_wstring("StorePurchaseVirtualCurrencyPackageResult.redirect_url")?;
        Ok(Self { success: f_success, error_code: f_error_code, url_privacy_policy: f_url_privacy_policy, url_terms_of_service: f_url_terms_of_service, url_legal_notice: f_url_legal_notice, url_privacy_rights: f_url_privacy_rights, url_cookies: f_url_cookies, payment_method_label: f_payment_method_label, masked_card_or_account: f_masked_card_or_account, order_token: f_order_token, subtotal: f_subtotal, tax: f_tax, total: f_total, redirect_url: f_redirect_url })
    }
}

impl Message for StorePurchaseVirtualCurrencyPackageResult {
    const OPCODE: u16 = 0x0991;
    const NAME: &'static str = "StorePurchaseVirtualCurrencyPackageResult";
    const DIRECTION: Direction = Direction::S2c;
}
