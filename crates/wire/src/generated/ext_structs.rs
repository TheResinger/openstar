// @generated from the protocol specs in spec/ -- do not edit.
// Provenance: the spec files and client functions cited on each item.

//! Nested structures from `spec/protocol/_STRUCTS.md` that `structs.rs` lacks, for the
//! messages of `ext_messages.rs` (`tools/gen_wire.py`).

use crate::bits::{BitReader, BitWriter};
use crate::error::{DecodeError, EncodeError};
use crate::wstring::WString;
use crate::Wire;
#[allow(unused_imports)]
use super::structs::*;

/// Nested structure PveRatingEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PveRatingEntry`); read FUN_14008f9b0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PveRatingEntry {
    /// PvE rating season (`+0x00`, `FUN_14006be30`; matched against `GameFormula.tbl` ID `2394` `dataint0 = 2` in `FUN_14076dc20`)
    /// Wire: 8 bits.
    pub season: u8,
    /// `MatchingGameMap.tbl` row ID (`+0x04`, node `+0x24`, Lua `tOwnBestEntry.nMgMapId`)
    /// Wire: 32 bits.
    pub matching_map_id: u32,
    /// `1` for `PveExpeditionSolo` (`CodeEnumLeaderboardType = 9`), `0` for group Expedition/Dungeon (`+0x08`, node `+0x28`)
    /// Wire: 32 bits.
    pub is_solo: u32,
    /// Prime difficulty tier (`+0x0c`, node `+0x2c`, Lua `tOwnBestEntry.nPrimeLevel`)
    /// Wire: 32 bits.
    pub prime_level: u32,
    /// medal tier `PublicEventsLib.PublicEventRewardTier_*` (`0` None, `1` Bronze, `2` Silver, `3` Gold; `+0x10`, node `+0x30`, Lua `tOwnBestEntry.nRewardedTier`)
    /// Wire: 32 bits.
    pub rewarded_tier: u32,
    /// personal best run time in milliseconds (`+0x14`, node `+0x34`, Lua `tOwnBestEntry.nCompletionTimeMS`)
    /// Wire: 32 bits.
    pub completion_time_ms: u32,
}

impl Wire for PveRatingEntry {
    const MIN_BITS: usize = 8 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.season as u64, 8);
        w.put(self.matching_map_id as u64, 32);
        w.put(self.is_solo as u64, 32);
        w.put(self.prime_level as u64, 32);
        w.put(self.rewarded_tier as u64, 32);
        w.put(self.completion_time_ms as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_season = r.read_bits(8)? as u8;
        let f_matching_map_id = r.read_bits(32)? as u32;
        let f_is_solo = r.read_bits(32)? as u32;
        let f_prime_level = r.read_bits(32)? as u32;
        let f_rewarded_tier = r.read_bits(32)? as u32;
        let f_completion_time_ms = r.read_bits(32)? as u32;
        Ok(Self { season: f_season, matching_map_id: f_matching_map_id, is_solo: f_is_solo, prime_level: f_prime_level, rewarded_tier: f_rewarded_tier, completion_time_ms: f_completion_time_ms })
    }
}

/// Nested structure PvpRatingEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PvpRatingEntry`); read FUN_14008fb20.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpRatingEntry {
    /// PvP rating season (`+0x00`, `FUN_14006be30`; active season resolved via `FUN_1403e00e0` / `GameFormula.tbl` ID `815` `dataint0 = 5`)
    /// Wire: 8 bits.
    pub season: u8,
    /// `MatchMakingLib.RatingType`: `0` `Arena2v2`, `1` `Arena3v3`, `2` `Arena5v5`, `3` `RatedBattleground`, `4` `Warplot` (`+0x04`, node `+0x24`)
    /// Wire: 3 bits.
    pub rating_type: u8,
    /// personal PvP rating (`+0x08`, node `+0x28`, Lua `nRating`)
    /// Wire: 32 bits.
    pub rating: u32,
    /// matches won (`+0x0c`, node `+0x2c`, Lua `nWins`)
    /// Wire: 32 bits.
    pub wins: u32,
    /// matches lost (`+0x10`, node `+0x30`, Lua `nLosses`)
    /// Wire: 32 bits.
    pub losses: u32,
    /// matches drawn (`+0x14`, node `+0x34`, Lua `nDraws`)
    /// Wire: 32 bits.
    pub draws: u32,
}

impl Wire for PvpRatingEntry {
    const MIN_BITS: usize = 8 + 3 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.season as u64, 8);
        w.write_uint(self.rating_type as u64, 3, "PvpRatingEntry.rating_type")?;
        w.put(self.rating as u64, 32);
        w.put(self.wins as u64, 32);
        w.put(self.losses as u64, 32);
        w.put(self.draws as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_season = r.read_bits(8)? as u8;
        let f_rating_type = r.read_bits(3)? as u8;
        let f_rating = r.read_bits(32)? as u32;
        let f_wins = r.read_bits(32)? as u32;
        let f_losses = r.read_bits(32)? as u32;
        let f_draws = r.read_bits(32)? as u32;
        Ok(Self { season: f_season, rating_type: f_rating_type, rating: f_rating, wins: f_wins, losses: f_losses, draws: f_draws })
    }
}

/// Nested structure CommodityOrderRecord.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## CommodityOrderRecord`); read FUN_140099bb0 / write FUN_140099940.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommodityOrderRecord {
    /// server-assigned order ID (`+0x00`; `0` on C2S submit [0x06DA](0x06DA-PostCommodityOrder.md), nonzero when posted `IsPosted` / [0x0093](0x0093-CancelCommodityOrder.md))
    /// Wire: 64 bits.
    pub order_id: u64,
    /// `Item2.tbl` commodity item ID (`+0x08`, `CommodityOrder:GetItem`)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// unit quantity (`+0x0c`, `1..kMaxCommodityOrder` (`200`), `CommodityOrder:GetCount`)
    /// Wire: 32 bits.
    pub count: u32,
    /// limit/listing price per unit in Credits (`+0x10`, `CommodityOrder:GetPricePerUnit`)
    /// Wire: 64 bits.
    pub price_per_unit: u64,
    /// reserve price per unit in Credits (`+0x18`, set equal to `price_per_unit` by `CommodityOrder:SetPrices`, used by `GetReservePricePerUnit` and `GetTax`)
    /// Wire: 64 bits.
    pub reserve_price_per_unit: u64,
    /// `1` for buy order, `0` for sell order (`+0x20`, `CommodityOrder:IsBuy`)
    pub is_buy: bool,
    /// `1` for Buy Now / Sell Now market order, `0` for limit order (`+0x24`, `CommodityOrder:IsForceImmediate`)
    pub force_immediate: bool,
    /// UTC Windows `FILETIME` when listed (`+0x28`; `0` on C2S submit, read by `CommodityOrder:GetListTime`)
    /// Wire: 64 bits.
    pub list_time_filetime: u64,
    /// UTC Windows `FILETIME` when order expires (`+0x30`; `0` on C2S submit, read by `CommodityOrder:GetExpirationTime`)
    /// Wire: 64 bits.
    pub expiration_filetime: u64,
}

impl Wire for CommodityOrderRecord {
    const MIN_BITS: usize = 64 + 18 + 32 + 64 + 64 + 1 + 1 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.order_id, 64);
        w.write_uint(self.item_id as u64, 18, "CommodityOrderRecord.item_id")?;
        w.put(self.count as u64, 32);
        w.put(self.price_per_unit, 64);
        w.put(self.reserve_price_per_unit, 64);
        w.write_bool(self.is_buy);
        w.write_bool(self.force_immediate);
        w.put(self.list_time_filetime, 64);
        w.put(self.expiration_filetime, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_order_id = r.read_bits(64)?;
        let f_item_id = r.read_bits(18)? as u32;
        let f_count = r.read_bits(32)? as u32;
        let f_price_per_unit = r.read_bits(64)?;
        let f_reserve_price_per_unit = r.read_bits(64)?;
        let f_is_buy = r.read_bool()?;
        let f_force_immediate = r.read_bool()?;
        let f_list_time_filetime = r.read_bits(64)?;
        let f_expiration_filetime = r.read_bits(64)?;
        Ok(Self { order_id: f_order_id, item_id: f_item_id, count: f_count, price_per_unit: f_price_per_unit, reserve_price_per_unit: f_reserve_price_per_unit, is_buy: f_is_buy, force_immediate: f_force_immediate, list_time_filetime: f_list_time_filetime, expiration_filetime: f_expiration_filetime })
    }
}

/// Nested structure GuildIdentity.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildIdentity`); read FUN_1400852f0 / write FUN_140085170.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildIdentity {
    /// realm ID (`+0x00`; client C2S senders load `*(u32 *)(DAT_140c635f0 + 0x1680)`)
    /// Wire: 14 bits.
    pub realm_id: u16,
    /// 64-bit guild/circle/warparty/arena/community ID (`+0x08`, matched by `FUN_1405845f0`)
    /// Wire: 64 bits.
    pub guild_id: u64,
}

impl Wire for GuildIdentity {
    const MIN_BITS: usize = 14 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.realm_id as u64, 14, "GuildIdentity.realm_id")?;
        w.put(self.guild_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_realm_id = r.read_bits(14)? as u16;
        let f_guild_id = r.read_bits(64)?;
        Ok(Self { realm_id: f_realm_id, guild_id: f_guild_id })
    }
}

/// Nested structure VisualEffectInstance.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## VisualEffectInstance`); read FUN_1400959c0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisualEffectInstance {
    /// the effect's id, which ends it ([0x0784](0x0784-VisualEffectEnd.md)) (`+0x00`)
    /// Wire: 32 bits.
    pub instance_id: u32,
    /// the unit it is on, 0 for one at `position` (`+0x04`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// `VisualEffect.tbl` row (`+0x08`) ``
    /// Wire: 17 bits.
    pub visual_effect_id: u32,
    /// a second `VisualEffect.tbl` row, as `Spell4Visual.visualEffectIdSound` gives a spell's: whose sounds play (`+0x0c`) ``
    /// Wire: 17 bits.
    pub visual_effect_id_2: u32,
    /// `Spell4Visual.tbl` row whose `modelOffsetX/Y/Z` place the model (`+0x10`) ``
    /// Wire: 17 bits.
    pub spell4_visual_id: u32,
    /// not read by anything traced (`+0x14`)
    /// Wire: 32 bits.
    pub unknown_14: u32,
    /// where, with `unit_id` 0 (`+0x18..+0x20`, `FUN_1400a8a30`)
    pub position: Vector3,
}

impl Wire for VisualEffectInstance {
    const MIN_BITS: usize = 32 + 32 + 17 + 17 + 17 + 32 + <Vector3 as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.instance_id as u64, 32);
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.visual_effect_id as u64, 17, "VisualEffectInstance.visual_effect_id")?;
        w.write_uint(self.visual_effect_id_2 as u64, 17, "VisualEffectInstance.visual_effect_id_2")?;
        w.write_uint(self.spell4_visual_id as u64, 17, "VisualEffectInstance.spell4_visual_id")?;
        w.put(self.unknown_14 as u64, 32);
        self.position.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_instance_id = r.read_bits(32)? as u32;
        let f_unit_id = r.read_bits(32)? as u32;
        let f_visual_effect_id = r.read_bits(17)? as u32;
        let f_visual_effect_id_2 = r.read_bits(17)? as u32;
        let f_spell4_visual_id = r.read_bits(17)? as u32;
        let f_unknown_14 = r.read_bits(32)? as u32;
        let f_position = Vector3::decode(r)?;
        Ok(Self { instance_id: f_instance_id, unit_id: f_unit_id, visual_effect_id: f_visual_effect_id, visual_effect_id_2: f_visual_effect_id_2, spell4_visual_id: f_spell4_visual_id, unknown_14: f_unknown_14, position: f_position })
    }
}

/// Nested structure AccountFriendCharacter.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AccountFriendCharacter`); read FUN_14009c460.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountFriendCharacter {
    /// character name (`+0x00`, Lua `strCharacterName`)
    /// Wire: a wide string.
    pub character_name: WString,
    /// `(realm_id, character_id)` pair (`+0x08..+0x17`; `realm_id` resolves `strRealm` via `FUN_140014df0`)
    pub identity: ItemCharacterIdentity,
    /// `Class.tbl` row ID (`+0x18`, Lua `nClassId`)
    /// Wire: 14 bits.
    pub class_id: u16,
    /// `Race.tbl` row ID (`+0x1c`, Lua `nRaceId`)
    /// Wire: 14 bits.
    pub race_id: u16,
    /// `PlayerPathLib.PlayerPathType` (`+0x20`, Lua `nPathId`)
    /// Wire: 32 bits.
    pub path_id: u32,
    /// character level (`+0x24`, Lua `nLevel`)
    /// Wire: 32 bits.
    pub level: u32,
    /// `WorldZone.tbl` row ID (`+0x28`, resolves Lua `strWorldZone` via `DAT_140c63718`)
    /// Wire: 15 bits.
    pub world_zone_id: u16,
    /// `Faction2.tbl` row ID (`+0x2c`, Lua `nFactionId`)
    /// Wire: 14 bits.
    pub faction_id: u16,
}

impl Wire for AccountFriendCharacter {
    const MIN_BITS: usize = 8 + <ItemCharacterIdentity as Wire>::MIN_BITS + 14 + 14 + 32 + 32 + 15 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.character_name, "AccountFriendCharacter.character_name")?;
        self.identity.encode(w)?;
        w.write_uint(self.class_id as u64, 14, "AccountFriendCharacter.class_id")?;
        w.write_uint(self.race_id as u64, 14, "AccountFriendCharacter.race_id")?;
        w.put(self.path_id as u64, 32);
        w.put(self.level as u64, 32);
        w.write_uint(self.world_zone_id as u64, 15, "AccountFriendCharacter.world_zone_id")?;
        w.write_uint(self.faction_id as u64, 14, "AccountFriendCharacter.faction_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_name = r.read_wstring("AccountFriendCharacter.character_name")?;
        let f_identity = ItemCharacterIdentity::decode(r)?;
        let f_class_id = r.read_bits(14)? as u16;
        let f_race_id = r.read_bits(14)? as u16;
        let f_path_id = r.read_bits(32)? as u32;
        let f_level = r.read_bits(32)? as u32;
        let f_world_zone_id = r.read_bits(15)? as u16;
        let f_faction_id = r.read_bits(14)? as u16;
        Ok(Self { character_name: f_character_name, identity: f_identity, class_id: f_class_id, race_id: f_race_id, path_id: f_path_id, level: f_level, world_zone_id: f_world_zone_id, faction_id: f_faction_id })
    }
}

/// Nested structure AccountFriendInvite.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AccountFriendInvite`); read FUN_14009c2e0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountFriendInvite {
    /// 64-bit account invite ID (`+0x00`, Lua `nId`)
    /// Wire: 64 bits.
    pub invite_uuid: u64,
    /// 2-bit account invite source/type (`+0x08`, pushed as integer under Lua key `strInviteType`)
    /// Wire: 2 bits.
    pub invite_type: u8,
    /// inviter's account display name (`+0x10`, Lua `strDisplayName`)
    /// Wire: a wide string.
    pub display_name: WString,
    /// invite message/note (`+0x18`, Lua `strNote`)
    /// Wire: a wide string.
    pub note: WString,
    /// days remaining until invite expires (`+0x20`, `FUN_14006c1c0`, Lua `fDaysUntilExpired`)
    /// Wire: 32 bits.
    pub days_until_expired: f32,
    /// invite state flags (`+0x24`; bit `0` = seen, so Lua `bIsNew = (~flags & 1) != 0`; set locally by `AccountInviteMarkSeen` `FUN_1405df020`)
    /// Wire: 32 bits.
    pub flags: u32,
}

impl Wire for AccountFriendInvite {
    const MIN_BITS: usize = 64 + 2 + 8 + 8 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.invite_uuid, 64);
        w.write_uint(self.invite_type as u64, 2, "AccountFriendInvite.invite_type")?;
        w.write_wstring(&self.display_name, "AccountFriendInvite.display_name")?;
        w.write_wstring(&self.note, "AccountFriendInvite.note")?;
        w.write_f32(self.days_until_expired);
        w.put(self.flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_invite_uuid = r.read_bits(64)?;
        let f_invite_type = r.read_bits(2)? as u8;
        let f_display_name = r.read_wstring("AccountFriendInvite.display_name")?;
        let f_note = r.read_wstring("AccountFriendInvite.note")?;
        let f_days_until_expired = r.read_f32()?;
        let f_flags = r.read_bits(32)? as u32;
        Ok(Self { invite_uuid: f_invite_uuid, invite_type: f_invite_type, display_name: f_display_name, note: f_note, days_until_expired: f_days_until_expired, flags: f_flags })
    }
}

/// Nested structure AccountFriendEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AccountFriendEntry`); read FUN_14009c580.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountFriendEntry {
    /// session-scoped 32-bit account key matched by `0x0399`, `0x039A`, `0x039C`, `0x03AA`, `0x03AD`, `0x03B1`, and `0x03B2` (`+0x00`, stored at `entry + 0x20`)
    /// Wire: 32 bits.
    pub account_key: u32,
    /// 64-bit account friendship ID (`+0x08`, Lua `nId`, matched by `0x039D`, `0x03A4`, `0x03AE`, `0x03AF`, and `0x03B0`)
    /// Wire: 64 bits.
    pub friend_uuid: u64,
    /// friend's public status note (`+0x10`, Lua `strPublicNote`)
    /// Wire: a wide string.
    pub public_note: WString,
    /// days elapsed since last online (`+0x18`, `FUN_14006c1c0`; exposed as Lua `fLastOnline` when `character_count == 0`, else `0.0`)
    /// Wire: 32 bits.
    pub last_online_days: f32,
    /// local player's private note on this account friend (`+0x20`, Lua `strPrivateNote`)
    /// Wire: a wide string.
    pub private_note: WString,
    /// friend's public account display name (`+0x28`, exposed under Lua key `strCharacterName` on the top-level account table)
    /// Wire: a wide string.
    pub display_name: WString,
    /// `FriendshipLib.AccountPresenceState_*` (`+0x30`, `0` Available, `1` Away, `2` Busy, `3` Invisible; Lua `nPresenceState`)
    /// Wire: 3 bits.
    pub presence_state: u8,
    /// currently online WildStar characters (`*(+0x38)`, Lua `arCharacters`)
    /// Wire: a 32-bit count (`character_count`), then the elements.
    pub characters: Vec<AccountFriendCharacter>,
}

impl Wire for AccountFriendEntry {
    const MIN_BITS: usize = 32 + 64 + 8 + 32 + 8 + 8 + 3 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.account_key as u64, 32);
        w.put(self.friend_uuid, 64);
        w.write_wstring(&self.public_note, "AccountFriendEntry.public_note")?;
        w.write_f32(self.last_online_days);
        w.write_wstring(&self.private_note, "AccountFriendEntry.private_note")?;
        w.write_wstring(&self.display_name, "AccountFriendEntry.display_name")?;
        w.write_uint(self.presence_state as u64, 3, "AccountFriendEntry.presence_state")?;
        w.write_count(self.characters.len(), 32, "AccountFriendEntry.character_count")?;
        for e in self.characters.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_account_key = r.read_bits(32)? as u32;
        let f_friend_uuid = r.read_bits(64)?;
        let f_public_note = r.read_wstring("AccountFriendEntry.public_note")?;
        let f_last_online_days = r.read_f32()?;
        let f_private_note = r.read_wstring("AccountFriendEntry.private_note")?;
        let f_display_name = r.read_wstring("AccountFriendEntry.display_name")?;
        let f_presence_state = r.read_bits(3)? as u8;
        let n_character_count = r.read_count(32, <AccountFriendCharacter as Wire>::MIN_BITS, "AccountFriendEntry.character_count")?;
        let mut f_characters = Vec::with_capacity(n_character_count);
        for _ in 0..n_character_count { f_characters.push(AccountFriendCharacter::decode(r)?); }
        Ok(Self { account_key: f_account_key, friend_uuid: f_friend_uuid, public_note: f_public_note, last_online_days: f_last_online_days, private_note: f_private_note, display_name: f_display_name, presence_state: f_presence_state, characters: f_characters })
    }
}

/// Nested structure AccountFriendLocationEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AccountFriendLocationEntry`); read FUN_14009ca90.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountFriendLocationEntry {
    /// 64-bit account friendship ID (`+0x00`)
    /// Wire: 64 bits.
    pub friend_uuid: u64,
    /// `(realm_id, character_id)` of the online character whose zone changed (`+0x08..+0x17`)
    pub character: ItemCharacterIdentity,
    /// updated `WorldZone.tbl` row ID (`+0x18`)
    /// Wire: 15 bits.
    pub world_zone_id: u16,
}

impl Wire for AccountFriendLocationEntry {
    const MIN_BITS: usize = 64 + <ItemCharacterIdentity as Wire>::MIN_BITS + 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.friend_uuid, 64);
        self.character.encode(w)?;
        w.write_uint(self.world_zone_id as u64, 15, "AccountFriendLocationEntry.world_zone_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_friend_uuid = r.read_bits(64)?;
        let f_character = ItemCharacterIdentity::decode(r)?;
        let f_world_zone_id = r.read_bits(15)? as u16;
        Ok(Self { friend_uuid: f_friend_uuid, character: f_character, world_zone_id: f_world_zone_id })
    }
}

/// Nested structure GuildStandardPartGroup.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildStandardPartGroup`); read FUN_140090470 / write FUN_140090230.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildStandardPartGroup {
    /// `GuildStandardPart.tbl` row ID (`+0x00`, `maxid = 171`, Lua `idPart`)
    /// Wire: 14 bits.
    pub part_id: u16,
    /// primary `DyeColorRamp.tbl` ID (`+0x04`, Lua `idDye1`)
    /// Wire: 14 bits.
    pub dye_ramp_1: u16,
    /// secondary `DyeColorRamp.tbl` ID (`+0x08`, Lua `idDye2`)
    /// Wire: 14 bits.
    pub dye_ramp_2: u16,
    /// tertiary `DyeColorRamp.tbl` ID (`+0x0c`, Lua `idDye3`)
    /// Wire: 14 bits.
    pub dye_ramp_3: u16,
}

impl Wire for GuildStandardPartGroup {
    const MIN_BITS: usize = 14 + 14 + 14 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.part_id as u64, 14, "GuildStandardPartGroup.part_id")?;
        w.write_uint(self.dye_ramp_1 as u64, 14, "GuildStandardPartGroup.dye_ramp_1")?;
        w.write_uint(self.dye_ramp_2 as u64, 14, "GuildStandardPartGroup.dye_ramp_2")?;
        w.write_uint(self.dye_ramp_3 as u64, 14, "GuildStandardPartGroup.dye_ramp_3")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_part_id = r.read_bits(14)? as u16;
        let f_dye_ramp_1 = r.read_bits(14)? as u16;
        let f_dye_ramp_2 = r.read_bits(14)? as u16;
        let f_dye_ramp_3 = r.read_bits(14)? as u16;
        Ok(Self { part_id: f_part_id, dye_ramp_1: f_dye_ramp_1, dye_ramp_2: f_dye_ramp_2, dye_ramp_3: f_dye_ramp_3 })
    }
}

/// Nested structure GuildStandard.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildStandard`); read FUN_140090530 / write FUN_1400904f0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildStandard {
    /// background emblem layer (`+0x00..+0x0f`, Lua `tBackgroundIcon`)
    pub background_icon: GuildStandardPartGroup,
    /// foreground emblem layer (`+0x10..+0x1f`, Lua `tForegroundIcon`)
    pub foreground_icon: GuildStandardPartGroup,
    /// scan-line/trim layer (`+0x20..+0x2f`, Lua `tScanLines`)
    pub scan_lines: GuildStandardPartGroup,
}

impl Wire for GuildStandard {
    const MIN_BITS: usize = <GuildStandardPartGroup as Wire>::MIN_BITS + <GuildStandardPartGroup as Wire>::MIN_BITS + <GuildStandardPartGroup as Wire>::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.background_icon.encode(w)?;
        self.foreground_icon.encode(w)?;
        self.scan_lines.encode(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_background_icon = GuildStandardPartGroup::decode(r)?;
        let f_foreground_icon = GuildStandardPartGroup::decode(r)?;
        let f_scan_lines = GuildStandardPartGroup::decode(r)?;
        Ok(Self { background_icon: f_background_icon, foreground_icon: f_foreground_icon, scan_lines: f_scan_lines })
    }
}

/// Nested structure GuildCharterData.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildCharterData`); write FUN_140090e80.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildCharterData {
    /// `GuildLib.GuildType_*` (`+0x00`: `1` `Guild`, `2` `Circle`, `3` `WarParty`, `4` `ArenaTeam_2v2`, `5` `ArenaTeam_3v3`, `6` `ArenaTeam_5v5`, `7` `Community`)
    /// Wire: 4 bits.
    pub guild_type: u8,
    /// proposed organization name (`+0x08`, `FUN_140336040`)
    /// Wire: a wide string.
    pub name: WString,
    /// initial rank 1 (leader) title (`+0x10`, `FUN_140336040`)
    /// Wire: a wide string.
    pub master_rank_name: WString,
    /// initial rank 2 (council/officer) title (`+0x18`, `FUN_140336040`)
    /// Wire: a wide string.
    pub council_rank_name: WString,
    /// initial default member rank title (`+0x20`, `FUN_140336040`)
    /// Wire: a wide string.
    pub member_rank_name: WString,
    /// initial holomark/banner (`+0x28..+0x57`, `FUN_1400904f0`; zeroed for Circles/Arena/Communities)
    pub standard: GuildStandard,
    /// `1` when founding with alternate currency/token (`+0x58`, `FUN_1400a7250`)
    pub use_alternate_cost: bool,
}

impl Wire for GuildCharterData {
    const MIN_BITS: usize = 4 + 8 + 8 + 8 + 8 + <GuildStandard as Wire>::MIN_BITS + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.guild_type as u64, 4, "GuildCharterData.guild_type")?;
        w.write_wstring(&self.name, "GuildCharterData.name")?;
        w.write_wstring(&self.master_rank_name, "GuildCharterData.master_rank_name")?;
        w.write_wstring(&self.council_rank_name, "GuildCharterData.council_rank_name")?;
        w.write_wstring(&self.member_rank_name, "GuildCharterData.member_rank_name")?;
        self.standard.encode(w)?;
        w.write_bool(self.use_alternate_cost);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild_type = r.read_bits(4)? as u8;
        let f_name = r.read_wstring("GuildCharterData.name")?;
        let f_master_rank_name = r.read_wstring("GuildCharterData.master_rank_name")?;
        let f_council_rank_name = r.read_wstring("GuildCharterData.council_rank_name")?;
        let f_member_rank_name = r.read_wstring("GuildCharterData.member_rank_name")?;
        let f_standard = GuildStandard::decode(r)?;
        let f_use_alternate_cost = r.read_bool()?;
        Ok(Self { guild_type: f_guild_type, name: f_name, master_rank_name: f_master_rank_name, council_rank_name: f_council_rank_name, member_rank_name: f_member_rank_name, standard: f_standard, use_alternate_cost: f_use_alternate_cost })
    }
}

/// Nested structure GuildEventLogEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildEventLogEntry`); read FUN_140091140.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildEventLogEntry {
    /// unique 64-bit event log ID (`+0x00`, key in `guild + 0x338`, removed by [0x048A](0x048A-GuildEventLogRemoved.md))
    /// Wire: 64 bits.
    pub event_id: u64,
    /// `0..9` = `GuildLib.CodeEnumGuildEventType`; `1000` = bank money deposit (`uMoneyDeposit`); `1001` = bank money withdraw (`uMoneyWithdraw`); `2000` = bank repair withdraw (`uRepairWithdraw`); `>= 100000` = bank tab item log (`(event_type - 100000) % 1000`: `0` = `uItemDeposit`, `1` = `uItemWithdraw`) (`+0x08`)
    /// Wire: 17 bits.
    pub event_type: u32,
    /// raw 32-byte argument union (`+0x10..+0x2f`, `FUN_140337160`): `+0x10` `u64 actor_character_id` (resolved via character name cache `FUN_1403f82f0`), `+0x18` `u64 target_or_item_id` (`u32 Item2.tbl` ID for item logs), `+0x20` `u64 amount_or_stack` (`u64` Credits for money/repair logs, `u32` `nStack` for item logs), `+0x28` `u64 extra_arg`
    /// Wire: 32 raw bytes, unaligned.
    pub args_raw: [u8; 32],
    /// days offset of occurrence (`+0x30`, `FUN_14006c1c0`; negated as Lua `fOccuredAgoDays` in `GuildBankLog` or converted via `FUN_1401e82f0` to `FILETIME` at `entry + 0x38`)
    /// Wire: 32 bits.
    pub elapsed_days: f32,
}

impl Wire for GuildEventLogEntry {
    const MIN_BITS: usize = 64 + 17 + 256 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.event_id, 64);
        w.write_uint(self.event_type as u64, 17, "GuildEventLogEntry.event_type")?;
        w.write_bytes(&self.args_raw);
        w.write_f32(self.elapsed_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_event_id = r.read_bits(64)?;
        let f_event_type = r.read_bits(17)? as u32;
        let mut f_args_raw = [0u8; 32];
        r.read_bytes_into(&mut f_args_raw)?;
        let f_elapsed_days = r.read_f32()?;
        Ok(Self { event_id: f_event_id, event_type: f_event_type, args_raw: f_args_raw, elapsed_days: f_elapsed_days })
    }
}

/// Nested structure GuildRankData.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildRankData`); read FUN_1400901b0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildRankData {
    /// rank title (`+0x00`, `FUN_140336a40`, Lua `strName`; empty string marks `bValid = false`)
    /// Wire: a wide string.
    pub name: WString,
    /// `GuildPermission.tbl` bitmask (`+0x08`, unpacked into Lua permission boolean keys via `DAT_140c7e9c0`)
    /// Wire: 32 bits.
    pub permissions: u32,
    /// packed per-tab view/deposit/withdraw-limit bitfield across up to 10 tabs (`+0x10`)
    /// Wire: 64 bits.
    pub bank_tab_permissions: u64,
    /// daily Credits withdrawal limit for this rank (`+0x18`; `0xFFFFFFFFFFFFFFFF` = unlimited)
    /// Wire: 64 bits.
    pub bank_money_limit: u64,
    /// daily vendor-repair Credits limit for this rank (`+0x20`)
    /// Wire: 64 bits.
    pub bank_repair_limit: u64,
}

impl Wire for GuildRankData {
    const MIN_BITS: usize = 8 + 32 + 64 + 64 + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.name, "GuildRankData.name")?;
        w.put(self.permissions as u64, 32);
        w.put(self.bank_tab_permissions, 64);
        w.put(self.bank_money_limit, 64);
        w.put(self.bank_repair_limit, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_name = r.read_wstring("GuildRankData.name")?;
        let f_permissions = r.read_bits(32)? as u32;
        let f_bank_tab_permissions = r.read_bits(64)?;
        let f_bank_money_limit = r.read_bits(64)?;
        let f_bank_repair_limit = r.read_bits(64)?;
        Ok(Self { name: f_name, permissions: f_permissions, bank_tab_permissions: f_bank_tab_permissions, bank_money_limit: f_bank_money_limit, bank_repair_limit: f_bank_repair_limit })
    }
}

/// Nested structure GuildPerkRecord.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildPerkRecord`); read FUN_14008d430.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildPerkRecord {
    /// `GuildPerk.tbl` row ID (`+0x00`, `maxid = 38`)
    /// Wire: 14 bits.
    pub perk_id: u16,
    /// remaining active duration in days (`+0x04`, `FUN_14006c1c0`; converted on receipt to `FILETIME` deadline `now + remaining_days * 864000000000`)
    /// Wire: 32 bits.
    pub remaining_days: f32,
}

impl Wire for GuildPerkRecord {
    const MIN_BITS: usize = 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.perk_id as u64, 14, "GuildPerkRecord.perk_id")?;
        w.write_f32(self.remaining_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_perk_id = r.read_bits(14)? as u16;
        let f_remaining_days = r.read_f32()?;
        Ok(Self { perk_id: f_perk_id, remaining_days: f_remaining_days })
    }
}

/// Nested structure GuildPvpStats.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildPvpStats`); read FUN_140090790.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildPvpStats {
    /// team PvP wins (`+0x00` -> `guild + 0x200`, Lua `nWins`)
    /// Wire: 32 bits.
    pub wins: u32,
    /// team PvP losses (`+0x04` -> `guild + 0x1fc`, Lua `nLosses`)
    /// Wire: 32 bits.
    pub losses: u32,
    /// team PvP draws (`+0x08` -> `guild + 0x204`, Lua `nDraws`)
    /// Wire: 32 bits.
    pub draws: u32,
    /// current PvP team rating (`+0x0c` -> `guild + 0x208`, Lua `nRating`)
    /// Wire: 32 bits.
    pub rating: u32,
    /// unread by `FUN_14057b840` (`+0x10`, `[inferred]` season/rank stat)
    /// Wire: 32 bits.
    pub unknown_10: u32,
    /// unread by `FUN_14057b840` (`+0x14`, `[inferred]` season/rank stat)
    /// Wire: 32 bits.
    pub unknown_14: u32,
}

impl Wire for GuildPvpStats {
    const MIN_BITS: usize = 32 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.wins as u64, 32);
        w.put(self.losses as u64, 32);
        w.put(self.draws as u64, 32);
        w.put(self.rating as u64, 32);
        w.put(self.unknown_10 as u64, 32);
        w.put(self.unknown_14 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_wins = r.read_bits(32)? as u32;
        let f_losses = r.read_bits(32)? as u32;
        let f_draws = r.read_bits(32)? as u32;
        let f_rating = r.read_bits(32)? as u32;
        let f_unknown_10 = r.read_bits(32)? as u32;
        let f_unknown_14 = r.read_bits(32)? as u32;
        Ok(Self { wins: f_wins, losses: f_losses, draws: f_draws, rating: f_rating, unknown_10: f_unknown_10, unknown_14: f_unknown_14 })
    }
}

/// Nested structure GuildInfo.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildInfo`); read FUN_140090840.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildInfo {
    /// unique 64-bit guild/circle/warparty/arena/community ID (`+0x00` -> `guild + 0x00`)
    /// Wire: 64 bits.
    pub guild_id: u64,
    /// organization display name (`+0x08` -> `guild + 0x08`, `Game.Guild:GetName`)
    /// Wire: a wide string.
    pub name: WString,
    /// guild flags bitmask (`+0x10` -> `guild + 0x14`, `Game.Guild:GetFlags`: bit `0` tax, bit `2` council vote, etc.)
    /// Wire: 32 bits.
    pub flags: u32,
    /// `GuildLib.GuildType_*` (`+0x14` -> `guild + 0x10`: `1` `Guild`, `2` `Circle`, `3` `WarParty`, `4..6` `ArenaTeam_2v2/3v3/5v5`, `7` `Community`)
    /// Wire: 4 bits.
    pub guild_type: u8,
    /// 10 rank definitions (`+0x18..+0x1a7`, `FUN_1400901b0` -> `guild + 0x18..+0x1a7`)
    /// Wire: 10 `GuildRankData`.
    pub ranks: [GuildRankData; 10],
    /// 3-layer banner/holomark (`+0x1a8..+0x1d7`, `FUN_140090530` -> `guild + 0x1a8..+0x1d7`)
    pub standard: GuildStandard,
    /// total roster count (`+0x1d8` -> `guild + 0x1d8`, `Game.Guild:GetMemberCount`)
    /// Wire: 32 bits.
    pub member_count: u32,
    /// currently online roster count (`+0x1dc` -> `guild + 0x1e0`, `Game.Guild:GetOnlineMemberCount`)
    /// Wire: 32 bits.
    pub online_member_count: u32,
    /// current guild influence (`+0x1e0` -> `guild + 0x1e8`, `Game.Guild:GetInfluence`)
    /// Wire: 32 bits.
    pub influence: u32,
    /// remaining weekly bonus influence (`+0x1e4` -> `guild + 0x1ec`, `Game.Guild:GetBonusInfluenceRemaining`)
    /// Wire: 32 bits.
    pub bonus_influence_remaining: u32,
    /// guild bank balance in Credits (`+0x1e8` -> `guild + 0x1f0`, `Game.Guild:GetMoney`)
    /// Wire: 64 bits.
    pub bank_money: u64,
    /// Warparty War Coins balance (`+0x1f0` -> `guild + 0x1f8`, `Game.Guild:GetWarCoins`)
    /// Wire: 32 bits.
    pub war_coins: u32,
    /// unlocked bank tab count (`+0x1f4`, clamped to `<= 10`; allocates `GameFormula` `644` = `128` slots per tab in `guild + 0x270`)
    /// Wire: 32 bits.
    pub bank_tab_count: u32,
    /// 10 bank tab names (`+0x1f8..+0x247`, `FUN_140336a40` -> `tab[i] + 0x18`, `Game.Guild:GetBankTabName`)
    /// Wire: 10 wide strings.
    pub bank_tab_names: [WString; 10],
    /// 128-bit (`u64[2]`) unlocked `GuildPerk.tbl` bitmap (`+0x248..+0x257`, `FUN_140337160` -> `guild + 0x210..+0x21f`)
    /// Wire: 16 raw bytes, unaligned.
    pub unlocked_perks_bitmap: [u8; 16],
    /// currently active perks (`*(+0x260)`, `FUN_14008d430` -> `guild + 0x240`)
    /// Wire: a 32-bit count (`active_perk_count`), then the elements.
    pub active_perks: Vec<GuildPerkRecord>,
    /// Message of the Day (`+0x268` -> `guild + 0x220`, `Game.Guild:GetMessageOfTheDay`)
    /// Wire: a wide string.
    pub message_of_the_day: WString,
    /// guild info text (`+0x270` -> `guild + 0x228`, `Game.Guild:GetInfoMessage`)
    /// Wire: a wide string.
    pub info_message: WString,
    /// `GuildLib.GuildQueueState_*` (`+0x278` -> `guild + 0x230`: `0` `Normal`, `2` `Queuing`, `4` `CanLock`, `5` `Locked`, `6` `InBattle`)
    /// Wire: 3 bits.
    pub queue_state: u8,
    /// Warparty / Arena Team PvP stats (`+0x27c..+0x293`, `FUN_140090790`)
    pub pvp_stats: GuildPvpStats,
    /// days offset converted by `FUN_1401e82f0` to a `FILETIME` at `guild + 0x238` (`+0x294`, `FUN_14006c1c0`, read by `Game.Guild:GetCreationDate` via `FUN_1401e83a0`)
    /// Wire: 32 bits.
    pub creation_offset_days: f32,
}

impl Wire for GuildInfo {
    const MIN_BITS: usize = 64 + 8 + 32 + 4 + 10 * (<GuildRankData as Wire>::MIN_BITS) + <GuildStandard as Wire>::MIN_BITS + 32 + 32 + 32 + 32 + 64 + 32 + 32 + 10 * (8) + 128 + 32 + 8 + 8 + 3 + <GuildPvpStats as Wire>::MIN_BITS + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.guild_id, 64);
        w.write_wstring(&self.name, "GuildInfo.name")?;
        w.put(self.flags as u64, 32);
        w.write_uint(self.guild_type as u64, 4, "GuildInfo.guild_type")?;
        for e in self.ranks.iter() {
            (*e).encode(w)?;
        }
        self.standard.encode(w)?;
        w.put(self.member_count as u64, 32);
        w.put(self.online_member_count as u64, 32);
        w.put(self.influence as u64, 32);
        w.put(self.bonus_influence_remaining as u64, 32);
        w.put(self.bank_money, 64);
        w.put(self.war_coins as u64, 32);
        w.put(self.bank_tab_count as u64, 32);
        for e in self.bank_tab_names.iter() {
            w.write_wstring(e, "GuildInfo.bank_tab_names")?;
        }
        w.write_bytes(&self.unlocked_perks_bitmap);
        w.write_count(self.active_perks.len(), 32, "GuildInfo.active_perk_count")?;
        for e in self.active_perks.iter() {
            (*e).encode(w)?;
        }
        w.write_wstring(&self.message_of_the_day, "GuildInfo.message_of_the_day")?;
        w.write_wstring(&self.info_message, "GuildInfo.info_message")?;
        w.write_uint(self.queue_state as u64, 3, "GuildInfo.queue_state")?;
        self.pvp_stats.encode(w)?;
        w.write_f32(self.creation_offset_days);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild_id = r.read_bits(64)?;
        let f_name = r.read_wstring("GuildInfo.name")?;
        let f_flags = r.read_bits(32)? as u32;
        let f_guild_type = r.read_bits(4)? as u8;
        let f_ranks = [GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?, GuildRankData::decode(r)?];
        let f_standard = GuildStandard::decode(r)?;
        let f_member_count = r.read_bits(32)? as u32;
        let f_online_member_count = r.read_bits(32)? as u32;
        let f_influence = r.read_bits(32)? as u32;
        let f_bonus_influence_remaining = r.read_bits(32)? as u32;
        let f_bank_money = r.read_bits(64)?;
        let f_war_coins = r.read_bits(32)? as u32;
        let f_bank_tab_count = r.read_bits(32)? as u32;
        let f_bank_tab_names = [r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?, r.read_wstring("GuildInfo.bank_tab_names")?];
        let mut f_unlocked_perks_bitmap = [0u8; 16];
        r.read_bytes_into(&mut f_unlocked_perks_bitmap)?;
        let n_active_perk_count = r.read_count(32, <GuildPerkRecord as Wire>::MIN_BITS, "GuildInfo.active_perk_count")?;
        let mut f_active_perks = Vec::with_capacity(n_active_perk_count);
        for _ in 0..n_active_perk_count { f_active_perks.push(GuildPerkRecord::decode(r)?); }
        let f_message_of_the_day = r.read_wstring("GuildInfo.message_of_the_day")?;
        let f_info_message = r.read_wstring("GuildInfo.info_message")?;
        let f_queue_state = r.read_bits(3)? as u8;
        let f_pvp_stats = GuildPvpStats::decode(r)?;
        let f_creation_offset_days = r.read_f32()?;
        Ok(Self { guild_id: f_guild_id, name: f_name, flags: f_flags, guild_type: f_guild_type, ranks: f_ranks, standard: f_standard, member_count: f_member_count, online_member_count: f_online_member_count, influence: f_influence, bonus_influence_remaining: f_bonus_influence_remaining, bank_money: f_bank_money, war_coins: f_war_coins, bank_tab_count: f_bank_tab_count, bank_tab_names: f_bank_tab_names, unlocked_perks_bitmap: f_unlocked_perks_bitmap, active_perks: f_active_perks, message_of_the_day: f_message_of_the_day, info_message: f_info_message, queue_state: f_queue_state, pvp_stats: f_pvp_stats, creation_offset_days: f_creation_offset_days })
    }
}

/// Nested structure GuildMemberEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildMemberEntry`); read FUN_140090590.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildMemberEntry {
    /// member `(realm_id, character_id)` (`+0x00..+0x0f`; matched against `guild + 0x318/+0x320` for local-player fields)
    pub identity: ItemCharacterIdentity,
    /// 0-based rank slot `0..9` (`+0x10`; exposed 1-based as Lua `nRank = rank_index + 1` and `Game.Guild:GetMyRank`)
    /// Wire: 32 bits.
    pub rank_index: u32,
    /// character name (`+0x18`, `FUN_140336a40`, Lua `strName`)
    /// Wire: a wide string.
    pub name: WString,
    /// gender (`+0x20`; `1` selects female `Class.tbl` name `+0x14`, else male `+0x10` for Lua `strClass`)
    /// Wire: 2 bits.
    pub gender: u8,
    /// `Class.tbl` row ID (`+0x24`, Lua `eClass` and `strClass`)
    /// Wire: 32 bits.
    pub class_id: u32,
    /// `PlayerPathLib.PlayerPathType` (`+0x28`, `0..3`, Lua `ePathType`)
    /// Wire: 32 bits.
    pub path_id: u32,
    /// character level (`+0x2c`, Lua `nLevel`)
    /// Wire: 32 bits.
    pub level: u32,
    /// `0.0` while online, else days elapsed/offset (`+0x30`, `FUN_14006c1c0`, Lua `fLastOnline`)
    /// Wire: 32 bits.
    pub last_online_days: f32,
    /// personal team PvP wins (`+0x34`, Lua `nPvPWins` and `GetMyPvpRatings().nWins`)
    /// Wire: 32 bits.
    pub pvp_wins: u32,
    /// personal team PvP losses (`+0x38`, Lua `nPvPLosses` and `GetMyPvpRatings().nLosses`)
    /// Wire: 32 bits.
    pub pvp_losses: u32,
    /// personal team PvP draws (`+0x3c`, stored at `member + 0x40` and `guild + 0x310`; note client bug in `FUN_1405808c0` reads `member + 0x3c` `pvp_losses` again for `nPvPDraws`)
    /// Wire: 32 bits.
    pub pvp_draws: u32,
    /// member note (`+0x40`, `FUN_140336a40`, Lua `strNote`)
    /// Wire: a wide string.
    pub note: WString,
    /// member flags (`+0x48`; bit `1` = `0x02` sets `guild + 0x37c` for local player, read by `Game.Guild:GetMyRecruitmentAvailability`)
    /// Wire: 32 bits.
    pub member_flags: u32,
    /// Housing Community reserved plot index (`+0x4c`, Lua `nCommunityReservedPlotIndex`)
    /// Wire: 32 bits.
    pub community_reserved_plot_index: u32,
}

impl Wire for GuildMemberEntry {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 32 + 8 + 2 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 8 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.identity.encode(w)?;
        w.put(self.rank_index as u64, 32);
        w.write_wstring(&self.name, "GuildMemberEntry.name")?;
        w.write_uint(self.gender as u64, 2, "GuildMemberEntry.gender")?;
        w.put(self.class_id as u64, 32);
        w.put(self.path_id as u64, 32);
        w.put(self.level as u64, 32);
        w.write_f32(self.last_online_days);
        w.put(self.pvp_wins as u64, 32);
        w.put(self.pvp_losses as u64, 32);
        w.put(self.pvp_draws as u64, 32);
        w.write_wstring(&self.note, "GuildMemberEntry.note")?;
        w.put(self.member_flags as u64, 32);
        w.put(self.community_reserved_plot_index as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_identity = ItemCharacterIdentity::decode(r)?;
        let f_rank_index = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("GuildMemberEntry.name")?;
        let f_gender = r.read_bits(2)? as u8;
        let f_class_id = r.read_bits(32)? as u32;
        let f_path_id = r.read_bits(32)? as u32;
        let f_level = r.read_bits(32)? as u32;
        let f_last_online_days = r.read_f32()?;
        let f_pvp_wins = r.read_bits(32)? as u32;
        let f_pvp_losses = r.read_bits(32)? as u32;
        let f_pvp_draws = r.read_bits(32)? as u32;
        let f_note = r.read_wstring("GuildMemberEntry.note")?;
        let f_member_flags = r.read_bits(32)? as u32;
        let f_community_reserved_plot_index = r.read_bits(32)? as u32;
        Ok(Self { identity: f_identity, rank_index: f_rank_index, name: f_name, gender: f_gender, class_id: f_class_id, path_id: f_path_id, level: f_level, last_online_days: f_last_online_days, pvp_wins: f_pvp_wins, pvp_losses: f_pvp_losses, pvp_draws: f_pvp_draws, note: f_note, member_flags: f_member_flags, community_reserved_plot_index: f_community_reserved_plot_index })
    }
}

/// Nested structure GuildBankWithdrawLimits.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildBankWithdrawLimits`); read FUN_140090730.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildBankWithdrawLimits {
    /// Credits withdrawn today by local player (`+0x00` -> `guild + 0x260`, `Game.Guild:GetBankMoneyWithdrawnToday`)
    /// Wire: 64 bits.
    pub money_withdrawn_today: u64,
    /// raw 40-byte block (`+0x08..+0x2f`, `FUN_140337160`): items withdrawn today per bank tab `0..9` (`tab[i] + 0x20`, `Game.Guild:GetBankTabItemWithdrawnToday`)
    /// Wire: 10 32-bit values.
    pub tab_items_withdrawn_today: [u32; 10],
    /// repair Credits used today by local player (`+0x30` -> `guild + 0x268`, `Game.Guild:GetBankMoneyRepairToday`)
    /// Wire: 64 bits.
    pub repair_money_used_today: u64,
}

impl Wire for GuildBankWithdrawLimits {
    const MIN_BITS: usize = 64 + 10 * (32) + 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.money_withdrawn_today, 64);
        for e in self.tab_items_withdrawn_today.iter() {
            w.put(*e as u64, 32);
        }
        w.put(self.repair_money_used_today, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_money_withdrawn_today = r.read_bits(64)?;
        let f_tab_items_withdrawn_today = [r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32, r.read_bits(32)? as u32];
        let f_repair_money_used_today = r.read_bits(64)?;
        Ok(Self { money_withdrawn_today: f_money_withdrawn_today, tab_items_withdrawn_today: f_tab_items_withdrawn_today, repair_money_used_today: f_repair_money_used_today })
    }
}

/// Nested structure GuildIdEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GuildIdEntry`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GuildIdEntry {
    /// 64-bit guild/circle/warparty/arena/community ID (`unit + 0xa0`, queried by `Game.Guild:IsUnitMember`)
    /// Wire: 64 bits.
    pub guild_id: u64,
}

impl Wire for GuildIdEntry {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.guild_id, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_guild_id = r.read_bits(64)?;
        Ok(Self { guild_id: f_guild_id })
    }
}

/// Nested structure ItemAuctionRecord.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## ItemAuctionRecord`); read FUN_140099c90.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemAuctionRecord {
    /// unique 64-bit auction ID (`+0x00`, echoed in [0x0094](0x0094-CancelItemAuction.md) and [0x055E](0x055E-PlaceItemAuctionBid.md))
    /// Wire: 64 bits.
    pub auction_id: u64,
    /// seller `character_id` (`+0x08`, compared against `DAT_140c635f0 + 0x16a0` in `ItemAuction:IsOwned`)
    /// Wire: 64 bits.
    pub owner_character_id: u64,
    /// minimum acceptable bid in Credits (`+0x10`, `ItemAuction:GetMinBid`)
    /// Wire: 64 bits.
    pub min_bid: u64,
    /// buyout price in Credits, or `0` for bid-only (`+0x18`, `ItemAuction:GetBuyoutPrice`)
    /// Wire: 64 bits.
    pub buyout_price: u64,
    /// highest current bid in Credits, or `0` if unbid (`+0x20`, `ItemAuction:GetCurrentBid`)
    /// Wire: 64 bits.
    pub current_bid: u64,
    /// leading bidder `character_id`, or `0` (`+0x28`, compared against `DAT_140c635f0 + 0x16a0` in `ItemAuction:IsTopBidder`)
    /// Wire: 64 bits.
    pub top_bidder_character_id: u64,
    /// seconds remaining until expiration (`+0x30`; `FUN_1406a0620` computes `expiration_filetime = GetSystemTimeAsFileTime() + time_remaining_sec * 10000000` for `GetExpirationTime` and `GetTimeRemainingEnum`)
    /// Wire: 64 bits.
    pub time_remaining_sec: u64,
    /// `Item2.tbl` row ID (`+0x38`, `ItemAuction:GetItem`)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// stack count (`+0x3c`, `ItemAuction:GetCount`)
    /// Wire: 32 bits.
    pub stack_count: u32,
    /// crafted schematic ID, or `0` (`+0x40`, unpacked in `FUN_1406a1530` like `MailAttachmentRecord.schematic_id`)
    /// Wire: 18 bits.
    pub schematic_id: u32,
    /// raw `microchip_count * 4` byte array of socketed rune `Item2.tbl` / microchip IDs (`*(+0x48)`, `FUN_140337160`)
    /// Wire: a 3-bit count (`microchip_count`), then the elements.
    pub microchips: Vec<u32>,
    /// per-instance stat/special roll (`+0x50`, low 56 bits + top 8 bits unpacked in `FUN_1406a1530`, same as `ItemRecord.unknown_28`)
    /// Wire: 64 bits.
    pub random_stat_data: u64,
    /// packed rune socket layout (`+0x58`, bits `0..2`, `3..5`, bit `6`, and `8 x 3`b socket types `7..30`, same as `ItemRecord.rune_layout`)
    /// Wire: 32 bits.
    pub rune_socket_types: u32,
    /// packed dyes (`+0x60`, 4-bit mask + `3 x 10`b dye IDs, same as `ItemRecord.unknown_38`)
    /// Wire: 64 bits.
    pub dye_data: u64,
    /// trailing 32-bit word (`+0x68`, unread by `FUN_1406a1530`)
    /// Wire: 32 bits.
    pub unknown_68: u32,
}

impl Wire for ItemAuctionRecord {
    const MIN_BITS: usize = 64 + 64 + 64 + 64 + 64 + 64 + 64 + 18 + 32 + 18 + 3 + 64 + 32 + 64 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.auction_id, 64);
        w.put(self.owner_character_id, 64);
        w.put(self.min_bid, 64);
        w.put(self.buyout_price, 64);
        w.put(self.current_bid, 64);
        w.put(self.top_bidder_character_id, 64);
        w.put(self.time_remaining_sec, 64);
        w.write_uint(self.item_id as u64, 18, "ItemAuctionRecord.item_id")?;
        w.put(self.stack_count as u64, 32);
        w.write_uint(self.schematic_id as u64, 18, "ItemAuctionRecord.schematic_id")?;
        w.write_count(self.microchips.len(), 3, "ItemAuctionRecord.microchip_count")?;
        for e in self.microchips.iter() {
            w.write_uint(*e as u64, 32, "ItemAuctionRecord.microchips")?;
        }
        w.put(self.random_stat_data, 64);
        w.put(self.rune_socket_types as u64, 32);
        w.put(self.dye_data, 64);
        w.put(self.unknown_68 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_auction_id = r.read_bits(64)?;
        let f_owner_character_id = r.read_bits(64)?;
        let f_min_bid = r.read_bits(64)?;
        let f_buyout_price = r.read_bits(64)?;
        let f_current_bid = r.read_bits(64)?;
        let f_top_bidder_character_id = r.read_bits(64)?;
        let f_time_remaining_sec = r.read_bits(64)?;
        let f_item_id = r.read_bits(18)? as u32;
        let f_stack_count = r.read_bits(32)? as u32;
        let f_schematic_id = r.read_bits(18)? as u32;
        let n_microchip_count = r.read_count(3, 32, "ItemAuctionRecord.microchip_count")?;
        let mut f_microchips = Vec::with_capacity(n_microchip_count);
        for _ in 0..n_microchip_count { f_microchips.push(r.read_bits(32)? as u32); }
        let f_random_stat_data = r.read_bits(64)?;
        let f_rune_socket_types = r.read_bits(32)? as u32;
        let f_dye_data = r.read_bits(64)?;
        let f_unknown_68 = r.read_bits(32)? as u32;
        Ok(Self { auction_id: f_auction_id, owner_character_id: f_owner_character_id, min_bid: f_min_bid, buyout_price: f_buyout_price, current_bid: f_current_bid, top_bidder_character_id: f_top_bidder_character_id, time_remaining_sec: f_time_remaining_sec, item_id: f_item_id, stack_count: f_stack_count, schematic_id: f_schematic_id, microchips: f_microchips, random_stat_data: f_random_stat_data, rune_socket_types: f_rune_socket_types, dye_data: f_dye_data, unknown_68: f_unknown_68 })
    }
}

/// Nested structure KeyBindingEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## KeyBindingEntry`); read FUN_14008c9d0 / write FUN_14008c6f0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyBindingEntry {
    /// input action ID (`+0x00`, action table at `*(world+0x7588)`)
    /// Wire: 14 bits.
    pub action_id: u16,
    /// binding slot 0 device or input type (`+0x04`, action entry `+0x9c`)
    /// Wire: 32 bits.
    pub slot0_device: u32,
    /// binding slot 1 device or input type (`+0x08`, action entry `+0xb8`)
    /// Wire: 32 bits.
    pub slot1_device: u32,
    /// binding slot 2 device or input type (`+0x0c`, action entry `+0xd4`)
    /// Wire: 32 bits.
    pub slot2_device: u32,
    /// binding slot 0 key or button code (`+0x10`, action entry `+0xa4`)
    /// Wire: 32 bits.
    pub slot0_code: u32,
    /// binding slot 1 key or button code (`+0x14`, action entry `+0xc0`)
    /// Wire: 32 bits.
    pub slot1_code: u32,
    /// binding slot 2 key or button code (`+0x18`, action entry `+0xdc`)
    /// Wire: 32 bits.
    pub slot2_code: u32,
    /// binding slot 0 modifier bitmask (`+0x1c`, action entry `+0xa0`)
    /// Wire: 32 bits.
    pub slot0_modifiers: u32,
    /// binding slot 1 modifier bitmask (`+0x20`, action entry `+0xbc`)
    /// Wire: 32 bits.
    pub slot1_modifiers: u32,
    /// binding slot 2 modifier bitmask (`+0x24`, action entry `+0xd8`)
    /// Wire: 32 bits.
    pub slot2_modifiers: u32,
    /// zeroed on C2S write by `FUN_1404db030` (`+0x28`)
    /// Wire: 32 bits.
    pub reserved_28: u32,
    /// zeroed on C2S write by `FUN_1404db030` (`+0x2c`)
    /// Wire: 32 bits.
    pub reserved_2c: u32,
    /// zeroed on C2S write by `FUN_1404db030` (`+0x30`)
    /// Wire: 32 bits.
    pub reserved_30: u32,
}

impl Wire for KeyBindingEntry {
    const MIN_BITS: usize = 14 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.action_id as u64, 14, "KeyBindingEntry.action_id")?;
        w.put(self.slot0_device as u64, 32);
        w.put(self.slot1_device as u64, 32);
        w.put(self.slot2_device as u64, 32);
        w.put(self.slot0_code as u64, 32);
        w.put(self.slot1_code as u64, 32);
        w.put(self.slot2_code as u64, 32);
        w.put(self.slot0_modifiers as u64, 32);
        w.put(self.slot1_modifiers as u64, 32);
        w.put(self.slot2_modifiers as u64, 32);
        w.put(self.reserved_28 as u64, 32);
        w.put(self.reserved_2c as u64, 32);
        w.put(self.reserved_30 as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_action_id = r.read_bits(14)? as u16;
        let f_slot0_device = r.read_bits(32)? as u32;
        let f_slot1_device = r.read_bits(32)? as u32;
        let f_slot2_device = r.read_bits(32)? as u32;
        let f_slot0_code = r.read_bits(32)? as u32;
        let f_slot1_code = r.read_bits(32)? as u32;
        let f_slot2_code = r.read_bits(32)? as u32;
        let f_slot0_modifiers = r.read_bits(32)? as u32;
        let f_slot1_modifiers = r.read_bits(32)? as u32;
        let f_slot2_modifiers = r.read_bits(32)? as u32;
        let f_reserved_28 = r.read_bits(32)? as u32;
        let f_reserved_2c = r.read_bits(32)? as u32;
        let f_reserved_30 = r.read_bits(32)? as u32;
        Ok(Self { action_id: f_action_id, slot0_device: f_slot0_device, slot1_device: f_slot1_device, slot2_device: f_slot2_device, slot0_code: f_slot0_code, slot1_code: f_slot1_code, slot2_code: f_slot2_code, slot0_modifiers: f_slot0_modifiers, slot1_modifiers: f_slot1_modifiers, slot2_modifiers: f_slot2_modifiers, reserved_28: f_reserved_28, reserved_2c: f_reserved_2c, reserved_30: f_reserved_30 })
    }
}

/// Nested structure LeaderboardTeamMember.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## LeaderboardTeamMember`); read FUN_1400a3050.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LeaderboardTeamMember {
    /// team member character name (`+0x00`, `FUN_140336a40`, Lua `strName`)
    /// Wire: a wide string.
    pub name: WString,
    /// `Class.tbl` row ID (`+0x08`, Lua `eClass`)
    /// Wire: 5 bits.
    pub class_id: u8,
}

impl Wire for LeaderboardTeamMember {
    const MIN_BITS: usize = 8 + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.name, "LeaderboardTeamMember.name")?;
        w.write_uint(self.class_id as u64, 5, "LeaderboardTeamMember.class_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_name = r.read_wstring("LeaderboardTeamMember.name")?;
        let f_class_id = r.read_bits(5)? as u8;
        Ok(Self { name: f_name, class_id: f_class_id })
    }
}

/// Nested structure PveLeaderboardEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PveLeaderboardEntry`); read FUN_1400a32e0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PveLeaderboardEntry {
    /// entry character ID (`+0x00`; compared against local player `character_id` to populate `tOwnEntry`)
    /// Wire: 64 bits.
    pub character_id: u64,
    /// `Class.tbl` row ID (`+0x08`, Lua `eClass`)
    /// Wire: 5 bits.
    pub class_id: u8,
    /// `MatchingGameMap.tbl` row ID (`+0x0c`, internal `+0x10`, Lua `nMgMapId`)
    /// Wire: 32 bits.
    pub matching_map_id: u32,
    /// Prime difficulty tier (`+0x10`, internal `+0x18`, Lua `nPrimeLevel`)
    /// Wire: 32 bits.
    pub prime_level: u32,
    /// medal tier `PublicEventsLib.PublicEventRewardTier_*` (`+0x14`, internal `+0x1c`, Lua `nRewardedTier`)
    /// Wire: 32 bits.
    pub rewarded_tier: u32,
    /// run completion time in milliseconds (`+0x18`, internal `+0x20`, Lua `nCompletionTimeMS`)
    /// Wire: 32 bits.
    pub completion_time_ms: u32,
    /// current 1-based leaderboard rank (`+0x1c`, internal `+0x24`, Lua `nRank`)
    /// Wire: 32 bits.
    pub rank: u32,
    /// previous snapshot rank, or `0` if previously unranked (`+0x20`, internal `+0x28`, Lua `nLastRank`)
    /// Wire: 32 bits.
    pub last_rank: u32,
    /// character display name (`+0x28`, internal `+0x30`, Lua `strName`)
    /// Wire: a wide string.
    pub name: WString,
    /// party members in the run (`*(+0x38)`, Lua `tTeamMembers`)
    /// Wire: a 32-bit count (`team_member_count`), then the elements.
    pub team_members: Vec<LeaderboardTeamMember>,
}

impl Wire for PveLeaderboardEntry {
    const MIN_BITS: usize = 64 + 5 + 32 + 32 + 32 + 32 + 32 + 32 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id, 64);
        w.write_uint(self.class_id as u64, 5, "PveLeaderboardEntry.class_id")?;
        w.put(self.matching_map_id as u64, 32);
        w.put(self.prime_level as u64, 32);
        w.put(self.rewarded_tier as u64, 32);
        w.put(self.completion_time_ms as u64, 32);
        w.put(self.rank as u64, 32);
        w.put(self.last_rank as u64, 32);
        w.write_wstring(&self.name, "PveLeaderboardEntry.name")?;
        w.write_count(self.team_members.len(), 32, "PveLeaderboardEntry.team_member_count")?;
        for e in self.team_members.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)?;
        let f_class_id = r.read_bits(5)? as u8;
        let f_matching_map_id = r.read_bits(32)? as u32;
        let f_prime_level = r.read_bits(32)? as u32;
        let f_rewarded_tier = r.read_bits(32)? as u32;
        let f_completion_time_ms = r.read_bits(32)? as u32;
        let f_rank = r.read_bits(32)? as u32;
        let f_last_rank = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("PveLeaderboardEntry.name")?;
        let n_team_member_count = r.read_count(32, <LeaderboardTeamMember as Wire>::MIN_BITS, "PveLeaderboardEntry.team_member_count")?;
        let mut f_team_members = Vec::with_capacity(n_team_member_count);
        for _ in 0..n_team_member_count { f_team_members.push(LeaderboardTeamMember::decode(r)?); }
        Ok(Self { character_id: f_character_id, class_id: f_class_id, matching_map_id: f_matching_map_id, prime_level: f_prime_level, rewarded_tier: f_rewarded_tier, completion_time_ms: f_completion_time_ms, rank: f_rank, last_rank: f_last_rank, name: f_name, team_members: f_team_members })
    }
}

/// Nested structure PvpLeaderboardEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PvpLeaderboardEntry`); read FUN_1400a30a0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpLeaderboardEntry {
    /// entry character ID (`+0x00`; compared against local player `character_id` to populate `tOwnEntry`)
    /// Wire: 64 bits.
    pub character_id: u64,
    /// `Class.tbl` row ID (`+0x08`, Lua `eClass`)
    /// Wire: 5 bits.
    pub class_id: u8,
    /// PvP rating score (`+0x0c`, Lua `nRating`)
    /// Wire: 32 bits.
    pub rating: u32,
    /// current 1-based leaderboard rank (`+0x10`, Lua `nRank`)
    /// Wire: 32 bits.
    pub rank: u32,
    /// previous snapshot rank, or `0` if previously unranked (`+0x14`, Lua `nLastRank`)
    /// Wire: 32 bits.
    pub last_rank: u32,
    /// character or arena team display name (`+0x18`, Lua `strName`)
    /// Wire: a wide string.
    pub name: WString,
    /// arena team members (`*(+0x28)`, Lua `tTeamMembers`)
    /// Wire: a 32-bit count (`team_member_count`), then the elements.
    pub team_members: Vec<LeaderboardTeamMember>,
}

impl Wire for PvpLeaderboardEntry {
    const MIN_BITS: usize = 64 + 5 + 32 + 32 + 32 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.character_id, 64);
        w.write_uint(self.class_id as u64, 5, "PvpLeaderboardEntry.class_id")?;
        w.put(self.rating as u64, 32);
        w.put(self.rank as u64, 32);
        w.put(self.last_rank as u64, 32);
        w.write_wstring(&self.name, "PvpLeaderboardEntry.name")?;
        w.write_count(self.team_members.len(), 32, "PvpLeaderboardEntry.team_member_count")?;
        for e in self.team_members.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character_id = r.read_bits(64)?;
        let f_class_id = r.read_bits(5)? as u8;
        let f_rating = r.read_bits(32)? as u32;
        let f_rank = r.read_bits(32)? as u32;
        let f_last_rank = r.read_bits(32)? as u32;
        let f_name = r.read_wstring("PvpLeaderboardEntry.name")?;
        let n_team_member_count = r.read_count(32, <LeaderboardTeamMember as Wire>::MIN_BITS, "PvpLeaderboardEntry.team_member_count")?;
        let mut f_team_members = Vec::with_capacity(n_team_member_count);
        for _ in 0..n_team_member_count { f_team_members.push(LeaderboardTeamMember::decode(r)?); }
        Ok(Self { character_id: f_character_id, class_id: f_class_id, rating: f_rating, rank: f_rank, last_rank: f_last_rank, name: f_name, team_members: f_team_members })
    }
}

/// Nested structure PvpKillPlayer.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PvpKillPlayer`); read FUN_1400993d0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpKillPlayer {
    /// player `(realm_id, character_id)` (`+0x00..+0x0f`)
    pub character: ItemCharacterIdentity,
    /// `Class.tbl` row ID (`+0x10`, exposed as Lua `eKillerClass` when `killer` is `Player`)
    /// Wire: 5 bits.
    pub class_id: u8,
}

impl Wire for PvpKillPlayer {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 5;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.character.encode(w)?;
        w.write_uint(self.class_id as u64, 5, "PvpKillPlayer.class_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character = ItemCharacterIdentity::decode(r)?;
        let f_class_id = r.read_bits(5)? as u8;
        Ok(Self { character: f_character, class_id: f_class_id })
    }
}

/// Nested structure PvpKillCreature.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PvpKillCreature`); read FUN_140080e80.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpKillCreature {
    /// world unit ID (`+0x00`, queried first via `FUN_1403d90d0`)
    /// Wire: 32 bits.
    pub unit_id: u32,
    /// `Creature2.tbl` row ID fallback when `unit_id` is not in world (`+0x04`, `FUN_1404835c0`)
    /// Wire: 18 bits.
    pub creature_id: u32,
}

impl Wire for PvpKillCreature {
    const MIN_BITS: usize = 32 + 18;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.unit_id as u64, 32);
        w.write_uint(self.creature_id as u64, 18, "PvpKillCreature.creature_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_unit_id = r.read_bits(32)? as u32;
        let f_creature_id = r.read_bits(18)? as u32;
        Ok(Self { unit_id: f_unit_id, creature_id: f_creature_id })
    }
}

/// Nested structure PvpKillEnvironment.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PvpKillEnvironment`); read FUN_1400807f0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpKillEnvironment {
    /// 1-bit environment/hazard flag (`+0x00`, unread by `FUN_1405c2530`)
    pub unknown_0: bool,
}

impl Wire for PvpKillEnvironment {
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

/// Tagged union `PvpKillParticipant.body`, selected by `PvpKillParticipant.participant_type` (the variant's tag is written in its place).
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PvpKillParticipant`).
/// participant-specific identity (`+0x08..+0x1f`)
#[derive(Debug, Clone, PartialEq)]
pub enum PvpKillParticipantBody {
    /// Tag 0.
    Player(PvpKillPlayer),
    /// Tag 1.
    Creature(PvpKillCreature),
    /// Tag 2.
    Environment(PvpKillEnvironment),
}

impl Default for PvpKillParticipantBody {
    fn default() -> Self {
        Self::Player(Default::default())
    }
}

impl PvpKillParticipantBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<PvpKillPlayer as Wire>::MIN_BITS, <PvpKillCreature as Wire>::MIN_BITS, <PvpKillEnvironment as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 3] = ["Player", "Creature", "Environment"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 3] = [0, 1, 2];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Player(_) => 0,
            Self::Creature(_) => 1,
            Self::Environment(_) => 2,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Player(_) => "Player",
            Self::Creature(_) => "Creature",
            Self::Environment(_) => "Environment",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Player(b) => b.encode(w),
            Self::Creature(b) => b.encode(w),
            Self::Environment(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Player(PvpKillPlayer::decode(r)?),
            1 => Self::Creature(PvpKillCreature::decode(r)?),
            2 => Self::Environment(PvpKillEnvironment::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Nested structure PvpKillParticipant.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PvpKillParticipant`); read FUN_140099440.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PvpKillParticipant {
    /// participant-specific identity (`+0x08..+0x1f`)
    /// Wire: the 2-bit tag `participant_type`, then the body it selects.
    pub body: PvpKillParticipantBody,
}

impl Wire for PvpKillParticipant {
    const MIN_BITS: usize = 2 + PvpKillParticipantBody::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.body.tag() as u64, 2, "PvpKillParticipant.participant_type")?;
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_participant_type = r.read_bits(2)?;
        let f_body = PvpKillParticipantBody::decode_body(t_participant_type, r, "PvpKillParticipant.body")?;
        Ok(Self { body: f_body })
    }
}

/// Nested structure MatchQueueDebugEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## MatchQueueDebugEntry`); read FUN_140098500.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatchQueueDebugEntry {
    /// queued player `(realm_id, character_id)` (`+0x00..+0x0f`; `realm_id` printed as `Realm:%d`)
    pub character: ItemCharacterIdentity,
    /// character name (`+0x10`, printed as `%s`)
    /// Wire: a wide string.
    pub name: WString,
    /// `Faction2.tbl` row ID (`+0x18`; `167` prints `"Exiles"`, else `"Dominion"`)
    /// Wire: 14 bits.
    pub faction_id: u16,
    /// `Race.tbl` row ID (`+0x1c`, `[inferred]` matching `GroupMemberInfo` order)
    /// Wire: 14 bits.
    pub race_id: u16,
    /// `Class.tbl` row ID (`+0x20`, `[inferred]` matching `GroupMemberInfo` order)
    /// Wire: 14 bits.
    pub class_id: u16,
    /// 2-bit gender/name variant (`+0x24`, `[inferred]` matching `GroupMemberInfo` order)
    /// Wire: 2 bits.
    pub gender: u8,
    /// character level (`+0x28`, printed as `lvl:%d`)
    /// Wire: 32 bits.
    pub level: u32,
    /// `PlayerPathLib.PlayerPathType` (`+0x2c`, `[inferred]` `0..3`)
    /// Wire: 3 bits.
    pub path_id: u8,
    /// unread by `FUN_1405c3f50` (`+0x30`, `[inferred]` role mask)
    /// Wire: 32 bits.
    pub unknown_30: u32,
    /// unread by `FUN_1405c3f50` (`+0x34`)
    pub unknown_34: bool,
    /// unread by `FUN_1405c3f50` (`+0x38`)
    /// Wire: 32 bits.
    pub unknown_38: u32,
    /// 32-bit read via `FUN_14006c1c0` (`+0x3c`; an integer or an `f32`, `[inferred]` gear score)
    /// Wire: 32 bits.
    pub unknown_3c: u32,
    /// five `{u16, u8}` pairs (`+0x40..+0x53`, `FUN_1400823c0`)
    /// Wire: 5 `GroupMemberShortStat`.
    pub unknown_40: [GroupMemberShortStat; 5],
    /// per-world Prime unlock tiers (`*(+0x58)`, `FUN_1400ad150`)
    /// Wire: a 32-bit count (`prime_count`), then the elements.
    pub prime_levels: Vec<GroupPrimeLevel>,
}

impl Wire for MatchQueueDebugEntry {
    const MIN_BITS: usize = <ItemCharacterIdentity as Wire>::MIN_BITS + 8 + 14 + 14 + 14 + 2 + 32 + 3 + 32 + 1 + 32 + 32 + 5 * (<GroupMemberShortStat as Wire>::MIN_BITS) + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        self.character.encode(w)?;
        w.write_wstring(&self.name, "MatchQueueDebugEntry.name")?;
        w.write_uint(self.faction_id as u64, 14, "MatchQueueDebugEntry.faction_id")?;
        w.write_uint(self.race_id as u64, 14, "MatchQueueDebugEntry.race_id")?;
        w.write_uint(self.class_id as u64, 14, "MatchQueueDebugEntry.class_id")?;
        w.write_uint(self.gender as u64, 2, "MatchQueueDebugEntry.gender")?;
        w.put(self.level as u64, 32);
        w.write_uint(self.path_id as u64, 3, "MatchQueueDebugEntry.path_id")?;
        w.put(self.unknown_30 as u64, 32);
        w.write_bool(self.unknown_34);
        w.put(self.unknown_38 as u64, 32);
        w.put(self.unknown_3c as u64, 32);
        for e in self.unknown_40.iter() {
            (*e).encode(w)?;
        }
        w.write_count(self.prime_levels.len(), 32, "MatchQueueDebugEntry.prime_count")?;
        for e in self.prime_levels.iter() {
            (*e).encode(w)?;
        }
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_character = ItemCharacterIdentity::decode(r)?;
        let f_name = r.read_wstring("MatchQueueDebugEntry.name")?;
        let f_faction_id = r.read_bits(14)? as u16;
        let f_race_id = r.read_bits(14)? as u16;
        let f_class_id = r.read_bits(14)? as u16;
        let f_gender = r.read_bits(2)? as u8;
        let f_level = r.read_bits(32)? as u32;
        let f_path_id = r.read_bits(3)? as u8;
        let f_unknown_30 = r.read_bits(32)? as u32;
        let f_unknown_34 = r.read_bool()?;
        let f_unknown_38 = r.read_bits(32)? as u32;
        let f_unknown_3c = r.read_bits(32)? as u32;
        let f_unknown_40 = [GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?, GroupMemberShortStat::decode(r)?];
        let n_prime_count = r.read_count(32, <GroupPrimeLevel as Wire>::MIN_BITS, "MatchQueueDebugEntry.prime_count")?;
        let mut f_prime_levels = Vec::with_capacity(n_prime_count);
        for _ in 0..n_prime_count { f_prime_levels.push(GroupPrimeLevel::decode(r)?); }
        Ok(Self { character: f_character, name: f_name, faction_id: f_faction_id, race_id: f_race_id, class_id: f_class_id, gender: f_gender, level: f_level, path_id: f_path_id, unknown_30: f_unknown_30, unknown_34: f_unknown_34, unknown_38: f_unknown_38, unknown_3c: f_unknown_3c, unknown_40: f_unknown_40, prime_levels: f_prime_levels })
    }
}

/// Nested structure RaidLockoutEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## RaidLockoutEntry`); read FUN_14008bf80.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RaidLockoutEntry {
    /// 64-bit raid lockout instance ID (`+0x00`, formatted `"%I64u"` as Lua `strSavedInstanceId`)
    /// Wire: 64 bits.
    pub saved_instance_id: u64,
    /// `World.tbl` row ID of the raid instance (`+0x08`, Lua `nWorldId` and `strWorldName` via `World.localizedTextIdName`)
    /// Wire: 15 bits.
    pub world_id: u16,
    /// UTC Windows `FILETIME` when the lockout resets (`+0x10`, formatted via `FileTimeToLocalFileTime` + `FileTimeToSystemTime` + `FUN_14034bfc0` as Lua `strDateExpireUTC`)
    /// Wire: 64 bits.
    pub expire_filetime: u64,
    /// fractional days remaining until lockout reset (`+0x18`, `FUN_14006c1c0`, Lua `fDaysFromNow`)
    /// Wire: 32 bits.
    pub days_from_now: f32,
    /// Prime difficulty tier of the lockout, or `0` for non-Prime raids (`+0x1c`, Lua `nPrimeLevel`)
    /// Wire: 32 bits.
    pub prime_level: u32,
}

impl Wire for RaidLockoutEntry {
    const MIN_BITS: usize = 64 + 15 + 64 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.saved_instance_id, 64);
        w.write_uint(self.world_id as u64, 15, "RaidLockoutEntry.world_id")?;
        w.put(self.expire_filetime, 64);
        w.write_f32(self.days_from_now);
        w.put(self.prime_level as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_saved_instance_id = r.read_bits(64)?;
        let f_world_id = r.read_bits(15)? as u16;
        let f_expire_filetime = r.read_bits(64)?;
        let f_days_from_now = r.read_f32()?;
        let f_prime_level = r.read_bits(32)? as u32;
        Ok(Self { saved_instance_id: f_saved_instance_id, world_id: f_world_id, expire_filetime: f_expire_filetime, days_from_now: f_days_from_now, prime_level: f_prime_level })
    }
}

/// Nested structure GenericMapNodeEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## GenericMapNodeEntry`); read FUN_1400812e0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GenericMapNodeEntry {
    /// `GenericMapNode.tbl` row ID (`+0x00`, `maxid = 171`)
    /// Wire: 14 bits.
    pub node_id: u16,
    /// node availability (`+0x04`, exposed as Lua `bEnabled`)
    pub enabled: bool,
}

impl Wire for GenericMapNodeEntry {
    const MIN_BITS: usize = 14 + 1;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.node_id as u64, 14, "GenericMapNodeEntry.node_id")?;
        w.write_bool(self.enabled);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_node_id = r.read_bits(14)? as u16;
        let f_enabled = r.read_bool()?;
        Ok(Self { node_id: f_node_id, enabled: f_enabled })
    }
}

/// Nested structure RewardRotationGrant.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## RewardRotationGrant`); read FUN_1400a1ee0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardRotationGrant {
    /// `RewardRotationContent.contentTypeEnum` (`+0x00`; indexes the manager's per-type rotations, `mgr + 8 + type * 0x20`)
    /// Wire: 3 bits.
    pub content_type: u8,
    /// `RewardRotationContent.tbl` ID (`+0x04`; the key of the rotation within its type)
    /// Wire: 32 bits.
    pub content_id: u32,
    /// the reward's row (`+0x08`): `RewardRotationItem.tbl`, `RewardRotationEssence.tbl` or `RewardRotationModifier.tbl` ID by `reward_kind`, matched against a rotation reward's row id
    /// Wire: 32 bits.
    pub reward_id: u32,
    /// `GameLib.CodeEnumRewardRotationRewardType` (`+0x0c`): 1 item, 2 essence, 3 modifier
    /// Wire: 8 bits.
    pub reward_kind: u8,
    /// (`+0x10`) the reward counts as granted when bit 31 is set for an essence, bit 0 for an item or modifier (`FUN_14063a0e0`, `FUN_14063aa90`)
    /// Wire: 32 bits.
    pub granted_flags: u32,
}

impl Wire for RewardRotationGrant {
    const MIN_BITS: usize = 3 + 32 + 32 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.content_type as u64, 3, "RewardRotationGrant.content_type")?;
        w.put(self.content_id as u64, 32);
        w.put(self.reward_id as u64, 32);
        w.put(self.reward_kind as u64, 8);
        w.put(self.granted_flags as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_content_type = r.read_bits(3)? as u8;
        let f_content_id = r.read_bits(32)? as u32;
        let f_reward_id = r.read_bits(32)? as u32;
        let f_reward_kind = r.read_bits(8)? as u8;
        let f_granted_flags = r.read_bits(32)? as u32;
        Ok(Self { content_type: f_content_type, content_id: f_content_id, reward_id: f_reward_id, reward_kind: f_reward_kind, granted_flags: f_granted_flags })
    }
}

/// Nested structure RewardRotationEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## RewardRotationEntry`); read FUN_1400a1d90.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RewardRotationEntry {
    /// (`+0x00`) the reward's id within its rotation: an entry whose id the rotation's list of that kind already holds is ignored (kept at reward `+0x04`)
    /// Wire: 32 bits.
    pub entry_id: u32,
    /// `RewardRotationContent.tbl` ID (`+0x04`); an entry for an id that is not a row is ignored, the row's `contentTypeEnum` picks the per-type rotations
    /// Wire: 14 bits.
    pub content_id: u16,
    /// (`+0x08`) days the reward stays: it expires at the client's `GetSystemTimeAsFileTime` plus `days * 864 000 000 000` (whole days and fraction converted apart); expired rewards are swept on every 0x07CA
    /// Wire: 32 bits.
    pub days_remaining: f32,
    /// `GameLib.CodeEnumRewardRotationRewardType` (`+0x0c`): 1 item, 2 essence, 3 modifier; other kinds are ignored
    /// Wire: 8 bits.
    pub reward_kind: u8,
    /// (`+0x10`) `RewardRotationItem.tbl`, `RewardRotationEssence.tbl` or `RewardRotationModifier.tbl` ID by `reward_kind` (kept at reward `+0x00`)
    /// Wire: 32 bits.
    pub reward_id: u32,
}

impl Wire for RewardRotationEntry {
    const MIN_BITS: usize = 32 + 14 + 32 + 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.entry_id as u64, 32);
        w.write_uint(self.content_id as u64, 14, "RewardRotationEntry.content_id")?;
        w.write_f32(self.days_remaining);
        w.put(self.reward_kind as u64, 8);
        w.put(self.reward_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_entry_id = r.read_bits(32)? as u32;
        let f_content_id = r.read_bits(14)? as u16;
        let f_days_remaining = r.read_f32()?;
        let f_reward_kind = r.read_bits(8)? as u8;
        let f_reward_id = r.read_bits(32)? as u32;
        Ok(Self { entry_id: f_entry_id, content_id: f_content_id, days_remaining: f_days_remaining, reward_kind: f_reward_kind, reward_id: f_reward_id })
    }
}

/// Nested structure AuctionFilterPropertyValue.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AuctionFilterPropertyValue`); write FUN_14009a250.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuctionFilterPropertyValue {
    /// unit/item stat property enum `0..0xC4` (`+0x00`, Lua `nProperty`)
    /// Wire: 8 bits.
    pub property_id: u8,
    /// minimum (`PropertyMin`) or maximum (`PropertyMax`) property threshold (`+0x04`, `FUN_14006bd80`)
    /// Wire: 32 bits.
    pub value: f32,
}

impl Wire for AuctionFilterPropertyValue {
    const MIN_BITS: usize = 8 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.property_id as u64, 8);
        w.write_f32(self.value);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_property_id = r.read_bits(8)? as u8;
        let f_value = r.read_f32()?;
        Ok(Self { property_id: f_property_id, value: f_value })
    }
}

/// Nested structure AuctionFilterU32Range.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AuctionFilterU32Range`); write FUN_14007ec70.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuctionFilterU32Range {
    /// inclusive minimum required/item level (`+0x00`, Lua `nMin`)
    /// Wire: 32 bits.
    pub min_val: u32,
    /// inclusive maximum required/item level (`+0x04`, Lua `nMax`)
    /// Wire: 32 bits.
    pub max_val: u32,
}

impl Wire for AuctionFilterU32Range {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.min_val as u64, 32);
        w.put(self.max_val as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_min_val = r.read_bits(32)? as u32;
        let f_max_val = r.read_bits(32)? as u32;
        Ok(Self { min_val: f_min_val, max_val: f_max_val })
    }
}

/// Nested structure AuctionFilterQualityRange.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AuctionFilterQualityRange`); write FUN_14009a310.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuctionFilterQualityRange {
    /// minimum `Item.CodeEnumItemQuality` (`+0x00`, `0..7`, Lua `nMin`)
    /// Wire: 4 bits.
    pub min_quality: u8,
    /// maximum `Item.CodeEnumItemQuality` (`+0x04`, `0..7`, Lua `nMax`)
    /// Wire: 4 bits.
    pub max_quality: u8,
}

impl Wire for AuctionFilterQualityRange {
    const MIN_BITS: usize = 4 + 4;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.min_quality as u64, 4, "AuctionFilterQualityRange.min_quality")?;
        w.write_uint(self.max_quality as u64, 4, "AuctionFilterQualityRange.max_quality")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_min_quality = r.read_bits(4)? as u8;
        let f_max_quality = r.read_bits(4)? as u8;
        Ok(Self { min_quality: f_min_quality, max_quality: f_max_quality })
    }
}

/// Nested structure AuctionFilterRuneSlot.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AuctionFilterRuneSlot`); write FUN_14009a4a0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuctionFilterRuneSlot {
    /// rune/sigil element `Item.CodeEnumMicrochipType` (`+0x00`, `0..17`, Lua `eMicrochipType`)
    /// Wire: 5 bits.
    pub microchip_type: u8,
    /// minimum matching rune slots `0..8` (`+0x04`, Lua `nMin`)
    /// Wire: 32 bits.
    pub min_slots: u32,
}

impl Wire for AuctionFilterRuneSlot {
    const MIN_BITS: usize = 5 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.microchip_type as u64, 5, "AuctionFilterRuneSlot.microchip_type")?;
        w.put(self.min_slots as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_microchip_type = r.read_bits(5)? as u8;
        let f_min_slots = r.read_bits(32)? as u32;
        Ok(Self { microchip_type: f_microchip_type, min_slots: f_min_slots })
    }
}

/// Nested structure AuctionFilterBuyoutMax.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AuctionFilterBuyoutMax`); write FUN_14007d840.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuctionFilterBuyoutMax {
    /// maximum buyout price in Credits (`+0x00`, `> 0`, Lua `monMax`)
    /// Wire: 64 bits.
    pub max_buyout: u64,
}

impl Wire for AuctionFilterBuyoutMax {
    const MIN_BITS: usize = 64;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.max_buyout, 64);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_max_buyout = r.read_bits(64)?;
        Ok(Self { max_buyout: f_max_buyout })
    }
}

/// Nested structure AuctionFilterEquippableBy.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AuctionFilterEquippableBy`); write FUN_14007c3d0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuctionFilterEquippableBy {
    /// `Race.tbl` ID, or `0` (`+0x00`, Lua `eRace`)
    /// Wire: 14 bits.
    pub race_id: u16,
    /// `Class.tbl` ID, or `0` (`+0x04`, Lua `eClass`)
    /// Wire: 14 bits.
    pub class_id: u16,
    /// `Faction2.tbl` ID, or `0` (`+0x08`, Lua `eFaction`)
    /// Wire: 14 bits.
    pub faction_id: u16,
    /// character level cap, or `0` (`+0x0c`, Lua `nLevel`)
    /// Wire: 32 bits.
    pub max_level: u32,
}

impl Wire for AuctionFilterEquippableBy {
    const MIN_BITS: usize = 14 + 14 + 14 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.race_id as u64, 14, "AuctionFilterEquippableBy.race_id")?;
        w.write_uint(self.class_id as u64, 14, "AuctionFilterEquippableBy.class_id")?;
        w.write_uint(self.faction_id as u64, 14, "AuctionFilterEquippableBy.faction_id")?;
        w.put(self.max_level as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_race_id = r.read_bits(14)? as u16;
        let f_class_id = r.read_bits(14)? as u16;
        let f_faction_id = r.read_bits(14)? as u16;
        let f_max_level = r.read_bits(32)? as u32;
        Ok(Self { race_id: f_race_id, class_id: f_class_id, faction_id: f_faction_id, max_level: f_max_level })
    }
}

/// Tagged union `AuctionSearchFilter.body`, selected by `AuctionSearchFilter.filter_type` (the variant's tag is written in its place).
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AuctionSearchFilter`).
/// filter-specific predicate (`+0x08..+0x17`)
#[derive(Debug, Clone, PartialEq)]
pub enum AuctionSearchFilterBody {
    /// Tag 0.
    PropertyMin(AuctionFilterPropertyValue),
    /// Tag 1.
    PropertyMax(AuctionFilterPropertyValue),
    /// Tag 2.
    Level(AuctionFilterU32Range),
    /// Tag 3.
    Quality(AuctionFilterQualityRange),
    /// Tag 4.
    RuneSlot(AuctionFilterRuneSlot),
    /// Tag 5.
    BuyoutMax(AuctionFilterBuyoutMax),
    /// Tag 6.
    EquippableBy(AuctionFilterEquippableBy),
}

impl Default for AuctionSearchFilterBody {
    fn default() -> Self {
        Self::PropertyMin(Default::default())
    }
}

impl AuctionSearchFilterBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<AuctionFilterPropertyValue as Wire>::MIN_BITS, <AuctionFilterPropertyValue as Wire>::MIN_BITS, <AuctionFilterU32Range as Wire>::MIN_BITS, <AuctionFilterQualityRange as Wire>::MIN_BITS, <AuctionFilterRuneSlot as Wire>::MIN_BITS, <AuctionFilterBuyoutMax as Wire>::MIN_BITS, <AuctionFilterEquippableBy as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 7] = ["PropertyMin", "PropertyMax", "Level", "Quality", "RuneSlot", "BuyoutMax", "EquippableBy"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 7] = [0, 1, 2, 3, 4, 5, 6];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::PropertyMin(_) => 0,
            Self::PropertyMax(_) => 1,
            Self::Level(_) => 2,
            Self::Quality(_) => 3,
            Self::RuneSlot(_) => 4,
            Self::BuyoutMax(_) => 5,
            Self::EquippableBy(_) => 6,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::PropertyMin(_) => "PropertyMin",
            Self::PropertyMax(_) => "PropertyMax",
            Self::Level(_) => "Level",
            Self::Quality(_) => "Quality",
            Self::RuneSlot(_) => "RuneSlot",
            Self::BuyoutMax(_) => "BuyoutMax",
            Self::EquippableBy(_) => "EquippableBy",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::PropertyMin(b) => b.encode(w),
            Self::PropertyMax(b) => b.encode(w),
            Self::Level(b) => b.encode(w),
            Self::Quality(b) => b.encode(w),
            Self::RuneSlot(b) => b.encode(w),
            Self::BuyoutMax(b) => b.encode(w),
            Self::EquippableBy(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::PropertyMin(AuctionFilterPropertyValue::decode(r)?),
            1 => Self::PropertyMax(AuctionFilterPropertyValue::decode(r)?),
            2 => Self::Level(AuctionFilterU32Range::decode(r)?),
            3 => Self::Quality(AuctionFilterQualityRange::decode(r)?),
            4 => Self::RuneSlot(AuctionFilterRuneSlot::decode(r)?),
            5 => Self::BuyoutMax(AuctionFilterBuyoutMax::decode(r)?),
            6 => Self::EquippableBy(AuctionFilterEquippableBy::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Nested structure AuctionSearchFilter.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AuctionSearchFilter`); write FUN_14009a620.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AuctionSearchFilter {
    /// filter-specific predicate (`+0x08..+0x17`)
    /// Wire: the 3-bit tag `filter_type`, then the body it selects.
    pub body: AuctionSearchFilterBody,
}

impl Wire for AuctionSearchFilter {
    const MIN_BITS: usize = 3 + AuctionSearchFilterBody::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.body.tag() as u64, 3, "AuctionSearchFilter.filter_type")?;
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_filter_type = r.read_bits(3)?;
        let f_body = AuctionSearchFilterBody::decode_body(t_filter_type, r, "AuctionSearchFilter.body")?;
        Ok(Self { body: f_body })
    }
}

/// Nested structure Quaternion.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## Quaternion`); read FUN_14008f650.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Quaternion {
    /// quaternion X (`+0x00`)
    /// Wire: 32 bits.
    pub x: f32,
    /// quaternion Y (`+0x04`)
    /// Wire: 32 bits.
    pub y: f32,
    /// quaternion Z (`+0x08`)
    /// Wire: 32 bits.
    pub z: f32,
    /// quaternion W (`+0x0c`)
    /// Wire: 32 bits.
    pub w: f32,
}

impl Wire for Quaternion {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.x);
        w.write_f32(self.y);
        w.write_f32(self.z);
        w.write_f32(self.w);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_x = r.read_f32()?;
        let f_y = r.read_f32()?;
        let f_z = r.read_f32()?;
        let f_w = r.read_f32()?;
        Ok(Self { x: f_x, y: f_y, z: f_z, w: f_w })
    }
}

/// Nested structure SplineNodeInfo.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## SplineNodeInfo`); read FUN_1400afa80 / write FUN_1400af9b0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineNodeInfo {
    /// node timestamp in seconds (`+0x00`, `FUN_14006c1c0` / `FUN_14006bd80`; matches `Spline2Node.frameTime` `+0x2c`) ``
    /// Wire: 32 bits.
    pub frame_time: f32,
    /// node world coordinates (`+0x04..+0x0f`, `FUN_1400a8a30`; matches `Spline2Node.position0..2` `+0x0c..+0x17`) ``
    pub position: Vector3,
    /// node orientation quaternion (`+0x10..+0x1f`, `FUN_14008f650`; matches `Spline2Node.facing0..3` `+0x18..+0x27`) ``
    pub facing: Quaternion,
    /// node camera FOV / scalar (`+0x20`, `FUN_14006c1c0` / `FUN_14006bd80`; matches `Spline2Node.fovy` `+0x34`) ``
    /// Wire: 32 bits.
    pub fovy: f32,
    /// spline node event ID (`+0x24`, `FUN_14006c090(..., 0x20)` / `FUN_1400a7110(..., 0x20)`; matches `Spline2Node.eventId` `+0x28`) ``
    /// Wire: 32 bits.
    pub event_id: u32,
}

impl Wire for SplineNodeInfo {
    const MIN_BITS: usize = 32 + <Vector3 as Wire>::MIN_BITS + <Quaternion as Wire>::MIN_BITS + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_f32(self.frame_time);
        self.position.encode(w)?;
        self.facing.encode(w)?;
        w.write_f32(self.fovy);
        w.put(self.event_id as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_frame_time = r.read_f32()?;
        let f_position = Vector3::decode(r)?;
        let f_facing = Quaternion::decode(r)?;
        let f_fovy = r.read_f32()?;
        let f_event_id = r.read_bits(32)? as u32;
        Ok(Self { frame_time: f_frame_time, position: f_position, facing: f_facing, fovy: f_fovy, event_id: f_event_id })
    }
}

/// Nested structure PublicEventUnitRef.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## PublicEventUnitRef`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PublicEventUnitRef {
    /// `PublicEvent.tbl` ID (`ref_type == 0`) or `PublicEventObjective.tbl` ID (`ref_type == 2`) (`+0x00`)
    /// Wire: 32 bits.
    pub target_id: u32,
    /// `0` = `PublicEvent` (`FUN_14047e7e0`), `2` = `PublicEventObjective` (`FUN_14047e920`) (`+0x04`)
    /// Wire: 3 bits.
    pub ref_type: u8,
}

impl Wire for PublicEventUnitRef {
    const MIN_BITS: usize = 32 + 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.target_id as u64, 32);
        w.write_uint(self.ref_type as u64, 3, "PublicEventUnitRef.ref_type")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_target_id = r.read_bits(32)? as u32;
        let f_ref_type = r.read_bits(3)? as u8;
        Ok(Self { target_id: f_target_id, ref_type: f_ref_type })
    }
}

/// Nested structure StatExperienceEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## StatExperienceEntry`); read FUN_140095660.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatExperienceEntry {
    /// 3-bit progression category (`+0x00`, first argument to `FUN_14046a3d0`)
    /// Wire: 3 bits.
    pub kind: u8,
    /// 18-bit table row ID (`+0x04`, second argument to `FUN_14046a3d0`)
    /// Wire: 18 bits.
    pub target_id: u32,
    /// 32-bit auxiliary ID (`+0x08`, third argument to `FUN_14046a3d0`)
    /// Wire: 32 bits.
    pub sub_id: u32,
    /// float gain amount (`+0x0c`, read via `FUN_14006c1c0`; ignored when `<= 0.0f`)
    /// Wire: 32 bits.
    pub amount: f32,
}

impl Wire for StatExperienceEntry {
    const MIN_BITS: usize = 3 + 18 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.kind as u64, 3, "StatExperienceEntry.kind")?;
        w.write_uint(self.target_id as u64, 18, "StatExperienceEntry.target_id")?;
        w.put(self.sub_id as u64, 32);
        w.write_f32(self.amount);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_kind = r.read_bits(3)? as u8;
        let f_target_id = r.read_bits(18)? as u32;
        let f_sub_id = r.read_bits(32)? as u32;
        let f_amount = r.read_f32()?;
        Ok(Self { kind: f_kind, target_id: f_target_id, sub_id: f_sub_id, amount: f_amount })
    }
}

/// Nested structure WarPartyBossTokenEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WarPartyBossTokenEntry`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WarPartyBossTokenEntry {
    /// `Item2.tbl` row ID of the Warplot Boss Token (`+0x00`, linked via `HousingWarplotBossToken.tbl`, Lua `nItemId`)
    /// Wire: 18 bits.
    pub item_id: u32,
    /// quantity of this boss token owned by the Warparty (`+0x04`, Lua `nCount`)
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for WarPartyBossTokenEntry {
    const MIN_BITS: usize = 18 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.item_id as u64, 18, "WarPartyBossTokenEntry.item_id")?;
        w.put(self.count as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_item_id = r.read_bits(18)? as u32;
        let f_count = r.read_bits(32)? as u32;
        Ok(Self { item_id: f_item_id, count: f_count })
    }
}

/// Nested structure WarPartyTeamMatchResult.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WarPartyTeamMatchResult`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WarPartyTeamMatchResult {
    /// post-match Warparty rating (`+0x00`, Lua `nRating`)
    /// Wire: 32 bits.
    pub rating: u32,
    /// Warplot repair cost in War Coins (`+0x04`, Lua `nRepairCost`)
    /// Wire: 32 bits.
    pub repair_cost: u32,
    /// enemy Warplot plugs destroyed (`+0x08`, Lua `nDestroyedPlugs`)
    /// Wire: 32 bits.
    pub destroyed_plugs: u32,
    /// War Coins earned in the match (`+0x0c`, Lua `nWarCoinsEarned`)
    /// Wire: 32 bits.
    pub war_coins_earned: u32,
}

impl Wire for WarPartyTeamMatchResult {
    const MIN_BITS: usize = 32 + 32 + 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.rating as u64, 32);
        w.put(self.repair_cost as u64, 32);
        w.put(self.destroyed_plugs as u64, 32);
        w.put(self.war_coins_earned as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_rating = r.read_bits(32)? as u32;
        let f_repair_cost = r.read_bits(32)? as u32;
        let f_destroyed_plugs = r.read_bits(32)? as u32;
        let f_war_coins_earned = r.read_bits(32)? as u32;
        Ok(Self { rating: f_rating, repair_cost: f_repair_cost, destroyed_plugs: f_destroyed_plugs, war_coins_earned: f_war_coins_earned })
    }
}

/// Nested structure WarplotPlugStateEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WarplotPlugStateEntry`); read FUN_1400911c0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WarplotPlugStateEntry {
    /// Warplot plug slot index (`+0x00`, `FUN_14006be30`, Lua `nPlugIndex`)
    /// Wire: 8 bits.
    pub plug_index: u8,
    /// current plug structure health (`+0x04`, Lua `nCurrentHealth`)
    /// Wire: 32 bits.
    pub current_health: u32,
    /// maximum plug structure health (`+0x08`, Lua `nMaxHealth`; `0` omits the slot in `GetWarplotBattleState`)
    /// Wire: 32 bits.
    pub max_health: u32,
    /// Warplot plug upgrade tier `0..3` (`+0x0c`, Lua `nUpgradeTier`)
    /// Wire: 2 bits.
    pub upgrade_tier: u8,
}

impl Wire for WarplotPlugStateEntry {
    const MIN_BITS: usize = 8 + 32 + 32 + 2;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.plug_index as u64, 8);
        w.put(self.current_health as u64, 32);
        w.put(self.max_health as u64, 32);
        w.write_uint(self.upgrade_tier as u64, 2, "WarplotPlugStateEntry.upgrade_tier")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_plug_index = r.read_bits(8)? as u8;
        let f_current_health = r.read_bits(32)? as u32;
        let f_max_health = r.read_bits(32)? as u32;
        let f_upgrade_tier = r.read_bits(2)? as u8;
        Ok(Self { plug_index: f_plug_index, current_health: f_current_health, max_health: f_max_health, upgrade_tier: f_upgrade_tier })
    }
}

/// Nested structure WhoFilterLevelRange.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoFilterLevelRange`); write FUN_14007ec70.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoFilterLevelRange {
    /// inclusive minimum character level (`+0x00`)
    /// Wire: 32 bits.
    pub min_level: u32,
    /// exclusive upper level bound (`+0x04`; `FUN_140647740` / `FUN_140647c90` writes `max_level + 1`)
    /// Wire: 32 bits.
    pub max_level_exclusive: u32,
}

impl Wire for WhoFilterLevelRange {
    const MIN_BITS: usize = 32 + 32;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.put(self.min_level as u64, 32);
        w.put(self.max_level_exclusive as u64, 32);
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_min_level = r.read_bits(32)? as u32;
        let f_max_level_exclusive = r.read_bits(32)? as u32;
        Ok(Self { min_level: f_min_level, max_level_exclusive: f_max_level_exclusive })
    }
}

/// Nested structure WhoFilterId14.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoFilterId14`); write FUN_14007a610.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoFilterId14 {
    /// 14-bit table row ID (`+0x00`, `Race.tbl`, `Class.tbl`, or `Faction2.tbl` depending on `WhoFilter.filter_type`)
    /// Wire: 14 bits.
    pub id: u16,
}

impl Wire for WhoFilterId14 {
    const MIN_BITS: usize = 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.id as u64, 14, "WhoFilterId14.id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_id = r.read_bits(14)? as u16;
        Ok(Self { id: f_id })
    }
}

/// Nested structure WhoFilterPath.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoFilterPath`); write FUN_14007edf0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoFilterPath {
    /// `PlayerPathLib.PlayerPathType` (`+0x00`, `0..3`: Soldier, Settler, Scientist, Explorer; `FUN_1400a7300`)
    /// Wire: 3 bits.
    pub path_id: u8,
}

impl Wire for WhoFilterPath {
    const MIN_BITS: usize = 3;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.path_id as u64, 3, "WhoFilterPath.path_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_path_id = r.read_bits(3)? as u8;
        Ok(Self { path_id: f_path_id })
    }
}

/// Nested structure WhoFilterZone.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoFilterZone`); write FUN_14007eea0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoFilterZone {
    /// `WorldZone.tbl` row ID (`+0x00`)
    /// Wire: 15 bits.
    pub world_zone_id: u16,
}

impl Wire for WhoFilterZone {
    const MIN_BITS: usize = 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.world_zone_id as u64, 15, "WhoFilterZone.world_zone_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_world_zone_id = r.read_bits(15)? as u16;
        Ok(Self { world_zone_id: f_world_zone_id })
    }
}

/// Nested structure WhoFilterString.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoFilterString`); write FUN_14007ae80.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoFilterString {
    /// case-insensitive guild or player name substring (`+0x00`, `FUN_140336040`)
    /// Wire: a wide string.
    pub pattern: WString,
}

impl Wire for WhoFilterString {
    const MIN_BITS: usize = 8;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.pattern, "WhoFilterString.pattern")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_pattern = r.read_wstring("WhoFilterString.pattern")?;
        Ok(Self { pattern: f_pattern })
    }
}

/// Nested structure WhoFilterFreeText.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoFilterFreeText`); write FUN_14007efa0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoFilterFreeText {
    /// raw search token (`+0x00`, `FUN_140336040`)
    /// Wire: a wide string.
    pub text: WString,
    /// matched `Race.tbl` ID from `FUN_140647580`, or `0` (`+0x08`)
    /// Wire: 14 bits.
    pub race_id: u16,
    /// matched path `0..3` from `FUN_1406474c0`, or `4` when unmatched (`+0x0c`, `FUN_1400a7300`)
    /// Wire: 3 bits.
    pub path_id: u8,
    /// matched `Class.tbl` ID from `FUN_140647190`, or `0` (`+0x10`, `FUN_1400a7110`)
    /// Wire: 14 bits.
    pub class_id: u16,
    /// matched `WorldZone.tbl` primary zone ID from `FUN_140647340`, or `0` (`+0x14`)
    /// Wire: 15 bits.
    pub world_zone_id: u16,
    /// matched secondary/parent zone ID from `FUN_140647340`, or `0` (`+0x18`)
    /// Wire: 14 bits.
    pub world_zone_alt_id: u16,
}

impl Wire for WhoFilterFreeText {
    const MIN_BITS: usize = 8 + 14 + 3 + 14 + 15 + 14;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.text, "WhoFilterFreeText.text")?;
        w.write_uint(self.race_id as u64, 14, "WhoFilterFreeText.race_id")?;
        w.write_uint(self.path_id as u64, 3, "WhoFilterFreeText.path_id")?;
        w.write_uint(self.class_id as u64, 14, "WhoFilterFreeText.class_id")?;
        w.write_uint(self.world_zone_id as u64, 15, "WhoFilterFreeText.world_zone_id")?;
        w.write_uint(self.world_zone_alt_id as u64, 14, "WhoFilterFreeText.world_zone_alt_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_text = r.read_wstring("WhoFilterFreeText.text")?;
        let f_race_id = r.read_bits(14)? as u16;
        let f_path_id = r.read_bits(3)? as u8;
        let f_class_id = r.read_bits(14)? as u16;
        let f_world_zone_id = r.read_bits(15)? as u16;
        let f_world_zone_alt_id = r.read_bits(14)? as u16;
        Ok(Self { text: f_text, race_id: f_race_id, path_id: f_path_id, class_id: f_class_id, world_zone_id: f_world_zone_id, world_zone_alt_id: f_world_zone_alt_id })
    }
}

/// Tagged union `WhoFilter.body`, selected by `WhoFilter.filter_type` (the variant's tag is written in its place).
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoFilter`).
/// filter-specific predicate (`+0x08..+0x27`)
#[derive(Debug, Clone, PartialEq)]
pub enum WhoFilterBody {
    /// Tag 0.
    Level(WhoFilterLevelRange),
    /// Tag 1.
    Race(WhoFilterId14),
    /// Tag 2.
    Path(WhoFilterPath),
    /// Tag 3.
    Class(WhoFilterId14),
    /// Tag 4.
    Zone(WhoFilterZone),
    /// Tag 5.
    Guild(WhoFilterString),
    /// Tag 6.
    Player(WhoFilterString),
    /// Tag 7.
    FreeText(WhoFilterFreeText),
    /// Tag 8.
    Faction(WhoFilterId14),
}

impl Default for WhoFilterBody {
    fn default() -> Self {
        Self::Level(Default::default())
    }
}

impl WhoFilterBody {
    /// Fewest bits of any variant's body (the tag not included).
    pub const MIN_BITS: usize = crate::min_of(&[<WhoFilterLevelRange as Wire>::MIN_BITS, <WhoFilterId14 as Wire>::MIN_BITS, <WhoFilterPath as Wire>::MIN_BITS, <WhoFilterId14 as Wire>::MIN_BITS, <WhoFilterZone as Wire>::MIN_BITS, <WhoFilterString as Wire>::MIN_BITS, <WhoFilterString as Wire>::MIN_BITS, <WhoFilterFreeText as Wire>::MIN_BITS, <WhoFilterId14 as Wire>::MIN_BITS]);
    /// Variant names, in tag order.
    pub const NAMES: [&'static str; 9] = ["Level", "Race", "Path", "Class", "Zone", "Guild", "Player", "FreeText", "Faction"];
    /// The tag of each variant, in the order of [`Self::NAMES`].
    pub const TAGS: [u32; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

    /// The tag value of this variant.
    pub fn tag(&self) -> u32 {
        match self {
            Self::Level(_) => 0,
            Self::Race(_) => 1,
            Self::Path(_) => 2,
            Self::Class(_) => 3,
            Self::Zone(_) => 4,
            Self::Guild(_) => 5,
            Self::Player(_) => 6,
            Self::FreeText(_) => 7,
            Self::Faction(_) => 8,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Level(_) => "Level",
            Self::Race(_) => "Race",
            Self::Path(_) => "Path",
            Self::Class(_) => "Class",
            Self::Zone(_) => "Zone",
            Self::Guild(_) => "Guild",
            Self::Player(_) => "Player",
            Self::FreeText(_) => "FreeText",
            Self::Faction(_) => "Faction",
        }
    }

    /// Encode the selected body (the caller has written the tag).
    pub fn encode_body(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        match self {
            Self::Level(b) => b.encode(w),
            Self::Race(b) => b.encode(w),
            Self::Path(b) => b.encode(w),
            Self::Class(b) => b.encode(w),
            Self::Zone(b) => b.encode(w),
            Self::Guild(b) => b.encode(w),
            Self::Player(b) => b.encode(w),
            Self::FreeText(b) => b.encode(w),
            Self::Faction(b) => b.encode(w),
        }
    }

    /// Decode the body `tag` selects; a tag with no variant is an error.
    pub fn decode_body(tag: u64, r: &mut BitReader<'_>, field: &'static str) -> Result<Self, DecodeError> {
        Ok(match tag {
            0 => Self::Level(WhoFilterLevelRange::decode(r)?),
            1 => Self::Race(WhoFilterId14::decode(r)?),
            2 => Self::Path(WhoFilterPath::decode(r)?),
            3 => Self::Class(WhoFilterId14::decode(r)?),
            4 => Self::Zone(WhoFilterZone::decode(r)?),
            5 => Self::Guild(WhoFilterString::decode(r)?),
            6 => Self::Player(WhoFilterString::decode(r)?),
            7 => Self::FreeText(WhoFilterFreeText::decode(r)?),
            8 => Self::Faction(WhoFilterId14::decode(r)?),
            _ => return Err(DecodeError::BadTag { field, value: tag, bit: r.bit_pos() }),
        })
    }
}

/// Nested structure WhoFilter.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoFilter`); write FUN_14007f0c0.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoFilter {
    /// filter-specific predicate (`+0x08..+0x27`)
    /// Wire: the 4-bit tag `filter_type`, then the body it selects.
    pub body: WhoFilterBody,
}

impl Wire for WhoFilter {
    const MIN_BITS: usize = 4 + WhoFilterBody::MIN_BITS;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_uint(self.body.tag() as u64, 4, "WhoFilter.filter_type")?;
        self.body.encode_body(w)?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let t_filter_type = r.read_bits(4)?;
        let f_body = WhoFilterBody::decode_body(t_filter_type, r, "WhoFilter.body")?;
        Ok(Self { body: f_body })
    }
}

/// Nested structure WhoResponseEntry.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## WhoResponseEntry`); read FUN_14007f410.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WhoResponseEntry {
    /// character name (`+0x00`, Lua `strName`)
    /// Wire: a wide string.
    pub name: WString,
    /// second wide string (`+0x08`, read by `FUN_14007f410` but not pushed to Lua by `FUN_14042e720`; `[inferred]` guild name)
    /// Wire: a wide string.
    pub guild_or_unused_08: WString,
    /// character level (`+0x10`, Lua `nLevel`)
    /// Wire: 32 bits.
    pub level: u32,
    /// `Race.tbl` row ID (`+0x14`, Lua `eRaceId` and localized `strRace`)
    /// Wire: 5 bits.
    pub race_id: u8,
    /// `Class.tbl` row ID (`+0x18`, Lua `eClassId` and localized `strClass`)
    /// Wire: 5 bits.
    pub class_id: u8,
    /// character gender (`+0x1c`; `1` selects female `LocalizedText` column `+0x14` on `Race.tbl`/`Class.tbl`, else male `+0x10`)
    /// Wire: 2 bits.
    pub gender: u8,
    /// `Faction2.tbl` row ID (`+0x20`, Lua `eFactionId` and localized `strFaction`)
    /// Wire: 14 bits.
    pub faction_id: u16,
    /// `PlayerPathLib.PlayerPathType` (`+0x24`, `0..3`, Lua `ePlayerPathType` and localized `strPath`)
    /// Wire: 3 bits.
    pub path_id: u8,
    /// `WorldZone.tbl` row ID (`+0x28`, Lua `idWorldZone`, `strZone`, and `strSubZone`)
    /// Wire: 15 bits.
    pub world_zone_id: u16,
}

impl Wire for WhoResponseEntry {
    const MIN_BITS: usize = 8 + 8 + 32 + 5 + 5 + 2 + 14 + 3 + 15;

    fn encode(&self, w: &mut BitWriter) -> Result<(), EncodeError> {
        w.write_wstring(&self.name, "WhoResponseEntry.name")?;
        w.write_wstring(&self.guild_or_unused_08, "WhoResponseEntry.guild_or_unused_08")?;
        w.put(self.level as u64, 32);
        w.write_uint(self.race_id as u64, 5, "WhoResponseEntry.race_id")?;
        w.write_uint(self.class_id as u64, 5, "WhoResponseEntry.class_id")?;
        w.write_uint(self.gender as u64, 2, "WhoResponseEntry.gender")?;
        w.write_uint(self.faction_id as u64, 14, "WhoResponseEntry.faction_id")?;
        w.write_uint(self.path_id as u64, 3, "WhoResponseEntry.path_id")?;
        w.write_uint(self.world_zone_id as u64, 15, "WhoResponseEntry.world_zone_id")?;
        Ok(())
    }

    fn decode(r: &mut BitReader<'_>) -> Result<Self, DecodeError> {
        let f_name = r.read_wstring("WhoResponseEntry.name")?;
        let f_guild_or_unused_08 = r.read_wstring("WhoResponseEntry.guild_or_unused_08")?;
        let f_level = r.read_bits(32)? as u32;
        let f_race_id = r.read_bits(5)? as u8;
        let f_class_id = r.read_bits(5)? as u8;
        let f_gender = r.read_bits(2)? as u8;
        let f_faction_id = r.read_bits(14)? as u16;
        let f_path_id = r.read_bits(3)? as u8;
        let f_world_zone_id = r.read_bits(15)? as u16;
        Ok(Self { name: f_name, guild_or_unused_08: f_guild_or_unused_08, level: f_level, race_id: f_race_id, class_id: f_class_id, gender: f_gender, faction_id: f_faction_id, path_id: f_path_id, world_zone_id: f_world_zone_id })
    }
}

/// Nested structure AccountEntitlement.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AccountEntitlement`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountEntitlement {
    /// `Entitlement.tbl` ID (`+0x00`)
    /// Wire: 32 bits.
    pub entitlement_id: u32,
    /// account entitlement count (`+0x04`); `0` = not held / cleared
    /// Wire: 32 bits.
    pub count: u32,
}

impl Wire for AccountEntitlement {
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

/// Nested structure AccountItemCooldown.
///
/// Spec: `spec/protocol/_STRUCTS.md` (`## AccountItemCooldown`); read FUN_14007a040.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccountItemCooldown {
    /// `AccountItemCooldownGroup.tbl` ID (`+0x00`, referenced by `AccountItem.accountItemCooldownGroupId`)
    /// Wire: 32 bits.
    pub cooldown_group_id: u32,
    /// remaining cooldown in seconds (`+0x04`; client stores deadline `tick_ms + remaining_seconds * 1000`, or removes entry when `0`)
    /// Wire: 32 bits.
    pub remaining_seconds: u32,
}

impl Wire for AccountItemCooldown {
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
