---
opcode: 0x067B
name: PathMessage067B
direction: S2C
client_functions:
  read: FUN_14007a0a0
  sub_read: FUN_14007a040
  dispatcher: 0x1403eed85
  handler: FUN_140612180
  uses: FUN_1406163a0, FUN_1403d90d0
status: verified
date: 2026-11-18
---

# 0x067B PathMessage067B (S2C)

The reader consumes **one** counted array of two-word entries,
followed by a fixed trailer `[code]`. The trailer is present even when the
array is empty `[code]`. The loop calls `FUN_14007a040` at `0x14007a14b`;
the first trailer read is at `0x14007a16c`, outside that loop `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `entry_count` | Tracked holdout unit entry count (`+0x04`) `[code]` |
| 2 | entry_count x struct | SoldierHoldoutUnit[entry_count] | `entries` | 64-bit `(unit_id, kind)` pairs (`+0x08`, `FUN_14007a040`; see [SoldierHoldoutUnit](_STRUCTS.md#soldierholdoutunit)) `[code]` |
| 3 | 32 | u32 | `anchor_unit_id` | Anchor unit ID, resolved with `FUN_1403d90d0` at `0x140616485` (`+0x10`) `[code]` |
| 4 | 1 | bool | `is_boss` | Boss wave flag, returned by `IsBoss` (`+0x14`) `[code]` |
| 5 | 32 | u32 | `mode` | Holdout mode, returned by `GetState`: `0` `Inactive`, `1` `Setup`, `2` `InitialDelay`, `3` `Active` (`+0x18`) `[code]` |
| 6 | 32 | u32 | `wave_elapsed_ms` | Wave clock elapsed offset in milliseconds (`+0x1C`) `[code]` |
| 7 | 32 | u32 | `wave_key` | Last released `PathSoldierEventWave.tbl` wave key; used by `GetWavesReleased` (`+0x20`) `[code][table]` |
| 8 | 32 | f32 | `max_defend_health` | Maximum defend health (`+0x24`, `FUN_14006c1c0`) `[code]` |
| 9 | 32 | f32 | `max_auxiliary_health` | Maximum auxiliary health (`+0x28`, `FUN_14006c1c0`) `[code]` |
| 10 | 32 | u32 | `total_elapsed_ms` | Initial total elapsed milliseconds (`+0x2C`) `[code]` |

The handler needs an existing holdout event object with its definition
loaded `[code]`. `FUN_1406163a0` copies the trailer fields, and initializes
status +0x0C to the current client tick minus packet +0x2C if the
status did not already have a start tick. The wave clock stores the current tick as its anchor and packet +0x1C
as its offset. For active mode 3 and event types 2, 3, 6, and 8
(mask 0x14C), it subtracts the offset from the anchor and stores a
zero offset instead (`0x140616410–0x140616435`). This distinction
matters to clients that inspect or reset the two clock fields separately.
The snapshot clears both the existing unit-pair set and the built
tower set at `0x1406163e5` and `0x1406163ee` before rebuilding the
unit pairs.

The two entry words are keys of a single ordered set at status
+0x28, compared lexicographically by `FUN_140617d30`. The same
helper inserts the two words from [0x0678](0x0678-PathMessage0678.md).
The second word selects which maximum to update in that packet:
0 for defend and 1 for auxiliary. The first key is a unit ID: the defend-health getter resolves it
through the world unit lookup at `0x140616c45–0x140616c4f`.
The unit-list getters filter the second word as follows:

| Kind | Client list | Predicate |
|---|---|---|
| 0 | Defend units | `0x140683a20` |
| 1 | Auxiliary units | `0x140683c20` |
| 2 | Escaping units | `0x1406836c0` |

Each getter then resolves the first word as a world unit ID and
omits unresolved units. Other kinds have no known consumer.

The native Lua getter for `GetState` (`FUN_140682e00`) reads status
+0x00. The Lua registration at `0x14067b1ae–0x14067b259` names
mode 0 Inactive, 1 Setup, 2 InitialDelay, and 3 Active. `GetWavesReleased` calls `FUN_140616cf0`, which counts
distinct wave-map keys up to and including status +0x10, copied
from packet +0x20. `GetMaxDefendHealth` and
`GetMaxAuxiliaryHealth` read status +0x1C and +0x20
with `movss` at `0x1406834e5` and `0x140683585`, respectively,
then convert the floats to Lua numbers. Encode IEEE 754 words,
not integer health amounts.

After applying the snapshot the client emits `SoldierHoldoutStatus` `[code]`.
PathSoldierMissions.lua uses the supplied object to draw the timer and
select setup or active UI `[lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c37c`, `FUN_14007a0a0`, `FUN_14007a040`, `FUN_140612180`, `FUN_1406163a0`) matched all 11 fields (`271 + entry_count * 64` bits) and handler state transitions field-for-field. Promoted `status` from `partial` to `verified`.
