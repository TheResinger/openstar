---
opcode: 0x01AD
name: LootVacuumRequest
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_140398400
status: verified
date: 2026-11-19
---

# 0x01AD LootVacuumRequest (C2S)

Vacuum-loot keybind action: asks the server to collect all eligible world loot drops in range `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — when the vacuum prompt is active (`world + 0x66E0 != 0`) and the player triggers the vacuum input action (`0x140dff028` -> `FUN_140398400`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_140001ba0` writes nothing `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only while the local player is alive (`player + 0x250 == 0`) and `world + 0x66E0 != 0` (set by [0x07F2](0x07F2-LootList.md)); fires Apollo event `Vacuum` (`""`) and plays sound `0x6E` before sending `[code]`.
- Expected server response per collected drop: [0x08A5](0x08A5-UnitDestroyedByEvent.md) followed by the corresponding item / currency / satchel updates `[inferred]`.

## Evidence

- Registry entry: opcode 429 (`struct_size = 1`, `size = FUN_140001b70`, `write = FUN_140001ba0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_140398400`, `FUN_1403f4900`) matched the empty 0-bit payload and `Vacuum` / `world + 0x66E0` sender guards field-for-field. Promoted `status` from `derived` to `verified`.
