---
opcode: 0x00F2
name: WorldLoaded
direction: C2S
client_functions:
  write: FUN_14007eea0
  size: FUN_14007c610
  sender: FUN_1403e8000 (load state machine, load bit 0x10)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x00F2 WorldLoaded (C2S)

Sent once per world load once terrain, player model, and [0x00F1 WorldSettings](0x00F1-WorldSettings.md) are ready `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** world entry — client ready report; the server answers with [0x0061 WorldEntered](0x0061-WorldEntered.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `zone_id` | `WorldZone.tbl` zone ID (`+0x00`, `world + 0x7150`, copied from `controlled_unit + 0x17E8` after `FUN_1405b4e90` evaluates the unit's position; same width/domain as [0x063A](0x063A-ZoneChanged.md)) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Preconditions inside `FUN_1403e8000`, in order: load bit `0x01` (world object ready, `vtable + 0x98`), bit `0x02` (local player assigned by `0x019B` and model `unit + 0x16E8` exists), bit `0x04` (for world types `2, 5, 7, 8`: `DAT_140c7dfc0` non-empty and `FUN_1405b19b0() == 0`), bit `0x08` (`FUN_1406095e0` on `world + 0x73F8`), and for bit `0x10`: world ready, `world + 0x6420 != 0` (set by [0x00F1](0x00F1-WorldSettings.md)), `vtable + 0xA0` ready, and all pending loaders in `world + 0x6D70` finished `[code]`.
- When sending `0x00F2`, `FUN_1403e8000` also flushes queued name lookups (`FUN_1403f8940`: `0x0597` / `0x059C`), sets load bit `0x10`, and waits for [0x0061 WorldEntered](0x0061-WorldEntered.md) (bit `0x20`) `[code]`.

## Evidence

- Registry entry: opcode 242 (`struct_size = 4`, `size = FUN_14007c610`, `write = FUN_14007eea0`), from `FUN_14006c290` at `0x14006c885` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c885`, `FUN_14007c610`, `FUN_14007eea0`, `FUN_1403e8000`) matched the 15-bit `zone_id` layout and world-load state machine preconditions field-for-field. Promoted `status` from `derived` to `verified`.
