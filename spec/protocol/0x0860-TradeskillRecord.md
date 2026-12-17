---
opcode: 0x0860
name: TradeskillRecord
direction: S2C
client_functions:
  read: FUN_1400a3850
  dispatcher: 0x1403ec945
  handler: FUN_1405e52f0
  uses: FUN_1405e6000, FUN_1405e5900
status: derived
date: 2026-11-18
---

# 0x0860 TradeskillRecord (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `tradeskill_id` | `Tradeskill.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `xp` | Total profession XP used to select the tier (`+0x04` -> `prof+0x50`) `[code]` |
| 2 | 32 | u32 | `flags` | Profession flags; bit `0` is active (`+0x08` -> `prof+0x0C`) `[code]` |
| 3 | 32 | u32 | `unknown_0c` | Copied to `prof+0x10` (`+0x0C`); `CraftingLib.GetAvailableProperties` (`FUN_14059c210`) reads it as flags: a `UnitProperty2.profiencyFlagEnum` (`+0x2c`) must be all in it (every row has 0 in the shipped data) `[code]` |
| 4 | 32 | u32 | `talent_points` | Available/earned talent points (`+0x10` -> `prof+0x14`) `[code]` |
| 5 | 10 x 32 | u32[10] | `talent_ids` | Raw 40 bytes (`FUN_140337160(..., 0x28)`) of ten selected `TradeskillBonus.tbl` row IDs (`TradeskillTalentTier.tradeSkillBonusId00..04`), one per tier; `0` means no selection (`+0x14..+0x3B` -> `prof+0x18..+0x3F`) `[code][table]` |

This is also the record body (`TradeskillRecordEntry` in [_STRUCTS.md](_STRUCTS.md#tradeskillrecordentry)) in the first array of
[0x0856](0x0856-TradeskillState.md) `[code]`. The native reader obtains the final
40 bytes through the unaligned raw-block codec, not as an array with
its own count `[code]`.

The update handler at `0x1405e5304–0x1405e5337` selects the profession
by ID, writes XP at local +0x50, and stores only the least significant
flag bit at local +0x0c. It compares XP against the tier thresholds
at `0x1405e53b6–0x1405e53ce`. The remaining words are copied at
`0x1405e533a–0x1405e538b`; the +0x0c word and live behavior remain open.
The talent sender reads local +0x14 for the points threshold and
local +0x18 plus four times the zero-based tier for the selected ID
(`0x14059aa04–0x14059aa1e`). Schematic lists and discovery coordinates are
separate arrays in 0x0856, outside this record body.

## Delta processing and local schematic learning

The handler remembers the old XP, active bit and derived tier before
writing the incoming record. It creates an absent profession through
`FUN_1405e6000(manager, id, 1)`
(`0x1405e5304–0x1405e531e`). It recomputes tier by comparing
the new total XP with the profession's ordered tier thresholds
(`0x1405e53b6–0x1405e53da`).

When the player unit exists (guard at `0x1405e53dd`), deltas
produce separate presentation effects:

- Active bit changed: the client selects localized text 60108 when
  previously inactive or 215978 when previously active
  (`0x1405e53ef–0x1405e5409`), then emits chat and a floater.
  If now active, it also triggers the profession tutorial where
  configured. A further learned event excludes harvesting professions
  (static flag 2) and profession 22
  (`0x1405e548d–0x1405e54e9`).
- XP changed: the client formats localized text 195954 with
  `new_total - old_total`, then emits chat and a floater
  (`0x1405e54fd–0x1405e5580`). The wire field is a total,
  not an XP award.
- Tier changed: after a tier notification, the client walks the
  schematic table. For a row belonging to this profession with flag
  1, tier not above the new tier, and ID not already known, it invokes
  the local learn helper `FUN_1405e5900`
  (`0x1405e5674–0x1405e56ed`). The server need not send each
  auto-learn schematic merely to repeat this transition.

The generic profession-updated event is suppressed for profession 22
(`0x1405e5710–0x1405e573a`) `[code]`. The `+0x0c` packet word remains
unread in the client `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078e27`, `FUN_1400a3850`, `FUN_1405e52f0`) matched the fixed 480-bit (`5 x 32 + 10 x 32`) layout and delta handler field-for-field. Promoted `status` from `partial` to `derived`; `unknown_0c` (`prof+0x10`) was then thought unread; 2026-12-17: `CraftingLib.GetAvailableProperties` (`FUN_14059c210`) reads it as flags: a `UnitProperty2.profiencyFlagEnum` (`+0x2c`) must be all in it (every row has 0 in the shipped data).
