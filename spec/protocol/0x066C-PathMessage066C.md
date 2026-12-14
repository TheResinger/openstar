---
opcode: 0x066C
name: PathMessage066C
direction: S2C
client_functions:
  read: FUN_14007aa70
  dispatcher: 0x1403ed026
  uses: FUN_140432a10
status: derived
date: 2026-11-18
---

# 0x066C PathMessage066C (S2C)

Delivers the result of a Settler depot build request (`SettlerBuildResult`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `result` | Build result code passed to `SettlerBuildResult(result, name)` (`+0x00`; client registers no Lua enum) |
| 1 | 15 | bits | `unknown_4` | Nonzero enables localized group-name lookup (`+0x04`; `[inferred]` `PathSettlerImprovement.tbl` ID, exact value unproven) |
| 2 | 14 | bits | `group_id` | `PathSettlerImprovementGroup.tbl` row ID (`+0x08`) |

Inline dispatch branch `0x1403ed026` requires a local player and an active `0x1E` (`SettlerImprovement`) interaction at `world+0x6644`. When `unknown_4 != 0`, it resolves `group_id` via `FUN_140432a10` (`PathSettlerImprovementGroup.tbl`) and localizes `localizedTextIdName` (`row+0x08`, `*(group + 0x18) + 0x10`); otherwise it uses `""`. It fires `SettlerBuildResult(result, name)` at `0x1403ed091` (`BuildMap.lua` closes the build window regardless of `result`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c6f4`, `FUN_14007aa70`, `0x1403ed026`, `FUN_140432a10`) matched the `32 + 15 + 14` bit layout and resolved `group_id` to `PathSettlerImprovementGroup.tbl`. Promoted `status` from `partial` to `derived`; `result` enum values and exact non-boolean meaning of 15-bit `unknown_4` remain unproven.
