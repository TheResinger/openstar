---
opcode: 0x0471
name: GuildBankMoveItem
direction: C2S
client_functions:
  write: FUN_140091980
  size: FUN_140091970
  sender: FUN_14057f0b0 (via Game.Guild:EndBankItemTransfer FUN_140699230 -> FUN_14057f730)
status: derived
date: 2026-11-18
---

# 0x0471 GuildBankMoveItem (C2S)

Moves, swaps, or splits an item stack between two Guild Bank (`100..109`) or Warparty Bank (`200..209`) slots within the same organization. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): sent by `Game.Guild:EndBankItemTransfer(nDestinationTab, nDestinationSlot)` (`FUN_140699230` -> `FUN_14057f730` -> `FUN_14057f0b0`, `GuildBank.lua`) when both `source_location` and `dest_location` are bank tab containers (`100..199` for `Guild`, `200..299` for `WarParty`). Server replies with [0x046F](0x046F-GuildBankItemAdded.md) / [0x0470](0x0470-GuildBankItemRemoved.md) / [0x0476](0x0476-GuildBankItemStackUpdate.md) or [0x04C9](0x04C9-GuildResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 64 | u64 | `source_item_guid` | GUID of the bank item being moved (`+0x10`) |
| 2 | 64 | u64 | `dest_item_guid` | GUID of any item currently in `dest_location`, or `0` if empty (`+0x18`) |
| 3 | struct | ItemLocation | `source_location` | origin bank `(location, slot)` (`+0x20..+0x27`, `FUN_1400a8c80`: `100 + tab_idx` Guild, `200 + tab_idx` Warparty) |
| 4 | struct | ItemLocation | `dest_location` | destination bank `(location, slot)` (`+0x28..+0x2f`, `FUN_1400a8c80`) |
| 5 | 32 | u32 | `stack_count` | quantity to move (`+0x30`; `0` moves the entire stack) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `u64`, `u64`, `ItemLocation`, `ItemLocation`, `u32`, fixed `320` bits = `0x140` via `FUN_140091970` / `FUN_140091980` -> `FUN_140090fb0`) and `FUN_14057f0b0` bank-to-bank branch (`LAB_14057f2de`) are `[code][lua]`-proven.
