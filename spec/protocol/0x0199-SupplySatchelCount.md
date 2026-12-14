---
opcode: 0x0199
name: SupplySatchelCount
direction: S2C
client_functions:
  read: FUN_14008ddc0
  dispatcher: 0x1403ef087
  handler: FUN_1403c0d70
  uses: FUN_140244f40 (`TradeskillMaterial.tbl` lookup)
status: verified
date: 2026-11-19
---

# 0x0199 SupplySatchelCount (S2C)

Sets the stored count of one tradeskill material in the player's Supply Satchel (`world + 0x148`) `[code]`.

**Where in the flow:** in world — when a material count changes from harvesting, looting, crafting, or satchel deposit/withdrawal (initial counts arrive in `0x025E` `block_f0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `material_id` | `TradeskillMaterial.tbl` row ID (`+0x00`, validated via `FUN_140244f40`; IDs `>= 512` (`0x200`) are ignored) `[code][table]` |
| 1 | 16 | u16 | `count` | new satchel count stored at `world + 0x148 + 2 * material_id` (`+0x04`, `FUN_14006bf60`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- When `count` exceeds the previously stored `u16` value, constructs a preview item from the `TradeskillMaterial.tbl` row's `item2IdStatRevolution` (`+0x04`, **not** legacy `item2Id` at `+0x08`) and fires `ChannelUpdate_Loot` (`Item`, `{itemNew, nCount = increase}`) `[code][table]`.
- Signals inventory update (`events + 0xE88`) `[code]`.

## Evidence

- Registry entry: opcode 409 (`struct_size = 8`, `read = FUN_14008ddc0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008ddc0`, `FUN_1403ec6a0` at `0x1403ef087`, `FUN_1403c0d70`, `FUN_140244f40`, `TradeskillMaterial.tbl`) matched the 30-bit (`14 + 16`) layout and `world + 0x148` satchel update behaviour field-for-field. Promoted `status` from `derived` to `verified`.
