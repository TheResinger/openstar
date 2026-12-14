---
opcode: 0x0162
name: CharacterSelectFail
direction: S2C
client_functions:
  read: FUN_14007fdc0
  handler: FUN_140020ea0 (character_select state 4 -> 0, fires CharacterSelectFail)
status: verified
date: 2026-11-19
---

# 0x0162 CharacterSelectFail (S2C)

Server refusal of [0x07DD SelectCharacter](0x07DD-CharacterSelect.md) `[code]`.

**Where in the flow:** character select (`character_select` state `4 -> 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `result` | failure reason code (`+0x00`, passed directly to Apollo event `CharacterSelectFail(result)`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 354 (`struct_size = 4`, `read = FUN_14007fdc0`), from `FUN_14006c290` at `0x14006d0df` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d0df`, `FUN_14007fdc0`, `FUN_140020ea0`) matched the 3-bit `result` layout and `state 4 -> 0` / `CharacterSelectFail(result)` handling field-for-field. Promoted `status` from `derived` to `verified`.
