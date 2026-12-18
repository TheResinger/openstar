---
opcode: 0x0801
name: CancelCast
direction: C2S
client_functions:
  write: FUN_1400941a0
  size: FUN_140094190
  sender: FUN_14039cce0 (flag 1: FUN_1403981c0, FUN_14045e740, FUN_14055afc0, FUN_1404d8a90, FUN_1404d9f20, FUN_1405c0b80), FUN_14039cc30 (flag 0: FUN_1403be120, FUN_1403bef30)
status: derived
date: 2026-11-19
---

# 0x0801 CancelCast (C2S)

Cancels or releases a cast in progress, identified by the server's `casting_id`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world: the client stops one of its own running casts (`FUN_14039cce0`) or cancels/releases a threshold ability (`FUN_14039cc30`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | server cast ID (`+0x00`: `cast+0x5c` from [0x07FD](0x07FD-SpellStartOwn.md) / [0x07FF](0x07FF-SpellStart.md) in `FUN_14039cce0`, or `threshold_entry+0x18` from [0x0816](0x0816-SpellThresholdStart.md) in `FUN_14039cc30`) `[code]` |
| 1 | 9 | bits | `reason` | `Spell4CastResult.tbl` row ID (`+0x04`, `< 0x14C` via `FUN_140237240`): `0` `Ok` (`FUN_1403bef30` threshold release), `6` `SpellCancelled` (`FUN_1403981c0`, `FUN_1403be120`, `FUN_14045e740`, `FUN_14055afc0`, and Escape's `FUN_1404d8a90`: `mov r8d, 6` at `0x1404d8be9`), `11` `SpellInterrupted` (`FUN_1404d9f20`) `[code][table]` |
| 2 | 1 | bool | `unknown_8` | `1` when sent by `FUN_14039cce0` (direct cast cancel); `0` when sent by `FUN_14039cc30` (threshold cancel/release; server-side distinction `[unproven]`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- Both senders stop the local player's cast bar (`FUN_1404698a0`) and log the `Spell4CastResult.tbl` reason `[code]`.
- Related C2S [0x0802 CancelBuff](0x0802-CancelBuff.md) (`FUN_1405ba010 -> FUN_14039cda0`) sends `{ u32 casting_id }` when the player right-clicks an active `BuffWindow` icon with `Spell4Base.spellClass` `14` (`BuffNonDispelRightClickOk`) or `36` (`BuffDispellable`) `[code]`.

## Evidence

- Registry entry: opcode 2049 (`struct_size = 12`, `size = FUN_140094190`, `write = FUN_1400941a0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140094190`, `FUN_1400941a0`, `FUN_14039cce0`, `FUN_14039cc30`, `FUN_1403bef30`, `FUN_1403be120`, `Spell4CastResult.tbl`) matched the 42-bit layout (`u32 casting_id`, `9b reason`, `1b unknown_8`) and selector `3` field-for-field, and traced `FUN_14039cc30`'s `casting_id` source to `0x0816` `threshold_entry+0x18`. Kept `status: derived` because the server-side effect of `unknown_8` (`0` vs `1`) remains `[unproven]`.
