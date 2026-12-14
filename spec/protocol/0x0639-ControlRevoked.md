---
opcode: 0x0639
name: ControlRevoked
direction: S2C
client_functions:
  read: FUN_14007d8e0 (no fields)
  write: FUN_140001ba0 (registered; no client sender found)
  handler: FUN_14057a790 (world dispatcher case 0x1403ec7db)
  uses: FUN_1405b3cf0 (reset channels)
status: verified
date: 2026-11-19
---

# 0x0639 ControlRevoked (S2C)

Revokes client movement control of the controlled unit so the server can drive it `[code]`.

**Where in the flow:** in world: server takes movement control away from the client (e.g. taxi flight, knockback/scripted spline); control returns via [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_14007d8e0` only checks that the destination pointer is non-null `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_14057a790` empties the outgoing command buffer (`world + 0x7088`), stops timer `world + 0x7030` (ending [0x0637](0x0637-ClientUnitCommands.md)), clears the unit's command channels (`FUN_1405b3cf0`), sets `unit + 0xD50 = 0`, `unit + 0xD54 = 0`, `unit + 0xD58 = 1` (server-controlled), `unit + 0xD5C = 0`, and `world + 0x6488 = 0`, re-enabling [0x0638 UnitCommands](0x0638-UnitCommands.md) on that unit `[code]`.

## Evidence

- Registry entry: opcode 1593 (`struct_size = 1`, `size = FUN_140001b70`, `write = FUN_140001ba0`, `read = FUN_14007d8e0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d8e0`, `FUN_1403ec6a0` at `0x1403ec7db`, `FUN_14057a790`) matched the empty payload and control-revocation state transitions field-for-field. Promoted to `status: verified`.
