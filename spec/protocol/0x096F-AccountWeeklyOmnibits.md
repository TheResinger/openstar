---
opcode: 0x096F
name: AccountWeeklyOmnibits
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: FUN_140003fb0
  handler: FUN_140003fb0 (case 0x140004325)
  uses: FUN_1407087c0, FUN_140006ac0, FUN_140426b20, FUN_140195960
status: verified
date: 2026-12-26
---

# 0x096F AccountWeeklyOmnibits (S2C)

How many OmniBits the account has earned this week, for the "left to earn" line of the currency picker.

**Where in the flow:** once in each entry to a world `[capture]`. See [_STORE.md](_STORE.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `earned` | OmniBits earned this week (`+0x00` -> `mgr + 0x168`) `[code]` |

## Behaviour

- `FUN_140003fb0` (`0x140004325`) stores the number at `mgr + 0x168` (`mgr` = `*(DAT_140c635f0 + 0x15d0)`) and, in a world, asks for
  the in-game UI's throttled `AccountCurrencyChanged` (timer `ui + 0x10a8`, 200 ms, callback `FUN_140426b20`), whether or not
  the number changed. The store's environment is not told, unlike by [0x0967](0x0967-AccountCurrencyUpdate.md). `[code]`
- `GameLib.GetOmnibitsBonusInfo` (`FUN_1407087c0`) gives it as `nWeeklyBonusEarned`, next to `nWeeklyBonusMax`
  (`FUN_140006ac0`: `GameFormula` 0x4e3 times reward property 33). `[code]`
- The stock XPBar shows the maximum less this number, 0 at least, in the OmniBits entry's tooltip
  (`CRB_OmniBits_EarningsWeekly`, `XPBar.lua:344`). `[lua]`

## Confidence and open questions

- Verified against the real-client capture of 2026-12-25: five messages, one a world entry, each used up to its last byte, with
  199733, 199733, 199736, 199739 and 199739. The number rose by the OmniBits looted in between.
- The meaning is read from what the native and the addon make of it; the client itself only stores it.
