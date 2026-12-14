---
opcode: 0x00B3
name: ActivateUnitNoSpell
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_14039d4a0 (default activate method on 16 unit vtables 0x140c48220..)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x00B3 ActivateUnitNoSpell (C2S)

Direct unit activation request sent when `FUN_14039d4a0` finds no client-side activation spell for the clicked unit `[code]`. With an activation spell, the same click sends `0x0185` and [0x0097 ActivateTarget](0x0097-ActivateTarget.md); lootable units send [0x014F LootRequest](0x014F-LootRequest.md) `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — click / interact on an activatable unit whose `Creature2` record has no client-side activation spell (`+0x6C` or `+0x148` set, or all four spell slots fail prerequisites) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID being activated (`+0x00`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sends `unit_id` with no client-side cast object; the server handles the unit's interaction directly `[code]`.

## Evidence

- Registry entry: opcode 179 (`struct_size = 4`, `size = FUN_14007d000`, `write = FUN_14007d010`), from `FUN_14006c290` at `0x1400709da` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400709da`, `FUN_14007d000`, `FUN_14007d010`, `FUN_14039d4a0`) matched the fixed 32-bit `u32` layout and no-spell activation dispatch field-for-field. Promoted `status` from `derived` to `verified`.
