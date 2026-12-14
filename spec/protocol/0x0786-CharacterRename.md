---
opcode: 0x0786
name: CharacterRename
direction: C2S
client_functions:
  write: FUN_14007e540
  size: FUN_14007e4f0
  sender: FUN_140024dd0 (`CharacterScreenLib.RenameCharacter`), inside 0x0244
status: verified
date: 2026-11-19
---

# 0x0786 CharacterRename (C2S)

Requests renaming `character_id` to `new_name` (answered by S2C [0x014B CharacterRenameResult](0x014B-CharacterRenameResult.md)) `[code]`.

**Where in the flow:** `character_select` — sent inside `0x0244` by `CharacterScreenLib.RenameCharacter(nIndex, strNewName)` (`FUN_140024dd0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | 64-bit `character_id` (`+0x00`, read from `entry + 0x00` for 1-based `nIndex`) `[code]` |
| 1 | str | wstring | `new_name` | requested character name (`+0x08`, `FUN_140336040`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 1926 (`struct_size = 16`, `size = FUN_14007e4f0`, `write = FUN_14007e540`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007e4f0`, `FUN_14007e540`, `FUN_140024dd0`) matched `u64 character_id` + `wstring new_name` and `RenameCharacter` sender field-for-field. Promoted to `status: verified`.
