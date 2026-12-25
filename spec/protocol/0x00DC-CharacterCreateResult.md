---
opcode: 0x00DC
name: CharacterCreateResult
direction: S2C
client_functions:
  read: FUN_14007fd50
  handler: FUN_140021fb0 (character_select state 1 -> 0, on result == 3 enters the world with it via FUN_140023400, else fires CharacterCreateFailed)
status: derived
date: 2026-11-19
---

# 0x00DC CharacterCreateResult (S2C)

Server result of [0x025B CharacterCreate](0x025B-CharacterCreate.md) `[code]`.

**Where in the flow:** character create (`character_select` state `1 -> 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | new character ID (`+0x00`, passed to `FUN_140023400`, which sends [0x07DD SelectCharacter](0x07DD-CharacterSelect.md) for it, on `result == 3`) `[code]` |
| 1 | 32 | u32 | `unknown_8` | unread by `FUN_140021fb0` (`+0x08`) `[code][unproven]` |
| 2 | 6 | bits | `result` | creation result code (`+0x0C`, `PreGameLib.CodeEnumCharacterModifyResults`): `3` = created; any other value fires `CharacterCreateFailed(result)` `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Behaviour

- Ignored unless a create is under way (`character_select + 0x170 == 1`), which it ends `[code]`.
- On `result == 3` the row created (`character_select + 0xE0`) decides what follows (`FUN_140021fb0`): for a start of 3
  (Nexus) or 5 (Level50) the client selects the character at once; for any other it first plays the opening cinematic
  (`FUN_14001c590`; `BinkMovie.tbl` 5 for the Dominion, 4 for the Exiles, `FUN_14001ca90`) and selects it when that ends
  (`0x140021f40`; `spec/rules/movies.md` §5) `[code]`. The character list is not asked for again `[code]`.
- `CharacterCreateFailed` (`"i>b"`) returns whether an addon showed the failure; when none did, the client leaves for its
  error screen with `LocalizedText` `0x230A3` for result 6 and `0x230A5` for the rest (`FUN_1400232f0`) `[code]`.

## Evidence

- Registry entry: opcode 220 (`struct_size = 16`, `read = FUN_14007fd50`), from `FUN_14006c290` at `0x14006d1bb` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d1bb`, `FUN_14007fd50`, `FUN_140020ea0`, `FUN_140021fb0`, `FUN_140023400`) matched the 102-bit (`64 + 32 + 6`) layout and `result == 3` / `CharacterCreateFailed` handling field-for-field. Kept `status: derived` because `unknown_8` (`+0x08`) is unread by the client `[unproven]`.
