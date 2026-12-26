---
opcode: 0x07F4
name: SpellGo
direction: S2C
client_functions:
  read: FUN_1400953f0 (nested FUN_140094aa0, FUN_140094970, FUN_140094a00, FUN_140095340)
  handler: FUN_14053e5a0 (world dispatcher case 0x1403ee1c9: cast = FUN_140561c30(mgr, casting_id))
  uses: FUN_14053d680, FUN_14053d890, FUN_140546c40, FUN_140546e60, FUN_140717990, FUN_140718120, FUN_14046b1e0, FUN_1405450f0, FUN_140541130, FUN_140543630, FUN_140546060, FUN_1405458e0, FUN_140578460
status: derived
date: 2026-11-22
---

# 0x07F4 SpellGo (S2C)

The spell takes effect: lists every unit hit, per-unit applied effects (and `DamageDescription` payloads), placement records, and `Spell4ClientMissile` launch entries. Plays cast/impact visuals, creates buff entries, starts predicted spell cooldowns for the local player when `unknown_4 == 0`, and clears the caster's cast bar `[code]`.

**Where in the flow:** in world: a running cast executes (once for a single-shot spell, or once per pulse/phase for channelled and multi-phase spells) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`, from [0x07FF](0x07FF-SpellStart.md) / [0x07FD](0x07FD-SpellStartOwn.md)); unknown IDs are ignored `[code]` |
| 1 | 1 | bool | `unknown_4` | stored at `cast+0x144` (`+0x04`); when `0`, `FUN_14046b1e0` starts the spell's predicted cooldown on this execution; when `1`, cooldown start is suppressed (`[inferred]` more executions follow) `[code][unproven]` |
| 2 | struct | Vector3 | `position` | execution world position (`+0x08..+0x13` -> `cast+0x180`) `[code]` |
| 3 | 8 | u8 | `target_count` | number of `SpellTargetInfo` records (`+0x14`) `[code]` |
| 4 | target_count x struct | SpellTargetInfo[target_count] | `targets` | hit targets, stack counts, and applied effects (`+0x18`; see [SpellTargetInfo](_STRUCTS.md#spelltargetinfo)) `[code]` |
| 5 | 8 | u8 | `position_a_count` | number of `SpellPositionA` records (`+0x20`) `[code]` |
| 6 | position_a_count x struct | SpellPositionA[position_a_count] | `positions_a` | unit placement records (`+0x28` -> `cast+0x350`, consumed by `telegraphDamageFlags & 0x1000` in `FUN_140546e60`; see [SpellPositionA](_STRUCTS.md#spellpositiona)) `[code][table]` |
| 7 | 8 | u8 | `position_b_count` | number of `SpellPositionB` records (`+0x30`) `[code]` |
| 8 | position_b_count x struct | SpellPositionB[position_b_count] | `positions_b` | `(telegraph_damage_id, unit_id)`-keyed placement records (`+0x38` -> `cast+0x370`, consumed by `telegraphDamageFlags & 0x4000` in `FUN_140546e60`; see [SpellPositionB](_STRUCTS.md#spellpositionb)) `[code][table]` |
| 9 | 8 | u8 | `missile_count` | number of `SpellMissileInfo` records (`+0x40`) `[code]` |
| 10 | missile_count x struct | SpellMissileInfo[missile_count] | `missiles` | `Spell4ClientMissile.tbl` spawn records for the spell's type-0 rows (`+0x48`, consumed by `FUN_1405450f0` -> `FUN_1406008c0`; see [SpellMissileInfo](_STRUCTS.md#spellmissileinfo)) `[code][table]` |
| 11 | 8 | u8 | `phase` | `0`-based execution phase/pulse index (`+0x50` -> `cast+0x1b0`, stamping `cast+0x198 = clock` and matching `TelegraphDamage.phaseFlags & (1 << (phase + 1))` when `telegraphDamageFlags & 0x2000`; see [telegraphs.md](../rules/telegraphs.md)) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `cast+0x190` (execution counter) is incremented and `cast+0x150 = 3` (executing) `[code]`.
- **Cast bar ends:** the caster's `unit+0x1600` is cleared here (unless the spell's bar spans executions), so `unit:IsCasting()` turns `false` without a separate message `[code]`. The rule (`FUN_14053e5a0`, descriptor fields as in [0x07FF](0x07FF-SpellStart.md)): when `castBarType != 0`, `castTime != 0`, `castMethod` is not `1..3` or `7..8` and `parent_spell4_id == 0`, the caster's bar is cleared whatever cast it shows; otherwise it is cleared only when it shows this cast, the spell has no channel record and `castMethod` is not `2`, `7` or `8` `[code]`.
- **Cooldown, predicted by the client:** on the first execution (or the last pulse of cast method `1`) with `unknown_4 == 0`, `FUN_14046b1e0` adds for the caster a cooldown entry of type `1` (`Spell4.spellCoolDown`, scaled by `unit+0xa04` for flagged spells) and one of type `2` per `spellCoolDownId00..02` group (see [0x0804](0x0804-SpellCooldown.md)) `[code][table]`.
- **Per target (`FUN_14053d680`):** finds or creates the cast's target node for `unit_id` (`cast+0x48` list), sets its stack count, applies each effect (`FUN_140718120` dispatches by `Spell4Effects` effect type), and creates/updates the unit's buff entry when visible (see [_COMBAT.md](_COMBAT.md)) `[code]`.
- If the local player is hit by another unit's spell that is not a beneficial one while having no target, `FUN_14055b0e0` selects the attacker unless `DAT_140c45ed0` is set; a cast of the player's own may select the nearest unit it hit ([key-bindings.md](../rules/key-bindings.md) §6.10.1) `[code]`.
- **Damage numbers & multi-hits:** an effect with `SpellEffectInfo.body_type == 1` (`DamageDescription`) is applied via `FUN_1405d79f0` (damage) or `FUN_1405d8350` (heals/shields), firing `DamageOrHealingDone` (`FUN_140563930` -> `FUN_140429630`), hit reactions, `UnitGibbed` on high-damage killing crits, and multi-hit floaters/combat-log records from `DamageComponent` (`FUN_140563dc0`) `[code][lua]`.
  - **`DamageOrHealingDone` ("UUiiiibS", `FUN_140429630`):** caster, target, damage type, `adjusted_damage`, `shield_absorbed_amount`, `absorbed_amount`, `combat_result == 1` (critical), the spell's name (`spell + 0x198`). The record `FUN_1405d79f0` builds is `{ target, caster, effect type, ..., DamageDescription at +0x10, spell name at +0x50 }`. It is built only when the caster or the target is the local player (`world + 0x78`) or the unit it controls (`world + 0x6490`), the caster is in the player's list at `player + 0x2b8`, or `FUN_14047c1e0(player, target)` holds; `FUN_140563930` delays it by the effect's delay. `FUN_140563ad0` sends heal effects `10` / `118` to the listeners at `world + 0x6cc0` (damage type `4` / `5`; `118` on a target with `unit + 0x1604` set fires `SpellCastFailed` with result `0x146` instead) and the others to `world + 0x6cb8` via `FUN_1405a5bf0`, after scaling the three amounts by `raw_damage / raw_scaled_damage` for a target with flag `8` at `unit + 0x24` (option `DAT_140c4e050` off), and zeroing the amount for effect `138`. `FUN_140429630` fires nothing for `combat_result == 0` `[code]`.
- **Stage-`2`/`4` `Spell4Visual` attachment & persistent aura lifetime (`FUN_140541130` -> `FUN_140543630`):** queries the `Spell4VisualGroup` RB-tree (`DAT_140c65b70+0x650`, indexed in `FUN_140562560`) across `target_bucket` `0` (`targetTypeFlags & 0x01`, caster), `1` (`& 0x02`, primary target), `2` (`& 0x04`, secondary/hit target), `3` (`& 0x08`, `SpellPositionA`/world), and `4` (`& 0x10`, `TelegraphDamage`):
  - **Bucket `1` (`targetTypeFlags & 0x02`, e.g. *Static Barrier* `26613` -> `SV 15554` -> `VE 18529` `Shield_MysticBarrier_BLU.m3`):** if `Spell4TargetMechanics.targetType` is in `{0, 2, 7}` (`(0x85 >> targetType) & 1`, e.g. Static Wisp *Jolt - Proxy* `39916..39934` `targetType == 2` PBAE), attaches directly to `caster_unit_id`. Otherwise (e.g. `targetType == 1` `SingleTarget`), `FUN_140541130` scans `0x07F4.targets[]` for `targets[i].unit_id == cast->target_unit_id` ([0x07FF](0x07FF-SpellStart.md) `target_unit_id` at `cast+0x158`) and attaches **only** when both match — [0x0818](0x0818-SpellTargetAdded.md) never queries Bucket `1` `[code][table]`.
  - **Bucket `2` (`targetTypeFlags & 0x04`):** attaches to each `targets[i]` with `(targets[i].flags & 0x04) != 0` `[code]`.
  - **Persistent aura visuals (`VisualEffect.flags & 0x04` or `duration == -1`):** linked into `cast+0x218` / `cast+0x220` (`FUN_14054e9f0`, `FUN_140543630`). Sending [0x07FE](0x07FE-SpellFinish.md) (`FUN_14053e1b0`) or a second `0x07F4` on the same `casting_id` when `spellDuration == 0 && castMethod == 0` immediately destroys `cast+0x218`; keep the cast open until the aura ends ([0x0811](0x0811-SpellTargetsRemoved.md) + [0x07FE](0x07FE-SpellFinish.md)). If `unit+0x16e8` (`IModel*`) is still loading asynchronously after [0x0262](0x0262-RegisterWorldUnit.md), `FUN_140578460` queues the `VisualEffect` on `unit+0x5b8` and `FUN_140467f50 -> FUN_140579600` attaches it on model load (see [spell-visuals-and-beams.md](../rules/spell-visuals-and-beams.md)) `[code][table]`.
- **Client missiles & `castStage == 0` beams (`FUN_1405450f0` and `FUN_140546060`):** `FUN_1405450f0` spawns `SpellMissileInfo`-driven projectiles from `missiles[]`, while `FUN_140541130 -> FUN_140546060(cast, 0) -> FUN_1405458e0` launches `Spell4ClientMissile.tbl` rows with `castStage == 0` (`modelEventIdDelayedBy == 0`) using `cast->caster_unit_id`, `cast->target_unit_id` (`targetFlags & 0x02`), and `cast+0x48` targets (`targetFlags & 0x04`) `[code][table]`.
- The hot-bar slot matching the base spell ID restarts its press animation timers (`FUN_1405caa90`) `[code]`.

## Evidence

- Registry entry: opcode 2036 (`struct_size = 88`, `read = FUN_1400953f0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400953f0`, `FUN_140094aa0`, `FUN_140094890`, `FUN_1400946c0`, `FUN_1400945e0`, `FUN_140094970`, `FUN_140094a00`, `FUN_140095340`, `FUN_14053e5a0`, `FUN_1405450f0`, `FUN_140567380`, `FUN_140563dc0`, `FUN_14060cbd0`, `FUN_14060df10`) matched the top-level 12-field wire layout and `DamageDescription` field-for-field, newly resolved all 7 fields of `SpellMissileInfo` (`Spell4ClientMissile.tbl`) and all 8 fields of `DamageComponent` (`multi_hit_result` at `+0x1c`), and on 2026-11-21 (`FUN_140546e60`, `FUN_140546c40`, `FUN_140549e10`) resolved the telegraph-anchoring consumers of `SpellPositionA`, `SpellPositionB`, and `phase` (`1 << (phase + 1)`). Kept `status: derived` because `unknown_4`, `SpellTargetInfo.unknown_4`, `SpellEffectFlag.unknown_0`, and trailing `SpellPositionA.unknown_18` / `SpellPositionB.unknown_1c` remain `[unproven]`.
