---
opcode: 0x0758
name: GenericMapShow
direction: S2C
client_functions:
  read: FUN_140081340
  handler: FUN_1404315c0 (world dispatcher case 0x1403ee73d)
  uses: FUN_1400812e0, FUN_140200660, FUN_140200aa0
status: derived
date: 2026-11-18
---

# 0x0758 GenericMapShow (S2C)

Opens a `GenericMap.tbl` interactive map dialog and populates its `GenericMapNode.tbl` nodes (`{oNode, bEnabled}`), firing Apollo event `GenericMapShow`.

**Where in the flow:** in world (Level 1+): sent when interacting with a teleporter, shuttle, or multi-destination map object (answered by C2S [0x0754 GenericMapNodeSelect](0x0754-GenericMapNodeSelect.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `generic_map_id` | `GenericMap.tbl` row ID (`+0x00`, `maxid = 17`, looked up via `FUN_140200660`) |
| 1 | 32 | u32 | `count` | number of `GenericMapNodeEntry` records (`+0x04`) |
| 2 | count x struct | GenericMapNodeEntry[count] | `nodes` | map node IDs and enabled states (`*(+0x08)`, `15` bits each via `FUN_1400812e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits + `u32 count` + `GenericMapNodeEntry[count]`), `GenericMap.tbl` / `GenericMapNode.tbl` lookups, and `GenericMapShow(mapTypeEnum, tNodes)` emission are `[code][table]`-proven.
