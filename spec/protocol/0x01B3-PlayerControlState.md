---
opcode: 0x01B3
name: PlayerControlState
direction: S2C
client_functions:
  read: FUN_14008def0
  dispatcher: 0x1403ee10a
  handler: FUN_1403c1080
  uses: FUN_1403d90d0, FUN_1403968b0, FUN_1403c9740, FUN_1403c9800, FUN_1403c98c0, FUN_140425850, FUN_14050e830
status: derived
date: 2026-11-18
---

# 0x01B3 PlayerControlState (S2C)

Updates the local player's **death and resurrection dialog state** (`ShowResurrectDialog` via `FUN_1403c1080 -> FUN_140425850 -> FUN_14050e830`; filename kept as `0x01B3-PlayerControlState.md` for cross-link compatibility). Answered by C2S [0x015A ResurrectRequest](0x015A-ResurrectRequest.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `dead_camera_unit_id` | Corpse / camera unit ID (`+0x00`): when `is_dead != 0`, looked up (`FUN_1403d90d0`) and bound to `world + 0x6490` (`FUN_1403968b0`); when `is_dead == 0`, `world + 0x6490` is restored to `world + 0x78` |
| 1 | 32 | u32 | `rez_cost` | Wake-here resurrection cost in copper (`+0x04` -> `world + 0x1b70`, `Money` currency `1`, Lua `monRezCost`) |
| 2 | 32 | u32 | `death_penalty_ms` | Death penalty timer in milliseconds (`+0x08` -> `world + 0x1b48`/`+0x1b50` via `FUN_1403c9740`, Lua `fDeathPenalty` in seconds) |
| 3 | 1 | bool | `is_dead` | `1` while dead (`+0x0c` -> `world + 0x1b68`, Lua `bIsDead`), `0` when resurrected/alive |
| 4 | 8 | u8 | `rez_options_mask` | Enabled `GameLib.RezType` bitmask (`+0x10` -> `world + 0x1b6c`): `0x01` `bWakeHere`, `0x02` `bHolocrypt`, `0x04` `bAcceptCasterRez`, `0x20` `bExitInstance`, `0x40` `bWakeHereServiceToken` (bits `0x08`, `0x10`, `0x80` unread by `FUN_14050e830`) |
| 5 | 1 | bool | `has_caster_rez_request` | `1` when a player/spell resurrection offer is pending (`+0x14` -> `world + 0x1b88`, Lua `bHasCasterRezRequest`) |
| 6 | 32 | u32 | `wake_here_cooldown_ms` | Wake-here cooldown in milliseconds (`+0x18` -> `world + 0x1b58`/`+0x1b60` via `FUN_1403c9800`, Lua `fWakeHereCooldown` in seconds) |
| 7 | 32 | u32 | `force_rez_timer_ms` | Automatic force-resurrect countdown in milliseconds (`+0x1c` -> `world + 0x1b78` via `FUN_1403c98c0`, Lua `fForceRezTimer` in seconds) |

## Behaviour

- Dead and alive alike, `FUN_1403c1080` ends by calling `FUN_140425850` (`0x1403c1310`), which fires `ShowResurrectDialog(tDeathState)` (`"T"`); with `bIsDead` false, `death.lua` closes its window. The one exit before it is the assert on dying with no player unit `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072129`, `FUN_14008def0`, `FUN_1403c1080`, `FUN_140425850`, `FUN_14050e830`) confirmed all 8 wire bit widths (`32, 32, 32, 1, 8, 1, 32, 32`) and corrected the message's identification and field meanings in place from generic `PlayerControlState` (`unknown_4`, `delay_8_ms`, `control_flag`, `unknown_10`, `unknown_14`, `delay_18_ms`, `delay_1c_ms`) to the player death/resurrect state driving `ShowResurrectDialog` (`death.lua`). Left `status: derived` because bits `0x08`, `0x10`, and `0x80` of `rez_options_mask` are unread in the client binary.
