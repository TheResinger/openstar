---
opcode: 0x0473
name: GuildBankTransferItem
direction: C2S
client_functions:
  write: FUN_140091840
  size: FUN_140091830
  sender: FUN_14057f0b0 (via EndBankItemTransfer FUN_140699230, MoveBankItemToInventory FUN_1406992d0, right-click deposit FUN_1406d34c0)
status: derived
date: 2026-11-18
---

# 0x0473 GuildBankTransferItem (C2S)

Deposits an item from character inventory (`location = 1`) into a Guild/Warparty Bank tab (`100..299`) or withdraws a bank item into character inventory. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): sent by `FUN_14057f0b0` via `Game.Guild:EndBankItemTransfer` (`auto_place = 0`), `Game.Guild:MoveBankItemToInventory` (`auto_place = 1`), or right-clicking a bag item while the Guild Bank is open (`FUN_1406d34c0`, `auto_place = 1`). Server updates both containers and updates withdraw limits via [0x04A1](0x04A1-GuildBankWithdrawUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 64 | u64 | `bank_item_guid` | **always** the GUID of the item in the Guild/Warparty Bank slot (`+0x10`; `0` when depositing into an empty slot or with `auto_place = 1`) |
| 2 | 64 | u64 | `inventory_item_guid` | **always** the GUID of the item in character inventory (`+0x18`; `0` when withdrawing into an empty bag slot or with `auto_place = 1`) |
| 3 | 18 | bits | `bank_item_id` | **always** the `Item2.tbl` ID of the item in the bank slot (`+0x20`; `0` when `bank_item_guid == 0`) |
| 4 | struct | ItemLocation | `dest_location` | **destination** `(location, slot)` (`+0x24..+0x2b`, `FUN_1400a8c80`: `{1, slot}` on withdraw, `{100+tab or 200+tab, slot}` on deposit; `slot = 0` when `auto_place = 1`) |
| 5 | struct | ItemLocation | `source_location` | **source** `(location, slot)` (`+0x2c..+0x33`, `FUN_1400a8c80`: `{100+tab or 200+tab, slot}` on withdraw, `{1, slot}` on deposit) |
| 6 | 1 | bool | `auto_place` | `1` for right-click auto-placement (`MoveBankItemToInventory` / bag right-click), `0` for explicit `dest_location.slot` (`+0x34`) |
| 7 | 32 | u32 | `stack_count` | quantity to transfer (`+0x38`; `0` transfers the entire stack) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`339` bits = `0x153` via `FUN_140091830` / `FUN_140091840`) and the fixed bank-vs-inventory GUID/ID assignment (`+0x10` always bank GUID, `+0x18` always inventory GUID, `+0x20` always bank `Item2` ID, `+0x24` `dest_location` before `+0x2c` `source_location`) in both `LAB_14057f42f` (withdraw) and `LAB_14057f58d` (deposit) of `FUN_14057f0b0` are `[code][lua]`-proven.
