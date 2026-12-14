---
opcode: 0x00E7
name: CharacterDisabled
direction: S2C
client_functions:
  read: FUN_14007fde0
  dispatcher: 0x1403ec71b (in-world no-op)
  handlers: FUN_140020ea0 (character_select, updates entry+0x2c4 and fires CharacterDisabled), FUN_140023ec0 (realm_select no-op)
status: verified
date: 2026-11-19
---

# 0x00E7 CharacterDisabled (S2C)

Updates a character's `bDisabled` flag (`entry + 0x2C4`) on the character-select list `[code]`.

**Where in the flow:** character select (also accepted as a no-op in `realm_select` and `world`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | target character ID (`+0x00`, matched against `entry + 0x00` in the character list) `[code]` |
| 1 | 1 | bool | `disabled` | disabled state (`+0x08`, stored at `entry + 0x2C4` `bDisabled` and passed to `CharacterDisabled(index + 1, disabled)`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Behaviour

- In `character_select` (`FUN_140020ea0`), finds the character entry by `character_id`, updates `entry + 0x2C4 = disabled`, and fires Apollo event `CharacterDisabled(index + 1, disabled)` `[code]`.
- In `realm_select` (`FUN_140045a70` -> `FUN_140023ec0`) and `world` (`FUN_1403ec6a0` at `0x1403ec71b`), `0x00E7` is accepted and ignored `[code]`.

## Evidence

- Registry entry: opcode 231 (`struct_size = 16`, `read = FUN_14007fde0`), from `FUN_14006c290` at `0x14006d229` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d229`, `FUN_14007fde0`, `FUN_140020ea0`, `FUN_140023ec0`, `FUN_1403ec6a0` at `0x1403ec71b`) matched the 65-bit (`64 + 1`) layout and `entry + 0x2C4` / `CharacterDisabled` handling field-for-field. Promoted `status` from `derived` to `verified`.
