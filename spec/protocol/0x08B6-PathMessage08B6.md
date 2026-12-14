---
opcode: 0x08B6
name: PathMessage08B6
direction: S2C
client_functions:
  read: FUN_14007a8d0
  dispatcher: 0x1403edb26
  handler: FUN_14047c4b0
  uses: FUN_1403d90d0
status: verified
date: 2026-11-18
---

# 0x08B6 PathMessage08B6 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | World unit ID (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 14 | bits | `group_id` | `PathSettlerImprovementGroup.tbl` row ID (`+0x04` -> `unit+0x3728`) `[code][table]` |
| 2 | 32 | u32 | `duration_ms` | Remaining duration in milliseconds; `0xFFFFFFFF` means indefinite (`+0x08` -> `unit+0x3704`) `[code]` |
| 3 | 32 | u32 | `owner_count` | Number of owner character names (`+0x0C`) `[code]` |
| 4 | owner_count x str | wstring[owner_count] | `owner_names` | Standard wide strings exposed as `arOwnerNames` (`+0x10`, `FUN_140336a40`) `[code]` |
| 5 | 32 | u32 | `tier_count` | Number of contributor tier entries (`+0x18`) `[code]` |
| 6 | tier_count x struct | SettlerImprovementTierEntry[tier_count] | `tier_entries` | `(contributor_name, tier_index)` entries (`+0x20`; see [SettlerImprovementTierEntry](_STRUCTS.md#settlerimprovementtierentry)) `[code]` |

The handler resolves the unit, replaces both lists, copies the `PathSettlerImprovementGroup.tbl`
`group_id` (`IsSettlerImprovement` / `IsSettlerReward` / `GetSettlerRewardName`) to unit `+0x3728` and stores current tick plus
duration at `+0x3704` `[code][table]`. It preserves `0xFFFFFFFF` unchanged
(`0x14047c5f3–0x14047c61a`) `[code]`. The unit's
`GetSettlerImprovementInfo` exposes the first list as
`arOwnerNames`, reads `+0x3704` for the remaining time (`bIsInfiniteDuration` / `nRemainingTime`), and
exports the second list's strings as `strName` with the tier
incremented by one for `nTier` (`0x1406581c4–0x140658232`) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c6c3`, `FUN_14007a8d0`, `FUN_14047c4b0`) matched all 7 fields field-for-field and resolved `group_id` (`unit+0x3728`) as a `PathSettlerImprovementGroup.tbl` row ID. Promoted `status` from `partial` to `verified`.
