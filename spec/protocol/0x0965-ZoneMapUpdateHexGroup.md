---
opcode: 0x0965
name: ZoneMapUpdateHexGroup
direction: S2C
client_functions:
  read: FUN_1400a4f60
  handler: FUN_1404b4400 (world dispatcher case 0x1403f0b98)
status: derived
date: 2026-11-18
---

# 0x0965 ZoneMapUpdateHexGroup (S2C)

Adds, replaces, or removes a dynamic hex-group overlay entry in `DAT_140c659e8` and fires Apollo event `ZoneMapUpdateHexGroup`.

**Where in the flow:** in world (Level 1+): dynamic zone-map hex region highlighting.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `overlay_id` | 14-bit key in `DAT_140c659e8 + 0x08` (`+0x00`) |
| 1 | 21 | bits | `hex_group_id` | `MapZoneHexGroup.tbl` ID (`+0x04`, `maxid = 1712`) |
| 2 | 32 | u32 | `style_or_color` | 32-bit display attribute stored at `entry + 0x08` (`+0x08`) |
| 3 | 1 | bool | `active` | `1` = insert/replace entry in `DAT_140c659e8`; `0` = remove existing entry (`+0x0c`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 21 + 32 + 1 = 68` bits), insert/remove logic in `DAT_140c659e8`, and `ZoneMapUpdateHexGroup` emission are `[code][table]`-proven.
- Unproven: exact meaning of `style_or_color` (`entry + 0x08`); marked `[inferred]`.
