---
opcode: 0x0637
name: ClientUnitCommands
direction: C2S
client_functions:
  write: FUN_1400b0560 (nested FUN_1400af840)
  size: FUN_1400b04c0
  read: FUN_1400b06f0 (registered; the world dispatcher has no case for 0x0637)
  sender: FUN_14057a2c0 (timer at world+0x7030; also called directly before a cast and from the local movement update)
status: derived
date: 2026-11-19
---

# 0x0637 ClientUnitCommands (C2S)

The movement commands the client generated since the last send: position, rotation, velocity, move direction, platform, state, and mode changes of the controlled unit. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`. Each element is one [EntityCommand](_STRUCTS.md#entitycommand) (5-bit `type` `0..29` + per-type body) `[code]`.

**Where in the flow:** in world, periodic — the client's movement stream for its controlled unit `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `time` | client game clock (`DAT_140c636a8`, milliseconds, `+0x00`) when the batch is sent `[code]` |
| 1 | 32 | u32 | `command_count` | number of `EntityCommand` entries (`+0x04`) `[code]` |
| 2 | command_count x struct | EntityCommand[command_count] | `commands` | ordered command list (`*(+0x08)`, stride `0x48`, `FUN_1400af840`; a `SetTime` command sets the timestamp at which subsequent commands apply) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only while `unit + 0xD50 != 0` (see [0x0636](0x0636-SetControlledUnit.md)) and the outgoing queue is non-empty, on timer `world + 0x7030` (`movement_send_interval_ms` from `0x00F1`, `25..1000` ms) `[code]`.
- Each queued batch (`FUN_14057a190`) begins with `SetTime(clock + 2 * interval)` and is compacted per channel (`DAT_140b50f70`) by `FUN_140799e80` before serialization `[code]`.
- During normal player locomotion (`FUN_1403a25c0`), the client emits explicit `SetPosition` (`2`, `blend = 1` while streaming), `SetVelocity` (`8`), `SetMove` (`11`), `SetRotation` (`14`), `SetState` (`24`, `unit + 0x1070` bitmask — e.g. `0x101` standing on land, `0x102` moving on land, `0x40` jumping, `0x840` double-jumping, `0x1102`/`0x2102` evade dash), and `SetMode` (`27`, `unit + 0x1088`: `0..3`) rather than `*Defaults` commands; relaying these to observers in [0x0638](0x0638-UnitCommands.md) drives remote-player walk/run/jump/swim/hover animations directly. See [locomotion.md](../rules/locomotion.md) `[code]`.
- Each movement tick (`FUN_1403a25c0`, its tail) builds `SetPlatform(1, platform unit or 0)`, `SetPosition(2, blend = 1` unless the platform changed or the unit was just reset`)`, `SetVelocity(8)` from the controller velocity (state `+0x40`) and `SetMove(11)` from state `+0x50`, both packed to halves by `FUN_1401c9800` with `blend = 1` while the platform is unchanged, then `SetRotation(14, (yaw, 0, 0))` via `FUN_14079a780` when unit `+0x1620 == 0`, `SetState(24)` via `FUN_14079a810` and `SetMode(27)` via `FUN_14079a990`; it applies the batch locally (`FUN_1405b3b80`) and queues it (`FUN_14057a190`). `SetTime` is the client clock `DAT_140c636a8` plus `2 * DAT_140c3a004`, the send timer's interval; the packet's own `time` is the clock when sent `[code]`.
- `SetState` flags built there: `0x1` when the velocity's squared length is below `DAT_140c44798` (1e-10) and no move is held, `0x2` when the move is non-zero and one is held, `0x100` on the ground or `0x4` airborne (`0xc` from 0.5 s, state `+0x8c`), `0x40` jumping (state `+0xa0`), `0x800` double-jumped (`+0xb0`), `0x80` for modes 1 and 3, `0x400` for mode 2, `0x200` below the water surface, `0x10`/`0x30` from state `+0x94`/`+0x98` `[code]`. Which test gates `0x1`/`0x2` (a local named `iVar15` in the decompilation) is taken to be the move input `[unproven]`.
- In the same `FUN_14057a2c0` callback, if `controlled_unit + 0x17E8 != world + 0x7150`, the client sends [0x063A ZoneChanged](0x063A-ZoneChanged.md) `[code]`.

## Evidence

- Registry entry: opcode 1591 (`struct_size = 16`, `size = FUN_1400b04c0`, `write = FUN_1400b0560`, `read = FUN_1400b06f0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400b04c0`, `FUN_1400b0560`, `FUN_1400b06f0`, `FUN_1400af840`, `FUN_1403f4900`, `FUN_14057a2c0`) matched `u32 time` + `u32 command_count` + `EntityCommand[command_count]` and selector `3` field-for-field. Kept `status: derived` because several nested `EntityCommand` body variants in `protocol/_STRUCTS.md` retain `unknown_*` fields `[unproven]`.
