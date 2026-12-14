---
opcode: 0x0414
name: GroupInstanceDifficultyChanged
direction: S2C
client_functions:
  read: FUN_140083b40
  dispatcher: 0x1403f06a7
  uses: FUN_1400a8020
status: derived
date: 2026-11-19
---

# 0x0414 GroupInstanceDifficultyChanged (S2C)

Notifies the client that the primary group's configured instance difficulty (`group + 0x24`, exposed by `GroupLib.GetInstanceDifficulty`) has changed, and schedules a throttled `Group_Updated()` event `[code]`.

**Where in the flow:** in world — sent after the leader calls `GroupLib.SetInstanceDifficulty` ([0x0412 GroupSetInstanceDifficulty](0x0412-GroupSetInstanceDifficulty.md)) or when the server updates the group's instance difficulty `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against `*(primary_group + 0x48)`) `[code]` |
| 1 | 32 | u32 | `unknown_08` | 32-bit unsigned value (`+0x08`, unpacked by `FUN_140083b40` and unread by the inline world handler at `0x1403f06a7`; `[candidate]` sub-group / world / result code) `[code][unproven]` |
| 2 | 2 | bits | `difficulty` | `GroupLib.Difficulty` (`+0x10`, `0 = Normal`, `1 = Veteran`, stored at `primary_group + 0x24`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` / `u64` = 32/64-bit unsigned integer.

## Behaviour

- Inline dispatcher case `0x1403f06a7` loads `primary_group = *(world + 0x6c50)`. If `primary_group != NULL` and `*(u64 *)(primary_group + 0x48) == msg.group_id`, it writes `msg.difficulty` (`[RDI + 0x10]`) to `*(u32 *)(primary_group + 0x24)` and calls `FUN_1400a8020(*(world + 0x7340) + 0x11b8)` (coalesced `Group_Updated`) `[code]`.
- Note that unlike [0x0466](0x0466-GroupMemberStats.md) or [0x0436](0x0436-GroupMemberMatchPenalties.md), `0x1403f06a7` checks **only** `primary_group` (`world + 0x6c50`), not the stowed `secondary_group` (`world + 0x6c58`) `[code]`.

## Confidence and open questions

- Wire layout (`64 + 32 + 2 = 98` bits via `FUN_140083b40`) and handler behaviour (`0x1403f06a7`) are `[code]`-proven.
- Server semantics of `unknown_08` (`+0x08`) remain `[unproven]` because the client ignores it.
