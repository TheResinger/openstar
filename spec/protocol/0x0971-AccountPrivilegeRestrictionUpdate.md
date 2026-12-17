---
opcode: 0x0971
name: AccountPrivilegeRestrictionUpdate
direction: S2C
client_functions:
  read: FUN_1400808d0
  dispatcher: FUN_140003fb0 (account item manager)
  handler: FUN_140007180 (event check FUN_140007220)
  uses: FUN_140708710 (GameLib.IsPrivilegeRestricted), FUN_1401e82f0
status: derived
date: 2026-12-16
---

# 0x0971 AccountPrivilegeRestrictionUpdate (S2C)

Restricts one of the account's privileges until a time: the handler stores the end time and fires
`AccountPrivilegeRestrictionUpdate` `[code]`.

**Where in the flow:** handled by the account item manager (`*(DAT_140c635f0 + 0x15d0)`), whose message switch
`FUN_140003fb0` calls `FUN_140007180` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `privilege` | the privilege (`+0x00`); only 0..3 are kept: the handler ignores 4 and above `[code]` |
| 1 | 32 | f32 | `days` | how long the restriction lasts, in days (`+0x04`, read with `FUN_14006c1c0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `f32` = 32 bits read with the 32-bit
primitive and used as an IEEE float.

## Behaviour

- For `privilege < 4`, `FUN_1401e82f0(mgr + 0x1e8 + privilege * 8, days)` stores the system FILETIME plus `days`
  (whole days times 864 000 000 000, the fraction times 8.64e11 as a float; as for 0x096E's key time) `[code]`.
- Then, in the world, it fires `AccountPrivilegeRestrictionUpdate` with the format `"ifb"`: the privilege, the
  seconds (`days * 86400.0` as a float) and whether the privilege is restricted now (`FUN_140007220`: the system
  FILETIME is before the stored time) `[code]`.
- `GameLib.IsPrivilegeRestricted(nPrivilege = 4)` (`FUN_140708710`) is the same check: true while the system
  FILETIME is before `mgr + 0x1e8 + nPrivilege * 8`, false for a privilege of 4 or more (and for no argument)
  `[code]`.

## Evidence

- Reader `FUN_1400808d0`: 3 bits at `+0x00` (`FUN_14006c090`), an f32 at `+0x04` (`FUN_14006c1c0`) `[code]`.
- `FUN_140003fb0` case `0x971` calls `FUN_140007180(mgr, msg)` `[code]`.
- The event format string `DAT_1409efb9c` is `"ifb"` `[code]`.
