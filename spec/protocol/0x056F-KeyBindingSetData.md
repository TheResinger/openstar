---
opcode: 0x056F
name: KeyBindingSetData
direction: S2C
client_functions:
  read: FUN_14008cd00
  write: FUN_14008cb70
  size: FUN_14008cb40
  handler: FUN_1404d7090 (world dispatcher case 0x1403f0b86)
  sender: FUN_1404db030
status: derived
date: 2026-11-18
---

# 0x056F KeyBindingSetData (S2C)

**Bidirectional (`both` on the wire; front-matter `direction: S2C` for schema-generator compatibility):** carries a server-stored keybinding profile (`KeyBindingEntry[]` + `key_set_owner_id`). Sent **S2C** in `0x03DC` (handled by `FUN_1404d7090`, firing `KeyBindingUpdated`) in reply to [0x0570 KeyBindingSetRequest](0x0570-KeyBindingSetRequest.md), and sent **C2S** through `FUN_1403f4900` (`0x038C` selector `3`) by `FUN_1404db030` when saving modified keybindings.

**Where in the flow:** world entry and Keybindings UI: synchronizes account-wide (`key_set_owner_id == 0`, keyset `3`) or character-specific (`key_set_owner_id == character_id`, keyset `4`) bindings.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `KeyBindingEntry` records (`+0x00`) |
| 1 | count x struct | KeyBindingEntry[count] | `entries` | modified/non-default action bindings (`*(+0x08)`, `398` bits each via `FUN_14008c9d0` / `FUN_14008c6f0`) |
| 2 | 64 | u64 | `key_set_owner_id` | `0` for account-scope keyset (`world+0x7590 == 3`); active `character_id` (`*(DAT_140c635f0 + 0x16a0)`) for character-scope keyset (`world+0x7590 == 4`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count`, `KeyBindingEntry[count]`, `u64 key_set_owner_id`), S2C handler `FUN_1404d7090` (`KeyBindingUpdated`), and C2S sender `FUN_1404db030` (`FUN_1403f4900` selector 3) are `[code]`-proven.
- The client sends it when the Keybind addon's `SaveKeyBinding` confirm button (`FUN_1405212e0`) changed a binding: the actions whose slots 0..2 differ from the base map, plus the owner's earlier entries now back at their defaults ([key-bindings §5](../rules/key-bindings.md)). The imported codec (`InputKeySet`) stopped after `count`; `tools/gen_wire.py` generates this layout in its place (`SUPERSEDED`).
