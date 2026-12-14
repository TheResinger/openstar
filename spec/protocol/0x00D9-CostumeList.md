---
opcode: 0x00D9
name: CostumeList
direction: S2C
client_functions:
  read: FUN_1400a4430
  handler: FUN_1403cc270 (world dispatcher case 0x1403eddae)
  uses: FUN_1400a4390
status: derived
date: 2026-11-18
---

# 0x00D9 CostumeList (S2C)

Delivers the bulk list of `CostumeRecord` outfits on world entry, populating character Holo-Wardrobe slots (`world + 0x578`, `0..11`) and housing mannequin slots (`world + 0x8d8`, `0..4`).

**Where in the flow:** world entry (Level 1+ Holo-Wardrobe): initial costume snapshot (incremental updates use [0x00D8 CostumeUpdate](0x00D8-CostumeUpdate.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `CostumeRecord` entries (`+0x00`) |
| 1 | count x struct | CostumeRecord[count] | `costumes` | saved character and mannequin costumes (`*(+0x08)`, `514` bits each via `FUN_1400a4390`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `CostumeRecord[count]` via `FUN_1400a4430` -> `FUN_1400a4390`) and `FUN_1403cc270` populating `world + 0x578` / `world + 0x8d8` are `[code]`-proven.
