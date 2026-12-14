---
opcode: 0x00DC
name: CharacterCreateResult
direction: S2C
client_functions:
  read: FUN_14007fd50
  handler: FUN_140021fb0 (character_select state 1 -> 0, selects new character on result == 3 via FUN_140023400 or fires CharacterCreateFailed)
status: derived
date: 2026-11-19
---

# 0x00DC CharacterCreateResult (S2C)

Server result of [0x025B CharacterCreate](0x025B-CharacterCreate.md) `[code]`.

**Where in the flow:** character create (`character_select` state `1 -> 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | new character ID (`+0x00`, passed to `FUN_140023400` to auto-select on `result == 3`) `[code]` |
| 1 | 32 | u32 | `unknown_8` | unread by `FUN_140021fb0` (`+0x08`) `[code][unproven]` |
| 2 | 6 | bits | `result` | creation result code (`+0x0C`): `3` = created (selects `character_id`); any other value fires `CharacterCreateFailed(result)` (`6` maps to string `0x230A3`, others to `0x230A5`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 220 (`struct_size = 16`, `read = FUN_14007fd50`), from `FUN_14006c290` at `0x14006d1bb` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d1bb`, `FUN_14007fd50`, `FUN_140020ea0`, `FUN_140021fb0`, `FUN_140023400`) matched the 102-bit (`64 + 32 + 6`) layout and `result == 3` / `CharacterCreateFailed` handling field-for-field. Kept `status: derived` because `unknown_8` (`+0x08`) is unread by the client `[unproven]`.
