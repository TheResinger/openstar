---
opcode: 0x0061
name: WorldEntered
direction: S2C
client_functions:
  read: FUN_14007d8e0 (no fields)
  dispatcher: 0x1403ec9ff
  handler: FUN_1403c74d0
status: verified
date: 2026-11-19
---

# 0x0061 WorldEntered (S2C)

Tells the client it is in the world `[code]`. The handler sets the final load flags so `GameLib.IsCharacterLoaded()` turns true and the client drops the loading screen and starts taking input `[code]`.

**Where in the flow:** world entry — the server's answer to [0x00F2 WorldLoaded](0x00F2-WorldLoaded.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload; `FUN_14007d8e0` only checks that the message pointer is non-null `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sets load bit `0x20` at `world + 0x7B48`, and also sets bit `0x40` when no entry cinematic is pending (`world + 0x7198` has `+0x24 == 0`, `+0x1C == 0`, and `+0x1F0 == 0`); otherwise the cinematic manager `FUN_1405cc090` sets `0x40` when finished (running while flags equal `0x3F`) `[code]`.
- `GameLib.IsCharacterLoaded()` tests `*(uint *)(world + 0x7B48) == 0x7F`; the world tick `FUN_1403e85d0` runs its full in-world branch only at `0x7F` `[code]`.
- Fires Apollo event `PlayerEnteredWorld`, and before it `ZoneCompletionUpdated(mapZoneId)` when the map-zone manager (`DAT_140c658f8`) finds a zone (`FUN_140448be0`, [map-zones.md](../rules/map-zones.md) §3) for the world, `world + 0x7150` and the position of the player (`world + 0x78`, so send after [0x019B](0x019B-AssignLocalPlayer.md)) `[code]`.
- If `world + 0x6430` or `world + 0x6434` ([0x00F1 WorldSettings](0x00F1-WorldSettings.md) flags bits `3` / `2`) is set, starts the timer at `world + 0x6438` `[code]`.
- Messages gated on bit `0x20`: `0x0174` (spec change); messages gated on `0x7F`: `0x03B7` (presence) `[code]`.

## Evidence

- Registry entry: opcode 97 (`struct_size = 1`, `read = FUN_14007d8e0`), from `FUN_14006c290` at `0x140071ac4` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071ac4`, `FUN_14007d8e0`, `FUN_1403ec6a0` at `0x1403ec9ff`, `FUN_1403c74d0`) matched the 0-bit empty layout and all `world + 0x7B48` / `PlayerEnteredWorld` side effects field-for-field. Promoted `status` from `derived` to `verified`.
