---
opcode: 0x0598
name: CharacterNameLookupRecord
direction: S2C
client_functions:
  read: FUN_1400a2eb0
  dispatcher: 0x1403ec793
  handler: FUN_1403f3b50
  uses: FUN_1403f8590
status: derived
date: 2026-11-19
---

# 0x0598 CharacterNameLookupRecord (S2C)

Compact character-name lookup response (or unsolicited name-cache push) that inserts `(realm_id, character_id) -> name` into the world character-name cache (`world + 0x67e8`) and resolves pending name-only callbacks `[code]`.

**Where in the flow:** in world — sent in response to name-only [0x0597 CharacterNameLookupRequest](0x0597-CharacterNameLookupRequest.md) queries (types `0`, `1`, `5`, `8` — mask `0x123`), or pushed proactively by the server (e.g., when out-of-AOI party members or bots join a group so loot rolls [0x08A2](0x08A2-LootRollChoiceNotice.md)/[0x08A3](0x08A3-LootRollResult.md) and penalty queries [0x0436](0x0436-GroupMemberMatchPenalties.md) can resolve their names immediately) `[code]`. Contrast with [0x0599 CharacterNameLookupResponse](0x0599-CharacterNameLookupResponse.md), which carries the same prefix plus full character profile fields (`FUN_1403f3d30`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | NameLookupRecord | `record` | [NameLookupRecord](_STRUCTS.md#namelookuprecord) (`+0x00..+0x5f`, `FUN_1400a2eb0`): `3`-bit `status` (`0` = success), `14`-bit `realm_id`, `u64 character_id`, `wstring16 name` (16-bit UTF-16 code-unit count + raw UTF-16LE chars into `+0x18..+0x57`, null-terminated at `+0x58`, max 32 code units), and trailing `14`-bit `origin_realm_id` (`+0x5c`, unread by `FUN_1403f3b50`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the bitstream; `ItemCharacterIdentity` is `{14-bit realm_id, 64-bit character_id}` (`_STRUCTS.md`).

## Behaviour

- When `status == 0` and both `identity.realm_id != 0` and `identity.character_id != 0`, `FUN_1403f3b50` calls `FUN_1403f8590(world, msg + 0x18, msg + 0x08)`, inserting the UTF-16 name into the hash table at `world + 0x67e8` (keyed by `(realm_id, character_id)`) if not already present `[code]`.
- `FUN_1403f3b50` then drains any matching pending entries in `world + 0x6808` (name-only callbacks) and any matching entries in `world + 0x6810` whose `lookup_context` (`+0x38`) is `< 9` with bit set in `0x123` (`0, 1, 5, 8`) `[code]`.
- **Important buffer bound:** `FUN_1400a2eb0` reads `len * 2` bytes directly into the fixed 64-byte buffer `msg + 0x18..+0x57` before writing `u16 0` at `msg + 0x58`; `character_name` **must not** exceed `32` UTF-16 code units (`len <= 32`) or it will overwrite `msg + 0x58` `[code]`.

## Confidence and open questions

- Wire layout (`3 + 14 + 64 + 16 + 16*len + 14` bits via `FUN_1400a2eb0`) and `FUN_1403f3b50` -> `FUN_1403f8590` cache insertion are `[code]`-proven.
- Server meaning of `unknown_5c` (`+0x5c`) remains `[unproven]` because `FUN_1403f3b50` ignores it (`0` is safe).
