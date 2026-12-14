---
opcode: 0x0187
name: TaxiNodesCleared
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403edffa (inline handler)
  uses: FUN_140008410
status: verified
date: 2026-11-19
---

# 0x0187 TaxiNodesCleared (S2C)

Clears all unlocked taxi nodes from the client's unlocked flight-point set `[code]`.

**Where in the flow:** in world — resets the character's discovered flight points `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_14007d8e0` reads nothing `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Clears the unlocked set at `DAT_140c659d0 + 0x108` (`FUN_140008410`), fires Apollo event `FlightPathUpdate` (`""`), and sets `world + 0x6F98 = 1` to refresh nearby kiosk activation states `[code]`.
- Auto-unlocked nodes (`flags & 1`), Settler nodes (`flags & 4`), and Rapid Transport nodes (`FUN_1404ada70`) remain available per [_TAXI.md](_TAXI.md) `[code][table]`.

## Evidence

- Registry entry: opcode 391 (`struct_size = 1`, `read = FUN_14007d8e0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d8e0`, `FUN_1403ec6a0` at `0x1403edffa`, `FUN_140008410`) matched the empty 0-bit payload and `FlightPathUpdate` / `world + 0x6F98` reset behaviour field-for-field. Promoted `status` from `derived` to `verified`.
