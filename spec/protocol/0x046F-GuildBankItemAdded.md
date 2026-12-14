---
opcode: 0x046F
name: GuildBankItemAdded
direction: S2C
client_functions:
  read: FUN_140092580
  handler: FUN_14057d190 (via FUN_1405845f0, world dispatcher case 0x1403f0203)
  uses: FUN_1404277d0 (GuildBankItem)
status: derived
date: 2026-11-18
---

# 0x046F GuildBankItemAdded (S2C)

Inserts or replaces a single `ItemRecord` in a Guild or Warparty bank tab (`guild + 0x270` / `guild + 0x298`) and fires `GuildBankItem(guild, nTab, nInventorySlot, itemUpdated, false)`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): server notification after [0x0471 GuildBankMoveItem](0x0471-GuildBankMoveItem.md) or [0x0473 GuildBankTransferItem](0x0473-GuildBankTransferItem.md) places an item into a bank slot (`GuildBank.lua`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | struct | ItemRecord | `item` | full item instance (`+0x10..+0xb7`, `FUN_14008c0d0`; `item.location.location` is `100 + tab_idx` for Guild or `200 + tab_idx` for Warparty) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `ItemRecord` via `FUN_140092580`), container base (`100` Guild, `200` Warparty), and `GuildBankItem` (`"ZiiOb"`, `bRemoved = false`) emission in `FUN_14057d190` / `FUN_1404277d0` are `[code][lua]`-proven.
