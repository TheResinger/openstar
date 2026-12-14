---
opcode: 0x0893
name: DuelAccepted
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ed338)
  uses: FUN_14042cea0 (DuelStateChanged), FUN_14042cf30 (DuelAccepted)
status: derived
date: 2026-11-18
---

# 0x0893 DuelAccepted (S2C)

Notifies participants that a duel challenge was accepted, moving the target to `CodeEnumDuelState.Pending` (`2`) and starting the `5.0` s countdown (`DuelAccepted`).

**Where in the flow:** in world (Level 1+): broadcast after [0x00E8 DuelAccept](0x00E8-DuelAccept.md); `Duel.lua` `OnDuelAccepted` counts down 5 seconds until [0x0895 DuelBegin](0x0895-DuelBegin.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `challenger_unit_id` | challenger's world unit ID (`+0x00`) |
| 1 | 32 | u32 | `target_unit_id` | accepter's world unit ID (`+0x04`; if equal to `playerUnit->id`, sets `world + 0x6ee4 = 2` `Pending` and fires `DuelStateChanged`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `u32`s via `FUN_14007a040`), inline handler `0x1403ed338`, and `GameFormula.tbl` row `896` (`0x380`, `dataint0 = 5000` ms -> `5.0` s passed to `DuelAccepted`) in `FUN_14042cf30` are `[code][lua][table]`-proven.
