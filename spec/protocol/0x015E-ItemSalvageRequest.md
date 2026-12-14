---
opcode: 0x015E
name: ItemSalvageRequest
direction: C2S
client_functions:
  write: FUN_140088fe0 (nested FUN_1400a8c80)
  size: FUN_140088fd0
  sender: FUN_1403c1460
  callers: FUN_1405156d0 (confirm button, Lua event SalvageItemRequested), FUN_1403998e0 (use fallback on salvageable item)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x015E ItemSalvageRequest (C2S)

Requests salvaging the item at an `ItemLocation` `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — confirming salvage (`SalvageItemRequested` -> `FUN_1405156d0`) or right-click/use fallback on a non-usable salvageable item (`FUN_1403998e0`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemLocation | `location` | container and slot of the item (`+0x00`, written via `FUN_1400a8c80`; see `ItemLocation` in `_STRUCTS.md`) `[code]` |
| 1 | 64 | u64 | `item_guid` | instance GUID of the same item (`+0x08`, `item vtable + 0x30`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Refused locally with `GenericError` `0x48` when item flag `0x10` is set or `FUN_1403d67d0` reports the item cannot be salvaged `[code]`.

## Evidence

- Registry entry: opcode 350 (`struct_size = 16`, `size = FUN_140088fd0`, `write = FUN_140088fe0`), from `FUN_14006c290` at `0x1400708fe` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400708fe`, `FUN_140088fd0`, `FUN_140088fe0`, `FUN_1400a8c80`, `FUN_1403c1460`, `FUN_1405156d0`, `FUN_1403998e0`) matched the 105-bit (`41 + 64`) layout and local salvage checks field-for-field. Promoted `status` from `derived` to `verified`.
