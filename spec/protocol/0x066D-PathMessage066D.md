---
opcode: 0x066D
name: PathMessage066D
direction: S2C
client_functions:
  read: FUN_14007a550
  sub_read: FUN_140337160
  dispatcher: 0x1403ece32
  handler: FUN_14042dfd0
  uses: FUN_140432a10, FUN_1404342e0
status: derived
date: 2026-11-18
---

# 0x066D PathMessage066D (S2C)

Opens the Settler depot build UI with the depot's available improvement groups (`InvokeSettlerBuild`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `depot_unit_id` | Settler depot world unit ID (`+0x00`) |
| 1 | 32 | u32 | `count` | Number of `PathSettlerImprovementGroup.tbl` row IDs (`+0x04`; `0` is ignored) |
| 2 | count x 32 | u32[count] | `group_ids` | Raw `count * 4` bytes of `PathSettlerImprovementGroup.tbl` row IDs (`*(+0x08)`, `FUN_140337160` via `LEA R8, [R8*4]` at `0x14007a5dc`) |

Dispatch branch `0x1403ece32` requires a local player, an active `0x1E` (`SettlerImprovement`) interaction at `world+0x6644`, `count != 0`, and a resolvable `depot_unit_id`. `FUN_14042dfd0` resolves each `group_id` through `FUN_140432a10` (`PathSettlerImprovementGroup.tbl`), wraps each resolved group as a `Game.SettlerImprovement` Lua userdata (`FUN_1404342e0`), plays UI sound `0x62`, and fires `InvokeSettlerBuild(unit, improvements)` (`0x14042e0e4`). Tier construction requests are sent via [0x0670](0x0670-RequestSettlerBuildTier.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c630`, `FUN_14007a550`, `0x1403ece32`, `FUN_14042dfd0`, `FUN_140432a10`) matched the `32 + 32 + count*32` wire layout and resolved the array key namespace (`PathSettlerImprovementGroup.tbl` row IDs). Promoted `status` from `partial` to `derived`.
