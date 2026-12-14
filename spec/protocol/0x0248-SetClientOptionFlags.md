---
opcode: 0x0248
name: SetClientOptionFlags
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_1403f7640
status: derived
date: 2026-11-18
---

# 0x0248 SetClientOptionFlags (C2S)

Sends the updated `world+0x7ba4` client option bitmask (live update counterpart to field 1 of [0x00D5 ClientOptionsInit](0x00D5-ClientOptionFlags.md)). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent by `FUN_1403f7640` when bit `0` of `world+0x7ba4` changes.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `option_flags` | updated `world+0x7ba4` bitmask (`bit 0` toggled by `FUN_1403f7640`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `u32`) and `world+0x7ba4` update in `FUN_1403f7640` are `[code]`-proven.
