---
opcode: 0x0793
name: OpenFortunesWorldNotify
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_1404d6290 (GameLib.OpenFortunes)
status: derived
date: 2026-11-18
---

# 0x0793 OpenFortunesWorldNotify (C2S)

Empty world-server notification sent alongside [0x03D3 FortunesOpenSessionRequest](0x03D3-FortunesOpenSessionRequest.md) when the player opens Madam Fay's Fortunes (`OpenFortunes`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Madam Fay's Fortunes / Gacha UI): sent on selector `3` (`FUN_1403f4900`) immediately after sending `0x03D3` on selector `19` (`FUN_1400161d0`) in `FUN_1404d6290` (`OpenFortunes`) and firing `ShowGachaUI`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70`, `write FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`0` bits), dual send (`0x03D3` sel `19` + `0x0793` sel `3`) in `FUN_1404d6290`, and `ShowGachaUI` emission are `[code][lua]`-proven.
- Unproven: exact server-side side effect on the world server when `0x0793` arrives (e.g., character state / analytics / loot-pool sync trigger `[inferred]`).
