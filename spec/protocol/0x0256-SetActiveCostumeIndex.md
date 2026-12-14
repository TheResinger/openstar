---
opcode: 0x0256
name: SetActiveCostumeIndex
direction: C2S
client_functions:
  write: FUN_1400a6140
  size: FUN_14007d000
  sender: FUN_1403b8dc0 (CostumesLib.SetCostumeIndex FUN_140763300)
status: derived
date: 2026-11-18
---

# 0x0256 SetActiveCostumeIndex (C2S)

Selects which Holo-Wardrobe costume slot (`0..11`, or `-1` for equipped gear appearance) the local player displays. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Holo-Wardrobe): sent when Lua calls `CostumesLib.SetCostumeIndex(nIndex)` (`FUN_140763300` passes `nIndex - 1` to `FUN_1403b8dc0`, subject to a 15000 ms cooldown at `world + 0xa48`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | s32 | `costume_index` | 0-based character costume slot (`0..11` for Lua `1..12`), or `-1` (`0xffffffff`, Lua `0`) for no active costume (`+0x00`, `MOVSXD` in `FUN_1400a6140`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit signed `s32` via `FUN_14007d000` / `FUN_1400a6140`), `nIndex - 1` conversion in `CostumesLib.SetCostumeIndex` (`FUN_140763300`), unlock-count check (`FUN_1403bd8e0`), and 15 s cooldown at `world + 0xa48` in `FUN_1403b8dc0` are `[code][lua]`-proven.
