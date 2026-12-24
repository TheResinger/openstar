---
opcode: 0x0116
name: CreateOptionList
direction: S2C
client_functions:
  read: FUN_14007fe30 (nested FUN_14007f510)
  handler: FUN_140023230 (character_select, copies entries into list at +0x118)
status: derived
date: 2026-11-19
---

# 0x0116 CreateOptionList (S2C)

Populates the array of `0x40`-byte `CreateOption64` entries at `character_select + 0x118`: the account's deleted characters that can still be restored, which `CharacterScreenLib.GetDeletedCharacterInfo` (`FUN_140028020`) lists `[code]`. The message was named before that reader was found.

**Where in the flow:** character select `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `CreateOption64` entries (`+0x00`) `[code]` |
| 1 | count x struct | CreateOption64[count] | `entries` | `0x40`-byte option records (`+0x08`, read via `FUN_14007f510`; see `CreateOption64` in `_STRUCTS.md`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 278 (`struct_size = 16`, `read = FUN_14007fe30`), from `FUN_14006c290` at `0x14006d297` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d297`, `FUN_14007fe30`, `FUN_14007f510`, `FUN_140023230`) matched the `32 + count * CreateOption64` wire layout field-for-field. Kept `status: derived` because the first two fields and the unit of the last of `CreateOption64` (`_STRUCTS.md`) remain `[unproven]`.
