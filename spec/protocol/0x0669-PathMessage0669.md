---
opcode: 0x0669
name: PathMessage0669
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403eed76
  handler: FUN_1406120b0
status: derived
date: 2026-11-18
---

# 0x0669 PathMessage0669 (S2C)

Updates the Scientist ScanBot deployed/despawned state and summon cooldown (`ScanBotState`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `deployed` | ScanBot deployment state stored at `mgr+0xc0` (`+0x00`: `0` = despawned, nonzero = deployed) |
| 1 | 32 | u32 | `cooldown_ms` | Summon cooldown duration in milliseconds (`+0x04`) |

`FUN_1406120b0` (`0x1403eed76`) runs only when the local player's active path is Scientist (`2`). It stores `deployed` at `mgr+0xc0` (checked by [0x015F](0x015F-PathMessage015F.md) and [0x0180](0x0180-PathMessage0180.md)) and, when `cooldown_ms != 0`, stores `now + cooldown_ms` at `mgr+0xc4`. When `deployed != 0` it fires `PlayerPathScientistScanBotDeployed`; when `deployed == 0` it fires `PlayerPathScientistScanBotDespawned` followed by `PlayerPathScientistScanBotCooldown(cooldown_ms * 0.001)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c882`, `FUN_14007a040`, `FUN_1406120b0`) matched the existing specification field-for-field. Kept `status: derived` because `FUN_1406120b0` tests `deployed != 0` without resolving a world unit ID, leaving whether retail sends `1` or a ScanBot unit ID unproven.
