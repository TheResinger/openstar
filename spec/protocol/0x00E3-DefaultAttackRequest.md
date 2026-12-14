---
opcode: 0x00E3
name: DefaultAttackRequest
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_140397850 (`0x140397ca4`)
  callers: FUN_14077df60 (basic-attack input & Farmer `TradeskillNode` `0x53` handler `FUN_14039d8c0`), FUN_14039eaf0 (`case 7` deferred executor)
status: derived
date: 2026-11-20
---

# 0x00E3 DefaultAttackRequest (C2S)

Requests starting or triggering the player's class default basic attack (`Class.tbl` armed spell `+0x44` or unarmed spell `+0x4C` resolved by `FUN_140397740`) against the current target (`controlled + 0x108`) `[code][table]`. Also used when clicking a **Farmer** (`Tradeskill.tbl` ID `20`) harvesting crop (`Activation 0x53` `TradeskillNode`), because Farmer crops have `Creature2Difficulty = 2` (*Minion*) and are harvested by destroying them with a basic weapon swing rather than a `WeaponTool` (`ItemLocation(0, 6)`) `[code][table]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — when the player triggers basic attack (`FUN_14077df60`) or clicks a Farmer `TradeskillNode` (`FUN_14039d8c0` -> `FUN_14077df60` -> `FUN_140397850`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `continue_attack` | `1` when continuous/hold auto-attack is active (`DAT_140c45e90[mode] == input_state` or `*(int *)(world + 0x6364) != input_state`), or `0` for a single swing (`+0x00`, `FUN_14007e610`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Non-Farmer harvesting-node redirect (`FUN_14039d8c0` & `FUN_140397850`, `[code][table]`):**
  - Both `FUN_14039d8c0` (right-clicking a unit with activation `0x53` `TradeskillNode`) and `FUN_140397850` (`0x140397880..0x140397910`, basic-attacking a targeted node) inspect `target->creature2->tradeskillHarvestingInfoId` (`+0xA8` -> `FUN_140244b00`) and its `TradeskillTier` (`+0x04` -> `FUN_140246480`).
  - When `TradeskillTier.tradeSkillId != 20` (Mining `13`, Survivalist `15`, Relic Hunter `18`, Fishing `19`), the client checks `TradeskillHarvestingInfo.prerequisiteId` (`+0x08`) via `DAT_140c659a0`, looks up equipped `WeaponTool` `ItemLocation { location = 0, slot = 6 }`, and calls `FUN_1403998e0` -> sends [0x0943 ItemUseRequest](0x0943-ItemUseRequest.md) instead of `0x00E3`.
  - When `TradeskillTier.tradeSkillId == 20` (**Farmer**), `FUN_14039d8c0` calls `(*DAT_140c89d88->vtbl[+0x40])(DAT_140c89d88, 0)` (`FUN_14077df60`), which calls `FUN_140397850(world, 0, action)` and proceeds through the `0x00E3` basic-attack path.
- **Default-attack spell resolution (`FUN_140397740`, `[code][table]`):**
  - Requires `world + 0x1498 == 9` and resolves the player's `Class.tbl` row (`FUN_1401f31e0` on `player + 0xDC`).
  - Returns the class armed basic-attack `Spell4Base` spell (`class_row + 0x44`) when `ItemLocation { location = 0, slot = 16 }` (`WeaponPrimary`) is occupied and the player is not disarmed; otherwise falls back to the class unarmed `Spell4Base` spell (`class_row + 0x4C`).
- **Pre-checks, approach, stand-up & dismount (`FUN_140397850`, `[code]`):**
  - If the player is sitting/emoting (`controlled + 0x1CC != 0`), sends stand-up (`FUN_1403a2550`) and queues deferred executor `world + 0x6648 = 7`.
  - Validates target/range via `FUN_1403986f0`. On `0x69` (*Out of Range*), starts auto-approach mode `2` (`world + 0x70B4 = 2`, stop distance `max(1.0, spellMaxRange - 1.0)` at `world + 0x70EC`) when auto-approach is enabled (`DAT_140c4d2b0`).
  - If mounted (`FUN_14047bfd0 != 0`) and `FUN_1403986f0` fails with `0x43` / `0x45`, queues `world + 0x6648 = 7` and dismounts via `FUN_14039e400` ([0x01AF VehicleDisembarkRequest](0x01AF-VehicleDisembarkRequest.md)).
  - Plays the local attack visual (`FUN_14046afc0`), computes `continue_attack` at `0x140397c50..0x140397c95`, and sends `0x00E3` at `0x140397ca4`.

## Evidence

- Registry entry: `FUN_14006c290` at `0x1400707af..0x1400707e1` (`opcode = 0x00E3`, `struct_size = 4`, `size = FUN_14007e600`, `write = FUN_14007e610`, `read = NULL`) `[code]`.
