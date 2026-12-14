---
opcode: 0x0591
name: LoginFlag
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_1400370d0 (states 6/8 -> 9)
  uses: FUN_1400114e0 (store `account_name` at `DAT_140c635f0 + 0x1670`)
status: derived
date: 2026-11-19
---

# 0x0591 LoginFlag (S2C)

Login accepted marker: commits the login `account_name`, records `flags & 1`, and advances the login handler (`FUN_1400370d0`) from state `6` or `8` to state `9`, enabling [0x03DB RealmRedirect](0x03DB-RealmRedirect.md) `[code]`.

**Where in the flow:** `login` — after C2S [0x0592 LoginRequest](0x0592-LoginRequest.md) and before S2C [0x03DB RealmRedirect](0x03DB-RealmRedirect.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `flags` | 32-bit flag word (`+0x00`); `flags & 1` is stored at `DAT_140c635f0 + 0x166c` (read as boolean by `FUN_140027ff0`), while the upper 31 bits are unread `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Behaviour

- Accepted in `FUN_1400370d0` only when `*(int *)(login + 0xa8)` is `6` or `8`; calls `FUN_1400114e0(DAT_140c635f0, *(wchar_t **)(login + 0xb0))` (saving `account_name` at `+0x1670` and loading `Account.%s.ini`), stores `*param_4 & 1` at `+0x166c`, and sets `*(int *)(login + 0xa8) = 9` `[code]`.

## Evidence

- Registry entry: opcode 1425 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ab50`, `FUN_1400370d0`, `FUN_1400114e0`, `FUN_140027ff0`) matched the 32-bit `flags` field, bit `0` mask at `+0x166c`, `FUN_1400114e0` account-name commit, and state `6/8 -> 9` transition field-for-field. Kept `status: derived` because the upper 31 bits of `flags` and the exact game rule behind `+0x166c` remain `[unproven]`.
