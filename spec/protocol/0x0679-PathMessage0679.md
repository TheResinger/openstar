---
opcode: 0x0679
name: PathMessage0679
direction: S2C
client_functions:
  read: FUN_14007a330
  dispatcher: 0x1403eeda6
  handler: FUN_140612610
  uses: FUN_140570c10
status: verified
date: 2026-11-18
---

# 0x0679 PathMessage0679 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `wave_key` | Released `PathSoldierEventWave.tbl` wave key (`+0x04` -> `status+0x10`) `[code][table]` |
| 2 | 1 | bool | `is_boss` | Boss wave flag (`+0x08` -> `status+0x14`) `[code]` |

The handler requires an existing event with its definition loaded `[code]`.
Via `FUN_140570c10` it writes the wave key at status `+0x10` and
the boss flag at `+0x14`, and clears the wave clock offset at `+4` `[code]`.
For event types outside 2, 3, 6 and 8 it also sets the wave clock
anchor at `+8` to the current client tick (`0x1406167c0–0x1406167db`) `[code]`.
The initial event clock at `+0x0C` is unchanged `[code]`.

The key is compared against the wave definition map; it is not
the displayed wave count `[code]`. `GetWavesReleased` counts distinct
keys through the released key `[code]`. `IsBoss` tests the flag directly
at `0x140682efb` `[code]`. The handler emits `SoldierHoldoutNextWave`
with the event object `[code]`. PathSoldierMissions.lua updates the boss
frame, plays the matching sound and shows the incoming warning `[lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c440`, `FUN_14007a330`, `FUN_140612610`) matched the fixed 47-bit (`14 + 32 + 1`) layout and wave-transition logic field-for-field. Promoted `status` from `derived` to `verified`.
