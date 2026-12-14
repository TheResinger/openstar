---
opcode: 0x0142
name: RealmTransfer
direction: C2S
client_functions:
  write: FUN_14007e6d0
  size: FUN_14007e6c0
  sender: FUN_140027d80 (CharacterScreenLib.RealmTransfer, inside 0x0244)
status: derived
date: 2026-11-19
---

# 0x0142 RealmTransfer (C2S)

Requests transferring a character to another realm (`CharacterScreenLib.RealmTransfer`) `[code]`. Sent inside [0x0244](0x0244-EncryptedEnvelope.md) in `character_select` `[code]`.

**Where in the flow:** character select — realm transfer `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | character ID to transfer (`+0x00`, 1st argument of `CharacterScreenLib.RealmTransfer`) `[code]` |
| 1 | 14 | bits | `realm_id` | destination realm ID (`+0x08`, 2nd argument of `CharacterScreenLib.RealmTransfer`) `[code]` |
| 2 | 1 | bool | `flag` | boolean 3rd argument of `CharacterScreenLib.RealmTransfer` (`+0x0C`, `*(int *)(msg + 0x0C) != 0`) `[code]`; free-realm-transfer flag (`bFreeRealmTransfer` in `GetRealmInfo`) `[inferred]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 322 (`struct_size = 16`, `size = FUN_14007e6c0`, `write = FUN_14007e6d0`), from `FUN_14006c290` at `0x14006db72` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006db72`, `FUN_14007e6c0`, `FUN_14007e6d0`, `FUN_140027d80`) matched the 79-bit (`64 + 14 + 1`) layout and `CharacterScreenLib.RealmTransfer` argument packing field-for-field. Kept `status: derived` because the exact server-side meaning of `flag` (`bFreeRealmTransfer`) remains `[inferred]`.
