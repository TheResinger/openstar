---
opcode: 0x00FB
name: FallReport
direction: C2S
client_functions:
  write: FUN_1400896f0
  size: FUN_14007d000
  sender: FUN_1403a25c0 (per-frame local movement update)
  send: FUN_1403f4900
status: derived
date: 2026-11-19
---

# 0x00FB FallReport (C2S)

Reports a positive `f32` landing metric from the local movement step `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — sent by `FUN_1403a25c0` after a landing step (fall distance / impact metric for server fall damage `[inferred]`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `value` | positive `f32` from movement step output (`step + 0x48`, `+0x00`); sent only when `value > 0.0` and controlled unit kind (`unit + 0x80`) is not `0x17` `[code]`; exact server fall-damage formula and units `[inferred]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403a25c0` flushes the movement command queue ([0x0637](0x0637-ClientUnitCommands.md) via `FUN_14057a2c0`) immediately before sending `0x00FB` `[code]`.

## Evidence

- Registry entry: opcode 251 (`struct_size = 4`, `size = FUN_14007d000`, `write = FUN_1400896f0`), from `FUN_14006c290` at `0x14007119c` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007119c`, `FUN_14007d000`, `FUN_1400896f0`, `FUN_1403a25c0`) matched the 32-bit `f32` layout and `step + 0x48 > 0.0` / `unit + 0x80 != 0x17` send guard field-for-field. Kept `status: derived` because the exact physical units of `step + 0x48` and the server's fall-damage formula remain `[inferred]`.
