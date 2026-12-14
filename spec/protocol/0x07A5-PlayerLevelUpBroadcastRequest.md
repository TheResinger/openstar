---
opcode: 0x07A5
name: PlayerLevelUpBroadcastRequest
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_1403c9df0 (queued by FUN_1403c9e60 from PlayerLevelChange FUN_14045edd0 and GameLib.ReplayLevelUp FUN_140703b30)
status: derived
date: 2026-11-18
---

# 0x07A5 PlayerLevelUpBroadcastRequest (C2S)

Notifies the server when the local player's queued level-up ding/callout (`FUN_1403c9e60`) plays or `GameLib.ReplayLevelUp(nLevel)` is invoked, triggering the level-up visual/celebration for `level`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (first met at Level 1 -> Level 2!): queued automatically in `FUN_14045edd0` (`PlayerLevelChange`) and manually via `GameLib.ReplayLevelUp` (`FUN_140703b30`, rate-limited to 1/s).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `level` | character level being celebrated/replayed (`+0x00`, `<= local_player_level` at `player + 0x38`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `u32`), `PlayerLevelChange` (`FUN_14045edd0`) -> `FUN_1403c9e60` -> `FUN_1403c9df0`, and `GameLib.ReplayLevelUp` (`FUN_140703b30`) are `[code][lua]`-proven.
