---
opcode: 0x0436
name: GroupMemberMatchPenalties
direction: S2C
client_functions:
  read: FUN_140099530
  dispatcher: 0x1403f0596
  handler: FUN_1406029b0
  uses: FUN_14079ee60, FUN_14076bd30 (MatchMakingLib.GetPenalizedPartyMembers)
status: derived
date: 2026-11-19
---

# 0x0436 GroupMemberMatchPenalties (S2C)

Updates the 16 per-`MatchType` matchmaking penalty durations (`member + 0x134..+0x170`) for a member of the primary or secondary group and fires Apollo `MatchingPenaltyUpdated` `[code]`.

**Where in the flow:** in world — sent when a party member joins or incurs/clears a queue deserter/decline cooldown (the party counterpart to local-player [0x05D9 MatchingPenaltyUpdate](0x05D9-MatchingPenaltyUpdate.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | 32 | u32 | `unknown_08` | 32-bit unsigned value (`+0x08`, unpacked by `FUN_140099530` and unread by `FUN_1406029b0`) `[code][unproven]` |
| 2 | struct | ItemCharacterIdentity | `member` | target party member (`+0x10` 14-bit `realm_id`, `+0x18` 64-bit `character_id`) `[code]` |
| 3 | 16 x 32 | u32[16] | `penalties_ms` | 16 raw 32-bit remaining cooldown durations in milliseconds (`+0x20..+0x5f`, `0x40` bytes via `FUN_140337160`), indexed by `MatchMakingLib.MatchType` `0..15` (`member + 0x134 + matchType * 4`) `[code]` |

Types: `u32` / `u64` = unsigned integers, LSB first in the bitstream; `ItemCharacterIdentity` is `{14-bit realm_id, 64-bit character_id}` (`_STRUCTS.md`).

## Behaviour

- `FUN_1406029b0` matches `group_id` against `primary_group` (`world + 0x6c50`) or `secondary_group` (`world + 0x6c58`). If `group_id` matches, it looks up `member` via `FUN_14079ee60`; when found (`member != NULL`), it copies `penalties_ms[0..15]` into `member + 0x134..+0x170` and emits `MatchingPenaltyUpdated` `[code]`.
- `MatchMakingLib.GetPenalizedPartyMembers(eMatchType)` (`FUN_14076bd30`) inspects the **permanent/open-world group** (`primary_group` if `primary_group.flags & 0x0001 != 0`, else `secondary_group` if `secondary_group.flags & 0x0001 != 0`) `[code]`:
  - Checks local penalty `*(DAT_140c65b98 + 0x60 + eMatchType * 4)` (from [0x05D9](0x05D9-MatchingPenaltyUpdate.md)); if non-zero, sets `bSelfPenalized = true` and appends the local player's name (`*(world + 0x88)`) to `arPenalized`.
  - Iterates group members and, for each member with `*(u32 *)(member + 0x134 + eMatchType * 4) != 0`, takes `max(fPenaltyDuration, member_ms) * 0.001` seconds and resolves the member's name from `world + 0x67e8` (`FUN_1403f82f0`, falling back to string `0x6c` `"Unknown"` if uncached) into `arPenalized` `[code]`.
  - Note: unlike [0x05D9](0x05D9-MatchingPenaltyUpdate.md), neither `0x05D9` nor `0x0436` runs a client-side countdown timer on `penalties_ms[]`; the client displays `fPenaltyDuration` as stored until the server sends a refreshed `0x05D9` / `0x0436` (e.g. `0` on expiry) `[code]`.

## Confidence and open questions

- Wire layout (`64 + 32 + 14 + 64 + 512 = 686` bits via `FUN_140099530`), `FUN_1406029b0` storage, and `FUN_14076bd30` Lua exposure are `[code]`-proven.
- Server meaning of `unknown_08` (`+0x08`) and exact retail deserter/decline cooldown constants remain `[unproven]`.
