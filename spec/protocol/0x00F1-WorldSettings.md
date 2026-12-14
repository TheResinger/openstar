---
opcode: 0x00F1
name: WorldSettings
direction: S2C
client_functions:
  read: FUN_1400a37d0
  dispatcher: 0x1403ec80b
  handler: FUN_1403b67e0
  uses: FUN_14056a430
status: verified
date: 2026-11-19
---

# 0x00F1 WorldSettings (S2C)

Per-world session settings `[code]`. `FUN_1403b67e0` sets `world + 0x6420 = 1` (required before the load state machine `FUN_1403e8000` can send [0x00F2 WorldLoaded](0x00F2-WorldLoaded.md)), configures the movement-batch interval, and replies immediately with [0x00D5 ClientOptionFlags](0x00D5-ClientOptionFlags.md) and [0x063B ClientOptionValue](0x063B-ClientOptionValue.md) `[code]`.

**Where in the flow:** world entry — required before the client reports `WorldLoaded` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `difficulty` | world difficulty (`+0x00`, stored at `world + 0x6424`, returned by `GameLib.GetWorldDifficulty`; an in-world [0x00AD](0x00AD-WorldEntryPrepare.md) resets it to `2` until the next `0x00F1`) `[code]` |
| 1 | 32 | u32 | `prime_level` | world prime level (`+0x04`, stored at `world + 0x6428`, returned by `GameLib.GetWorldPrimeLevel`) `[code]` |
| 2 | 8 | u8 | `flags` | world/instance flags (`+0x08`): bit `0` (`0x01`) -> `world + 0x642C` (`GameLib.GetInstanceSettings`), bit `2` (`0x04`) -> `world + 0x6434` and bit `3` (`0x08`) -> `world + 0x6430` (timers started on [0x0061](0x0061-WorldEntered.md), callbacks `FUN_1403c9a70` / `FUN_1403c9970`); other bits unread `[code]` |
| 3 | 32 | u32 | `movement_send_interval_ms` | movement-batch timer period in ms (`+0x0C`, clamped to `25..1000` and stored in `DAT_140c3a004` for `FUN_14057a2c0` / [0x0637](0x0637-ClientUnitCommands.md)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sets `world + 0x6420 = 1`; while `world + 0x6420 == 0` and a connection exists, `FUN_1403e8000` will not reach load bit `0x10` or send [0x00F2 WorldLoaded](0x00F2-WorldLoaded.md) `[code]`.
- Sets `world + 0x558 = 1` and calls `FUN_14056a430` across the seven item containers at `world + 0xA4..` to refresh per-world/scaling item stats `[code]`.
- Sends [0x00D5 ClientOptionFlags](0x00D5-ClientOptionFlags.md) and [0x063B ClientOptionValue](0x063B-ClientOptionValue.md), and zeroes `world + 0x7F00..+0x7F17` `[code]`.
- Does not require `world + 0x78` (local player), so its relative ordering with `0x0262` / `0x019B` / `0x025E` is unconstrained `[code]`.

## Evidence

- Registry entry: opcode 241 (`struct_size = 16`, `read = FUN_1400a37d0`), from `FUN_14006c290` at `0x1400797ad` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400797ad`, `FUN_1400a37d0`, `FUN_1403ec6a0` at `0x1403ec80b`, `FUN_1403b67e0`, `FUN_14056a430`) matched the 74-bit (`2 + 32 + 8 + 32`) layout and all `world + 0x6420..+0x6434` / `0x00D5` / `0x063B` side effects field-for-field. Promoted `status` from `derived` to `verified`.
