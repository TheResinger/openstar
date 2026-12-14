---
opcode: 0x00C0
name: LogoutConfirm
direction: C2S
client_functions:
  write: FUN_140001ba0 (no fields)
  size: FUN_140001b70
  sender: FUN_14054f1d0 (exit manager vtable 0x140b6c620 +0x30)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x00C0 LogoutConfirm (C2S)

Asks the server to complete a pending logout immediately `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — after [0x0092 LogoutUpdate](0x0092-LogoutUpdate.md) started a logout, the player confirms leaving immediately (`ConfirmCamp()`, `ExitNow()`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload; `FUN_140001ba0` only checks that the message pointer is non-null `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only when a logout is pending (`manager + 0x0C != 0`) and not yet confirmed (`manager + 0x10 == 0`); sets `manager + 0x10 = 1` (`bConfirmed` in `GameLib.GetGameExitInfo()`) `[code]`.
- `ExitNow()` sends `0x00C0` when the pending event is Quit (`2`) and immediately posts `WM_QUIT` without waiting for a reply; `ConfirmCamp()` waits for [0x0594 LeaveWorld](0x0594-LeaveWorld.md) `[code]`.

## Evidence

- Registry entry: opcode 192 (`struct_size = 1`, `size = FUN_140001b70`, `write = FUN_140001ba0`), from `FUN_14006c290` at `0x140079c26` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079c26`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_14054f1d0`) matched the 0-bit empty layout and exit-manager confirmation guard field-for-field. Promoted `status` from `derived` to `verified`.
