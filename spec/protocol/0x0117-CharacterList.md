---
opcode: 0x0117
name: CharacterList
direction: S2C
client_functions:
  read: FUN_14007fab0 (nested FUN_14007f720, FUN_1400852f0)
  handler: FUN_140021540 (character_select, sets +0x168 = 1 and fires CharacterList)
  uses: FUN_1400201f0, FUN_1400235d0
status: derived
date: 2026-11-19
---

# 0x0117 CharacterList (S2C)

Delivers the account's character list on the connected realm, sets `CharacterScreenLib.HasReceivedCharacterList()` (`character_select + 0x168 = 1`), and emits `CharacterList` `[code]`.

**Where in the flow:** character select `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `unknown_0` | server Windows `FILETIME` (`+0x00`; `FUN_140021540` stores `unknown_0 - GetSystemTimeAsFileTime()` in `DAT_140c658b8`) `[code]` |
| 1 | 32 | u32 | `character_count` | number of `CharacterEntry` records (`+0x08`) `[code]` |
| 2 | character_count x struct | CharacterEntry[character_count] | `characters` | character records (`+0x10`, read via `FUN_14007f720`; see `CharacterEntry` in `_STRUCTS.md`) `[code]` |
| 3 | 32 | u32 | `enabled_count` | element count of `enabled_creations` (`+0x18`) `[code]` |
| 4 | enabled_count x 32 | u32[enabled_count] | `enabled_creations` | `CharacterCreation.tbl` ids (`+0x20`, sorted and stored at `character_select + 0xE8` via `FUN_1400291a0` / `FUN_140029250`): rows the create screen is offered although the table has `enabled` 0 (`FUN_140021bb0`) `[code]` |
| 5 | 32 | u32 | `disabled_count` | element count of `disabled_creations` (`+0x28`) `[code]` |
| 6 | disabled_count x 32 | u32[disabled_count] | `disabled_creations` | `CharacterCreation.tbl` ids (`+0x30`, sorted and stored at `character_select + 0xF8` via `FUN_1400291a0` / `FUN_140029250`): rows never offered, whatever the table or the first list say (`FUN_140021bb0`) `[code]` |
| 7 | 14 | bits | `realm_id` | current realm ID (`+0x38`, stored at `character_select + 0x1E0`; `FUN_140023400` copies it to `DAT_140c635f0 + 0x1680` on select) `[code]` |
| 8 | 14 | bits | `unknown_40` | pending-removal character's realm ID (`+0x40`, first field of `FUN_1400852f0`, stored at `+0x200`) `[code]` |
| 9 | 64 | u64 | `last_character_id` | pending-removal character's `character_id` (`+0x48`, second field of `FUN_1400852f0`, stored at `+0x208`; matched against `characters[i].character_id` to find 1-based `nCharacterIndex`) `[code]` |
| 10 | 32 | u32 | `unknown_50` | pending-removal remaining time (`+0x50`; when non-zero, stored at `+0x210` as `unknown_50 + DAT_140c636a8`, and pushed as `nCharacterRemoveTime` alongside `nCharacterIndex` in the 3rd `CharacterList` argument table when `unknown_40 != 0` and `last_character_id` matched) `[code]` |
| 11 | 32 | u32 | `character_reservations` | stored at `character_select + 0x218` (`+0x54`), what `CharacterScreenLib.GetNumCharacterReservations` returns (`FUN_140027f20`) `[code]` |
| 12 | 32 | u32 | `max_characters` | 1st integer argument of Apollo event `CharacterList(nMaxNumCharacters, tCharacters, tPendingRemove, eFactionRestriction)` (`+0x58`; the name is `Character.lua`'s) `[code][lua]` |
| 13 | 32 | u32 | `unknown_5c` | stored at `character_select + 0x238` (`+0x5C`) `[code][unproven]` |
| 14 | 14 | bits | `faction_restriction` | the only `Faction2` id the account may create on this realm, 0 for none: stored at `character_select + 0x23C`, passed as 4th integer argument of `CharacterList` (`+0x60`) and returned by `GetFactionRestriction` (`FUN_140027c30`); cleared by a delete that empties the list (`FUN_140020ea0`) `[code][lua]` |
| 15 | 1 | bool | `free_level_50s` | stored at `character_select + 0x240` (`+0x64`): the free level 50 characters are on (`GetFreeLevel50sRemaining` `FUN_140028ec0`, `CreateCharacter`'s price check `FUN_140023e90`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Behaviour

- `FUN_140021540` converts each `CharacterEntry` into its `0x330`-byte client slot (`FUN_1400201f0`) and Lua `tChar` table (`FUN_1400235d0` with `nIndex = i + 1`), builds the optional `{ nCharacterRemoveTime, nCharacterIndex }` table when `{unknown_40, last_character_id}` matches an entry, and fires `CharacterList` (`"iTTi"`) `[code]`.

## Evidence

- Registry entry: opcode 279 (`struct_size = 104`, `read = FUN_14007fab0`), from `FUN_14006c290` at `0x14006d071` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d071`, `FUN_14007fab0`, `FUN_14007f720`, `FUN_1400852f0`, `FUN_140021540`, `FUN_1400201f0`, `FUN_1400235d0`) matched all 16 top-level fields and nested `CharacterEntry` / `Visual16` bit widths field-for-field, resolved `unknown_0` (`FILETIME` delta), `{unknown_40, last_character_id, unknown_50}` (`{nCharacterRemoveTime, nCharacterIndex}` pending-removal character), `faction_restriction` (4th `CharacterList` argument), and the `tChar.*` fields of `CharacterEntry` / `Visual16`. Kept `status: derived` because `unknown_5c` and `CharacterEntry` `unknown_48` / `unknown_6c` remain `[unproven]`.
