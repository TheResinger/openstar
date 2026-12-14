---
opcode: 0x00FC
name: BelowWorldReport
direction: C2S
client_functions:
  write: FUN_14008b880
  size: FUN_1400847a0
  sender: FUN_1403a25c0 (per-frame local movement update), FUN_140640f60
  send: FUN_1403f4900
status: derived
date: 2026-11-19
---

# 0x00FC BelowWorldReport (C2S)

Reports a terrain-hit flag and recovery/current `Vector3` position when the controlled unit falls below world floor bounds `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — sent by `FUN_1403a25c0` or `FUN_140640f60` when the controlled unit drops below the terrain floor `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `unknown_0` | no-floor-hit flag (`+0x00`): `1` when the downward terrain raycast (`vtable + 0x1A8`) finds no surface hit (`FUN_1403a25c0` fallback or `FUN_140640f60`), `0` when `FUN_1403a25c0` hits terrain and snaps `position.y` to the surface height `[code]`; server handling (`kill` vs `snap`) `[inferred]` |
| 1 | struct | Vector3 | `position` | unit coordinates (`+0x04`, copied from `world + 0x71A0` `+0x40..+0x48` with `y` replaced by the raycast floor height when `unknown_0 == 0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403a25c0` flushes the movement queue ([0x0637](0x0637-ClientUnitCommands.md) via `FUN_14057a2c0`) immediately before sending `0x00FC` `[code]`.

## Evidence

- Registry entry: opcode 252 (`struct_size = 16`, `size = FUN_1400847a0`, `write = FUN_14008b880`), from `FUN_14006c290` at `0x1400707ae` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400707ae`, `FUN_1400847a0`, `FUN_14008b880`, `FUN_1403a25c0`, `FUN_140640f60`) matched the 97-bit (`1 + 96`) layout field-for-field and resolved the client computation of `unknown_0` (`1` = no terrain surface hit, `0` = floor surface hit). Kept `status: derived` because `unknown_0` was newly resolved in place and server-side handling remains `[inferred]`.
