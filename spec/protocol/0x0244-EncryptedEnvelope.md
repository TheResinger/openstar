---
opcode: 0x0244
name: EncryptedEnvelope
direction: C2S
client_functions:
  write: FUN_140079f30
  size: FUN_140079ef0
  sender: FUN_140332580 (connection vtable `+0xF0`)
status: verified
date: 2026-11-19
---

# 0x0244 EncryptedEnvelope (C2S)

Cleartext outer C2S carrier for every non-transport client-to-server frame: the inner frame is serialized (`vtable + 0x108`), encrypted in place from byte `+4` through `n - 1` with the connection cipher (`connection + 0x10`, `vtable + 0x10` `FUN_1400c2d10`), and wrapped in an unencrypted `0x0244` frame via `vtable + 0xF0` (`FUN_140332580`) (see [_CIPHER.md](_CIPHER.md)) `[code]`.

**Where in the flow:** all connection states (`login`, `realm_auth`, `realm_select`, `character_select`, `world`), every application send `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | align | pad | `(byte align)` | `FUN_140079ef0` / `FUN_1403365e0` rounds the bit cursor up to the next byte boundary `[code]` |
| 1 | n bytes | u8[n] | `frame` | complete inner frame (`u32 size`, `u16 id`, payload; `n = *(u32 *)frame`, or 4 zero bytes if null) written verbatim by `FUN_1403365e0`; bytes `4..n-1` are encrypted before wrapping `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 580 (`struct_size = 8`, `size = FUN_140079ef0`, `write = FUN_140079f30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140079ef0`, `FUN_140079f30`, `FUN_1403365e0`, `FUN_140332580`, `_CIPHER.md`) matched the byte-aligned `frame` layout and cipher boundary (`0..3` clear inner size, `4..n-1` ciphered) field-for-field. Promoted `status` from `derived` to `verified`.
