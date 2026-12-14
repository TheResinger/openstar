---
opcode: 0x007E
name: ItemTraders
direction: S2C
client_functions:
  read: FUN_1400a0a50 (nested FUN_1400a0960)
  dispatcher: 0x1403eef04
  handler: FUN_14056ac90
status: verified
date: 2026-11-19
---

# 0x007E ItemTraders (S2C)

Replaces the list of characters a bound item may still be traded to and the remaining trade-window duration (`ItemRecord` `traders` and `trade_window_ms`) `[code]`.

**Where in the flow:** in world — group loot that stays tradeable among eligible group members for a limited window `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | target item instance GUID (`+0x00`, matched in the client item containers) `[code]` |
| 1 | 32 | u32 | `trader_count` | number of `ItemCharacterIdentity` entries (`+0x08`) `[code]` |
| 2 | trader_count x struct | ItemCharacterIdentity[trader_count] | `traders` | eligible trade recipients (`+0x10`, read via `FUN_1400a0960`, copied to `item + 0x128`) `[code]` |
| 3 | 32 | u32 | `trade_window_ms` | remaining trade window in milliseconds (`+0x18`; sets `item + 0x138 = now + trade_window_ms`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Updates `item + 0x128` (`traders`) and `item + 0x138` (`now + trade_window_ms`) and fires Apollo event `ItemModified(item)` `[code]`.

## Evidence

- Registry entry: opcode 126 (`struct_size = 32`, `read = FUN_1400a0a50`), from `FUN_14006c290` at `0x140077e02` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077e02`, `FUN_1400a0a50`, `FUN_1400a0960`, `FUN_1403ec6a0` at `0x1403eef04`, `FUN_14056ac90`) matched the `64 + 32 + trader_count * 96 + 32` layout and `ItemModified` handling field-for-field. Promoted `status` from `derived` to `verified`.
