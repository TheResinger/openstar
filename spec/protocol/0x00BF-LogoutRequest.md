---
opcode: 0x00BF
name: LogoutRequest
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: exit manager (vtable 0x140b6c620) FUN_14054f110 (camp), FUN_14054f150 (exit game), FUN_14054f190 (cancel)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x00BF LogoutRequest (C2S)

Starts or cancels a logout countdown `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — the player requests logout (`Camp()`, `ExitGame()`) or cancels it (`CancelExit()`); the server answers with [0x0092 LogoutUpdate](0x0092-LogoutUpdate.md) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `start` | `1` = start logout countdown (`Camp` / `ExitGame`), `0` = cancel pending logout (`CancelExit`) (`+0x00`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `Camp()` (`FUN_14050c3d0` -> `FUN_1404da940` -> `vtable + 0x18` `FUN_14054f110`) and `ExitGame()` (`vtable + 0x20` `FUN_14054f150`) both send `start = 1`; they differ only in local exit-manager state (`manager + 0x0C`: `1` = camp to character select, `2` = quit game) `[code]`.
- Neither start method sends `0x00BF` while a logout is already pending (`manager + 0x0C != 0`); `CancelExit()` (`vtable + 0x28` `FUN_14054f190`) sends `start = 0` and clears local state `[code]`.
- Without an active world connection, `Camp()` goes straight to a new login screen (`FUN_1400367f0`, `FUN_140036bf0`) `[code]`.

## Evidence

- Registry entry: opcode 191 (`struct_size = 4`, `size = FUN_14007e600`, `write = FUN_14007e610`), from `FUN_14006c290` at `0x140079b4a` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079b4a`, `FUN_14007e600`, `FUN_14007e610`, vtable `0x140b6c620` methods `FUN_14054f110`, `FUN_14054f150`, `FUN_14054f190`) matched the 1-bit `bool` layout and exit-manager state machine field-for-field. Promoted `status` from `derived` to `verified`.
