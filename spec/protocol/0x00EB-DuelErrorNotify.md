---
opcode: 0x00EB
name: DuelErrorNotify
direction: S2C
client_functions:
  read: FUN_14007e950
  handler: FUN_1403cbb60 (world dispatcher case 0x1403ed2d1)
status: derived
date: 2026-11-18
---

# 0x00EB DuelErrorNotify (S2C)

Displays a localized duel error message on PvP/system chat (`channel 10`) when a duel request fails.

**Where in the flow:** in world (Level 1+): server reply to [0x00EC DuelInitiate](0x00EC-DuelInitiate.md) or [0x00E8 DuelAccept](0x00E8-DuelAccept.md) when a precondition fails.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `error_code` | duel error code `0..17` (`+0x00`, jump table `0x1403cbc34`: `0` self pending `0x75e9`, `1` target pending `0x69876`, `2` self in combat `0x754a`, `3` target in combat `0x6987a`, `4` self dueling `0x754b`, `5` target dueling `0x6987e`, `6` cannot duel `0x754c`, `7` too far `0x754d`, `8` wrong faction `0x754e`, `9` other phase `0x754f`, `10` ignoring you `0x757c`, `11` invalid target `0x5b5cd`, `12` cannot duel here `0x6989e`, `13` target cannot duel there `0x6989f`, `14` target ignoring duels `0x69a2e`, `15` self dead `0x8ff83`, `16` target dead `0x8ff84`, `17` cross-faction group `0xbae48`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`5` bits via `FUN_14007e950`) and all 18 jump-table cases `0..17` in `FUN_1403cbb60` resolved against `en-US.bin` are `[code][table]`-proven.
