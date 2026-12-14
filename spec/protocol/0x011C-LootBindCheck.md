---
opcode: 0x011C
name: LootBindCheck
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403ec90b
  handler: FUN_14039cee0
  uses: FUN_140430e00 (fires LootBindcheck)
status: derived
date: 2026-11-19
---

# 0x011C LootBindCheck (S2C)

Prompts the player to confirm looting a bind-on-pickup item (`LootBindcheck`) `[code][lua]`.

**Where in the flow:** in world — server reply when an unconfirmed loot or vacuum attempt hits a bind-on-pickup drop `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | unread by `FUN_14039cee0` (`+0x00`; owner unit ID candidate matching [0x014F](0x014F-LootRequest.md) `[inferred]`) `[code][unproven]` |
| 1 | 32 | u32 | `loot_id` | loot drop ID (`+0x04`, looked up in the client loot manager) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_14039cee0` -> `FUN_140430e00` fires Apollo event `LootBindcheck({nLootId, itemDrop})`; confirming in the `LootConfirm` addon sends [0x014F LootRequest](0x014F-LootRequest.md) with `confirmed = 1` `[code][lua]`.

## Evidence

- Registry entry: opcode 284 (`struct_size = 8`, `read = FUN_14007a040`), from `FUN_14006c290` at `0x140070360` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140070360`, `FUN_14007a040`, `FUN_1403ec6a0` at `0x1403ec90b`, `FUN_14039cee0`, `FUN_140430e00`) matched the 64-bit (`32 + 32`) layout and `LootBindcheck` dispatch field-for-field. Kept `status: derived` because `unknown_0` (`+0x00`) is unread by `FUN_14039cee0` `[unproven]`.
