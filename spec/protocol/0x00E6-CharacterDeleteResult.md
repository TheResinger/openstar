---
opcode: 0x00E6
name: CharacterDeleteResult
direction: S2C
client_functions:
  read: FUN_14007fcf0
  handler: FUN_140020ea0 (character_select state 2, removes entry on result == 0 and fires CharacterDelete)
status: verified
date: 2026-11-19
---

# 0x00E6 CharacterDeleteResult (S2C)

Server result of [0x0352 CharacterDelete](0x0352-CharacterDelete.md) `[code]`.

**Where in the flow:** character delete (`character_select` state `2 -> 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `result` | delete result code (`+0x00`; `0` = deleted, removing the pending entry from the character list; non-zero leaves it in place) `[code]` |
| 1 | 32 | u32 | `value` | second argument passed to Apollo event `CharacterDelete(result, value)` (`+0x04`); for `DeleteFailed_GuildMaster` (2) `CharacterSelect.lua` shows it as the number of guilds the character leads `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 230 (`struct_size = 8`, `read = FUN_14007fcf0`), from `FUN_14006c290` at `0x14006d14d` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d14d`, `FUN_14007fcf0`, `FUN_140020ea0`) matched the 38-bit (`6 + 32`) layout and `CharacterDelete(result, value)` handling field-for-field. Promoted `status` from `derived` to `verified`.
