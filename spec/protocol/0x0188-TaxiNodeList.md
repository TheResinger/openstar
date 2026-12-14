---
opcode: 0x0188
name: TaxiNodeList
direction: S2C
client_functions:
  read: FUN_14008eaa0
  dispatcher: 0x1403edf9f
  handler: FUN_1404accf0
status: verified
date: 2026-11-19
---

# 0x0188 TaxiNodeList (S2C)

Replaces the character's full set of unlocked `TaxiNode.tbl` flight points `[code][table]`.

**Where in the flow:** world entry (after [0x0262](0x0262-RegisterWorldUnit.md) + [0x019B](0x019B-AssignLocalPlayer.md)) — initializes the character's known flight points `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `TaxiNode.tbl` IDs (`+0x00`) `[code]` |
| 1 | count x 32 | u32[count] | `taxi_node_ids` | raw block of `count * 4` bytes (`+0x08`, `FUN_140337160`): `TaxiNode.tbl` row IDs; opposite-faction nodes (`row + 0x14`: `0` both, `1` Exile `0xA7`, `2` Dominion `0xA6`) are ignored `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Clears `DAT_140c659d0 + 0x108`, inserts each faction-matching `TaxiNode.tbl` ID, and fires Apollo event `FlightPathUpdate` (`""`) `[code]`.
- **World-entry ordering requirement (`world + 0x1BF0`):** `FUN_1404accf0` reads the local player's faction object from `*(world + 0x1BF0)`, which is populated by [0x019B AssignLocalPlayer](0x019B-AssignLocalPlayer.md) from [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md). Sending `0x0188` before `0x0262` + `0x019B` causes all faction-restricted (`1` / `2`) nodes to be silently dropped `[code]`.
- Nodes with `taxiNodeTypeEnum` `0`/`1` and `flags & 1` count as unlocked without being listed (`FUN_1404ad9b0`), Settler nodes (`flags & 4`) operate on the Settler network, and Rapid Transport (`0x0141`) uses `FUN_1404ada70` `[code][table]`.

## Evidence

- Registry entry: opcode 392 (`struct_size = 16`, `read = FUN_14008eaa0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008eaa0`, `FUN_140337160`, `FUN_1403ec6a0` at `0x1403edf9f`, `FUN_1404accf0`) matched the `32 + count * 32` layout and faction-gated `FlightPathUpdate` handling field-for-field. Promoted `status` from `derived` to `verified`.
