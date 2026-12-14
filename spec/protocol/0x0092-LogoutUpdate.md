---
opcode: 0x0092
name: LogoutUpdate
direction: S2C
client_functions:
  read: FUN_1400a4fe0 (nested FUN_1400ad1b0)
  dispatcher: 0x1403f103d
  handler: FUN_14054ef90 (exit manager vtable 0x140b6c620 +0x10)
status: derived
date: 2026-11-19
---

# 0x0092 LogoutUpdate (S2C)

Starts a logout countdown (`PlayerCampStart`) or cancels one (`PlayerCampCancel`) `[code]`.

**Where in the flow:** in world — the server's answer to [0x00BF LogoutRequest](0x00BF-LogoutRequest.md), starting or cancelling the logout countdown shown by the UI `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `time_remaining_ms` | countdown length in milliseconds (`+0x00`); `FUN_14054ef90` stores `clock + time_remaining_ms` so `GetGameExitInfo().fTimeRemaining` counts down to it; `0` with nothing pending or `0` with `cancel` set cancels `[code]` |
| 1 | 1 | bool | `cancel` | cancel flag (`+0x04`); with `time_remaining_ms == 0`, cancels even when the client itself requested the logout `[code]` |
| 2 | struct | LogoutInfo | `info` | `0x118` bytes (`+0x08`, `FUN_1400ad1b0`) copied to `exit_manager + 0x20` on start and exposed by `GetGameExitInfo` (`FUN_1407484f0`; see `LogoutInfo` in `_STRUCTS.md`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Cancel branch (`time_remaining_ms == 0 && (manager.requested == 0 || cancel)`): clears exit-manager state and fires `PlayerCampCancel` `[code]`.
- Start branch: sets `end_time = clock + time_remaining_ms`, sets pending event to the locally requested one (`1` camp, `2` quit) or `1` when server-initiated, copies `info` to `manager + 0x20`, and fires `PlayerCampStart` `[code]`. Thus `time_remaining_ms == 0` with `cancel == 0` after a client request is an immediate logout ready for [0x00C0 LogoutConfirm](0x00C0-LogoutConfirm.md) `[code]`.
- When logout completes, the server sends [0x0594 LeaveWorld](0x0594-LeaveWorld.md) (`_WORLD-ENTRY.md`) `[code]`.

## Evidence

- Registry entry: opcode 146 (`struct_size = 288`, `read = FUN_1400a4fe0`), from `FUN_14006c290` at `0x140079bb8` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079bb8`, `FUN_1400a4fe0`, `FUN_1400ad1b0`, `FUN_1403ec6a0` at `0x1403f103d`, `FUN_14054ef90`, `FUN_1407484f0`) matched the top-level and `LogoutInfo` wire bit layouts field-for-field and linked logout completion to [0x0594 LeaveWorld](0x0594-LeaveWorld.md). Kept `status: derived` because nested `LogoutInfo` (`_STRUCTS.md`) retains partially unresolved raw byte blocks (`rest_0x10`, `rest_0x90`) `[unproven]`.
