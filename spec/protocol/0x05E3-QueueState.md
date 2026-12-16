---
opcode: 0x05E3
name: QueueState
direction: S2C
client_functions:
  read: FUN_140099650
  dispatcher: 0x1403ef9c1
  handler: FUN_1405c3e40
  uses: FUN_1405c0760, FUN_1405c1850
status: derived
date: 2026-11-18
---

# 0x05E3 QueueState (S2C)

Synchronizes the full 16-slot matchmaking queue snapshot, active match category, and active role-check category.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `update_code` | Queue-state transition code (`+0x00`) |
| 1 | 5 | bits | `current_match_type` | Distinguished active `MatchType` stored at `mgr+0x10c`, or `16` for none (`+0x04`) |
| 2 | 5 | bits | `role_check_type` | Active role-check `MatchType` stored at `mgr+0x110`, or `16` for none (`+0x08`, echoed in [0x05B2](0x05B2-MatchingRoleCheckResponse.md)) |
| 3 | 1 | bool | `queued_battleground` | Queued flag for `MatchType` `0` `Battleground` (`+0x0c`) |
| 4 | 1 | bool | `queued_dungeon` | Queued flag for `MatchType` `1` `Dungeon` (`+0x10`) |
| 5 | 1 | bool | `queued_adventure` | Queued flag for `MatchType` `2` `Adventure` (`+0x14`) |
| 6 | 1 | bool | `queued_arena` | Queued flag for `MatchType` `3` `Arena` (`+0x18`) |
| 7 | 1 | bool | `queued_warplot` | Queued flag for `MatchType` `4` `Warplot` (`+0x1c`) |
| 8 | 1 | bool | `queued_rated_battleground` | Queued flag for `MatchType` `5` `RatedBattleground` (`+0x20`) |
| 9 | 1 | bool | `queued_open_arena` | Queued flag for `MatchType` `6` `OpenArena` (`+0x24`) |
| 10 | 1 | bool | `queued_event` | Queued flag for `MatchType` `7` `Event` (`+0x28`) |
| 11 | 1 | bool | `queued_shiphand` | Queued flag for `MatchType` `8` `Shiphand` (`+0x2c`) |
| 12 | 1 | bool | `queued_world_story` | Queued flag for `MatchType` `9` `WorldStory` (`+0x30`) |
| 13 | 1 | bool | `queued_prime_level_dungeon` | Queued flag for `MatchType` `10` `PrimeLevelDungeon` (`+0x34`) |
| 14 | 1 | bool | `queued_prime_level_expedition` | Queued flag for `MatchType` `11` `PrimeLevelExpedition` (`+0x38`) |
| 15 | 1 | bool | `queued_prime_level_adventure` | Queued flag for `MatchType` `12` `PrimeLevelAdventure` (`+0x3c`) |
| 16 | 1 | bool | `queued_scaled_prime_level_adventure` | Queued flag for `MatchType` `13` `ScaledPrimeLevelAdventure` (`+0x40`) |
| 17 | 1 | bool | `queued_scaled_prime_level_dungeon` | Queued flag for `MatchType` `14` `ScaledPrimeLevelDungeon` (`+0x44`) |
| 18 | 1 | bool | `queued_scaled_prime_level_expedition` | Queued flag for `MatchType` `15` `ScaledPrimeLevelExpedition` (`+0x48`) |

`FUN_1405c3e40` (`0x1403ef9c1`) calls `FUN_1405c0760(mgr, update_code, &queued[0], current_match_type)`. `FUN_1405c0760` loops over all 16 fixed slots (`0x1405c07aa–0x1405c0918`): a `1` bit inserts or preserves the category in `mgr+0x48` (a new entry gets the client clock `DAT_140c636a8` at `entry+0x44`) and sets `entry+0x3c = (slot == current_match_type)`; a `0` bit removes an existing entry and appends its `MatchType` to the `MatchingLeaveQueue` event payload (`0x1405c0a85`). After the update-code resets below, `MatchingLeaveQueue` fires (`FUN_14042fd40`) when any entry was removed, with a 1-based list of the removed `MatchType`s.

| `update_code` | Additional effect in `FUN_1405c0760` (`0x1405c0aa8`) |
|---|---|
| `1`, `6` | If a role check is active (`mgr+0xa4 != 0`), clears it and fires `MatchingRoleCheckCanceled` (`0x1405c0965`); otherwise nothing |
| `2..5`, `7..9` | No extra reset in `FUN_1405c0760` |
| `0`, `10..15` | If `mgr+0x10c != 16`, clears active match state and fires `MatchLeft`; then, if a role check is active, clears it and fires `MatchingRoleCheckCanceled` (`0x1405c097e–0x1405c0a59`) |

After `FUN_1405c0760` returns, if the previous `mgr+0x10c` was not `16` and differs from `current_match_type`, `FUN_1405c3e40` clears the assigned match state and fires `MatchLeft` (`0x1405c3e77–0x1405c3f1d`), then writes `current_match_type` and `role_check_type` to `mgr+0x10c` and `mgr+0x110` (`0x1405c3f27–0x1405c3f33`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075c6d`, `FUN_140099650`, `FUN_1405c3e40`, `FUN_1405c0760`) matched the `4 + 5 + 5 + 16*1` bit layout and handler transitions field-for-field. Kept `status: derived` because server enum distinctions among `update_code` values `2..5` and `7..9` are not distinguished on the client.
