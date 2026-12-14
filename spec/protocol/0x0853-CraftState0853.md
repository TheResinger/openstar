---
opcode: 0x0853
name: CraftState0853
direction: S2C
client_functions:
  read: FUN_1400a4560
  dispatcher: 0x1403ef2fa
  handler: FUN_1405e6690
  uses: FUN_140430bf0
status: derived
date: 2026-11-18
---

# 0x0853 CraftState0853 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `passed` | Craft pass/success flag (`+0x00`) `[code]` |
| 1 | 15 | bits | `crafted_schematic_id` | Crafted `TradeSkillSchematic2.tbl` row ID (`+0x04`) `[code][table]` |
| 2 | 18 | bits | `crafted_item_id` | Crafted `Item2.tbl` row ID (`+0x08`) `[code][table]` |
| 3 | 32 | u32 | `unknown_0c` | Decoded `u32` unread by `FUN_1405e6690` (`+0x0C`) `[code]` |
| 4 | 32 | u32 | `discovery_hot_cold` | `CraftingLib.CodeEnumCraftingDiscoveryHotCold` (`0` `Cold`, `1` `Warm`, `2` `Hot`, `3` `Success`, `+0x10`) `[code]` |
| 5 | 4 | bits | `discovery_direction` | Discovery compass direction `0..8` (`0` `None`, `1` `N`, `2` `NE`, `3` `E`, `4` `SE`, `5` `S`, `6` `SW`, `7` `W`, `8` `NW`, `+0x14`) `[code]` |
| 6 | 32 | u32 | `earned_xp` | Tradeskill XP earned (`+0x18`) `[code]` |
| 7 | 32 | u32 | `returned_material_count` | Number of returned material `Item2.tbl` IDs (`+0x1C`) `[code]` |
| 8 | returned_material_count x 32 | u32[returned_material_count] | `returned_material_ids` | Raw `returned_material_count * 4` bytes (`FUN_140337160`) of returned material `Item2.tbl` row IDs (`+0x20`) `[code][table]` |

The last count is in **32-bit items**, not bytes `[code]`. The reader multiplies
it by four both to allocate (`0x1400a4659`) and to read (`0x1400a4676–0x1400a4688`) `[code]`.

The handler emits `CraftingSchematicComplete` via `FUN_140430bf0` `[code]`. Native
argument order and the consumer in `CraftingSummaryScreen.lua:138`
agree: active schematic ID from the client's preexisting craft state,
pass flag, XP, returned material IDs, crafted schematic ID, crafted item
ID. The result builder drops zero material IDs. In its pass branch, if
the active schematic/profession exists and hot/cold is not 3, the
handler emits `CraftingDiscoveryHotCold(hot_cold, direction)` before
the completion event (0x1405e6719–0x1405e6746). The client registers hot/cold as 0 Cold, 1 Warm, 2 Hot, 3 Success
(`0x1405a3420–0x1405a3584`). The Success registration uses the string
at `0x140b20d40` and explicitly pushes the IEEE-754 double 3.0 at
`0x1405a354c–0x1405a3556`. The value 3 suppresses the hint. Direction
registration reads the nine entries at `0x140c2e780`:
0 None, 1 N, 2 NE, 3 E, 4 SE, 5 S, 6 SW, 7 W, 8 NW.

## Completion clears the session; XP presentation order

After emitting the completion event, the handler clears the
current-craft record beginning at profession manager +0x438
(`0x1405e67c4–0x1405e67e1`) and restores its default factors
(`0x1405e67f0–0x1405e681e`). This reset runs for failed as
well as successful completions; it is not conditional on the
crafted item ID being nonzero.

The stock `CraftingSummaryScreen.lua` handler returns immediately
when `idItemCrafted == 0` (lines 138–141). Thus a completion
with item ID zero can clear native craft state without opening
the summary window. This establishes client behavior, not a
retail server error convention.

When XP is positive, the summary reads the profession's current
total from `GetTradeskillInfo` and adds the completion's
`earned_xp` (lines 175–185). To avoid displaying that award
twice, the inferred server ordering is: send `0x0853` while the
client still has the old total, then send
[0x0860](0x0860-TradeskillRecord.md) with the new total `[inferred]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400794da`, `FUN_1400a4560`, `FUN_1405e6690`, `FUN_140430bf0`, `FUN_1405a3000`) matched all 9 fields (`166 + returned_material_count * 32` bits) and handler behavior field-for-field. Promoted `status` from `partial` to `derived`; `unknown_0c` (`+0x0C`) is unread in the client.
