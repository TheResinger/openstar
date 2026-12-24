---
opcode: 0x014B
name: CharacterRenameResult
direction: S2C
client_functions:
  read: FUN_140080460
  handler: FUN_140022190 (character_select state 3 -> 0, updates entry name and clears bRequiresRename on result == 0x12, fires CharacterRename)
status: verified
date: 2026-11-19
---

# 0x014B CharacterRenameResult (S2C)

Server result of [0x0786 CharacterRename](0x0786-CharacterRename.md) `[code]`.

**Where in the flow:** character rename (`character_select` state `3 -> 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `result` | rename result code (`+0x00`; `0x12` = renamed) `[code]` |
| 1 | 64 | u64 | `character_id` | target character ID (`+0x08`, matched against `entry + 0x00` in the character list) `[code]` |
| 2 | str | wstring | `new_name` | new character name (`+0x10`; on `result == 0x12`, copied to `entry + 0x08` with `entry + 0x2C8 = 0` `bRequiresRename` cleared; passed to `CharacterRename(result, new_name)`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Behaviour

- Ignored unless a rename is under way (`character_select + 0x170 == 3`), which it ends `[code]`.
- The client runs the same handler itself, with `result` 15 (`RenameFailed_InvalidName`), id 0 and no name, when
  `RenameCharacter` is given a name that is not valid (`FUN_140024dd0`) `[code]`.

## Evidence

- Registry entry: opcode 331 (`struct_size = 24`, `read = FUN_140080460`), from `FUN_14006c290` at `0x14006d58f` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d58f`, `FUN_140080460`, `FUN_140020ea0`, `FUN_140022190`) matched the `6 + 64 + wstring` layout and `result == 0x12` (`entry + 0x08` name update, `entry + 0x2C8` `bRequiresRename` clear, `CharacterRename(result, new_name)`) handling field-for-field. Promoted `status` from `derived` to `verified`.
