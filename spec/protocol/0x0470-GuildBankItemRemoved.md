---
opcode: 0x0470
name: GuildBankItemRemoved
direction: S2C
client_functions:
  read: FUN_140092600
  handler: FUN_14057d370 (via FUN_1405845f0, world dispatcher case 0x1403f024b)
  uses: FUN_1404277d0 (GuildBankItem)
status: derived
date: 2026-11-18
---

# 0x0470 GuildBankItemRemoved (S2C)

Removes an item by `item_guid` from a Guild or Warparty bank tab (`guild + 0x298` and `tab->slots`) and fires `GuildBankItem(guild, nTab, nInventorySlot, itemRemoved, true)`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): server notification when a bank slot is emptied by withdrawal ([0x0473](0x0473-GuildBankTransferItem.md)) or internal move/stack merge ([0x0471](0x0471-GuildBankMoveItem.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 64 | u64 | `item_guid` | 64-bit item instance GUID to remove from `guild + 0x298` (`+0x10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `u64 item_guid` via `FUN_140092600`) and `FUN_14057d370` (`GuildBankItem` with `bRemoved = true`) are `[code][lua]`-proven.
