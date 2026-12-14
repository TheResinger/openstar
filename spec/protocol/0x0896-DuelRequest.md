---
opcode: 0x0896
name: DuelRequest
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: FUN_1403ddec0 (world dispatcher case 0x1403ed326)
status: derived
date: 2026-11-18
---

# 0x0896 DuelRequest (S2C)

Broadcasts a new duel challenge from `challenger_unit_id` to `target_unit_id`, setting local duel state (`Pending = 2` for challenger, `WaitingToAccept = 1` for target) and posting chat notice.

**Where in the flow:** in world (Level 1+): broadcast after [0x00EC DuelInitiate](0x00EC-DuelInitiate.md); target's `Duel.lua` opens the accept/decline prompt on `DuelStateChanged(WaitingToAccept, unitOpponent)` (`0x00E8` / `0x00E9`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `challenger_unit_id` | challenging player's world unit ID (`+0x00`) |
| 1 | 32 | u32 | `target_unit_id` | challenged player's world unit ID (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (two `u32`s via `FUN_14007a040`), `CodeEnumDuelState` (`Pending = 2`, `WaitingToAccept = 1`) and `opponent_unit_id` (`world + 0x6ee0`) assignments, and localized strings `0x694f3`/`0x694ef`/`0x694f4` in `FUN_1403ddec0` are `[code][lua][table]`-proven.
