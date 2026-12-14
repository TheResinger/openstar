---
opcode: 0x08A6
name: LootItemNotice
direction: S2C
client_functions:
  read: FUN_1400a4cb0
  handler: FUN_1403db1f0 (world dispatcher case 0x1403ef6a5)
  uses: FUN_1405ff500, FUN_140427fa0
status: derived
date: 2026-11-19
---

# 0x08A6 LootItemNotice (S2C)

Notifies the client that another unit received a loot drop, inserting a temporary entry into `lootMgr` (`FUN_1405ff500`) and firing `ChannelUpdate_Loot` (`GameLib.ChannelUpdateLootType.Item`, `{itemNew, nCount, unitLooter}`) `[code][lua]`.

**Where in the flow:** in world: a group/raid member loots an item `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `loot_id` | drop ID (`+0x00`) `[code]` |
| 1 | 32 | u32 | `static_id` | table ID per `type` (`+0x04`: `Item2.tbl`, `CurrencyType.tbl`, `VirtualItem.tbl`, `LootSpell.tbl`, `AccountItem.tbl`; see [LootItem](_STRUCTS.md#lootitem)) `[code][table]` |
| 2 | 32 | u32 | `count` | quantity (`+0x08`, Lua `nCount`) `[code][lua]` |
| 3 | 32 | u32 | `looter_unit_id` | recipient unit ID (`+0x0c`, Lua `unitLooter`); **ignored when equal to the local player's unit ID** `[code][lua]` |
| 4 | 32 | u32 | `type` | `Item.CodeEnumLootItemType` (`+0x10`; see [LootItem](_STRUCTS.md#lootitem)) `[code][lua]` |
| 5 | 64 | u64 | `unknown_18` | packed item instance data copied to `lootMgr` entry `+0x18` (`+0x18`) `[code][unproven]` |
| 6 | 32 | u32 | `unknown_20` | packed item socket layout copied to `lootMgr` entry `+0x20` (`+0x20`) `[code][unproven]` |
| 7 | 32 | u32 | `unknown_24` | item instance word copied to `lootMgr` entry `+0x24` (`+0x24`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- Fires `ChannelUpdate_Loot(1, {itemNew, nCount, unitLooter})` via `FUN_140427fa0`; the local player's own loot notifications arrive through [0x0111](0x0111-ItemAdd.md), [0x017F](0x017F-ItemStackCount.md), [0x0199](0x0199-SupplySatchelCount.md), and [0x00DD](0x00DD-LootCurrencyNotice.md) `[code][lua]`.

## Evidence

- Registry entry: opcode 2214 (`struct_size = 40`, `read = FUN_1400a4cb0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a4cb0`, `FUN_1403db1f0`, `FUN_1405ff500`, `FUN_140427fa0`) matched all eight fields and `ChannelUpdate_Loot` behaviour field-for-field. Kept `status: derived` because `unknown_18`, `unknown_20`, and `unknown_24` packed item-instance subfields remain `[unproven]`.
