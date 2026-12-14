---
opcode: 0x07CC
name: RequestRewardRotationUpdate
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_140636ba0 (GameLib.RequestRewardUpdate FUN_1407091e0, GetRewardRotation FUN_140709210, GetRewardRotations FUN_140709370)
status: derived
date: 2026-11-18
---

# 0x07CC RequestRewardRotationUpdate (C2S)

Requests a refresh of active bonus reward rotations for a `RewardRotationContent.tbl` `contentTypeEnum` (`0..6`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 6+ Content Finder / Bonus Rewards): sent when Lua calls `GameLib.RequestRewardUpdate(eContentType)` or queries `GetRewardRotation` / `GetRewardRotations` (`FUN_140636ba0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `content_type` | `RewardRotationContent.contentTypeEnum` (`+0x00`, validated `< 7` in `FUN_140636ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Send limit

`FUN_140636ba0` keeps one limit per content type at `mgr + 0x150 + type * 0x14` (`DAT_140c65c20`): `+0x00` window start (client clock `DAT_140c636a8`), `+0x04` sends in the window, `+0x08` reset span, `+0x0c` most sends, `+0x10` window length. The constructor `FUN_140635840` (called from `FUN_1403e68f0` at world entry) sets them to start `clock - 1000`, count `0`, reset `1000`, most `1`, window `1000`. On a request with `elapsed = now - start`: below the window, the send is dropped when the count is at its most, else counted; below the reset span, the window moves on by its length (unreachable with these values); otherwise a new window starts at `now` with a count of `1`. So each content type is sent at most once per second, and the first request is sent at once. `GameLib.RequestRewardUpdate` (`FUN_1407091e0`) reads its argument with `FUN_140056d60` (`luaL_checkinteger`) and calls `FUN_140636ba0` only while the manager exists. `[code]`

## Confidence and open questions

- Wire layout (`32`-bit `u32` via `FUN_14007d000` / `FUN_14007d010`), `< 7` range check and per-content-type throttle in `FUN_140636ba0`, `0x038C` selector `11` (`FUN_1403f4740`), and Lua callers `RequestRewardUpdate` / `GetRewardRotation` / `GetRewardRotations` are `[code][table][lua]`-proven.
