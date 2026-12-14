---
opcode: 0x0905
name: UnitModelUpdate
direction: S2C
client_functions:
  read: FUN_1400982d0
  handler: FUN_1403dbb70 (world dispatcher case 0x1403ed8db)
status: derived
date: 2026-11-18
---

# 0x0905 UnitModelUpdate (S2C)

Rebuilds a spawned unit's model, race, gender, `Creature2.tbl` row, model IDs, and `Visual16` equipment/appearance array in place.

**Where in the flow:** in world (Level 1+): morph, disguise, creature swap, or full appearance refresh on an existing unit.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`) `[code]` |
| 1 | 5 | bits | `race_id` | 5-bit `Race.tbl` ID (`+0x04`, passed to `FUN_14045a840`) `[code][table]` |
| 2 | 2 | bits | `gender` | 2-bit gender enum (`+0x08`, passed to `FUN_14045a8f0`) `[code]` |
| 3 | 18 | bits | `creature_id` | 18-bit `Creature2.tbl` row ID (`+0x0c`, resolved via `FUN_1404835c0` into `unit+0x18` / `unit+0x20`) `[code][table]` |
| 4 | 17 | bits | `display_info_id` | 17-bit `Creature2DisplayInfo.tbl` row ID (`+0x10`, resolved via `FUN_14047c210` into `unit+0xd08`; `0` clears) `[code][table]` |
| 5 | 15 | bits | `outfit_info_id` | 15-bit `Creature2OutfitInfo.tbl` row ID (`+0x14`, resolved via `FUN_14047c320` into `unit+0xd10`; `0` clears) `[code][table]` |
| 6 | 32 | u32/f32 | `unknown_18` | 32-bit value (`+0x18`, read via `FUN_14006c1c0`; unread by `FUN_1403dbb70`) `[code][unproven]` |
| 7 | 1 | bool | `is_morphed` | 1-bit morph/disguise flag (`+0x1c`, stored at `unit+0xf0`; when `1`, suppresses player `ModelBone` sliders `unit+0xd28` in `FUN_140466ec0`) `[code]` |
| 8 | 32 | u32 | `visual_count` | number of `Visual16` records (`+0x20`) `[code]` |
| 9 | visual_count x struct | Visual16[visual_count] | `visuals` | equipment/costume visual records (`*(+0x28)`, `FUN_1400ab890` -> `FUN_140466d20`; when `(s32)unknown_c < 0`, bit `31` enables custom dye RGB and any zero 10-bit channel inherits its default from `ItemColorSet.tbl` `unknown_8`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32, 5, 2, 18, 17, 15, 32, 1, 32` + `Visual16[]`) and `FUN_1403dbb70` unit model/costume/dye/action-set rebuild are `[code]`-proven; field 6 (`unknown_18` at `+0x18`) is unread by the client (`[unproven]`).
