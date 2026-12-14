---
opcode: 0x00D8
name: CostumeUpdate
direction: S2C
client_functions:
  read: FUN_1400a4390
  handler: FUN_1403cc360 (world dispatcher case 0x1403eddc0)
status: derived
date: 2026-11-18
---

# 0x00D8 CostumeUpdate (S2C)

Updates a single saved Holo-Wardrobe character outfit (`costume_scope == 0`, `0..11`) or housing mannequin outfit (`costume_scope == 1`, `0..4`) in `world + 0x578` / `world + 0x8d8`.

**Where in the flow:** in world (Level 1+ Holo-Wardrobe): sent after [0x0255 CostumeSaveRequest](0x0255-CostumeSaveRequest.md) or costume modifications (bulk login sync uses [0x00D9 CostumeList](0x00D9-CostumeList.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CostumeRecord | `costume` | costume index, visibility mask, scope (`0` character, `1` mannequin), 7 `Item2.tbl` slot IDs, and 7 packed dye words (`+0x00..+0x43`, `514` bits via `FUN_1400a4390`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`CostumeRecord`, fixed `514` bits via `FUN_1400a4390`) and `FUN_1403cc360` storing into `world + 0x578 + index * 0x48` (`scope == 0`, `< 12`) or `world + 0x8d8 + index * 0x48` (`scope == 1`, `<= 4`) are `[code]`-proven.
- Unproven: exact bit-packing of the 3 `DyeColorRamp.tbl` channels inside each `u32` element of `slot_dyes_packed` (` DyeColorRamp.tbl` `maxid = 511` fits 9-10 bits per channel `[table][inferred]`).
