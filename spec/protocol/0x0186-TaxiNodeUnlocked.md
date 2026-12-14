---
opcode: 0x0186
name: TaxiNodeUnlocked
direction: S2C
client_functions:
  read: FUN_14007a530
  dispatcher: 0x1403edfba
  handler: FUN_1404aceb0
status: verified
date: 2026-11-19
---

# 0x0186 TaxiNodeUnlocked (S2C)

Unlocks a single `TaxiNode.tbl` flight point for the character `[code][table]`.

**Where in the flow:** in world — when the character discovers a new flight path kiosk `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `taxi_node_id` | `TaxiNode.tbl` row ID (`+0x00`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Inserts `taxi_node_id` into the unlocked taxi node set (`DAT_140c659d0 + 0x108`, filtering faction-restricted nodes via `*(world + 0x1BF0)` just like [0x0188 TaxiNodeList](0x0188-TaxiNodeList.md): requires [0x0262](0x0262-RegisterWorldUnit.md) + [0x019B](0x019B-AssignLocalPlayer.md) first), fires Apollo event `FlightPathUpdate` (`""`), and sets `world + 0x6F98 = 1` so nearby `0x2F FlightPathNew` kiosks refresh to `0x30 FlightPath` `[code]`.
- Receiving `0x0186` while a `0x2F` kiosk interaction is open does not rewrite `world + 0x6644`, so `Event_CancelTaxiVendor` (`FUN_14042efb0`) omits `0x07EA {0, 0x65}` on close (see [_TAXI.md](_TAXI.md)) `[code]`.

## Evidence

- Registry entry: opcode 390 (`struct_size = 4`, `read = FUN_14007a530`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007a530`, `FUN_1403ec6a0` at `0x1403edfba`, `FUN_1404aceb0`) matched the 14-bit `taxi_node_id` layout and `FlightPathUpdate` / `world + 0x6F98` behaviour field-for-field. Promoted `status` from `derived` to `verified`.
