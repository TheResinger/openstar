---
opcode: 0x068D
name: PetFlairUnlocked
direction: S2C
client_functions:
  read: FUN_14007a530
  handler: FUN_1403a8e10 (world dispatcher case 0x1403f0e76)
  uses: FUN_140224d00, FUN_1407a0fd0
status: derived
date: 2026-11-18
---

# 0x068D PetFlairUnlocked (S2C)

Unlocks a `PetFlair.tbl` customization item (`world + 0x7e68` / `world + 0x7ea8`), prints system chat string `0xb78d2` with the flair's spell name, and fires Apollo event `PetFlairUnlocked(flair_id)`.

**Where in the flow:** in world (Level 1+ Collectibles / Mount & Hoverboard Flair): sent when the player unlocks a new mount or hoverboard flair piece.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `flair_id` | `PetFlair.tbl` row ID (`+0x00`, `maxid = 1340`; looked up via `FUN_140224d00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits `0x0e` via `FUN_14007a530`), `PetFlair.tbl` lookup (`FUN_140224d00`, using `+0x0c type` and `+0x10 spell4Id`), chat string `0xb78d2`, and `PetFlairUnlocked` emission in `FUN_1403a8e10` are `[code][table]`-proven.
