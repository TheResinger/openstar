---
opcode: 0x0110
name: GenericErrorForUnit
direction: S2C
client_functions:
  read: FUN_14008de70
  dispatcher: 0x1403ef0ab
  handler: FUN_1403cc530 (called inline from FUN_1403ec6a0 when unit_id == local player)
status: derived
date: 2026-11-19
---

# 0x0110 GenericErrorForUnit (S2C)

Unit-scoped variant of [0x0106 GenericError](0x0106-GenericError.md): the world dispatcher displays `error` only when `unit_id` matches the local player `[code]`.

**Where in the flow:** in world — refused request addressed to a specific unit `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`; compared against `*(uint *)(local_player + 0x08)` at `0x1403ef0ab`, ignored on mismatch) `[code]` |
| 1 | 18 | bits | `unknown_4` | unread by client (`+0x04`; width matches an 18-bit `Item2` / `Spell4` ID `[inferred]`) `[code][unproven]` |
| 2 | 32 | u32 | `unknown_8` | unread by client (`+0x08`) `[code][unproven]` |
| 3 | 8 | bits | `error` | `GameLib.CodeEnumGenericError` (`+0x0C`), passed to `FUN_1403cc530` as in [0x0106](0x0106-GenericError.md) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- At `0x1403ef0ab`, if `world + 0x78 != 0` and `unit_id == *(uint *)(*(world + 0x78) + 0x08)`, calls `FUN_1403cc530(world, error)` to emit `GenericError(eError, strMessage)`; otherwise returns `0` via `0x1403ed41b` `[code]`.

## Evidence

- Registry entry: opcode 272 (`struct_size = 16`, `read = FUN_14008de70`), from `FUN_14006c290` at `0x140071db7` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071db7`, `FUN_14008de70`, `FUN_1403ec6a0` at `0x1403ef0ab`, `FUN_1403cc530`) matched the 90-bit (`32 + 18 + 32 + 8`) layout and local-player `unit_id` guard field-for-field. Kept `status: derived` because `unknown_4` and `unknown_8` are unread by the client `[unproven]`.
