---
opcode: 0x038C
name: WorldEnvelope
direction: C2S
client_functions:
  write: FUN_14007e1c0
  size: FUN_14007e180
  senders: FUN_1403f4900 (selector `3`), FUN_1403f4740 (selector `11`), FUN_140016010 (selector `11`), FUN_1400161d0 (selector `19`)
status: derived
date: 2026-11-19
---

# 0x038C WorldEnvelope (C2S)

Inner C2S routing envelope used for every `world`-state send: wraps the serialized application frame after a 5-bit selector and byte alignment, is encrypted once from byte `+4` through the end of `0x038C`, and is carried inside cleartext [0x0244 EncryptedEnvelope](0x0244-EncryptedEnvelope.md) (`0x0244{0x038C{inner}}`, see [_CIPHER.md](_CIPHER.md)) `[code]`.

**Where in the flow:** `world` — every application C2S send `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `unknown_0` | 5-bit sender selector (`+0x00`): `3` in `FUN_1403f4900` (world gameplay messages), `11` in `FUN_1403f4740` / `FUN_140016010` (chat/social/account messages), `19` in `FUN_1400161d0`; server-side service names not proven from client alone `[code][unproven]` |
| 1 | align | pad | `(byte align)` | `FUN_14007e180` / `FUN_1403365e0` rounds the bit cursor up to a byte boundary `[code]` |
| 2 | n bytes | u8[n] | `frame` | serialized inner application frame verbatim (`n = *(u32 *)frame`, or 4 zero bytes if null, written by `FUN_1403365e0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 908 (`struct_size = 16`, `size = FUN_14007e180`, `write = FUN_14007e1c0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007e180`, `FUN_14007e1c0`, `FUN_1403f4900`, `FUN_1403f4740`, `FUN_140016010`, `FUN_1400161d0`, `_CIPHER.md`) matched the `5 + align + frame` layout and all four sender helpers (`3`, `11`, `19`) field-for-field. Kept `status: derived` because the server-side routing meaning of `unknown_0` remains `[unproven]`.
