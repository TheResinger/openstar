---
opcode: 0x015A
name: ResurrectRequest
direction: C2S
client_functions:
  size: FUN_1400885b0
  write: FUN_1400885c0
  sender: FUN_140659070, FUN_140520f80
status: verified
date: 2026-11-18
---

# 0x015A ResurrectRequest (C2S)

Sent through world selector `3` (`FUN_1403f4900`) when Lua calls `Unit:Resurrect(eRezType, nData)` (`FUN_140659070`) or completes a service-token resurrection (`FUN_140520f80`), answering S2C [0x01B3](0x01B3-PlayerControlState.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Player unit ID (`+0x00`, `unit + 0x08`) |
| 1 | 7 | bits | `resurrection_type` | `GameLib.RezType` bit value (`+0x04`): `0x01` `WakeHere`, `0x02` `Holocrypt`, `0x04` `SpellCasterLocation`, `0x20` `ExitInstance`, `0x40` `WakeHereServiceToken` |
| 2 | 32 | u32 | `option_value` | Secondary `nData` argument (`+0x08`; `0` for `WakeHere`, `Holocrypt`, `SpellCasterLocation`, `ExitInstance`, and `WakeHereServiceToken`) |

`FUN_140659070` reads `resurrection_type` and `option_value` from Lua argument slots 2 and 3 (`0x140659101` and `0x140659112`) and skips `0x40`; `FUN_140520f80` sends `0x015A` with `resurrection_type = 0x40` and `option_value = 0`, then fires `WakeHereServiceTokenCompleted`.

| Type | Lua `GameLib.RezType` |
|---|---|
| 0x01 | WakeHere |
| 0x02 | Holocrypt |
| 0x04 | SpellCasterLocation |
| 0x20 | ExitInstance |
| 0x40 | WakeHereServiceToken |

The enum registration at `0x1407096fd–0x14070993f` pushes the **double payloads**, not the string lengths immediately before each registration call (`death.lua` passes `(eRezType, 0)`). `ExitInstance` is the death UI action; leaving a pending-removal instance while alive uses [0x057C](0x057C-LeavePendingRemovalInstance.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400702b9`, `FUN_1400885b0`, `FUN_1400885c0`, `FUN_140659070`, `FUN_140520f80`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
