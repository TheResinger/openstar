---
opcode: 0x085E
name: TradeskillState085E
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403ec96d
  handler: FUN_1405e5760
  uses: FUN_1405e7160, FUN_1405e5ae0
status: verified
date: 2026-11-18
---

# 0x085E TradeskillState085E (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `tradeskill_id` | `TradeSkill.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `schematic_id` | `TradeSkillSchematic2.tbl` row ID to remove/unlearn (`+0x04`) `[code][table]` |

The handler looks up the schematic and finds its profession using
the schematic table row `[code]`. If the coordinate map at profession `+0x58`
contains that schematic, the handler removes the matching triple via `FUN_1405e7160`
(`0x1405e5793–0x1405e57c6`) `[code]`. It then passes the explicit packet
tradeskill ID and schematic ID to `FUN_1405e5ae0` `[code]`. That helper
removes the ID from the profession's known schematic list at `+0x40`
and fires `ProfessionUpdated` on a match `[code]`.

This complements [0x085F](0x085F-TradeskillState085F.md), which
installs the coordinate and learns the schematic `[code]`. Use the profession
that owns the schematic so both paths address the same profession `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078f4d`, `FUN_14007a040`, `FUN_1405e5760`, `FUN_1405e5ae0`) matched the fixed 64-bit (`32 + 32`) layout and schematic removal behavior field-for-field. Promoted `status` from `partial` to `verified`.
