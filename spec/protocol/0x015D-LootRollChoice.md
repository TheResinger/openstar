---
opcode: 0x015D
name: LootRollChoice
direction: C2S
client_functions:
  write: FUN_1400889f0
  size: FUN_1400833e0
  senders: FUN_1406ff680 (Lua GameLib.RollOnLoot), FUN_1406ff820 (Lua GameLib.PassOnLoot)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x015D LootRollChoice (C2S)

Submits the player's Need / Greed / Pass decision for an active group loot roll `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — `GameLib.RollOnLoot(nLootId, bNeed)` (`FUN_1406ff680`) or `GameLib.PassOnLoot(nLootId)` (`FUN_1406ff820`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `owner_unit_id` | drop owner unit ID (`+0x00`, taken from `roll_entry + 0x04`, matching [0x014F](0x014F-LootRequest.md)) `[code]` |
| 1 | 32 | u32 | `loot_id` | active roll drop ID (`+0x04`, Lua `nLootId`) `[code][lua]` |
| 2 | 2 | bits | `choice` | roll choice (`+0x08`): `0` = Need (`bNeed == true`), `1` = Greed (`bNeed == false`), `2` = Pass (`PassOnLoot`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only when `loot_id` exists in the client loot manager's active roll map; `RollOnLoot` sends `choice = 0` (`bNeed` truthy) or `1` (`bNeed` falsy), and `PassOnLoot` sends `choice = 2` `[code]`.
- Shared structures and roll lifecycle: [_LOOT-ROLLS.md](_LOOT-ROLLS.md) `[code]`.

## Evidence

- Registry entry: opcode 349 (`struct_size = 12`, `size = FUN_1400833e0`, `write = FUN_1400889f0`), from `FUN_14006c290` at `0x140070403` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140070403`, `FUN_1400833e0`, `FUN_1400889f0`, `FUN_1406ff680`, `FUN_1406ff820`) matched the 66-bit (`32 + 32 + 2`) layout and `0 = Need, 1 = Greed, 2 = Pass` encoding field-for-field. Normalized formatting and promoted `status` from `derived` to `verified`.
