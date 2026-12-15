---
opcode: 0x096E
name: DailyLoginRewardState
direction: S2C
client_functions:
  read: FUN_140080810
  dispatcher: FUN_140003fb0 (account item manager)
  handler: FUN_140005540 (timer FUN_140006890, event FUN_140006fc0)
  uses: FUN_1404e65a0 (AccountItemLib.GetDailyLoginRewardsAvailable), FUN_1403e0840, FUN_1404e62f0
status: derived
date: 2026-12-14
---

# 0x096E DailyLoginRewardState (S2C)

The account's daily login reward counters: the login day, the last claimed day and the time to the next day `[code]`.

**Where in the flow:** in world; handled by the account item manager (`*(DAT_140c635f0 + 0x15d0)`), whose message switch `FUN_140003fb0` calls `FUN_140005540` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `login_days` | the login day (`mgr + 0x180`); `GetDailyLoginRewardsAvailable` lists rewards up to this day `[code]` |
| 1 | 32 | u32 | `unknown_04` | `mgr + 0x184`; the rollover timer increments it with `login_days` `[code][unproven]` |
| 2 | 32 | u32 | `claimed_days` | the last day already rewarded (`mgr + 0x188`); rewards after it are available, and a row is `bRewarded` when its `loginDay` is at most this `[code]` |
| 3 | 32 | u32 | `unknown_0c` | `mgr + 0x18c` `[code][unproven]` |
| 4 | 32 | u32 | `rollover_ms` | milliseconds until the next day: the handler arms a timer (`mgr + 0x190`) with it `[code]` |
| 5 | 32 | f32 | `days_until_key` | days until the next premium lockbox key: `FUN_1401e82f0` stores the system FILETIME plus whole days x 864 000 000 000 plus the fraction x 8.64e11 at `mgr + 0x1d8`; `fSecondsUntilNextKey` is `(that - now) / 10 000 000` (unsigned, then a float; `FUN_140003d80`) `[code]` |
| 6 | 3 | bits | `premium_key_status` | `mgr + 0x1e0`, Lua `ePremiumKeyStatus` (`FUN_140003d80`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- The handler stores the fields, arms the rollover timer and calls `FUN_140006fc0`, which fires `DailyLoginUpdate` with `{ nLoginDaysTotal = login_days, nRewardsAvailable, itemKey, ePremiumKeyStatus, fSecondsUntilNextKey }` (`FUN_140003c90`; `nRewardsAvailable` counts the rows `GetDailyLoginRewardsAvailable` lists, the rest is `FUN_140003d80`) `[code]`.
- `AccountItemLib.GetPremiumLockboxKeyInfo` (`FUN_1404e7d00`) gives `FUN_140003d80`'s fields: `itemKey` the `Item2` row (`+0x08`) of the `AccountItem.tbl` row named by `GameFormula.tbl` row `0x932` `dataint0` (`0x140003db8`), `ePremiumKeyStatus`, `fSecondsUntilNextKey` `[code]`.
- When the timer fires (`FUN_140006890`) `login_days` and `unknown_04` go up by one, `DailyLoginUpdate` fires again and the timer rearms for 86 400 000 ms (one day) `[code]`.
- `AccountItemLib.GetDailyLoginRewardsAvailable` (`FUN_1404e65a0`) walks `DailyLoginReward.tbl` in row order (`FUN_1403e0840(claimed_days + 1, login_days)`, stopping at the first row past `login_days`) and lists each row from `claimed_days + 1` whose `dailyLoginRewardTypeEnum` is 0 and whose `rewardObjectValue` is an `AccountItem.tbl` row, as `{ nLoginDay, eDailyLoginRewardType, eDailyLoginRewardTier, bRewarded, tReward }` (`FUN_1404e62f0`; `tReward` from `FUN_1404e34b0`) `[code]`.

- `AccountItemLib.GetDailyLoginRewards(nFrom = 1, nTo = -1)` (defaults at `0x1404e683d` / `0x1404e6851`; `nTo` passed unsigned, so by default every row) (`FUN_1404e67e0`) gives the same rows for `FUN_1403e0840(nFrom, nTo)` `[code]`.

## Evidence

- Reader `FUN_140080810`: five 32-bit reads at `+0x00..+0x10`, an f32 at `+0x14`, 3 bits at `+0x18` `[code]`.
- Handler `FUN_140005540` copies words 0..3 to `mgr + 0x180..0x18c`, arms the timer with word 4, passes the f32 to `FUN_1401e82f0(mgr + 0x1d8)` and stores the 3-bit value at `mgr + 0x1e0` `[code]`.
