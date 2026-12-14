---
opcode: 0x094F
name: SpellCastWithServiceToken
direction: C2S
client_functions:
  write: FUN_140091a80
  size: FUN_14007cb20
  sender: FUN_1403991b0
status: derived
date: 2026-11-18
---

# 0x094F SpellCastWithServiceToken (C2S)

Executes a service-token-funded spell cast (`ActionConfirmButton` `SpellCastWithServiceToken`) specifying the token owner identity, `Spell4.tbl` ID, and 32-bit target/context ID. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `FUN_1403991b0` when confirming a Service Token spell cast.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `character` | 14-bit `realm_id` + 64-bit `character_id` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 18 | bits | `spell_id` | `Spell4.tbl` ID (`+0x10`, `0x12` bits) |
| 2 | 32 | u32 | `target_or_context_id` | 32-bit target unit or cast parameter (`+0x14`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`ItemCharacterIdentity` 78b + `18`b + `32`b = `128` bits `0x80`) and sender `FUN_1403991b0` are `[code]`-proven.
