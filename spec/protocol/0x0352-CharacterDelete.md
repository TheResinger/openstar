---
opcode: 0x0352
name: CharacterDelete
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_140024c10 (`CharacterScreenLib.DeleteCharacter`), inside `0x0244`
status: verified
date: 2026-11-19
---

# 0x0352 CharacterDelete (C2S)

Requests deleting a character on the character selection screen `[code]`. Encrypted from byte `+4` and sent inside [0x0244 EncryptedEnvelope](0x0244-EncryptedEnvelope.md) (`FUN_140024c10`) `[code]`.

**Where in the flow:** `character_select` — `CharacterScreenLib.DeleteCharacter`; server replies with [0x00E6 CharacterDeleteResult](0x00E6-CharacterDeleteResult.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | 64-bit `CharacterEntry.character_id` to delete (`+0x00`, read from `char_list[idx * 0x330]`; sets `char_select + 0x170 = 2` pending delete) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 850 (`struct_size = 8`, `size = FUN_14007d830`, `write = FUN_14007d840`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d830`, `FUN_14007d840`, `FUN_140024c10`) matched the 64-bit `character_id` layout and `DeleteCharacter` sender behaviour field-for-field. Promoted `status` from `derived` to `verified`.
