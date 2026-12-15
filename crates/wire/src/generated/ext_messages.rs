// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

//! Messages whose specs were written after the imported codec (`tools/gen_wire.py`).

use crate::bits::{BitReader, BitWriter};
use crate::error::{DecodeError, EncodeError};
use crate::{Direction, Message, Wire};
#[allow(unused_imports)]
use super::structs::*;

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
    /// `1` to display the left-shoulder guild holomark (`+0x00`, `GameLib.GuildHolomark.Left`)
    pub visible_left: bool,
    /// `1` to display the right-shoulder guild holomark (`+0x04`, `GameLib.GuildHolomark.Right`)
    pub visible_right: bool,
    /// `1` to display the back/center guild holomark (`+0x08`, `GameLib.GuildHolomark.Back`)
    pub visible_back: bool,
    /// `1` to display holomarks at close camera distance (`+0x0c`, `GameLib.GetGuildHolomarkDistance`)
    pub display_near: bool,
}

impl Wire for ShowGuildHolomark {
    const MIN_BITS: usize = 1 + 1 + 1 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_bool(self.visible_left);
        w.write_bool(self.visible_right);
        w.write_bool(self.visible_back);
        w.write_bool(self.display_near);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_visible_left = r.read_bool()?;
        let f_visible_right = r.read_bool()?;
        let f_visible_back = r.read_bool()?;
        let f_display_near = r.read_bool()?;
        Ok(Self { visible_left: f_visible_left, visible_right: f_visible_right, visible_back: f_visible_back, display_near: f_display_near })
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
    /// 14-bit `CustomerSurvey.tbl` / category ID (`+0x00`)
    /// Wire: 14 bits.
    pub survey_type: u16,
    /// 32-bit survey instance/context ID (`+0x04`)
    /// Wire: 32 bits.
    pub survey_id: u32,
}

impl Wire for CustomerSurveyRequest {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.survey_type as u64, 14, "CustomerSurveyRequest.survey_type")?;
        w.put(self.survey_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_survey_type = r.read_bits(14)? as u16;
        let f_survey_id = r.read_bits(32)? as u32;
        Ok(Self { survey_type: f_survey_type, survey_id: f_survey_id })
    }
}

impl Message for CustomerSurveyRequest {
    const OPCODE: u16 = 0x033E;
    const NAME: &'static str = "CustomerSurveyRequest";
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

/// 0x0490 GuildInviteRespond (C2S).
///
/// Spec: `spec/protocol/0x0490-GuildInviteRespond.md` (status derived).
///
/// Client functions: write `FUN_14007e610`; sender `FUN_140584ba0 / FUN_14075bcc0 (GuildLib.Accept), FUN_140584bd0 / FUN_14075bcf0 (GuildLib.Decline)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildInviteRespond {
    /// `1` to accept the pending guild invitation (`DAT_140c7de28`), `0` to decline (`+0x00`)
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

/// 0x0571 SetCurrentInputKeySet (C2S).
///
/// Spec: `spec/protocol/0x0571-SetCurrentInputKeySet.md` (status derived).
///
/// Client functions: write `FUN_14007d010`; sender `FUN_1406f5fe0 (GameLib.SetCurrInputKeySet)`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetCurrentInputKeySet {
    /// active `CodeEnumInputSets` value (`+0x00`, stored at `world+0x7590` via `FUN_1404da540`)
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
    /// raw block of `count x 4` bytes (`*(+0x08)`, `FUN_140337160`), copied into `unit + 0xd28` (same array initialized from `0x0262` player `bones` and `CharacterEntry.bones`)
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
