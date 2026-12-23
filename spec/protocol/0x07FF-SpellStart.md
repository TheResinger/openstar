---
opcode: 0x07FF
name: SpellStart
direction: S2C
client_functions:
  read: FUN_140095110 (nested FUN_140094970, FUN_140094a00)
  handler: FUN_1405a51a0 (world dispatcher case 0x1403ee1b7)
  uses: FUN_140561780, FUN_14053d1f0, FUN_14053d890, FUN_14053dd00, FUN_140540c10, FUN_140546060, FUN_1405458e0, FUN_140546e60, FUN_140549e10, FUN_14046afc0
status: derived
date: 2026-11-22
---

# 0x07FF SpellStart (S2C)

Creates (or restarts) an active cast object for `casting_id` in `DAT_140c65b70+0x7a0` and starts its cast bar, animations, telegraph visuals, and (when cast by the local player) predicted global cooldown `[code]`.

**Where in the flow:** in world: a remote unit starts a spell, or the server initiates a cast without a client `client_cast_id` request (replies to local requests use [0x07FD](0x07FD-SpellStartOwn.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | server cast ID (`+0x00` -> `cast+0x5c`, map key in `DAT_140c65b70+0x7a0`) `[code]` |
| 1 | 18 | bits | `spell4_id` | `Spell4.tbl` row ID being cast (`+0x04` -> `cast+0x130`) `[code][table]` |
| 2 | 18 | bits | `root_spell4_id` | `cast+0x6c` (`+0x08`); when non-zero, global-cooldown and cooldown bookkeeping use this `Spell4.tbl` ID instead of `spell4_id` (`FUN_14046afc0`, cast methods `2` and `7`) `[code][inferred]` |
| 3 | 18 | bits | `parent_spell4_id` | `cast+0x70` (`+0x0c`); when non-zero, threshold/phase and finish paths look up this `Spell4.tbl` ID instead of `spell4_id` (`FUN_14053e1b0`, `FUN_14053e5a0`) `[code][inferred]` |
| 4 | 32 | u32 | `caster_unit_id` | casting unit ID (`+0x10` -> `cast+0x154`, linked into `unit+0x15c0`) `[code]` |
| 5 | 16 | u16 | `unknown_14` | copied into cast params `+0x20` (`cast+0x88`, `+0x14`); unread by client `[code][unproven]` |
| 6 | 32 | u32 | `target_unit_id` | primary target unit ID (`+0x18` -> `cast+0x158`, `0` = none) `[code]` |
| 7 | struct | Vector3 | `position` | cast-start world position (`+0x1c..+0x27` -> `cast+0x160`); anchors world-locked (`TelegraphDamage.targetTypeFlags & 0x08`) telegraphs across the entire cast (`FUN_140546e60` -> `FUN_140549e10`; see [telegraphs.md](../rules/telegraphs.md)) `[code][table]` |
| 8 | 32 | f32 | `yaw` | cast-start world yaw in radians (`+0x28` -> `cast+0x170`, `atan2(-f_x, -f_z)` where `0` = `-Z`); anchors world-locked (`TelegraphDamage.targetTypeFlags & 0x08`) telegraphs in `FUN_140546e60` -> `FUN_140549e10` `[code][table]` |
| 9 | 8 | u8 | `position_a_count` | number of `SpellPositionA` records (`+0x2c`) `[code]` |
| 10 | position_a_count x struct | SpellPositionA[position_a_count] | `positions_a` | unit placement records (`+0x30` -> `cast+0x350`, consumed by `telegraphDamageFlags & 0x1000` in `FUN_140546e60`; see [SpellPositionA](_STRUCTS.md#spellpositiona)) `[code][table]` |
| 11 | 8 | u8 | `position_b_count` | number of `SpellPositionB` records (`+0x38`) `[code]` |
| 12 | position_b_count x struct | SpellPositionB[position_b_count] | `positions_b` | `(telegraph_damage_id, unit_id)`-keyed placement records (`+0x40` -> `cast+0x370`, consumed by `telegraphDamageFlags & 0x4000` in `FUN_140546e60`; see [SpellPositionB](_STRUCTS.md#spellpositionb)) `[code][table]` |
| 13 | 1 | bool | `unknown_48` | cast params `+0x58` (`cast+0xc0`, `+0x48`); read by miss-floater helper `FUN_140542a30` `[code][unproven]` |
| 14 | 1 | bool | `use_target_cast_info` | cast params `+0x54` (`cast+0xbc`, `+0x4c`): when `1` and the target unit exposes spell data (`unit+0x18`), `FUN_14053d1f0` / `FUN_14054e340` takes cast time and cast-bar name from the target `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the 32-bit float primitive; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- Restarting an existing `casting_id` runs `FUN_14053fbf0` + `FUN_14053d850` in place `[code]`.
- **Cast bar:** `FUN_14053dd00` sets `caster+0x1600 = casting_id` (`FUN_1404697a0`) when the spell has a cast time (`FUN_1407a1820`) or `use_target_cast_info` supplies a non-zero cast time (`unit:IsCasting()`, `GetCastName`, `GetCastDuration`, `GetCastElapsed`) `[code][lua]`.
  - `FUN_1407a1820(spell_info, cast+0x68)` reads the spell descriptor `FUN_140568540` builds: `+0x18` = `Spell4Base.castMethod`, `+0x1c` = `Spell4.castTime`, `+0x2c` = `Spell4Base.castBarType`, `+0x184` = `Spell4.thresholdTime`. By `castMethod`: `0` / `10` show the bar when `castTime != 0 && castBarType != 0`; `1` when `cast+0x68 == cast+0x6c` (`[inferred]`: `spell4_id == root_spell4_id`) or the spell has a channel record (spell info `+0x50`) and `castBarType != 0`; `2` always; `3` / `9` never; `7` when `thresholdTime != 0`, else `castTime != 0`; `8` when `castTime != 0 || castBarType != 0`; any other when `castTime != 0` `[code][table]`.
  - The cast's duration (`cast+0x50`, `GetCastDuration`) is `Spell4.castTime`, or the channel record's maximum time (`Spell4.channelMaxTime`) when the spell has one, or for `castMethod 8` with `castTime == 0` the sum of its stage durations (spell info `+0x58`) (`FUN_14053d1f0`). `GetCastElapsed` is the client clock (`DAT_140c636a8`) minus `cast+0x194` (the clock at creation), and `GetCastTotalPercent` (`FUN_14053da10`) is `elapsed / duration * 100`, `100` for a zero duration `[code][lua]`.
- **Stage-`1` visuals & `castStage == 1` beams/missiles (`FUN_140540c10`):** `FUN_14053dd00` invokes `FUN_140540c10(cast)`, spawning `Spell4Visual` rows with `stageType == 1` (`Cast`) and calling `FUN_140546060(cast, 1)` -> `FUN_1405458e0` to immediately launch any `Spell4ClientMissile.tbl` row (`spell4ClientMissileId00..05`) with **`castStage == 1`**. When `Spell4ClientMissile.targetFlags & 0x02` is set (e.g. Stormtalon's Lair *Conduction* `39988` -> `SCM 5062` `Shock_ElectroStaticCharge_BLU.m3`), the beam's target endpoint resolves directly from **`target_unit_id` (`cast+0x158`)**; if `target_unit_id == 0`, no unit-to-unit beam is created (see [spell-visuals-and-beams.md](../rules/spell-visuals-and-beams.md)) `[code][table]`.
- **Primary-target visual invariant (`target_unit_id` at `cast+0x158`):** `cast+0x158` is set here (or from [0x0262](0x0262-RegisterWorldUnit.md) `entries_c8`) and is **never** overwritten by [0x07F4](0x07F4-SpellGo.md). For spells whose `Spell4TargetMechanics.targetType` is not in `{0, 2, 7}` (`0x85` mask) — notably `targetType == 1` (`SingleTarget`, e.g. Thundercall Channeler *Static Barrier* `26613`, `Spell4TargetMechanics 4`) — `FUN_140541130` on `0x07F4` only attaches `Spell4Visual.targetTypeFlags & 0x02` (`target_bucket = 1`, primary target) visuals if `0x07F4.targets[]` includes `unit_id == cast+0x158`. On self-cast single-target buffs (`26613`), **both `caster_unit_id` and `target_unit_id` must be the unit's own `unit_id`** `[code][table]`.
- **Predicted global cooldown:** when `caster_unit_id` is the unit the player controls (`world+0x6490`), `FUN_14046afc0` adds a type-`0` `SpellCoolDown.tbl` entry (`FUN_14046a3d0`) and the spell's type-1 and type-2 entries are removed (`FUN_1407a0390`), see [global-cooldown.md](../rules/global-cooldown.md) `[code][table]`.
- Sets `cast+0x150 = 2` (casting) `[code]`.

## Evidence

- Registry entry: opcode 2047 (`struct_size = 80`, `read = FUN_140095110`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095110`, `FUN_1405a51a0`, `FUN_140561780`, `FUN_14053d1f0`, `FUN_14053d890`, `FUN_14053dd00`, `FUN_14046afc0`) matched all 15 wire fields and cast initialization behaviour field-for-field. On 2026-11-21 (`FUN_140546e60`, `FUN_140549e10`), resolved `yaw` (`cast+0x170`) and the telegraph-anchoring consumers of `position`, `SpellPositionA`, and `SpellPositionB` (see [telegraphs.md](../rules/telegraphs.md)); kept `status: derived` because `unknown_14`, `unknown_48`, and trailing `SpellPositionA.unknown_18` / `SpellPositionB.unknown_1c` remain `[unproven]`.
