---
opcode: 0x0468
name: GroupMemberPrimeLevels
direction: S2C
client_functions:
  read: FUN_140084280 (nested FUN_1400ad150)
  dispatcher: 0x1403f08b3
  handler: FUN_140604b70
  uses: FUN_14079ee60, FUN_1403705b0, FUN_14079ef50, FUN_140744d00 (GroupLib.GetPrimeLevelAchieved)
status: derived
date: 2026-11-19
---

# 0x0468 GroupMemberPrimeLevels (S2C)

Replaces a group member's unlocked Prime-tier levels per `World.tbl` (`member + 0x100..+0x10f`), used by `GroupLib.GetPrimeLevelAchieved(worldId)` and Prime-tier Content Finder queueing (`MatchType` `10..12`) `[code]`.

**Where in the flow:** in world — sent after group join or when a party member unlocks a higher Prime tier for an Expedition, Dungeon, or Raid `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | struct | ItemCharacterIdentity | `member` | target party member (`+0x08` 14-bit `realm_id`, `+0x10` 64-bit `character_id`) `[code]` |
| 2 | 32 | u32 | `count` | number of `(world_id, prime_level)` entries (`+0x18`; **note:** `FUN_1403374e0(arena, count * 8)` fails with `-0x7fffbffb` if `count == 0`, so only send `0x0468` when `count >= 1`!) `[code]` |
| 3 | count x struct | GroupMemberPrimeLevel[count] | `entries` | `count` [GroupMemberPrimeLevel](_STRUCTS.md#groupmemberprimelevel) records (`*(+0x20)`, `FUN_1400ad150`, 8-byte in-memory stride): `15`-bit `world_id` (`+0x00` `u32`, `World.tbl` ID) followed by `16`-bit `prime_level` (`+0x04` `u16`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the bitstream; `ItemCharacterIdentity` is `{14-bit realm_id, 64-bit character_id}` (`_STRUCTS.md`).

## Behaviour

- **Zero-count codec hazard:** in `FUN_140084280`, `FUN_1403374e0(param_2, count * 8)` returns `NULL` when `count == 0`, causing `FUN_140084280` to fail decoding (`-0x7fffbffb`). The server **must not** send `0x0468` with `count == 0`; members with no entries default cleanly to Prime level `1` in `FUN_14079ef50` `[code]`.
- `FUN_140604b70` matches `group_id` against `primary_group` (`mgr + 0x40`) or `secondary_group` (`mgr + 0x48`), locates `member` via `FUN_14079ee60` (null-checked), replaces `member + 0x100` (`count` at `+0x108`) via `FUN_1403705b0`, and—if `primary_group` matched—schedules a throttled `Group_Updated()` (`*(world + 0x7340) + 0x11b8`) `[code]`.
- `GroupLib.GetPrimeLevelAchieved(nWorldId)` (`FUN_140744d00` -> `FUN_14079ef50`) computes the **minimum** across all members of `primary_group` of each member's highest `prime_level` entry matching `nWorldId` (defaulting to `1` for any member without an entry for `nWorldId`, so a bot or fresh character with no `0x0468` record caps the party at Prime `1`) `[code]`.

## Confidence and open questions

- Wire layout (`64 + 14 + 64 + 32 + count * (15 + 16)` bits via `FUN_140084280` + `FUN_1400ad150`), `count == 0` arena-allocation failure, `FUN_140604b70` handler, and `FUN_14079ef50` group-minimum calculation are `[code]`-proven.
