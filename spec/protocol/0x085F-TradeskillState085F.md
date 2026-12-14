---
opcode: 0x085F
name: TradeskillState085F
direction: S2C
client_functions:
  read: FUN_1400a3c60
  dispatcher: 0x1403ec95b
  handler: FUN_1403b6760
  uses: FUN_1405e7080, FUN_1405e5900, FUN_1405e5f20
status: verified
date: 2026-11-18
---

# 0x085F TradeskillState085F (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `tradeskill_id` | `TradeSkill.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `schematic_id` | Learned `TradeSkillSchematic2.tbl` row ID (`+0x04`) `[code][table]` |
| 2 | 32 | f32 | `x` | Revealed coordinate centre `fVectorX` (`+0x08`, `FUN_14006c1c0`) `[code]` |
| 3 | 32 | f32 | `y` | Revealed coordinate centre `fVectorY` (`+0x0C`, `FUN_14006c1c0`) `[code]` |

The handler resolves the schematic, obtains the profession from its
table row, writes the two coordinates into the same map (`prof+0x58`) via `FUN_1405e7080` as
[0x0856](0x0856-TradeskillState.md), then passes the explicit profession
and schematic IDs to the learn path `FUN_1405e5900` (`CraftingSchematicLearned`) `[code]`.

The lookup `FUN_1405e5f20` resolves the same schematic and reads the map
at profession `+0x58` `[code]`. The `GetSchematicInfo` Lua table builder calls the
lookup at `0x14059f324`; it writes its pair as `fVectorX` and
`fVectorY` at `0x14059f74d` and `0x14059f790` `[code]`. The client UI uses
those values as the revealed coordinate centre
(`CraftingGrid.lua:1068–1069`) `[lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078f1c`, `FUN_1400a3c60`, `FUN_1403b6760`, `FUN_1405e5900`) matched the fixed 128-bit (`32 + 32 + 32 + 32`) layout and schematic-learned handler field-for-field. Promoted `status` from `partial` to `verified`.
