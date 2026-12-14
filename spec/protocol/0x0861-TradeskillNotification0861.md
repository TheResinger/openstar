---
opcode: 0x0861
name: TradeskillNotification0861
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403ec999
  uses: FUN_140593ec0
status: verified
date: 2026-11-18
---

# 0x0861 TradeskillNotification0861 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `remaining_seconds` | Remaining tradeskill relearn cooldown in seconds; `0` clears (`+0x00`) `[code]` |

The handler at `0x1403ec999` sets the active flag at world `+0x1b34`
for a nonzero value and sets the expiration tick at `+0x1b38` to the
current tick plus `remaining_seconds * 1000` `[code]`. Zero clears the active
flag and records the current tick `[code]`. Both paths emit `ProfessionUpdated`
without arguments `[code]`. [0x0856](0x0856-TradeskillState.md) carries the same
cooldown in the full snapshot `[code]`.

`CraftingLib.GetRelearnCooldown` (`FUN_140593ec0`) exposes the remaining
time in days and returns zero when inactive `[code]`. TradeskillTrainer.lua
uses this value to disable profession swaps during the cooldown `[lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078f7e`, `FUN_14007ab50`, `0x1403ec999`, `FUN_140593ec0`) matched the fixed 32-bit layout and cooldown timer update field-for-field. Promoted `status` from `derived` to `verified`.
