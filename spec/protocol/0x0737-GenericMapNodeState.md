---
opcode: 0x0737
name: GenericMapNodeState
direction: S2C
client_functions:
  read: FUN_1400812e0
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ee75a)
  uses: FUN_1400ea3e0 (GenericMapNodeEnabled / GenericMapNodeDisabled)
status: derived
date: 2026-11-18
---

# 0x0737 GenericMapNodeState (S2C)

Enables or disables a dynamic map node (`GenericMapNode.tbl` row ID) by firing `GenericMapNodeEnabled` or `GenericMapNodeDisabled` (format `"R"`).

**Where in the flow:** in world (dynamic world/instance map POIs, `GenericMap.tbl` / `GenericMapNode.tbl`): toggles visibility/state of a `GenericMapNode`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `node_id` | `GenericMapNode.tbl` row ID (`+0x00`, passed as format `"R"` to `FUN_1400ea3e0`) |
| 1 | 1 | bool | `enabled` | `1` fires `GenericMapNodeEnabled`, `0` fires `GenericMapNodeDisabled` (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits + `1` bit via `FUN_1400812e0`), `GenericMapNode.tbl` schema, and inline handler `0x1403ee75a` (`GenericMapNodeEnabled` vs `GenericMapNodeDisabled`, format `"R"`) are `[code][table]`-proven.
