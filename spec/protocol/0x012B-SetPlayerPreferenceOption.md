---
opcode: 0x012B
name: SetPlayerPreferenceOption
direction: C2S
client_functions:
  write: FUN_14007ec70
  size: FUN_14007ec60
  sender: FUN_1403f7510, FUN_1403f7570, FUN_1403f75d0, FUN_1407055b0
status: derived
date: 2026-11-18
---

# 0x012B SetPlayerPreferenceOption (C2S)

Updates a server-persisted player preference value by `(option_type, value)`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** world entry / Options UI: sent when toggling `world+0x7ba0` bitmask flags (`option_type = 0`, bits `0x2`, `0x4`, `0x8` in `FUN_1403f7510..1403f75d0`) or challenge sharing preference (`option_type = 1` in `FUN_1407055b0` `GameLib.SetSharedChallengePreference`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `option_type` | `0` = `world+0x7ba0` preference bitmask; `1` = shared challenge preference (`world+0x7bac`) |
| 1 | 32 | u32 | `value` | new 32-bit bitmask or enum value for `option_type` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`2 x u32` = 64 bits) and all 4 sender functions (`option_type` `0` and `1`) are `[code]`-proven.
- `GameLib.SetSharedChallengePreference` is registered at `FUN_1407055b0` (it reads its argument with `FUN_140056d60` and calls `FUN_1403f4900(world, 299, {1, value})`); the earlier `FUN_140702010` is an address inside `GameLib.GetGameExitInfo` (`FUN_140701bd0`) `[code]`.
