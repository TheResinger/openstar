---
opcode: 0x025E
name: CharacterInitialize
direction: S2C
client_functions:
  read: FUN_14008cee0
  sub_readers: FUN_14008c0d0, FUN_1400ab910, FUN_14008cdf0, FUN_14006bff0
  handler: FUN_1403b5f80
  uses: FUN_1403b77d0, FUN_1403cab70, FUN_1403ca2b0, FUN_1403b5040
status: derived
date: 2026-11-20
---

# 0x025E CharacterInitialize (S2C)

The world handler (`FUN_1403b5f80`) applies initial character state and **emits Apollo `"CharacterCreated"` (`0x1403b6738`) — the SOLE emitter of `"CharacterCreated"` in `WildStar64.exe`** `[code]`. It requires the local-player unit at `world + 0x78`, set by [0x019B](0x019B-AssignLocalPlayer.md) `[code]`.

> **Critical Lifecycle & Action-Bar Invariants ([ui-lifecycle.md](../rules/ui-lifecycle.md)) `[code][table][lua]`:**
> 1. **Send `0x025E` STRICTLY ONCE per character world session (initial login from `0x07DD` only):** `CUIManager` (`world + 0x7340`) and all loaded Lua addons persist across in-world [0x00AD WorldEntryPrepare](0x00AD-WorldEntryPrepare.md) transfers (`FUN_1403b6de0`). During login's first `"CharacterCreated"`, `ClassResources.lua` builds its HUD form (`self.wndMain`) and sets **`self.xmlDoc = nil`** (`:257, :342, :474, :552, :678, :828`) **without unregistering `"CharacterCreated"`**. Re-sending `0x025E` on an in-world `0x00AD` transfer, subsequent `0x00F2`, or `0x063A ZoneChanged` fires `"CharacterCreated"` with `self.xmlDoc == nil`, making `Apollo.LoadForm(nil, ...)` (`FUN_14011cf30` -> `FUN_14012a990 == 0`) return `nil` and crashing `ClassResources.lua:646` (`attempt to index field 'wndMain' (a nil value)` on Warrior) `[code][lua]`.
> 2. **Include unlocked class active innate `Spell4Base.tbl` ID(s) in `items[]` (`location == 4` -> `world + 0xA90`):** `GCBar 2` (`DAT_140c89d90`, the `R` `ActionBarInnate` button set by [0x019F StanceChanged](0x019F-StanceChanged.md)) runs `FUN_1405c8ec0` every frame, which calls `FUN_1403c1780(world, spell4BaseId)` on `world + 0xA90`; if the class's active innate `Spell4Base.tbl` ID (`Warrior: 30828, [L6+] 30978`; `Engineer: 31779, [L6+] 31794`; `ESPer: 38012`; `Medic: 46615`; `Stalker: 30075, [L6+] 30076, [L10+] 23164`; `Spellslinger: 31213`) is absent from `world + 0xA90`, `FUN_1405cacc0` wipes the `R` button icon to `L""` every frame and `R` cannot be cast (`FUN_1405c9900`) `[code][table]`.

## Fields in wire order

| Bits | Name | Meaning |
|---|---|---|
| 32 | `item_count` | Number of records in the next field (`+0x00`) |
| variable | `items` | `item_count` [ItemRecord](_STRUCTS.md#itemrecord) entries (`FUN_14008c0d0`), each followed by a 6-bit `update_reason` at record offset `+0xa8` (`*(+0x08)`) |
| 960 | `currency_totals` | 15 little-endian `u64` currency totals (`+0x10..+0x87` -> `world + 0x15f8..+0x1668`) |
| 64 | `money_trade_limit` | Stored at world +0x1670 (`+0x88`); remaining copper cash-trade allowance exposed by `GameLib.GetMoneyTradeLimit` (`FUN_1406f7d60`) when `RewardProperty` `20` (`MoneyTradeLimit`) != 0 (0 / unused on NA/EU `Hybrid`) |
| 32 | `xp` | Current character XP stored at `world + 0x1678` (`+0x90`, fires `UI_XPChanged`) |
| 32 | `rest_xp` | Current rest XP stored at `world + 0x1688` (`+0x94`) |
| 32 | `item_proficiency_mask` | Stored at world +0x1b40 (`+0x98`); checked against `ItemProficiency` row masks |
| 32 | `elder_points` | Current Elder Points stored at `world + 0x168c` (`+0x9c`, updated incrementally by [0x01A4](0x01A4-ElderPointsGained.md)) |
| 32 | `rest_elder_points` | Rest Elder Points stored at `world + 0x1690` (`+0xa0`) |
| 3 | `active_spec_index` | Zero-based action set (`+0xa4` -> `world + 0x6dec`); Lua `GetCurrentSpec` returns this plus 1 |
| 16 | `amp_power_bonus` | Signed `i16` additive AMP power bonus (`+0xa6`, `FUN_14006bff0` -> `world + 0x6e64`; same slot as [0x01A1](0x01A1-AmpPowerUpdate.md)) |
| 32 | `num_unlocked_specs` | Unlocked action-set count / value stored at `world + 0x6de4` (`+0xa8`) |
| variable | `reputations` | Faction reputation block (`+0xb0`, `FUN_1400ab910` -> `FUN_1403cab70`): 14-bit `primary_faction_id`, 16-bit `faction_count`, then `faction_count` pairs of `{14-bit faction_id, f32 reputation}` |
| 32 | `record_count_c0` | Number of records in the next field (`+0xc0`) |
| 60 × count | `records_c8` | Each record (`FUN_14008cdf0`, `0x10` bytes) is `32, 18, 5, 5` bits (`*(+0xc8)`, candidate ability/cooldown seed entries; subfields partially unproven) |
| 32 | `input_key_set` | Current input key set (`+0xd0`); normalized to `3` or `4` at `world + 0x7590` |
| 16 | `bind_point_id` | `BindPoint.tbl` ID (`+0xd4` -> `world + 0x1694`) |
| 32 | `costume_index` | Zero-based costume index (`+0xd8` -> `world + 0xa40`); Lua `GetCostumeIndex` adds 1 |
| 32 | `attribute_points` | Stored at `world + 0x560` (`+0xdc`); exposed through `GetAttributePoints` |
| 32 | `pvp_flag_remaining_ms` | Remaining PvP flag duration in ms (`+0xe0`); added to current client tick at `world + 0x6de8` |
| 6 | `unlocked_amp_count` | Number of 16-bit unlocked AMP IDs in the next field (`+0xe4` -> `world + 0x6df0`) |
| 16 × count | `unlocked_amp_ids` | Raw little-endian `u16` `EldanAugmentation.tbl` IDs (`*(+0xe8)` -> `world + 0x6df4`) |
| 8192 | `supply_satchel` | 512 little-endian `u16` entries (`+0xf0..+0x4ef` -> `world + 0x148`) |
| 32 | `gear_score` | IEEE `f32` (`+0x4f0` -> `world + 0x55c`), exposed through `GetGearScore` |
| 1 | `is_pvp_server` | Exposed through `GameLib.IsPvpServer` (`+0x4f4` -> `world + 0x751c`) |
| 32 | `matching_state_4f8` | `MatchingMapPrerequisite.tbl` (`matchingEligibilityFlagEnum`) bitmask copied to `DAT_140c65b98 + 0xa0` (`+0x4f8`, updated incrementally by [0x05B8](0x05B8-MatchingEligibilityUpdate.md) and checked by `FUN_1405c3960`; `MatchingMapPrerequisite.tbl` is empty in Build 16042) `[code][table]` |
| 32 | `tradeskill_count` | Number of initial tradeskill summary records (`+0x4fc`) |
| 46 × count | `tradeskills` | Each inline record (`*(+0x500)`) is `14` bits `tradeskill_id` then `32` bits value |

The raw blocks and arrays read from the current bit cursor without padding. All numeric values use the shared LSB-first bitstream.

## Smallest structural payload

Zero counts omit the item list, the records at `c8` and `500`, and the variable words at `e8`. The record at `b0` still requires its 14-bit value and 16-bit count. Both fixed byte blocks are always present. The six-bit reason at item offset `a8` is consumed by the outer reader after each call to the nested item reader.

A zero count in `b0` passes `FUN_1403cab70` once the local-player unit is assigned. The handler skips the entry loop and returns success without reading the 14-bit header value. The header still has to be serialized. This confirms the empty-record gate in the binary. A live check of the complete minimal payload remains pending.

## Evidence

Capture verification is pending.

## Further handler meanings

The initial bind point at packet +0xd4 is copied to world
+0x1694 (`0x1403b61fa–0x1403b6200`), the same field updated
by [0x016D](0x016D-BindPointSet.md). `HasBindPoint`
(`FUN_1406fbe80`) resolves it with `FUN_1401ed460`;
the table descriptor at `0x140a69480` points to the
literal `BindPoint`. A zero or unresolved row makes the
Lua predicate false.

The bit at packet +0x4f4 goes to world +0x751c
(`0x1403b6234–0x1403b623a`). The Lua registration
`IsPvpServer` selects `FUN_140701310`, which returns
whether that field is nonzero. This is the realm/server flag,
not the local player's individual PvP flag.

Packet +0x98 is copied to world +0x1b40
(`0x1403b61ed–0x1403b61f3`). `FUN_1403ca2b0` resolves an
`ItemProficiency` row (`FUN_14020c160`, table descriptor
`0x140a6ade0`), then returns the intersection of the row's
nonzero mask at +0x04 with this field. A missing row or a row
with mask zero returns true. This establishes its role as the
character's item-proficiency mask; individual bit names have
not yet been mapped.

Separately, packet +0xd0 is normalized: values 3 and 4 are kept,
all others become 3 before storage at world +0x7590
(`0x1403b6365–0x1403b6387`). The local value is exposed by `GetCurrInputKeySet`
(`FUN_1406f5fb0`), and `SetCurrInputKeySet`
(`FUN_1406f5fe0`) writes the same field. Thus this is the
input key-set selector. The names of key sets 3 and 4 have
not yet been verified.

Packet +0xa4 goes to world +0x6dec at
`0x1403b6092–0x1403b6099`. `GetCurrentSpec`
(`FUN_140748e60`) returns that byte plus one; the wire value
is zero-based, distinct from the Lua index. This agrees with the
incremental [0x0175](0x0175-SpecChanged.md) path.

Packet +0xdc goes to world +0x560 at
`0x1403b6214–0x1403b621a`; `GetAttributePoints`
(`FUN_1406febc0`) converts it from a signed 32-bit integer
to a Lua number. This documents the final client's API, not a
claim that retail still awarded these points.

Packet +0x4f0 goes to world +0x55c at
`0x1403b629a–0x1403b62a3`. The value is float32:
`GetGearScore` (`FUN_1406f9c10`) loads it with
`movss` and converts it to a Lua double. These field meanings
do not prove a complete minimum character initialization payload.

The costume index at packet +0xd8 is copied to world +0xa40
(`0x1403b6207–0x1403b620d`). `GetCostumeIndex`
(`FUN_1407632c0`) reads that field and adds one for Lua,
so the wire and local storage use a zero-based index.

The PvP timer at packet +0xe0 is added directly to the current
client tick at `0x1403b6221–0x1403b622d` and stored at
world +0x6de8. `GetPvpFlagInfo` (`FUN_140700cc0`) uses
that deadline only while a player exists and its flag predicate
passes. It subtracts the current tick and converts milliseconds
to integer seconds for the Lua result
(`0x140700edb–0x140700f55`). Expired or inapplicable
deadlines clear the cached field and expose zero. This establishes
a remaining-duration input; it is not a timestamp supplied in
server clock units. The precise flag transition that starts
the timer remains a runtime question.

Packet +0x88 (`money_trade_limit`) is copied to world +0x1670 at
`0x1403b605b` (and updated incrementally by
[0x0919](0x0919-PlayerCounterUpdate.md) `type = 30`, firing
`"MoneyTradeLimitChanged"`). `GameLib.GetMoneyTradeLimit`
(`FUN_1406f7d60`), `P2PTrading.SetMoney` (`FUN_1403a6ce0`), and
guild-bank cash checks (`FUN_140587f10`, `FUN_14058e950`,
`FUN_14069a980`, `FUN_14069aa30`) consult world +0x1670 only when
`FUN_1403b5040(world)` ([0x092C](0x092C-RewardProperties.md)
`RewardProperty` `20` `MoneyTradeLimit`, `object_id = 0`) is
nonzero; on NA/EU `Hybrid` (`RewardProperty` `20` omitted/`0`),
`GetMoneyTradeLimit()` returns `nil` regardless of world +0x1670.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071a77`, `FUN_14008cee0`, `FUN_1403b5f80`) matched all 28 wire fields and bit widths bit-for-bit. Added resolved field meanings for `xp` (`+0x90`), `rest_xp` (`+0x94`), `elder_points` (`+0x9c`), `rest_elder_points` (`+0xa0`), signed `i16` `amp_power_bonus` (`+0xa6`), `num_unlocked_specs` (`+0xa8`), `reputations` (`+0xb0`, `FUN_1400ab910` -> `FUN_1403cab70`), `unlocked_amp_ids` (`+0xe4`/`+0xe8`), `matching_state_4f8` (`+0x4f8`), and `tradeskills` (`+0x4fc`/`+0x500`). Left `status: derived` because `records_c8` (`FUN_14008cdf0`) subfields and `matching_state_4f8` server semantics remain partially unproven.
