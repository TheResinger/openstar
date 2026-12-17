---
opcode: 0x018E
name: P2PTradeItemAdded
direction: S2C
client_functions:
  read: FUN_1400aa3d0
  write: FUN_1400aa3c0
  size: FUN_1400aa3b0
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403eca70)
  uses: FUN_1400aa2b0, FUN_140718bd0, FUN_14074b1d0 (P2PTrading.GetTradeItems)
status: derived
date: 2026-11-18
---

# 0x018E P2PTradeItemAdded (S2C)

Adds an offered item record (`516` bits) to the active P2P trade session (`trade + 0x18`) and resets both players' commit flags, but only while the trade has been accepted (`trade + 0x10`, set by [0x0196](0x0196-P2PTradeResult.md) result 3) and the two sides are not both committed (`trade + 0x04` and `+0x0c`); otherwise the record is dropped. Whenever a trade exists, it then fires `P2PTradeChange()`, applied or not.

**Where in the flow:** in world (active P2P trade): sent to both trade partners after [0x018D P2PTradeAddItem](0x018D-P2PTradeAddItem.md); exposed to UI via `P2PTrading.GetTradeItems()` (`FUN_14074b8d0 -> FUN_14074b1d0`, `trading.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `trade_slot_id` | session-scoped item offer ID (`+0x00`, Lua `nId` passed to `P2PTrading.RemoveItem(tItem.nId)`) |
| 1 | 32 | u32 | `owner_unit_id` | offering player's world unit ID (`+0x04`; `owner_unit_id == playerUnit->id` sets Lua `bIsMine`) |
| 2 | 18 | bits | `item_id` | `Item2.tbl` row ID (`+0x08`, Lua `nItemId`) |
| 3 | 64 | u64 | `item_unique_id` | 64-bit unique item instance ID (`+0x10`, echoed in [0x0194 P2PTradeRemoveItem](0x0194-P2PTradeRemoveItem.md) and matched by [0x0195 P2PTradeItemRemoved](0x0195-P2PTradeItemRemoved.md)) |
| 4 | 32 | u32 | `quantity` | offered stack count (`+0x18`, Lua `nQuantity`) |
| 5 | 64 | u64 | `packed_dye_or_charges` | low 56 bits + high 8-bit mode passed at `puStack_750` to item builder `FUN_14040c310` (`+0x20`; `0` uses item defaults) |
| 6 | 32 | u32 | `packed_rune_slots` | ten 3-bit rune slot element types + high bits unpacked into `local_7c0`/`local_7c8` for `itemTrading` (`+0x28`) |
| 7 | 64 | u64 | `packed_random_props` | low 4 bits + three 10-bit property IDs (`& 0x03ff03ff03ff000f`) passed at `local_770` to `FUN_14040c310` (`+0x30`) |
| 8 | 18 | bits | `special_or_imbue_id` | 18-bit `Item2`/imbuement ID passed at `local_768` (`local_760 = 5`) to `FUN_14040c310` (`+0x38`) |
| 9 | 5 x 32 | u32[5] | `rune_item_ids` | five 32-bit socketed rune `Item2.tbl` IDs (`+0x3c..+0x4f`, read via `FUN_140337160` 20 bytes and passed at `local_758` to `FUN_14040c310`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Handler (inline at `0x1403eca70`, read by hand from the bytes; the decompiler does not cover that case): `if trade: { if trade.accepted && !(trade.init_committed && trade.target_committed) { clear both flags; FUN_140718bd0(push entry) } fire P2PTradeChange() }` (`[code]`, 2026-12-16).
- Wire layout (fixed `0x204` = `516` bits via `FUN_1400aa3b0` / `FUN_1400aa2b0`), inline handler `0x1403eca70` (`P2PTradeChange`), and every field's consumption in `P2PTrading.GetTradeItems` (`FUN_14074b1d0`) are `[code][lua][table]`-proven.
