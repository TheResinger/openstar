---
opcode: 0x063A
name: ZoneChanged
direction: C2S
client_functions:
  write: FUN_1400b0a50
  size: FUN_1400b0a40
  read: FUN_1400b0be0 (registered; the world dispatcher has no case for 0x063A)
  sender: FUN_14057a2c0 (movement timer), FUN_14057a630 (0x0636 handler)
status: verified
date: 2026-11-19
---

# 0x063A ZoneChanged (C2S)

Reports that the controlled unit moved from `old_zone_id` to `new_zone_id` (`WorldZone.tbl`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code][table]`.

**Where in the flow:** in world: whenever `controlled_unit + 0x17E8` differs from `world + 0x7150` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `old_zone_id` | previous `WorldZone.tbl` ID at `world + 0x7150` (`+0x00`, initially reported by `0x00F2`) `[code][table]` |
| 1 | 15 | bits | `new_zone_id` | current `WorldZone.tbl` ID at `controlled_unit + 0x17E8` (`+0x04`, stored into `world + 0x7150`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Checked on every movement-timer tick (`FUN_14057a2c0`) right after sending [0x0637](0x0637-ClientUnitCommands.md) `[code]`.
- Also sent by `FUN_14057a630` ([0x0636](0x0636-SetControlledUnit.md)) with `old_zone_id = new_zone_id = *(world + 0x7150)` when the local player regains control from `unit + 0xD58 != 0` `[code]`.

## Evidence

- Real-client capture of 2026-12-25: `(0, 0)` after the `0x0636` of each world entry, which comes before `0x00F2`; the last zone twice after the `0x0636` of each teleport in the world (`0x0639` came first), then `(old, new)` within half a second; `(old, new)` alone when the player walks into another zone.

- Registry entry: opcode 1594 (`struct_size = 8`, `size = FUN_1400b0a40` `30 bits`, `write = FUN_1400b0a50`, `read = FUN_1400b0be0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400b0a40`, `FUN_1400b0a50`, `FUN_1400b0be0`, `FUN_1403f4900`, `FUN_14057a2c0`, `FUN_14057a630`) matched `15 + 15 = 30` bits (`old_zone_id`, `new_zone_id`), selector `3`, and both send sites field-for-field. Promoted to `status: verified`.
