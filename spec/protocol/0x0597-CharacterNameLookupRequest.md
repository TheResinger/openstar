---
opcode: 0x0597
name: CharacterNameLookupRequest
direction: C2S
client_functions:
  write: FUN_1400a2990
  size: FUN_140084d40
  sender: FUN_1403f82f0, FUN_1403f8660, FUN_1403f8940
status: derived
date: 2026-11-18
---

# 0x0597 CharacterNameLookupRequest (C2S)

Queries the server for the character name (and summary metadata) of a `(realm_id, character_id)` pair not yet present in the client's name cache (`world+0x67e8`). Answered by S2C [0x0599 CharacterNameLookupResponse](0x0599-CharacterNameLookupResponse.md). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** world entry and in world: queued during world load (e.g., mail/crafter/item trader identities) and flushed immediately after `0x00F2` (`FUN_1403f8940`), or sent immediately while in world (`FUN_1403f82f0` / `FUN_1403f8660`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `lookup_type` | 4-bit requester context (`+0x00`; values `0, 1, 5, 8` tested by bitmask `0x123` in `FUN_1403f3b50`) |
| 1 | struct | ItemCharacterIdentity | `identity` | target character (`14`-bit `realm_id` at `+0x08` + `64`-bit `character_id` at `+0x10`, `FUN_140085170`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

- `FUN_1403f82f0` sends it only when its caller passes a callback (the object and function at its fifth argument are not both 0, `0x1403f8390`), no earlier lookup of the same character is pending, and `world + 0x7b48` has bit `0x10`. The loot roll handlers (`0x1403db551`, `0x1403db66f`) and `GameLib.GetMasterLoot` (`0x1406ff15d`) pass none, so a roller with no name in the cache is never asked for and its event is skipped `[code]`.

## Confidence and open questions

- Wire layout (`4` bits + `ItemCharacterIdentity` = `82` bits `0x52`) and all 3 send sites (`FUN_1403f82f0`, `FUN_1403f8660`, `FUN_1403f8940`) are `[code]`-proven.
