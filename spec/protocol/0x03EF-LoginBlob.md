---
opcode: 0x03EF
name: LoginBlob
direction: S2C
client_functions:
  read: FUN_14007d790
  handler: FUN_1400370d0 (`login`, returns `0` without reading payload)
status: derived
date: 2026-11-19
---

# 0x03EF LoginBlob (S2C)

Variable-length login-state byte blob whose decoded payload is ignored (`return 0`) by the login dispatcher `FUN_1400370d0` `[code]`.

**Where in the flow:** `login` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | 32-bit word (`+0x00`), unread by `FUN_1400370d0` `[code][unproven]` |
| 1 | 32 | u32 | `length` | byte length of `data` (`+0x04`), unread by `FUN_1400370d0` `[code][unproven]` |
| 2 | length bytes | u8[length] | `data` | raw `length` bytes (`+0x08`, read via `FUN_140337160`), unread by `FUN_1400370d0` `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 1007 (`struct_size = 16`, `read = FUN_14007d790`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d790`, `FUN_140337160`, `FUN_1400370d0`) matched `32 + 32 + u8[length]` and confirmed `FUN_1400370d0` returns `0` immediately without reading any field. Kept `status: derived` because all wire fields are unread on the client `[unproven]`.
