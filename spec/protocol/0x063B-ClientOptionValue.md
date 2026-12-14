---
opcode: 0x063B
name: ClientOptionValue
direction: C2S
client_functions:
  write: FUN_14007d010 (32 bits)
  size: FUN_14007d000
  sender: FUN_1403b67e0 (0x00F1 handler), FUN_1404dafb0 (`player.moveSpeed` CVar change callback, registered in FUN_14093ddc0)
status: derived
date: 2026-11-19
---

# 0x063B ClientOptionValue (C2S)

Reports the client's `player.moveSpeed` CVar value (`DAT_140c45de0` / `DAT_140c45df0`, default `2`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** world entry (sent by `FUN_1403b67e0` in reply to every `0x00F1` right after `0x00D5`) and in world whenever the `player.moveSpeed` CVar changes (`FUN_1404dafb0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `option_value` | current value of CVar `"player.moveSpeed"` (`+0x00`, `DAT_140c45df0[min(DAT_140c45de0, *DAT_140c63750)]`, registered in `FUN_14093ddc0` with default `2`; tested against `1` in sprint toggle `FUN_1403980a0` for `0x017E`, and passed to `PlayerMovementSpeedUpdate(nSpeed)`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1404dafb0` sends `0x063B` whenever `player.moveSpeed` changes while in world (`DAT_140c65910 != 0`) and fires Apollo event `PlayerMovementSpeedUpdate(nSpeed)` (`"i"`) `[code]`.
- Whether and how the server acts on `option_value` (`0` walk / `1` run / `2` sprint-auto `[inferred]`) is server-side `[unproven]`.

## Evidence

- Registry entry: opcode 1595 (`struct_size = 4`, `size = FUN_14007d000`, `write = FUN_14007d010`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d000`, `FUN_14007d010`, `FUN_1403f4900`, `FUN_1403b67e0`, `FUN_1404dafb0`, `FUN_14093ddc0`, `FUN_1403980a0`) matched the 32-bit `option_value` and selector `3` field-for-field, newly identified the option as CVar `"player.moveSpeed"` (default `2`), and added its second sender `FUN_1404dafb0` (`PlayerMovementSpeedUpdate`). Kept `status: derived` because `player.moveSpeed` and `FUN_1404dafb0` were newly resolved on this pass and server-side use of `option_value` remains `[unproven]`.
