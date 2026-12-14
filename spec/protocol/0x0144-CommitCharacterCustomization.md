---
opcode: 0x0144
name: CommitCharacterCustomization
direction: C2S
client_functions:
  write: FUN_14008b9d0
  size: FUN_14008b980
  sender: FUN_1404fd1c0 (ActionConfirmButton FUN_140520280)
status: derived
date: 2026-11-18
---

# 0x0144 CommitCharacterCustomization (C2S)

Commits in-world character appearance customization changes (race, gender, `CharacterCustomizationLabel` / `CharacterCustomizationSelection` pairs, and facial bone slider weights) from the Chop-Shop / Holo-Wardrobe appearance editor. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Holo-Wardrobe / Appearance Customization): sent when clicking the customization confirm button (`FUN_140520280` -> `FUN_1404fd1c0`), firing window event `CommitCustomizationChangesResult`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `race_id` | `UnitRace.tbl` ID (`+0x00`, `*(editor + 0x1c14) & 0x1f`) |
| 1 | 2 | bits | `gender` | unit gender enum (`+0x04`, `*(editor + 0x1c18) & 3`) |
| 2 | 32 | u32 | `slider_count` | number of customization label/value pairs (`+0x08`, `*(editor + 0x1ba0)`) |
| 3 | slider_count x 32 | u32[slider_count] | `custom_labels` | raw block of `slider_count x 4` bytes (`*(+0x10)`, `FUN_1403360d0`): `CharacterCustomizationLabel.tbl` IDs (`node + 0x20` in `editor + 0x1b98`) |
| 4 | slider_count x 32 | u32[slider_count] | `custom_values` | raw block of `slider_count x 4` bytes (`*(+0x18)`, `FUN_1403360d0`): `CharacterCustomizationSelection.tbl` values (`node + 0x24` in `editor + 0x1b98`) |
| 5 | 32 | u32 | `bone_count` | number of bone customization values (`+0x20`, `FUN_1400a7110`) |
| 6 | bone_count x 32 | f32[bone_count] | `bones` | raw block of `bone_count x 4` bytes (`*(+0x28)`, `FUN_1403360d0`): bone slider floats extracted via model `vtable + 0x140` |
| 7 | 1 | bool | `use_service_tokens` | `0` = pay in standard currency, `1` = pay with Service Tokens (`+0x30`, `FUN_1400a7250`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`5 + 2 + 32 + 32*slider_count + 32*slider_count + 32 + 32*bone_count + 1` bits in `FUN_14008b980` / `FUN_14008b9d0`), sender `FUN_1404fd1c0`, and confirm button `FUN_140520280` (`CommitCustomizationChangesResult`) are `[code][table]`-proven.
