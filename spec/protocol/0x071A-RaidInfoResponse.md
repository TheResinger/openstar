---
opcode: 0x071A
name: RaidInfoResponse
direction: S2C
client_functions:
  read: FUN_14008c010
  handler: FUN_1406042b0 (world dispatcher case 0x1403eee79)
  uses: FUN_14008bf80 (RaidLockoutEntry)
status: derived
date: 2026-11-18
---

# 0x071A RaidInfoResponse (S2C)

Delivers the local player's active raid instance lockouts (`RaidLockoutEntry[]`) and fires `RaidInfoResponse(arRaidInfo)`.

**Where in the flow:** in world (Level 50 Raids, `GroupDisplay.lua` L587): server response to [0x0719 RaidInfoRequest](0x0719-RaidInfoRequest.md) (`/raidinfo`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of active raid lockouts (`+0x00`) |
| 1 | count x struct | RaidLockoutEntry[count] | `lockouts` | active raid lockout entries (`*(+0x08)`, unpacked into `arRaidInfo` for `RaidInfoResponse`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `count x RaidLockoutEntry` via `FUN_14008c010` / `FUN_14008bf80`), `World.tbl` name lookup, `FILETIME` formatting (`strDateExpireUTC`), and Lua keys (`strSavedInstanceId`, `nWorldId`, `strWorldName`, `strDateExpireUTC`, `fDaysFromNow`, `nPrimeLevel`) in `FUN_1406042b0` are `[code][table][lua]`-proven.
