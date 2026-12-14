---
opcode: 0x0180
name: PathMessage0180
direction: C2S
client_functions:
  size: FUN_14007ae90
  write: FUN_14007aea0
  sender: FUN_140571200, FUN_1405712a0
  uses: FUN_140571350, FUN_1406ef450
status: verified
date: 2026-11-18
---

# 0x0180 PathMessage0180 (C2S)

Summons the Scientist's ScanBot (`ScanBotSummon`), sent via world selector `3` (`FUN_1403f4900`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `profile_id` | `PathScientistScanBotProfile.tbl` ID (`+0x00`, option table `0x140c4d470`) |
| 1 | 1 | bool | `scan_on_deploy` | `1` from the primary Scientist path action (`FUN_140571200`), `0` from `ScientistToggleScanBot` (`FUN_1405712a0`) (`+0x04`) |

When no ScanBot is deployed (`mgr + 0xC0 == 0`), the primary Scientist path action sends `0x0180` with `scan_on_deploy = 1` at `0x14057128e`, and `ScientistToggleScanBot` sends it with `scan_on_deploy = 0` at `0x140571316` (requiring cooldown `mgr + 0xC4` expired and prerequisite `35491` met via `FUN_140571350`). With a deployed ScanBot, those paths instead send [0x015F](0x015F-PathMessage015F.md) (scan) and [0x00F0](0x00F0-PathMessage00F0.md) (dismiss).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c958`, `FUN_14007ae90`, `FUN_14007aea0`, `FUN_140571200`, `FUN_1405712a0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
