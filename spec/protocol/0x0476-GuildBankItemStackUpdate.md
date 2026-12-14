---
opcode: 0x0476
name: GuildBankItemStackUpdate
direction: S2C
client_functions:
  read: FUN_140092660
  handler: FUN_14057d530 (via FUN_1405845f0, world dispatcher case 0x1403f026f)
  uses: FUN_1404277d0 (GuildBankItem)
status: derived
date: 2026-11-18
---

# 0x0476 GuildBankItemStackUpdate (S2C)

Updates the `stack_count` (`item + 0x78`) of an existing item in a Guild or Warparty Bank tab and fires `GuildBankItem(guild, nTab, nInventorySlot, itemUpdated, false)`.

**Where in the flow:** in world (Level 12+ Guild / Warparty Bank): server notification after a partial stack split or merge on an existing bank item.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 64 | u64 | `item_guid` | 64-bit item instance GUID in `guild + 0x298` (`+0x10`) |
| 2 | 32 | u32 | `stack_count` | updated stack quantity stored at `item + 0x78` (`+0x18`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `u64`, `u32` via `FUN_140092660`) and `FUN_14057d530` (`*(u32 *)(item + 0x78) = stack_count` + `GuildBankItem`) are `[code][lua]`-proven.
