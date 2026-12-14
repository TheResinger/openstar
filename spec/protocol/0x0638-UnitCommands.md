---
opcode: 0x0638
name: UnitCommands
direction: S2C
client_functions:
  read: FUN_1400b03a0 (nested FUN_1400af930)
  write: FUN_1400b0140 (registered; no client sender found)
  handler: FUN_14057a830 (world dispatcher case 0x1403ec7ea)
  uses: FUN_1405b4ab0 (apply command), FUN_14079ab90 (clock estimator), FUN_1405b3cf0 (reset channels)
status: derived
date: 2026-11-20
---

# 0x0638 UnitCommands (S2C)

Movement commands for one world unit. Each element is one [EntityCommand](_STRUCTS.md#entitycommand) (5-bit `type` `0..29` + per-type body) `[code]`.

**Where in the flow:** in world: updates movement tracks of remote units (and the local player's unit while server-driven) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`; unknown ID logs an error and drops the message) `[code]` |
| 1 | 32 | u32 | `time` | server clock in ms (`+0x04`), fed with the client clock to `FUN_14079ab90(unit + 0xD5C, ...)` `[code]` |
| 2 | 1 | bool | `reset_commands` | when `1` (`+0x08`), clears `unit`'s command channels (`FUN_1405b3cf0`) and zeros `unit + 0xD5C` before applying `[code]` |
| 3 | 1 | bool | `server_controlled` | stored at `unit + 0xD58` (`+0x0C`; tested by `0x0636` before sending `0x063A`) `[code]` |
| 4 | 5 | bits | `command_count` | number of `EntityCommand` entries (`+0x10`, `0..31`) `[code]` |
| 5 | command_count x struct | EntityCommand[command_count] | `commands` | applied in order via `FUN_1405b4ab0` (`*(+0x18)`, stride `0x48`, `FUN_1400af930`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Ignored when `*(int *)(unit + 0xD50) != 0` (locally controlled unit):** to move the player's controlled unit from the server (e.g. Fear, taxi, or server-scripted knockback), first send [0x0639 ControlRevoked](0x0639-ControlRevoked.md) and later restore with [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md); conversely, `Spell4Effects` `effectType 3` (`ForcedMove`, `FUN_1405d6c10`) and `effectType 142` (`VectorSlide`, `FUN_1405da630`) execute client-side **only** when `unit + 0xD50 != 0` and stream resulting commands via C2S [0x0637 ClientUnitCommands](0x0637-ClientUnitCommands.md) (`SetPosition` `type 2` for blinks/ballistic launches, `SetPositionKeys` `type 3` + `SetStateKeys` `type 25` via `FUN_14039fff0 -> FUN_1407bbf40` for ground/arc slides such as Warrior *Leap*), whereas NPCs and remote players always move via S2C `0x0638` (`SetPositionKeys` `type 3` relayed from `0x0637`, `CommandPositionPath` `type 4` for constant-speed waypoint paths, `CommandPosition5`/`6` `types 5/6` for static `Spline2.tbl` or dynamic [0x081A](0x081A-SplineCreate.md)/[0x081B](0x081B-SplineCloneOffset.md) splines, or `CommandPosition7` `type 7` for closed-form parabolic ballistic leaps/knockbacks). See [forced-movement.md](../rules/forced-movement.md) `[code][table]`.
- `SetTime` (`type == 0`) maps server timestamps onto the client clock via `unit + 0xD5C`; after applying `commands`, `FUN_14057a830` re-evaluates platform, position/rotation, and attached units at the current clock `[code]`.
- **Walk / Run / Idle animation gating (`unit + 0x1070` & `unit + 0x1030`):** `FUN_1405b5070` runs the `unit + 0x1320` gear search (`FUN_1405b4780` per-gear speeds: `3.0 m/s` -> `gear 3` Walk, `8.0 m/s` -> `gear 4` Run on both standard `(3.0, 10.0)` creatures and `(3.0, 8.0)` players) **only when `(unit + 0x1070 & 0x02) != 0` and horizontal `move` (`unit + 0x1030`) is non-zero**; otherwise `gear` stays `2` (`Idle`) and the unit idle-slides. For server-driven creatures/NPCs, keep `SetVelocityDefaults` (`type 10`), `SetMoveDefaults` (`type 13`), and `SetStateDefault` (`type 26`, `flag = 0` or `1`) active on channels `2, 3, 6` (seeded in [0x0262](0x0262-RegisterWorldUnit.md) `entries_98` or sent in `0x0638`) and send `SetPositionPath` (`type 4`, `speed_half = 0x4200` for `3.0 m/s` walk or `0x4800` for `8.0 m/s` run) + `SetRotationDefaults` (`type 21`) / `SetRotationUnit` (`type 18`); reaching the final waypoint zeroes `unit + 0xfa0 -> +0x1030`, causing `SetStateDefault` (`FUN_1407831b0`) to clear bit `0x02` and return to Idle automatically. Note that `reset_commands = 1` (`FUN_1405b3cf0`) replaces `*Defaults` tracks with static `SetVelocity` / `SetMove` / `SetState` snapshots of current channel values, so re-emit `10, 13, 26` whenever sending `reset_commands = 1`. See [locomotion.md](../rules/locomotion.md) `[code][table]`.
- **Same-world player teleport out of water / off platforms (`0x0639 -> 0x0638 -> 0x0636`):** `FUN_1405b3cf0` (`reset_commands = 1`) snapshots the unit's *existing* `unit + 0x1070` (`SetState` `24`, keeping `0x280 = InWater | Pitch3DMode`) and `unit + 0x1088` (`SetMode` `27`, keeping `1 = Swim` at `0x1405b3ddf`) onto Channels `6` and `7` and **never emits `SetPlatform` (`type 1`, Channel `0`)**. Therefore, to teleport a player onto dry land within the same `CWorld`, send [0x0639](0x0639-ControlRevoked.md), then `0x0638` (`reset_commands = 1`, `server_controlled = 1`) containing explicit `SetTime(time)` (`0`), `SetPlatform(0)` (`1`), `SetPosition(dest, blend = 0)` (`2`), `SetVelocity({0,0,0}, 0)` (`8`), `SetMove({0,0,0}, 0)` (`11`), `SetRotation({yaw,0,0}, 0)` (`14`), `SetState(0x00000101)` (`24`), and `SetMode(0)` (`27`), followed by [0x0636](0x0636-SetControlledUnit.md) (`reset_commands = 0`) and [0x0935](0x0935-UnitStatFloat.md) (`stat = 19`, `value = 100.0f` to clear the Breath bar). Never use `0x0638` alone for cross-world teleports — only [0x00AD](0x00AD-WorldEntryPrepare.md) replaces `CScene` (`world + 0x7248`); see [map-transfers.md](../rules/map-transfers.md) `[code][lua]`.

## Evidence

- Registry entry: opcode 1592 (`struct_size = 32`, `size = FUN_1400b00a0`, `write = FUN_1400b0140`, `read = FUN_1400b03a0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400b03a0`, `FUN_1400af930`, `FUN_1403ec6a0` at `0x1403ec7ea`, `FUN_14057a830`, `FUN_1405b4ab0`) matched all 6 wire fields (`32 + 32 + 1 + 1 + 5 + EntityCommand[command_count]`) and `unit + 0xD50` gating field-for-field. Kept `status: derived` because several nested `EntityCommand` body variants in `protocol/_STRUCTS.md` retain `unknown_*` fields `[unproven]`.
