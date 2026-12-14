---
opcode: 0x071B
name: RandomRollRequest
direction: C2S
client_functions:
  write: FUN_1400a2a60
  size: FUN_140083180
  sender: FUN_14063f320 (/roll and /random)
status: derived
date: 2026-11-18
---

# 0x071B RandomRollRequest (C2S)

Requests a server-authoritative random roll (`/roll` or `/random`, default `1..100`, max `1000000`). Answered by S2C [0x071C RandomRollResult](0x071C-RandomRollResult.md). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 1+): sent when typing `/roll` (`0x97078`) or `/random` (`0x97077`), with optional `<max>` or `<min> <max>` arguments (`0 <= min <= max <= 1000000`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `roller` | 14-bit `realm_id` + 64-bit `character_id` (`+0x00..+0x0f`, zeroed `{0, 0}` on C2S send by `FUN_14063f320`; filled by server in `0x071C`) |
| 1 | 32 | u32 | `min_roll` | inclusive minimum roll (`+0x10`; default `1`) |
| 2 | 32 | u32 | `max_roll` | inclusive maximum roll (`+0x14`; default `100` `0x64`, client rejects `> 1000000` `0xf4240` or `< min_roll`) |
| 3 | 32 | u32 | `roll_result` | placeholder result (`+0x18`, always `0` on C2S send; filled by server in `0x071C`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`174` bits `0xae`), `/roll` & `/random` slash bindings (`0x97077`, `0x97078`), default `1..100`, and cap `1000000` in `FUN_14063f320` are `[code][table]`-proven.
