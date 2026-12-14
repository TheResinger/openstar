---
opcode: 0x018B
name: CharacterTitleList
direction: S2C
client_functions:
  read: FUN_14008e9f0
  handler: 0x1403edf51 -> FUN_140615f20 + FUN_1400ea3e0
  uses: FUN_14008e970
status: derived
date: 2026-11-18
---

# 0x018B CharacterTitleList (S2C)

Replaces the player's earned title collection (`world + 0x6308`) with `CharacterTitleEntry[]` and fires Apollo event `PlayerTitleUpdate`.

**Where in the flow:** world entry: full character title list initialization (`CharacterTitle.GetAvailableTitles`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `CharacterTitleEntry` records (`+0x00`) |
| 1 | count x struct | CharacterTitleEntry[count] | `titles` | unlocked title records (`*(+0x08)`, `48` bits each via `FUN_14008e970`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `CharacterTitleEntry[count]`), `world + 0x6308` population in `FUN_140615f20`, and `PlayerTitleUpdate` emission at `0x1403edf51` are `[code][table]`-proven.
