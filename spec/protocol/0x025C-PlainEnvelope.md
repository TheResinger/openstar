---
opcode: 0x025C
name: PlainEnvelope
direction: C2S
client_functions:
  write: FUN_140079f30
  size: FUN_140079ef0
  sender: FUN_140023e90 (`CharacterScreenLib.CreateCharacter`)
status: derived
date: 2026-11-19
---

# 0x025C PlainEnvelope (C2S)

Intermediate C2S envelope used exclusively by `CharacterScreenLib.CreateCharacter` (`FUN_140023e90` at `0x140024aaa`): wraps a serialized [0x025B CharacterCreate](0x025B-CharacterCreate.md) frame verbatim, is then encrypted once from byte `+4` through the end of `0x025C` (covering `0x025C`'s opcode and the entire inner `0x025B` frame), and is sent inside cleartext outer [0x0244 EncryptedEnvelope](0x0244-EncryptedEnvelope.md) (`0x0244{0x025C{0x025B}}`, see [_CIPHER.md](_CIPHER.md)) `[code]`.

**Where in the flow:** `character_select` — character creation `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | align | pad | `(byte align)` | `FUN_140079ef0` / `FUN_1403365e0` rounds the bit cursor up to a byte boundary `[code]` |
| 1 | n bytes | u8[n] | `frame` | inner frame verbatim (`0x025B` in the only call site `FUN_140023e90`, `n = *(u32 *)frame`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 604 (`struct_size = 8`, `size = FUN_140079ef0`, `write = FUN_140079f30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140079ef0`, `FUN_140079f30`, `FUN_140023e90`, `_CIPHER.md`) matched the byte-aligned `frame` layout field-for-field and corrected the pilot prose ("Unencrypted envelope"): `0x025B` is unencrypted when placed into `0x025C`, and `FUN_140023e90` then encrypts the `0x025C` frame from byte `+4` before wrapping it in cleartext `0x0244`. Kept `status: derived` per standing rule because that cipher description was corrected in place.
