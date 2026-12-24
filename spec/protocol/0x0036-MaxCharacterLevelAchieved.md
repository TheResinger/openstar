---
opcode: 0x0036
name: MaxCharacterLevelAchieved
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: FUN_140020ea0 (character_select, stores at +0x16c and fires MaxCharacterLevelAchieved)
status: verified
date: 2026-11-19
---

# 0x0036 MaxCharacterLevelAchieved (S2C)

Highest level any character on the account reached (`CharacterScreenLib.GetMaxCharacterLevelAchieved`, `FUN_1400266c0`). A `CharacterCreation.tbl` row whose start level is above it is offered but not allowed (`FUN_140021d40`, rebuilt by this message; [character-creation.md](../rules/character-creation.md) §2): the Nexus starts (`xp` 1710, level 3) need a character of level 3 `[code][table]`.

**Where in the flow:** character select `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `level` | highest character level achieved on the account (`+0x00`, 0 until it arrives; stored at `character_select + 0x16C` and passed to Apollo event `MaxCharacterLevelAchieved(level)`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 54 (`struct_size = 4`, `read = FUN_14007ab50`), from `FUN_14006c290` at `0x1400782c1` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400782c1`, `FUN_14007ab50`, `FUN_140020ea0`, `FUN_140024bb0`) matched the 32-bit `u32` layout and `character_select + 0x16C` / `MaxCharacterLevelAchieved` handling field-for-field. Promoted `status` from `derived` to `verified`.
