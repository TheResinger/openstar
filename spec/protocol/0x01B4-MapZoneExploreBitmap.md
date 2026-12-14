---
opcode: 0x01B4
name: MapZoneExploreBitmap
direction: S2C
client_functions:
  read: FUN_14007d790
  handler: 0x1403ef63d -> vtable 0x140b739d0+0x90 (FUN_1407131b0)
  uses: FUN_140448420, FUN_140713400
status: derived
date: 2026-11-18
---

# 0x01B4 MapZoneExploreBitmap (S2C)

Delivers the fog-of-war hex exploration bitmap for a `MapZone.tbl` zone, copying revealed hex bits into the client's `MapZone` entry (`entry + 0x48`) and recomputing revealed hex counts (`FUN_140713400`).

**Where in the flow:** world entry & zone transitions (Level 1+ Zone Map): synchronizes revealed fog-of-war hexes for a `MapZone.tbl` map.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `map_zone_id` | `MapZone.tbl` row ID (`+0x00`, binary-searched in `DAT_140c658f8 + 0x08` via `FUN_140448420`) |
| 1 | 32 | u32 | `byte_count` | byte length of `explored_hex_bitmap` (`+0x04`; `FUN_1407131b0` requires `byte_count == ceil(hex_cell_count / 8)`) |
| 2 | byte_count bytes | u8[byte_count] | `explored_hex_bitmap` | packed fog-of-war exploration bits (`*(+0x08)`, `FUN_140337160`, copied into `*(zone_entry + 0x48)`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 map_zone_id` + `u32 byte_count` + `u8[byte_count]` via `FUN_14007d790`), `DAT_140c658f8` lookup (`FUN_140448420`), vtable `0x140b739d0 + 0x90` = `FUN_1407131b0`, exact `ceil(hex_cells / 8)` length check, and `FUN_140713400` recount are `[code][table]`-proven.
