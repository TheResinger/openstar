---
opcode: 0x0636
name: SetControlledUnit
direction: S2C
client_functions:
  read: FUN_1400b09d0
  write: FUN_1400b07c0 (registered; no client sender found)
  handler: FUN_14057a630 (world dispatcher case 0x1403ec7c9)
  uses: FUN_14057a450 (take control), FUN_1405b3cf0 (reset command channels)
status: derived
date: 2026-11-20
---

# 0x0636 SetControlledUnit (S2C)

Names the unit the client drives. The client acknowledges with [0x0635 ControlAck](0x0635-ControlAck.md), takes control of `unit_id` (arming the movement timer and queuing the initial [0x0637](0x0637-ClientUnitCommands.md) batch), and ignores [0x0638 UnitCommands](0x0638-UnitCommands.md) for that unit while controlling it `[code]`.

**Where in the flow:** world entry (after [0x019B AssignLocalPlayer](0x019B-AssignLocalPlayer.md)) and in world (vehicles, possession): **without it the client never sends movement** `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `token` | control sequence token (`+0x00`), echoed back in C2S `0x0635` `[code]` |
| 1 | 1 | bool | `reset_commands` | when `1` (`+0x04`), clears the controlled unit's movement command channels at the current clock via `FUN_1405b3cf0` `[code]` |
| 2 | 32 | u32 | `unit_id` | world unit ID to control (`+0x08`; for the player itself, the unit ID from `0x0262` / `0x019B`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Ignored unless `world + 0x6490` is already non-null (set by `0x019B` to the local player): send `0x0636` **after `0x019B`** `[code]`.
- Clears the current target (`FUN_14055b0e0(world, 0)` -> sends `0x0185`) if `unit_id` was targeted `[code]`.
- If `unit_id` differs from `world + 0x6490`: switches immediately when `unit_id` is spawned, or parks `unit_id` at `world + 0x6480` so `0x0262` (`FUN_1403d9760` -> `FUN_14057a450`) takes control upon spawn `[code]`.
- If the unit had `unit + 0xD58 != 0` (server-controlled, e.g. after [0x0639 ControlRevoked](0x0639-ControlRevoked.md)) and is the local player, sends [0x063A ZoneChanged](0x063A-ZoneChanged.md) with `old_zone_id = new_zone_id = *(world + 0x7150)` `[code]`. *(Do not bracket self-executed `effectType 3` leaps with `0x0639 -> 0x0638 -> 0x0636` on the caster, and never re-send [0x025E CharacterInitialize](0x025E-CharacterInitialize.md) in response to `0x063A`; see [ui-lifecycle.md](../rules/ui-lifecycle.md#42-why-warrior-leap-0x0639---0x0638---0x0636-interacted-with-this-session-code))* `[code][lua]`.
- Sets `unit + 0xD54 = 1` and calls `FUN_14057a450` (`unit + 0xD50 = 1`, `unit + 0xD58 = 0`, clears outgoing command queue, arms `world + 0x7030` with the `0x00F1` interval, and queues `SetTime` + `SetPosition`) `[code]`.
- **`reset_commands = 1` (`FUN_1405b3cf0`) does NOT clear `Swim` mode, `InWater` state, or `Platform`:** `FUN_1405b3cf0` snapshots the unit's *existing* `unit + 0x1070` (`SetState` `24`) and `unit + 0x1088` (`SetMode` `27`) back onto Channels `6` and `7` and never emits `SetPlatform` (`type 1`), while `FUN_14057a450` only queues `SetTime` + `SetPosition`. When teleporting a player out of water or off a platform within the same world, reset Channels `0, 1, 2, 3, 4, 6, 7` explicitly in [0x0638 UnitCommands](0x0638-UnitCommands.md) before sending `0x0636(..., reset_commands = 0, player_id)` (and send [0x0935](0x0935-UnitStatFloat.md) `stat = 19, value = 100.0f` *after* `0x0636` once `unit + 0xD50 == 1`); see [map-transfers.md](../rules/map-transfers.md#52-same-world-teleport-out-of-water-or-off-a-platform-without-0x00ad-codelua) `[code][lua]`.

## Evidence

- Registry entry: opcode 1590 (`struct_size = 12`, `size = FUN_140082c00` `65 bits`, `read = FUN_1400b09d0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140082c00`, `FUN_1400b09d0`, `FUN_1403ec6a0` at `0x1403ec7c9`, `FUN_14057a630`, `FUN_14057a450`) matched all 3 wire fields (`32 + 1 + 32 = 65` bits) and all control-handoff invariants field-for-field. Set `status: derived` per standing rule after adding `FUN_1405b3cf0` swim/platform and `0x063A` leap/lifecycle notes in place.
