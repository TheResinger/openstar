---
opcode: 0x07FB
name: SpellTargetResults
direction: S2C
client_functions:
  read: FUN_1400956e0
  handler: FUN_14053f090 (world dispatcher case 0x1403ee1fe: cast = FUN_140561c30(mgr, casting_id))
status: derived
date: 2026-11-19
---

# 0x07FB SpellTargetResults (S2C)

Reports per-unit non-hit outcomes of a cast (e.g. misses/deflects where no `SpellTargetInfo` effects are applied); `result == 0` displays the miss floater on the unit `[code]`.

**Where in the flow:** in world: a cast resolves against units without applying effects to them `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, looked up via `FUN_140561c30`); unknown IDs are ignored `[code]` |
| 1 | 32 | u32 | `entry_count` | number of `SpellTargetResult` entries (`+0x04`) `[code]` |
| 2 | entry_count x struct | SpellTargetResult[entry_count] | `entries` | per-unit non-hit outcomes (`+0x08`; see [SpellTargetResult](_STRUCTS.md#spelltargetresult)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Sets `cast+0x150 = 6` `[code]`.
- For `result == 0`, `FUN_140542a30` spawns a world-text miss floater (`0x3030`) on `unit_id`, and `FUN_14039c720` records combat events `1` / `4` when the controlled unit is the caster or target; non-zero `result` values look up localized string `0x302F` (unused further in `FUN_14053f090`) `[code]`.
- If the controlled unit is the missed unit, has no target (`unit+0x108 == 0`), and `DAT_140c45ed0` is clear, `FUN_14055b0e0` auto-targets the caster `[code]`.

## Evidence

- Registry entry: opcode 2043 (`struct_size = 16`, `read = FUN_1400956e0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400956e0`, `FUN_14053f090`, `FUN_140542a30`) matched all top-level and `SpellTargetResult` fields field-for-field. Kept `status: derived` because `SpellTargetResult.unknown_8` and non-zero `SpellTargetResult.result` values remain `[unproven]`.
