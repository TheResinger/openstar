---
opcode: 0x0635
name: ControlAck
direction: C2S
client_functions:
  write: FUN_14007d010 (32 bits)
  size: FUN_14007d000
  read: FUN_14007ab50 (registered; the world dispatcher has no case for 0x0635)
  sender: FUN_14057a630 (the 0x0636 handler)
status: verified
date: 2026-11-19
---

# 0x0635 ControlAck (C2S)

Acknowledges [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — sent immediately by `FUN_14057a630` for every `0x0636` the client processes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `token` | echoed `token` (`+0x00`) of the `0x0636` being acknowledged `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Lets the server fence outgoing [0x0637 ClientUnitCommands](0x0637-ClientUnitCommands.md) batches before vs after a controlled-unit switch `[inferred]`.

## Evidence

- Registry entry: opcode 1589 (`struct_size = 4`, `size = FUN_14007d000`, `write = FUN_14007d010`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d000`, `FUN_14007d010`, `FUN_1403f4900`, `FUN_14057a630`) matched the 32-bit `token`, selector `3`, and immediate ack send in `FUN_14057a630` field-for-field. Promoted to `status: verified`.
