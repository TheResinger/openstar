---
opcode: 0x00B1
name: RequestActionSetChanges
direction: C2S
client_functions:
  size: FUN_14008a990
  write: FUN_14008a9f0
  sub_write: FUN_14008a810
  sender: FUN_1403bb480
  lua: FUN_1407580e0
status: verified
date: 2026-11-18
---

# 0x00B1 RequestActionSetChanges (C2S)

Commits the current spec's 12-slot Limited Action Set (`ActionSetLib.RequestActionSetChanges`), staged ability tier changes (`world + 0x1458`), and full desired AMP list (committed + pending additions). Sent via world selector `3` (`FUN_1403f4900`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | u8 | `slot_count` | Number of LAS slots (`+0x00`; always `12` in `FUN_1403bb480`) |
| 1 | 32 × slot_count | u32[] | `slot_spell_ids` | `Spell4Base.tbl` IDs for slots `0..11` (`*(+0x08)`, raw `FUN_1403360d0`: slots `0..7` LAS abilities, `8` gadget, `9` path ability, `10..11` `0`) |
| 2 | 3 | u8 | `spec_index` | Zero-based current spec index (`+0x10`, `world + 0x6dec`, `0..3`) |
| 3 | 5 | u8 | `tier_change_count` | Number of staged ability tier edits (`+0x11`) |
| 4 | tier_change_count x struct | AbilityTierEntry[tier_change_count] | `tier_changes` | `{18-bit spell4_base_id, 8-bit tier}` records (`*(+0x18)`, `FUN_14008a810`; see [AbilityTierEntry](_STRUCTS.md#abilitytierentry)) |
| 5 | 7 | u8 | `amp_count` | Total desired AMP count for the current spec (`+0x20`) |
| 6 | 16 × amp_count | u16[] | `amp_ids` | `EldanAugmentation.tbl` IDs (`*(+0x28)`, raw `FUN_1403360d0`: committed list followed by pending additions) |

`AbilitiesBuilder.lua:284–292` (and `PathFrame.lua:221–227`) supplies a 12-item array of `Spell4Base` IDs. The Lua binding `FUN_1407580e0` rejects tables whose length is not `12` (`eResult = 25`, `InvalidActionSetTable`). `FUN_1403bb480` also refuses locally when a LAS update spell is active (`GameFormula` `1054` = `Spell4` `63684`, `eResult = 38`), the player is missing/dead (`27`), local validation `FUN_1404aacb0` fails, in combat (`30`), or in a restricted zone (`28`).

`AbilityBook.UpdateSpellTier(id, tier)` stages requested tiers (`1..9`) in `world + 0x1458` (`FUN_1403bb340`). `FUN_1403bb480` packs active staged entries into 8-byte native structs serialized as `18 + 8` bits by `FUN_14008a810`, appends the current spec's committed AMPs plus pending additions (`world + 0x6eb0`), and clears pending AMPs after sending.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007111e`, `FUN_14008a990`, `FUN_14008a9f0`, `FUN_14008a810`, `FUN_1403bb480`) matched the existing specification field-for-field with all fields and client guards proven. Promoted `status` from `partial` to `verified`.
