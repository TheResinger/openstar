---
opcode: 0x00FE
name: CharacterFlagsUpdate
direction: S2C
client_functions:
  read: FUN_14007ab50
  handler: inline in FUN_1403ec6a0 (world dispatcher case 0x1403ef871)
  uses: FUN_1400ea3e0 (CharacterFlagsUpdated), FUN_140701260 (GameLib.IsIgnoringDuelRequests)
status: derived
date: 2026-11-18
---

# 0x00FE CharacterFlagsUpdate (S2C)

Updates the local player's 32-bit character preference/status flags (`world + 0x6328`, bit `0x08` = `IsIgnoringDuelRequests`) and fires `CharacterFlagsUpdated()`.

**Where in the flow:** in world (Level 1+): server confirmation after [0x0170 SetIgnoreDuelRequests](0x0170-SetIgnoreDuelRequests.md) or character flag updates (`OptionsInterface.lua:718` `OnCharacterFlagsUpdated`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `character_flags` | character flags stored at `world + 0x6328` (`+0x00`; `(flags >> 3) & 1` = `GameLib.IsIgnoringDuelRequests()` `FUN_140701260`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32` via `FUN_14007ab50`), `world + 0x6328` storage and `CharacterFlagsUpdated()` emission at `0x1403ef871`, and bit `0x08` (`IsIgnoringDuelRequests`) in `FUN_140701260` / `FUN_140701290` / `OptionsInterface.lua` are `[code][lua]`-proven.
- Other bits of `character_flags` (`world + 0x6328`) are not read by `OptionsInterface.lua` (`[inferred]` server-side character flags).
