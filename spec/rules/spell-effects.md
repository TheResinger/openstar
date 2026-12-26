---
title: Client Spell Effects, Crowd Control, Forced Movement, Shields/Absorbs, Stealth, Auras, and Combat Floaters (Phase 1)
status: derived
date: 2026-11-19
client_functions:
  - FUN_140200220
  - FUN_140398360
  - FUN_14039daf0
  - FUN_14039eff0
  - FUN_14039f600
  - FUN_14039fb30
  - FUN_14039fff0
  - FUN_1403a0670
  - FUN_1403a25c0
  - FUN_1403a6590
  - FUN_1403a8080
  - FUN_1403add00
  - FUN_1403c3190
  - FUN_1403c7ac0
  - FUN_1403d3a60
  - FUN_1403d90d0
  - FUN_1403d9a60
  - FUN_1403da0b0
  - FUN_1403da360
  - FUN_1403eb430
  - FUN_1403ec6a0
  - FUN_140429630
  - FUN_140453d90
  - FUN_140454380
  - FUN_140459330
  - FUN_14045d310
  - FUN_14045d440
  - FUN_14045d890
  - FUN_14045d9c0
  - FUN_14045e1d0
  - FUN_14045e5e0
  - FUN_14045e630
  - FUN_14045e680
  - FUN_14045e6d0
  - FUN_14045e720
  - FUN_14045e9e0
  - FUN_14045f080
  - FUN_140466510
  - FUN_14046acc0
  - FUN_14046b1e0
  - FUN_14046b920
  - FUN_14046cdc0
  - FUN_14047dcf0
  - FUN_1404d9f20
  - FUN_1404daeb0
  - FUN_14053d680
  - FUN_14053e5a0
  - FUN_14053f340
  - FUN_14053f3f0
  - FUN_140543460
  - FUN_1405450f0
  - FUN_140563930
  - FUN_140563ad0
  - FUN_140563dc0
  - FUN_14057a190
  - FUN_14057a830
  - FUN_1405a7380
  - FUN_1405b4ab0
  - FUN_1405d6c10
  - FUN_1405d77a0
  - FUN_1405d79f0
  - FUN_1405d8110
  - FUN_1405d8350
  - FUN_1405d86a0
  - FUN_1405d8730
  - FUN_1405d8bd0
  - FUN_1405d91f0
  - FUN_1405d9850
  - FUN_1405d9980
  - FUN_1405d9a20
  - FUN_1405d9be0
  - FUN_1405d9db0
  - FUN_1405d9f80
  - FUN_1405da180
  - FUN_1405da280
  - FUN_1405da3f0
  - FUN_1405da570
  - FUN_1405da630
  - FUN_1405da6b0
  - FUN_14064a580
  - FUN_14064a620
  - FUN_14064fb40
  - FUN_14064fbe0
  - FUN_14064fc80
  - FUN_14064fd10
  - FUN_1406538a0
  - FUN_140653fc0
  - FUN_140713ab0
  - FUN_140713c00
  - FUN_140714010
  - FUN_140715730
  - FUN_1407157f0
  - FUN_1407158d0
  - FUN_140717990
  - FUN_140718120
  - FUN_140781140
  - FUN_140781300
  - FUN_1407820a0
  - FUN_140782ea0
tables:
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4Effects.tbl
  - Spell4HitResults.tbl
  - Spell4ClientMissile.tbl
  - Spell4Modification.tbl
  - Spell4EffectModification.tbl
  - CCStates.tbl
  - CCStateAdditionalData.tbl
  - CCStateDiminishingReturns.tbl
  - FinishingMoveDeathVisual.tbl
  - FullScreenEffect.tbl
  - GameFormula.tbl
  - UnitProperty2.tbl
supporting_opcodes:
  - 0x00C3
  - 0x00C4
  - 0x00DE
  - 0x015C
  - 0x019F
  - 0x0247
  - 0x0355
  - 0x0635
  - 0x0636
  - 0x0637
  - 0x0638
  - 0x0639
  - 0x07F4
  - 0x07F5
  - 0x07F6
  - 0x07F7
  - 0x07F8
  - 0x07FB
  - 0x07FE
  - 0x0801
  - 0x0802
  - 0x0804
  - 0x080E
  - 0x080F
  - 0x0810
  - 0x0811
  - 0x0812
  - 0x0813
  - 0x0818
  - 0x0819
  - 0x087F
  - 0x0880
  - 0x0881
  - 0x0885
  - 0x08AC
  - 0x08F4
  - 0x08F5
  - 0x0914
  - 0x0919
  - 0x092F
  - 0x0935
  - 0x0937
  - 0x0938
  - 0x093A
  - 0x093D
  - 0x093F
  - 0x0940
---

# Client Spell Effects, Crowd Control, Forced Movement, Shields/Absorbs, Stealth, Auras, and Combat Floaters

This specification defines what `WildStar64.exe` (Build 16042) computes locally versus what it expects the server to report over the wire for every `Spell4Effects.tbl` `effectType` used in Phase 1 (class kits at levels 1–20, Tier 1–2 AMPs, Path abilities at levels 1–20, movement/dash spells, open-world creatures in Phase-1 zones up to level 22, and **Stormtalon's Lair**).

Related specifications:
- [_COMBAT.md](../protocol/_COMBAT.md) — cast/target-node wire flow.
- [dispels.md](dispels.md) — `effectType 53` (`SpellDispel`) & `80` (`SpellForceRemove`), `Spell4Base.spellClass` immunity, smart AoE cleanse/purge targeting, right-click buff cancel (`0x0802`), and `CombatLogDispel`.
- [combat-formulas.md](combat-formulas.md) and [regen-and-resources.md](regen-and-resources.md) — stat conversions, tooltip math, shields, cooldowns, and resources.

---

## 1. Client vs. Server Execution Architecture (`FUN_140718120`) `[code][table]`

### 1.1 How `SpellEffectInfo` Instantiates Client Effects `[code]`

When [0x07F4-SpellGo.md](../protocol/0x07F4-SpellGo.md) (`FUN_14053e5a0` -> `FUN_14053d680` -> `FUN_140717990`) or [0x0818-SpellTargetAdded.md](../protocol/0x0818-SpellTargetAdded.md) applies a spell to a target unit, it creates or updates a **target node** (`unit + 0x15c8` list, `cast + 0x48` list) and calls `FUN_140718120(target_node, spell_effect_info)` for each `SpellEffectInfo` entry in the packet `[code]`:

1. `FUN_140718120` looks up `Spell4Effects.tbl` row `spell4_effect_id` (`FUN_1404e1c50`) and switches on `row.effectType` (`+0x0c`) `[code][table]`.
2. **Only 22 `effectType` IDs (across 18 `CSpellEffect` C++ subclasses)** execute specialized client-side logic when applied (`vtable + 0x08`), ticked via `0x07F8`, or removed (`vtable + 0x10`) `[code]`:
   - **Combat floaters, hit reactions, & critical gibs (6 IDs, 2 classes):** `8` (`Damage`), `12` (`DistanceDependentDamage`), `33` (`DistributedDamage`), `138` (`DamageShields`) -> `FUN_1405d77a0` / `FUN_1405d79f0`; `10` (`Heal`), `118` (`HealShields`) -> `FUN_1405d8350`.
   - **Local controlled-unit physics & movement (2 IDs, 2 classes):** `3` (`ForcedMove`, `FUN_1405d6c10` — local unit only!), `142` (`VectorSlide`, `FUN_1405da630` — local unit only!).
   - **Crowd-control rendezvous (1 ID, 1 class):** `4` (`CCStateSet`, `FUN_1405d86a0` / `FUN_1405d8730` — pairs with `0x087F`).
   - **Shield overload state (1 ID, 1 class):** `64` (`ShieldOverload`, `FUN_1405da570`).
   - **Local spell, cooldown, & charge modifiers (5 IDs, 5 classes):** `55` (`ModifySpell`, `FUN_1405da6b0`), `56` (`ModifySpellEffect`, `FUN_1405d91f0`), `73` (`ModifySpellCooldown`, `FUN_1405d9850`), `90` (`ModifyAbilityCharges`, `FUN_1405da3f0`), `108` (`CooldownReset`, `FUN_1405d9980`).
   - **Unit/UI presentation & visual overrides (7 IDs, 7 classes):** `18` (`Scale`, `FUN_1405d8bd0`), `36` (`SummonMount`, `FUN_1405da180`), `75` (`ChangeIcon`, `FUN_1405d9a20`), `76` (`ItemVisualSwap`, `FUN_1405d9be0`), `82` (`ChangeDisplayName`, `FUN_1405d9db0`), `95` (`FullScreenEffect`, `FUN_1405da280`), `99` (`MimicDisplayName`, `FUN_1405d9f80`).
3. **All other 128 `SpellEffectType` IDs** fall into the `default` branch of `FUN_140718120`, allocating the base `CSpellEffect` (`vtable 0x140b6e240`), whose apply and remove methods are **no-ops** beyond tracking effect lifetime (`delay_ms`, `duration_ms`, `effect_instance_id` at `effect + 0x64`) for buff-bar timers (`FUN_140717990`) `[code]`. Every gameplay outcome of those 128 effect types (`UnitPropertyModifier` `11`, `VitalModifier` `1`, `Absorption` `29`, `ModifyInterruptArmor` `52`, `Stealth` `83`, `SpellDispel` `53`, `Proc` `14`, `Proxy` `26`, `SummonCreature` `21`, etc.) **must be sent explicitly by the server** using the corresponding unit/player/world S2C opcodes `[code]`.

### 1.2 Phase-1 Spell & Effect Census `[table]`

- **`Spell.CodeEnumSpellEffectType` (`0x140c34140`):** registers **150** named enum values (`1..149` and `151`; `150` does not exist; `17` `UNUSED*` / retired IDs have `0` rows in `Spell4Effects.tbl`, while `18` legacy rows use `effectType = 0`, yielding **134** distinct `effectType` values globally across `131,010` `Spell4Effects.tbl` rows) `[code][table]`.
- **Phase-1 transitive spell set (`6,124` `Spell4.tbl` rows):** spans L1–20 class abilities/innates/pets/tiers 0–4 (`3,042`), Tier 1–2 AMPs (`630`), L1–20 Path spells (`538`), Dash/Knockdown-Dash spells (`8`), Phase-1 L1–22 creature spells (`1,845`), and **Stormtalon's Lair** encounter spells (`176` direct + transitive proxy/sub-spells) `[table]`.
- **Phase-1 coverage:** uses **92** distinct `effectType` IDs (including **24** in Stormtalon's Lair: `{3, 4, 7, 8, 9, 10, 11, 14, 17, 19, 21, 26, 28, 35, 46, 51, 60, 65, 71, 80, 81, 95, 97, 107}`) `[table]`.

---

## 2. Phase-1 `Spell4Effects` Reference Matrix `[code][table][lua]`

In the table below:
- **Exec:** **`CLIENT`** = dedicated `CSpellEffect` subclass in `FUN_140718120`; **`HYBRID`** = client runs local prediction/visuals/rendezvous, server owns state/authority; **`SERVER`** = base no-op `CSpellEffect` (`0x140b6e240`), 100% driven by server S2C messages.
- **`STL`** marks the 24 effect types used in **Stormtalon's Lair**.
- `db0..db9` denote `Spell4Effects.dataBits00..dataBits09` (`int32` bit-patterns reinterpreted as `float` where noted `f32`).

### 2.1 All 92 Phase-1 `SpellEffectType` IDs `[code][table]`

| ID | `CodeEnumSpellEffectType` | P1 Rows | Exec | `dataBits` & Effect Parameters (`[table]` / `[code]`) | Client Behaviour & Required S2C / C2S Wire Messages | Phase-1 / STL Examples |
|---:|---|---:|---|---|---|---|
| `1` | `VitalModifier` | 228 | `SERVER` | `db0`=vital (`GameLib.CodeEnumVital`), `db1`=op, `db2`=amount/mode | Base no-op. Server sends [0x0935](../protocol/0x0935-UnitStatFloat.md) (Focus `1`, Innates `2..9`, `23..25`), [0x0938](../protocol/0x0938-UnitStatInteger.md) (Shield `20`), [0x092F](../protocol/0x092F-PlayerHealth.md)/[0x0937](../protocol/0x0937-UnitHealth.md) (HP), opt. [0x0247](../protocol/0x0247-CombatLog.md) kind `16` (`CombatLogVitalModifier`). | Esper *Telekinetic Strike* (`150`, `+1` Psi Point) |
| `2` | `SpellCounter` | 9 | `SERVER` | `db3`=counter/vital target | Base no-op. Server updates Sprint/Dash meter via [0x0935](../protocol/0x0935-UnitStatFloat.md) (`stat 8` Sprint, `stat 9` Dash). | *Sprint* (`1316`), *Dash* (`25293..25296`) |
| `3` | `ForcedMove` (`STL`) | 236 | `HYBRID` | `db0`=mode `0..15`, `db1`/`db2`=`f32` min/max dist (m), `db3`=dur ms, `db4`=`f32` `arc_gravity`, `db5`=flags, `db6`=`f32` `arc_height` ($g=8H/T^2$), `db7`=`f32` yaw deg, `db8`=`f32` spin turns | **Local unit (`unit+0xd50 != 0`):** `FUN_1405d6c10` runs Blink (`FUN_14039fb30`), Path/Arc (`FUN_14039fff0 -> FUN_1407bbf40`, `SetPositionKeys` `3` + `SetStateKeys` `25`), or Ballistic Jump (`FUN_1403a0670`) and streams C2S [0x0637](../protocol/0x0637-ClientUnitCommands.md). **Remote/NPC units:** ignored; server sends [0x0638](../protocol/0x0638-UnitCommands.md) (`type 2/3/4/5/7`). See §6 & [forced-movement.md](forced-movement.md). | SS *Gate* (`34355`), Warrior *Leap* (`48251->48279`), Stormtalon *Storm Leap* (`35347`), STL *Twister* (`39648`) |
| `4` | `CCStateSet` (`STL`) | 397 | `HYBRID` | `db0`=`cc_state` `0..27`, `db2`=flags (`&0x04` tested by `0x0880`), `db4..6`=VFX overrides (each replaces `CCStates.visualEffectId00..02` when not 0; [0x087F](../protocol/0x087F-UnitCCStateSet.md)), `db7`=`CCStateAdditionalData` ID | `FUN_1405d86a0`/`FUN_1405d8730` **must rendezvous** on `effect_instance_id` with [0x087F](../protocol/0x087F-UnitCCStateSet.md); clear with [0x0880](../protocol/0x0880-UnitCCStateRemove.md). Stun needs prior [0x00C4](../protocol/0x00C4-StunBreakoutDirection.md); Tether needs [0x0881](../protocol/0x0881-UnitTetherAnchor.md); log/floater via [0x0247](../protocol/0x0247-CombatLog.md) kind `1`. See §5. | *Concussion* (`18309`), *Freeze Breath* (`23500`) |
| `5` | `Transference` | 24 | `SERVER` | `db0`=vital, `db2`=`f32` dmg scalar, `db5`=`f32` leech ratio | Base no-op. Server sends `DamageDescription` on `8` or [0x0247](../protocol/0x0247-CombatLog.md) kind `15` (`CombatLogTransference` -> fires `FloaterTransference`) + vital updates ([0x092F](../protocol/0x092F-PlayerHealth.md)/[0x0937](../protocol/0x0937-UnitHealth.md)/[0x0938](../protocol/0x0938-UnitStatInteger.md)). | Stalker *Nano Field* (`39185`), *Siphon* (`37552`) |
| `6` | `SummonVehicle` | 4 | `SERVER` | `db0`=`Creature2` ID, `db1`=`UnitVehicle` ID | Base no-op. Server spawns vehicle via [0x0262](../protocol/0x0262-RegisterWorldUnit.md) (`kind 3/7/9`) and seats rider via passenger/seat opcodes. | *Summon Hoverbike* (`39310`), *Mounted* (`80238`) |
| `7` | `Activate` (`STL`) | 1,454 | `SERVER` | Interactive object / gadget activation trigger | Base no-op. Server advances interactive object/quest/CSI state ([0x0889](../protocol/0x0889-UnitDisplayFlags.md), [0x093C](../protocol/0x093C-UnitPostureStateUpdate.md), quest/CSI opcodes). | *Activating* (`116`), *Plant Harvesting* (`448`) |
| `8` | `Damage` (`STL`) | 1,146 | `CLIENT` | `damageType` `1..3`; `parameterType00..03` / `Value00..03` (Weasel tooltip math) | `FUN_1405d77a0`/`FUN_1405d79f0` expects `SpellEffectInfo.body_type = 1` (`DamageDescription`) in [0x07F4](../protocol/0x07F4-SpellGo.md) (initial) and [0x07F8](../protocol/0x07F8-SpellEffectDamageList.md) (DoT ticks). Fires `DamageOrHealingDone` floater, hit anim, gibs, & multi-hit floaters. Server still sends [0x092F](../protocol/0x092F-PlayerHealth.md)/[0x0937](../protocol/0x0937-UnitHealth.md)/[0x0938](../protocol/0x0938-UnitStatInteger.md) + [0x0247](../protocol/0x0247-CombatLog.md) kind `3`/`6`. See §3. | *Basic Ranged 1* (`16`), all class direct/DoT attacks |
| `9` | `FactionSet` (`STL`) | 3 | `SERVER` | `db0`=`Faction2.tbl` ID | Base no-op. Server updates unit faction via [0x0934-UnitAffiliationUpdate.md](../protocol/0x0934-UnitAffiliationUpdate.md). | STL *A Mother's Devotion* (`83010`, faction `1413`) |
| `10` | `Heal` (`STL`) | 376 | `CLIENT` | `parameterType00..03` / `Value00..03` | `FUN_1405d8350` expects `DamageDescription` in [0x07F4](../protocol/0x07F4-SpellGo.md)/[0x07F8](../protocol/0x07F8-SpellEffectDamageList.md); passes `damage_type = 4` (`Heal`) to `DamageOrHealingDone`, plus a second `damage_type = 5` floater if `UnitProperty2[111] != 0`. Server sends [0x092F](../protocol/0x092F-PlayerHealth.md)/[0x0937](../protocol/0x0937-UnitHealth.md) + [0x0247](../protocol/0x0247-CombatLog.md) kind `12`/`13`. See §3. | Medic *Triage* (`29888`), *Field Medicine* (`31307`) |
| `11` | `UnitPropertyModifier` (`STL`) | 1,292 | `SERVER` | `db0`=`UnitProperty2` ID (`0..196`), `db1`=op, `db2`/`db3`=`f32` | Base no-op. Server recomputes the unit's `UnitProperty2` slot and sends [0x093A-UnitProperties.md](../protocol/0x093A-UnitProperties.md) (`fBase`, `fValue`). | *Sprint* (`1316`, `prop[100]` MoveSpeed), *Havoc Ray* (`224`) |
| `13` | `Script` | 1 | `SERVER` | `db0`=server script ID | Base no-op (`[unproven]` server script hook). | *Q544 Lightning Overload* (`206`) |
| `14` | `Proc` (`STL`) | 478 | `SERVER` | `db0`=trigger mask, `db1`=triggered `Spell4` ID, `db2`=`f32` chance, `db5`=ICD ms | Base no-op. Server evaluates proc gates/RNG/ICD (`[unproven]`) and casts `db1` via [0x07FF](../protocol/0x07FF-SpellStart.md) + [0x07F4](../protocol/0x07F4-SpellGo.md) + [0x07FE](../protocol/0x07FE-SpellFinish.md). | *Sprint* (`1316`), *Killing Spree Holder* (`22831`), *Vulnerable* (`27029`) |
| `15` | `UnitStateSet` (`STL`) | 2 | `SERVER` | `db0`=unit state enum | Base no-op. Server sends [0x093C-UnitPostureStateUpdate.md](../protocol/0x093C-UnitPostureStateUpdate.md) / [0x0889-UnitDisplayFlags.md](../protocol/0x0889-UnitDisplayFlags.md). | *Spectral Escape* (`42580`), *Wilderrun Trap* (`47818`) |
| `16` | `Resurrect` | 13 | `SERVER` | `db0`=`f32` HP pct/flat, `db1`=`f32` shield/focus | Base no-op. Server offers/applies rez via [0x01AB](../protocol/0x01AB-ResurrectOptions.md)/[0x01B3](../protocol/0x01B3-PlayerControlState.md), [0x088C](../protocol/0x088C-UnitDeathState.md), [0x092F](../protocol/0x092F-PlayerHealth.md)/[0x0937](../protocol/0x0937-UnitHealth.md), [0x0247](../protocol/0x0247-CombatLog.md) kind `23`. | Medic *Resuscitate* (`30330`), Esper *Resurrect* (`32935`) |
| `17` | `Fluff` (`STL`) | 966 | `SERVER` | Cosmetic/aura placeholder (`db0..3` visual/tag params) | Base no-op; keeps target node & `Spell4VisualGroup` VFX alive for `duration_ms` and shows buff icon if `Spell4.uiFlags` allows. | *Virtue of Strength* (`1771`), *Talking Effect* (`1085`) |
| `18` | `Scale` | 30 | `CLIENT` | `db0`=`f32` scale mult, `db1`=blend-in ms, `db2`=blend-out ms | `FUN_1405d8bd0` scales `unit+0xe94`/`+0xe98` (`clamped [0.1, 10.0]`) over `db1` (or `0.1 * dur` `GF[189]`, or `1000` ms `GF[191]` if infinite); divides by `db0^stacks` on removal. | *Killing Spree* (`22832`, `1.25x`), *Bulletproof* (`14283`) |
| `19` | `ProxyLinearAE` (`STL`) | 20 | `SERVER` | `db0`=sub-`Spell4` ID, `db1`=`f32` angle deg, `db2`=`f32` dist m | Base no-op. Server spawns moving/delayed AoE sub-casts (`db0`) via [0x07FF](../protocol/0x07FF-SpellStart.md) + [0x07F4](../protocol/0x07F4-SpellGo.md). | STL *Hail Storm* (`82981` -> `82982`) |
| `20` | `UnlockActionBar` | 4 | `SERVER` | `db0`=action set index `0..3` | Base no-op. Server updates unlocked action sets via [0x019D-ActionSet.md](../protocol/0x019D-ActionSet.md) / character state. | *Action Set 2..4 Unlock* (`67532`, `67740..67742`) |
| `21` | `SummonCreature` (`STL`) | 106 | `SERVER` | `db0`=`Creature2` ID, `db1`=flags, `db2`=count | Base no-op. Server spawns unit(s) via [0x0262-RegisterWorldUnit.md](../protocol/0x0262-RegisterWorldUnit.md) and despawns on expiry via [0x0355](../protocol/0x0355-UnitDestroy.md)/[0x08A5](../protocol/0x08A5-UnitDestroyedByEvent.md). | Engi *[Bot] Barrage* (`35123`), *Marker Flare* (`36104`) |
| `22` | `HousingTeleport` | 4 | `SERVER` | `db0`=destination mode, `db1`=flag | Base no-op. Server initiates world transfer / housing recall sequence. | *Report Home* (`59702`), *Teleport to Skymap* (`70970`) |
| `23` | `ActionBarSet` | 82 | `SERVER` | `db0`=temporary action bar / LAS override ID | Base no-op. Server pushes temporary bar slots via [0x019D-ActionSet.md](../protocol/0x019D-ActionSet.md) / [0x019F](../protocol/0x019F-StanceChanged.md). | *Lock & Load* (`26786`), *Rocket Launcher Equipped* (`29104`) |
| `24` | `ForcedAction` | 19 | `SERVER` | `db0..5`=proc/modifier params | Base no-op. Server triggers forced spell/stat effects via [0x07FF](../protocol/0x07FF-SpellStart.md)/[0x07F4](../protocol/0x07F4-SpellGo.md) or [0x093A](../protocol/0x093A-UnitProperties.md). | Stalker *Preparation* (`50237`), AMP *Dirty Tricks* (`57447`) |
| `26` | `Proxy` (`STL`) | 2,121 | `SERVER` | `db0`/`db1`=sub-`Spell4` ID, `db3`=`f32` chance, `db5`=target mode | Base no-op. Server evaluates and casts sub-spell `db0`/`db1` via [0x07FF](../protocol/0x07FF-SpellStart.md) + [0x07F4](../protocol/0x07F4-SpellGo.md) + [0x07FE](../protocol/0x07FE-SpellFinish.md). | Esper *Psyblade Strike* (`960`), *Sprint* (`1316`) |
| `27` | `CCStateBreak` | 39 | `SERVER` | `db0`=`cc_state` (`0..27`) or mask to break | Base no-op. Server removes matching CC state(s) via [0x0880-UnitCCStateRemove.md](../protocol/0x0880-UnitCCStateRemove.md) + [0x0811](../protocol/0x0811-SpellTargetsRemoved.md) + [0x0247](../protocol/0x0247-CombatLog.md) kind `2` (`CombatLogCCStateBreak`). | *Roll Backward* (`27339`), Knockdown *Dash* (`28770..28773`) |
| `28` | `ForceFacing` (`STL`) | 7 | `SERVER` | Facing lock/snap toward caster or target | Base no-op. Server sends rotation command (`type 14/18/19/20`) in [0x0638-UnitCommands.md](../protocol/0x0638-UnitCommands.md) (with [0x0639](../protocol/0x0639-ControlRevoked.md) if local unit). | *Grappling Hook* (`40552`), *Jetpack Launch* (`44211`) |
| `29` | `Absorption` | 50 | `SERVER` | `damageType`, `db0`=`f32` scale, `db1`=`f32` flat, `db4`=damage type mask (`7`=all) | Base no-op. **Server MUST send BOTH** [0x093D](../protocol/0x093D-UnitStatMax.md) (`stat=22`, `value=max`) **AND** [0x0938](../protocol/0x0938-UnitStatInteger.md) (`stat=22`, `value=cur`), plus [0x0247](../protocol/0x0247-CombatLog.md) kind `0`. Reset both to `0` on expiry! See §7.2. | Esper *Phantasmal Armor* (`32823`), SS *Shatter Impairment* (`42803`) |
| `30` | `SapVital` | 7 | `SERVER` | `db0`=vital (`1`=HP, `5`=Resource0), `db1`=`f32` pct, `db2`=`f32` pct/flat, `db3`=mode | Base no-op. Server updates target vital ([0x092F](../protocol/0x092F-PlayerHealth.md)/[0x0937](../protocol/0x0937-UnitHealth.md)/[0x0935](../protocol/0x0935-UnitStatFloat.md)/[0x0938](../protocol/0x0938-UnitStatInteger.md)). | *Level-Up* (`410` full heal), *Load of Ore Explosion* (`35705`) |
| `31` | `Disguise` | 24 | `SERVER` | `db0`=mode/race, `db2`=`Creature2` display ID | Base no-op. Server swaps model/display state via unit visual/appearance opcodes ([0x0933](../protocol/0x0933-UnitVisualSlotsUpdate.md) / model override). | *Transmorphing* (`34861`), *Communing* (`34864`) |
| `32` | `SpellImmunity` | 9 | `SERVER` | `db0`=mode (`0`=specific spell), `db1`=`Spell4` ID or school | Base no-op. For school/invuln immunity, server sets [0x08F4-UnitIndexedValue.md](../protocol/0x08F4-UnitIndexedValue.md) (`index 3..12`); blocked hits emit [0x0247](../protocol/0x0247-CombatLog.md) kind `18` (`CombatLogImmunity`). | *Hazmat Protection* (`41435`), *Fire Blast* (`48020`) |
| `33` | `DistributedDamage` | 4 | `CLIENT` | Same as `8` (`Damage`); `db0`/`db3`=`f32` split scalars | `FUN_1405d77a0`/`FUN_1405d79f0` (`DamageDescription` in [0x07F4](../protocol/0x07F4-SpellGo.md)); server divides damage across hit targets (`[unproven]` split curve) and sets `effect_type=33` in [0x0247](../protocol/0x0247-CombatLog.md) kind `3`. | Warrior *Rive* (`88012`, `88111..88113`) |
| `34` | `ChangePhase` | 26 | `SERVER` | `db0`/`db1`=world phase ID | Base no-op. Server transitions player world phase and spawns/despawns phased units ([0x0262](../protocol/0x0262-RegisterWorldUnit.md)/[0x0355](../protocol/0x0355-UnitDestroy.md)). | *Use Portal* (`1783`, `2363`, `3214`) |
| `35` | `NpcExecutionDelay` (`STL`) | 21 | `SERVER` | `durationTime` = AI cast/action pause ms | Base no-op (pure server AI state pause). | STL *Thunder Call* (`39633`), *Lightning Storm* (`39825`) |
| `36` | `SummonMount` | 2 | `HYBRID` | `db0`=mount `Spell4`/`Creature2` ID | `FUN_1405da180` sets `unit+0xcc = db0` (and `world+0x67b0 = db0` on local player), clearing to `0` on removal; server also updates mount unit/speed ([0x093A](../protocol/0x093A-UnitProperties.md), [0x0247](../protocol/0x0247-CombatLog.md) kind `25`). | *Hoverboard* (`85562`) |
| `37` | `ReputationModify` | 11 | `SERVER` | `db0`=`Faction2` ID, `db1`=`f32` rep amount | Base no-op. Server updates reputation via faction/reputation S2C opcodes. | *Auroria Canimid Repellent* (`31078`), *Bingbane Scent* (`45266`) |
| `42` | `QuestAdvanceObjective` | 75 | `SERVER` | `db0`=`Quest2` ID, `db1`=objective idx, `db2`=count | Base no-op. Server advances quest objective and sends quest-update S2C packet. | *Summoning Vinkov's Scanbot* (`35946..35948`) |
| `43` | `GiveItemToPlayer` | 5 | `SERVER` | `db0`=`Item2` ID, `db1`=stack count | Base no-op. Server grants item into inventory and sends bag/loot S2C update ([0x08A6](../protocol/0x08A6-LootItemNotice.md)). | *Issuing Portable Turret* (`33856`), *Gather Supplies* (`47914`) |
| `44` | `GiveLootTableToPlayer` | 1 | `SERVER` | `db0`=loot table ID | Base no-op. Server rolls loot (`[unproven]`) and sends loot/inventory S2C messages ([0x07F2](../protocol/0x07F2-LootList.md)/[0x08A6](../protocol/0x08A6-LootItemNotice.md)). | *Activating* (`57061`) |
| `46` | `ThreatModification` (`STL`) | 9 | `SERVER` | `db0`=op (`0`=mult, `2`=drop), `db1`=`f32` mult | Base no-op. Server modifies NPC threat table and sends [0x0908](../protocol/0x0908-UnitTargetThreat.md) / [0x0909](../protocol/0x0909-TargetThreatList.md) / [0x090A](../protocol/0x090A-UnitThreatEntry.md). | Esper *Calm* (`41603`), *Drop Threat* (`34298`) |
| `47` | `ThreatTransfer` | 10 | `SERVER` | `db0`=mode, `db1`=`f32` ratio | Base no-op. Server transfers threat between units and sends [0x0908](../protocol/0x0908-UnitTargetThreat.md) / [0x0909](../protocol/0x0909-TargetThreatList.md). | *Enrage* (`36737`), *Activating Terminal* (`34243`) |
| `50` | `RewardPropertyModifier` | 16 | `SERVER` | `db0`=reward prop enum, `db2`=`f32` bonus | Base no-op. Server modifies XP/prestige/renown gain and syncs player reward properties. | *Killing Spree* (`22832`, `+100%` XP), *Experience Boost* (`25859`) |
| `51` | `SpellForceRemoveChanneled` (`STL`) | 8 | `SERVER` | `db0`=match mode (`2`=`Spell4`, `3`=`Spell4Base`), `db1`=ID | Base no-op. Server terminates matching active channel(s) via [0x07F9](../protocol/0x07F9-SpellFinishWithReason.md) / [0x0811](../protocol/0x0811-SpellTargetsRemoved.md) / [0x07FE](../protocol/0x07FE-SpellFinish.md). | STL *Thunder Call* (`39633`), Medic *Quantum Cascade* (`81649`) |
| `52` | `ModifyInterruptArmor` | 7 | `SERVER` | `db0`=IA delta (`+1`, etc.) | Base no-op. Server updates bonus max IA via [0x093D](../protocol/0x093D-UnitStatMax.md) (`stat=21`) and current IA via [0x0938](../protocol/0x0938-UnitStatInteger.md) (`stat=21`), plus [0x0247](../protocol/0x0247-CombatLog.md) kind `14` (`CombatLogModifyInterruptArmor`). See §8. | SS *Phase Shift* (`35170`, `49766..49768`) |
| `53` | `SpellDispel` | 28 | `SERVER` | `db0`=`min_count`, `db1`=`max_count` (`-1`=all), `db2`=order (`1`=rand, `2`=max power), `db3`=`CodeEnumSpellClass` (`36`/`38`/`14`/`39`), `db5`=power tier `1..3` | Base no-op. `targetFlags` (`1/2/4/5`) picks unit(s), `prereqAoePref` (`Type 93`) prefers matching targets; server sends [0x0811](../protocol/0x0811-SpellTargetsRemoved.md)/[0x0813](../protocol/0x0813-SpellTargetStackRemoved.md)/[0x07FE](../protocol/0x07FE-SpellFinish.md) + state resets + [0x0247](../protocol/0x0247-CombatLog.md) kind `11` (`CombatLogDispel`). See [dispels.md](dispels.md). | Medic *Antidote* (`41420`), Esper *Catharsis* (`36806`), SS *Purify* (`38881`), Warrior *Expulsion* (`47214`), *Arcane Shock* (`46160`) |
| `55` | `ModifySpell` | 23 | `HYBRID` | `db1`=`Spell4Modification.tbl` ID | `FUN_1405da6b0` registers `Spell4Modification` entry in `world+0x7cd0` on local player (adjusting client tooltip/cast time/cost/range/cooldown); server enforces modified values and sends [0x0885](../protocol/0x0885-PlayerModifierRemove.md) if stripped. | AMPs *Healing Cloak I–III* (`56679..56681`), *Swift Gadgetry* (`57421`) |
| `56` | `ModifySpellEffect` | 23 | `HYBRID` | `db0`=`Spell4EffectModification.tbl` ID | `FUN_1405d91f0` registers `Spell4EffectModification` in `world+0x7cf0` on local player (adjusting tooltip effect parameters); server enforces modified values. | SS *Void Touch* (`43317`), AMP *Empowered Eradication* (`57118`) |
| `60` | `ModifyCreatureFlags` (`STL`) | 3 | `SERVER` | `db0`=flag word idx, `db1`=mask, `db2`/`db3`=clear/set | Base no-op. Server sends updated unit flags in [0x0889-UnitDisplayFlags.md](../protocol/0x0889-UnitDisplayFlags.md). | STL *Direct Current* (`70365`), *Uncovering Discovery* (`83956`) |
| `64` | `ShieldOverload` | 2 | `HYBRID` | `durationTime` = overload ms | `FUN_1405da570` sets `unit+0x1604 = 1` and fires `ShieldsOverloaded(unit, true)` (clears to `0` & fires `false` on removal). Server sets shields to `0` via [0x0938](../protocol/0x0938-UnitStatInteger.md) (`stat=20`) and halts shield regen while active. See §7.1. | Medic *Meltdown* (`60796`), SS *Unstable Anomaly* (`70005`) |
| `65` | `Teleport` (`STL`) | 111 | `SERVER` | `db0`=destination world location / transfer ID | Base no-op. Server teleports unit via [0x0639](../protocol/0x0639-ControlRevoked.md)+[0x0638](../protocol/0x0638-UnitCommands.md)+[0x0636](../protocol/0x0636-SetControlledUnit.md) (same map) or world-transfer sequence (cross-map). | *Enter the Forge of Kel Voreth* (`34304`), *Activating Terminal* (`34243`) |
| `66` | `TitleGrant` | 1 | `SERVER` | `db0`=`CharacterTitles` ID | Base no-op. Server grants title (`0x018B` / title unlock S2C). | *Vortex Crystal - Grant Title* (`9000`) |
| `69` | `ApplyLASChanges` | 1 | `SERVER` | Commits pending LAS changes | Base no-op. Server updates [0x019D-ActionSet.md](../protocol/0x019D-ActionSet.md) + [0x0247](../protocol/0x0247-CombatLog.md) kind `31` (`CombatLogLAS`). | *Update Action Set* (`63684`) |
| `71` | `FacilityModification` (`STL`) | 46 | `SERVER` | `db0`=socket/plug/facility ID | Base no-op. Server updates Settler depot / warplot / world socket state. | *Building Skeech Totem* (`31568`) |
| `73` | `ModifySpellCooldown` | 158 | `HYBRID` | `db0`=match (`0`=`Spell4Base`, `1`=`Spell4`, `2`=tag/group, `3`=cat), `db1`=ID, `db2`=op (`0`=mult capped, `1`=mult, `2`=add ms, `3`=set ms), `db3`=`f32` | `FUN_1405d9850` adjusts active cooldowns (`FUN_14046b920` on `unit+0x1608`) and charge timers (`FUN_1405a7380` on `world+0x6da0`) locally; server may also sync via [0x0804](../protocol/0x0804-SpellCooldown.md) / [0x0914](../protocol/0x0914-AbilityCharges.md). | Esper *Fixation* (`33272`), SS *Charged Shot* (`34720..34766`) |
| `75` | `ChangeIcon` | 4 | `CLIENT` | `db0`=target `Spell4` ID, `db1`=icon-source `Spell4` ID | `FUN_1405d9a20` swaps action-bar icon of `db0` to `db1`'s icon on the local player while active; restores on removal. | Stalker *Stealth Icon* (`39728`), Engi *Mech Suit* (`38058`) |
| `76` | `ItemVisualSwap` | 1 | `CLIENT` | `db0`=visual slot `<31`, `db1`=`ItemDisplay` ID | `FUN_1405d9be0` overrides `unit+0xcc0` equipment display slot `db0` with `db1`; restores on removal. | *Hazmat Suit* (`45726`) |
| `77` | `AggroImmune` | 10 | `SERVER` | AI aggro ignore state | Base no-op (pure server AI aggro suppression). | *Spectral Escape* (`42580`), *Beverage Endorsement* (`47274`) |
| `78` | `GiveAbilityPointsToPlayer` | 1 | `SERVER` | `db0`=ability tier points granted | Base no-op. Server sends [0x0169-AbilityPoints.md](../protocol/0x0169-AbilityPoints.md). | *Ability Tier Point Unlock* (`67478`) |
| `79` | `SpellEffectImmunity` | 9 | `SERVER` | `db0`=`effectType` (`4`=CCStateSet), `db3`/`db4`=cap | Base no-op. Server blocks matching effect applications (emitting [0x0247](../protocol/0x0247-CombatLog.md) kind `1` `Target_Immune` or kind `18` `CombatLogImmunity`). | Warrior *Unstoppable Force* (`30568`, `49547..49549`) |
| `80` | `SpellForceRemove` (`STL`) | 405 | `SERVER` | `db0`=match (`1`=`Spell4Group`, `2`=`Spell4`, `3`=`Spell4Base`), `db1`=ID | Base no-op. Server strips matching active cast/buff regardless of `spellClass` via [0x0811](../protocol/0x0811-SpellTargetsRemoved.md) / [0x07FE](../protocol/0x07FE-SpellFinish.md) (no `CombatLogDispel`). | *Cancel Sprint* (`26194`), *Experience Boost* (`25859`) |
| `81` | `RavelSignal` (`STL`) | 554 | `SERVER` | `db0`=scope (`1..5`), `db1`=Ravel signal ID, `db2`=int arg, `db3`=`f32` radius | Base no-op (`[unproven]` server encounter/quest Ravel state-machine signal; drives boss mechanic banners via [0x075B StoryPanelText](../protocol/0x075B-StoryPanelText.md) — see [encounter-alerts.md](encounter-alerts.md)). | *Prod of Discipline* (`50`), STL *Lightning Rod* (`39793`), *Tempest* (`39682`/`63114`) |
| `82` | `ChangeDisplayName` | 9 | `CLIENT` | `db0`=`localizedTextId` | `FUN_1405d9db0` overrides `unit+0x88` display name with localized string `db0` and fires `UnitNameChanged`; restores original name on removal. | *Freeing Scientist Scanbot* (`31094`), *Overloading Medical Station* (`44113`) |
| `83` | `Stealth` | 11 | `SERVER` | `db0`=prereq/group, `db2`=combat-stealth flag | Base no-op! **Server MUST send** [0x08F5-UnitStealth.md](../protocol/0x08F5-UnitStealth.md) (`stealthed=1`, and `0` on removal) + [0x019F](../protocol/0x019F-StanceChanged.md) for Stalker innate. See §9. | Stalker *Stealth* (`38784`), *Settler Stealth* (`27362`) |
| `86` | `HazardEnable` | 1 | `SERVER` | `db0`=`Hazards.tbl` ID | Base no-op. Server activates hazard meter on player (`0x0107`/`0x0108`). | *EVA XR-51* (`41029`) |
| `87` | `HazardModify` | 3 | `SERVER` | `db0`=type, `db2`/`db3`=`f32` delta, `db4`=`Hazards` ID | Base no-op. Server updates hazard meter (`0x0108`). | *Clean Air* (`44774`) |
| `88` | `HazardSuspend` | 3 | `SERVER` | `db0`=`Hazards.tbl` ID | Base no-op. Server suspends/clears hazard (`0x0109`). | *Hazmat Protection* (`41435`), *Hazmat Suit* (`45018`) |
| `90` | `ModifyAbilityCharges` | 6 | `HYBRID` | `db0`=`Spell4Base.tbl` ID, `db1`=bonus max charges | `FUN_1405da3f0` adds `db1` bonus max charges to `db0` in `world+0x6db8` on local player (removed on expiry); server syncs live charges via [0x0914-AbilityCharges.md](../protocol/0x0914-AbilityCharges.md). | SS *Assassinate* (`54652`, `+3`), Warrior *Stance: Onslaught* (`46867`) |
| `92` | `AchievementAdvance` | 2 | `SERVER` | `db0`=`Achievement` ID, `db1`=count | Base no-op. Server advances achievement progress S2C. | *Drink* (`79328`), *Activate Console* (`80491`) |
| `93` | `PathXpModify` | 2 | `SERVER` | `db0`=amount/mode | Base no-op. Server grants Path XP via [0x01AA-PathExperience.md](../protocol/0x01AA-PathExperience.md). | *Uncovering Discovery* (`7105`, `83956`) |
| `95` | `FullScreenEffect` (`STL`) | 13 | `CLIENT` | `db0`=`FullScreenEffect.tbl` ID | `FUN_1405da280` plays screen shader/overlay `db0` (`FUN_1403eb430`) when target is the locally controlled unit; fades out on removal. | STL *Static Wave* (`39681`), *Generic Snare/Hold/Root* (`36250..36273`) |
| `96` | `ProxyRandomExclusive` | 3 | `SERVER` | `(db0,db1)..(db6,db7)` = `(Spell4 ID, weight)` pairs | Base no-op. Server picks one sub-spell by weight and casts it via [0x07FF](../protocol/0x07FF-SpellStart.md) + [0x07F4](../protocol/0x07F4-SpellGo.md). | SS *Pistol Shot* (`55665`), *Vera* (`41093`) |
| `97` | `DespawnUnit` (`STL`) | 186 | `SERVER` | Despawns target/caster NPC | Base no-op. Server removes world unit via [0x0355-UnitDestroy.md](../protocol/0x0355-UnitDestroy.md) / [0x08A5](../protocol/0x08A5-UnitDestroyedByEvent.md). | *Clearing Weeds* (`24958`), *Clearing Honey Trap* (`29204`) |
| `98` | `SummonPet` | 56 | `SERVER` | `db0`=`Creature2` ID, `db1`=pet slot/count | Base no-op. Server spawns pet unit (`owner_unit_id` set) via [0x0262](../protocol/0x0262-RegisterWorldUnit.md), updates pet list, and logs [0x0247](../protocol/0x0247-CombatLog.md) kind `26` (`CombatLogPet`). | Esper *Geist* (`36155`), *Spectral Swarm* (`33353`), Path *Summon Turret* (`36815`) |
| `99` | `MimicDisplayName` | 1 | `CLIENT` | Copies target's name onto caster | `FUN_1405d9f80` copies `target+0x88` onto `caster+0x88` and fires `UnitNameChanged`; restores `caster`'s original name on removal. | Stalker *Clone* (`38986`) |
| `100` | `MimicDisguise` | 2 | `SERVER` | `db1`=copy equipment/appearance flag | Base no-op. Server copies appearance/visual slots onto clone/pet on spawn ([0x0262](../protocol/0x0262-RegisterWorldUnit.md) / [0x0933](../protocol/0x0933-UnitVisualSlotsUpdate.md)). | Stalker *Clone* (`38974`), *Generic Owner Mimic* (`39396`) |
| `105` | `SettlerCampfire` | 3 | `SERVER` | `db0`=tier, `db1`=buff/regen param | Base no-op. Server applies campfire buff/regen S2C. | *Settler's Campfire* (`32759`, `32771`, `32772`) |
| `106` | `SummonTrap` | 13 | `SERVER` | `db0`=`Creature2` ID, `db1`=trigger `Spell4` ID, `db4`=`f32` radius m | Base no-op. Server spawns trap unit ([0x0262](../protocol/0x0262-RegisterWorldUnit.md)) and casts `db1` when triggered (`[unproven]` server proximity tick). | Stalker *Tether Mine* (`38860`), Esper *Mirage* (`33366`), Medic *Rejuvenator* (`40653`) |
| `107` | `SetBusy` (`STL`) | 313 | `SERVER` | `db0`=busy state (`1`=busy) | Base no-op. Server updates unit interaction/busy flags via [0x0889-UnitDisplayFlags.md](../protocol/0x0889-UnitDisplayFlags.md). | *X-24 Boulder Buster* (`31031`), *Memory Match* (`31073`) |
| `109` | `RestedXpDecorBonus` | 3 | `SERVER` | `db0`=`f32` rested bonus ratio | Base no-op. Server updates housing/rested XP pool accrual. | *Takin' a Breather* (`32775`, `32776`) |
| `111` | `PetCastSpell` | 64 | `SERVER` | `db0`=pet `Creature2` group/ID, `db1`=pet `Spell4` ID | Base no-op. Server commands player's active pet to cast `db1` ([0x07FF](../protocol/0x07FF-SpellStart.md) + [0x07F4](../protocol/0x07F4-SpellGo.md)). | Engi *[Bot] Barrage* (`35123`), *[Bot] Shield Boost* (`35657`), *[Bot] Blitz* (`52419`) |
| `112` | `DisguiseOutfit` | 48 | `SERVER` | `db0`/`db1`=costume/outfit ID | Base no-op. Server updates visual equipment slots via [0x0933-UnitVisualSlotsUpdate.md](../protocol/0x0933-UnitVisualSlotsUpdate.md). | Esper *Phantasmal Armor* (`32823`), *Mining Laser* (`40541`) |
| `117` | `NPCForceAIMovement` | 1 | `SERVER` | Commands NPC AI move | Base no-op. Server moves NPC via [0x0638-UnitCommands.md](../protocol/0x0638-UnitCommands.md). | Pet *Go To Location* (`41693`) |
| `118` | `HealShields` | 57 | `CLIENT` | `parameterType00..03` / `Value00..03` | `FUN_1405d8350` (`DamageDescription` in [0x07F4](../protocol/0x07F4-SpellGo.md)/[0x07F8](../protocol/0x07F8-SpellEffectDamageList.md)): clamps floater amount to missing shield, passes `damage_type = 5` (`HealShields`); if `unit+0x1604 != 0` (`ShieldOverload`), `FUN_140563ad0` suppresses floater and fires `SpellCastFailed(326)`. Server sends [0x0938](../protocol/0x0938-UnitStatInteger.md) (`stat=20`) + [0x0247](../protocol/0x0247-CombatLog.md) kind `12`/`13`. | Medic *Shield Surge* (`30356`), *Triage* (`29888`), Warrior *Bolstering Strike* (`32346`) |
| `121` | `DelayDeath` | 3 | `SERVER` | `db0`=mode, `db1`=proc `Spell4` ID, `db4`=cooldown ms | Base no-op. Server intercepts lethal damage, triggers `db1`, and emits [0x0247](../protocol/0x0247-CombatLog.md) kind `10` (`CombatLogDelayDeath`). | Medic *Self-Destruct* (`60615`), AMP *From the Grave* (`57806`) |
| `123` | `UnlockPetFlair` | 20 | `SERVER` | `db0`=`PetFlair.tbl` ID | Base no-op. Server unlocks Scientist scanbot/pet flair S2C. | *Scanbot ROM* (`46207..46211`) |
| `128` | `GiveAugmentPowerToPlayer` | 1 | `SERVER` | `db0`=AMP power bonus (`+1`) | Base no-op. Server sends [0x01A1-AmpPowerUpdate.md](../protocol/0x01A1-AmpPowerUpdate.md). | *AMP Power Unlock* (`67476`) |
| `132` | `Disembark` | 1 | `SERVER` | `db0`=seat/mode | Base no-op. Server ejects unit from vehicle. | *Life Mote* (`44302`) |
| `133` | `ChangePlane` | 4 | `SERVER` | `db0`/`db1`=realm plane (`Void Slip`) | Base no-op. Server shifts unit plane, clears hostile target/threat, updates visibility/phase. | SS *Void Slip* (`58428`, `58437..58439`) |
| `142` | `VectorSlide` | 4 | `HYBRID` | `db0`=mode (`0`=radial point, `1`=directional wind), `db1`=`f32` speed m/s, `db2`=ref (`0`=caster, `1`=primary target) | **Local unit (`unit+0xd50 != 0`):** `FUN_1405da630` + `FUN_1403a25c0` adds continuous velocity every physics tick (unless active CC has `CCStates.flags & 0x40`) and streams C2S [0x0637](../protocol/0x0637-ClientUnitCommands.md). **Remote/NPC units:** server sends [0x0638](../protocol/0x0638-UnitCommands.md). See §6.2. | Engi *Portable Black Hole* (`88034`, `88143..88145`) |
| `145` | `UnitPropertyConversion` | 1 | `SERVER` | `db0`=src `UnitProperty2`, `db1`=dst `UnitProperty2`, `db2`=`f32` ratio | Base no-op. Server converts `db2 * prop[db0]` into `prop[db1]` and sends [0x093A-UnitProperties.md](../protocol/0x093A-UnitProperties.md). | Engi *Mode: Eradicate* (`45000`) |
| `146` | `ActivateSpellCooldown` | 1 | `SERVER` | `db1`=`Spell4` ID (`63410`) | Base no-op. Server starts cooldown via [0x0804-SpellCooldown.md](../protocol/0x0804-SpellCooldown.md). | Medic *Fusion Probe* (`88590`) |
| `148` | `SharedHealthPool` | 4 | `SERVER` | Links target/caster health damage | Base no-op. Server splits incoming damage (`[unproven]` ratio) and updates health via [0x092F](../protocol/0x092F-PlayerHealth.md)/[0x0937](../protocol/0x0937-UnitHealth.md). | Medic *Barrier* (`41369`, `60231..60233`) |
| `151` | `PersonalDmgHealMod` | 31 | `SERVER` | `db0`=category, `db1`=op, `db2`=`f32` mult | Base no-op. Server applies caster-specific damage/heal multiplier (`0.8x`, etc.) when resolving `DamageDescription`. | Stalker *Unsteady Miasma* (`41491`, `56391`) |

### 2.2 Remaining Global `SpellEffectType` IDs Outside Phase-1 Seed `[code][table]`

Six additional `effectType` IDs used in higher-level dungeons/raids have dedicated client handlers or dedicated S2C unit-state opcodes and are documented in full below:

| ID | `CodeEnumSpellEffectType` | Global Rows | Exec | Client Handler / Wire Contract |
|---:|---|---:|---|---|
| `12` | `DistanceDependentDamage` | 10 | `CLIENT` | `FUN_1405d77a0`/`FUN_1405d79f0` (`DamageDescription` in `0x07F4`/`0x07F8`); server computes range falloff (`[unproven]`), `CombatLog.lua` selects distance-dependent wording when `effect_type == 12` `[code][lua]`. |
| `84` | `RemoveStealth` | 9 | `SERVER` | Base no-op; server clears stealth via [0x08F5-UnitStealth.md](../protocol/0x08F5-UnitStealth.md) (`stealthed = 0`) `[code]`. |
| `108` | `CooldownReset` | 10 | `HYBRID` | `FUN_1405d9980` -> `FUN_14046acc0` clears matching cooldowns in `unit+0x1608` (`db0`=match mode `0..3`, `db1`=ID); server may also send [0x080E](../protocol/0x080E-SpellCooldownsCleared.md) / [0x0804](../protocol/0x0804-SpellCooldown.md) `[code]`. |
| `138` | `DamageShields` | 5 | `CLIENT` | `FUN_1405d77a0`/`FUN_1405d79f0` zeroes `adjusted_damage` (`param_2[8] = 0`) on the floater so only shield/absorb damage is shown and uses CombatLog kind `4`/`7` instead of `3`/`6` `[code]`. |
| `143` | `ClampVital` | 23 | `SERVER` | Base no-op; server clamps unit health bounds via [0x093F-UnitHealthCeiling.md](../protocol/0x093F-UnitHealthCeiling.md) (`unit+0x248`) and [0x0940-UnitHealthFloor.md](../protocol/0x0940-UnitHealthFloor.md) (`unit+0x24c`) `[code]`. |
| `144` | `HealingAbsorption` | 7 | `SERVER` | Base no-op; server sets max/current healing absorb via [0x093D](../protocol/0x093D-UnitStatMax.md) (`stat=26`) + [0x0938](../protocol/0x0938-UnitStatInteger.md) (`stat=26`) and logs [0x0247](../protocol/0x0247-CombatLog.md) kind `35` `[code][lua]`. |

All remaining `CodeEnumSpellEffectType` IDs instantiate base `CSpellEffect` (`0x140b6e240`, server-driven):
- **Used in non-Phase-1 rows (36 IDs):** `0` (*legacy unnamed*, 18), `25` `ProxyChannel` (6), `38` `GiveSchematic` (1,171), `41` `TradeSkillProfession` (3), `45` `NpcLootTableModify` (2), `48` `WarplotTeleport` (2), `49` `CraftItem` (1), `57` `AddSpell` (4), `58` `AddSpellEffect` (25), `59` `SuppressSpellEffect` (16), `62` `VacuumLoot` (5), `67` `TitleRevoke` (1), `68` `VendorPriceModifier` (3), `85` `PathActionExplorerDig` (3), `89` `NpcForceFacing` (79), `94` `ProxyChannelVariableTime` (86), `101` `GrantXP` (6), `110` `LearnDyeColor` (223), `113` `RewardBuffModifier` (3), `116` `HousingEscape` (1), `119` `PathMissionIncrement` (2), `120` `GrantLevelScaledXP` (11), `122` `GrantLevelScaledPrestige` (12), `124` `WarplotPlugUpgrade` (1), `125` `UnlockMount` (221), `126` `SetMatchingEligibility` (8), `127` `UnlockInlaidAugment` (281), `129` `TemporarilyUnflagPvp` (1), `130` `SupportStuck` (2), `131` `MiniMapIcon` (3), `134` `ModifyRestedXP` (3), `135` `HousingPlantSeed` (20), `136` `UnlockVanityPet` (278), `137` `SummonVanityPet` (280), `139` `RapidTransport` (2), `149` `Kill` (17) `[code][table]`.
- **Zero rows in `Spell4Effects.tbl` (17 IDs):** `39` `UNUSED039`, `40` `UNUSED040`, `54` `UNUSED054`, `61` `UNUSED061`, `63` `UNUSED063`, `70` `UNUSED070`, `72` `UNUSED072`, `74` `UNUSED074`, `91` `UNUSED091`, `102` `UNUSED102`, `103` `UNUSED103`, `104` `UNUSED104`, `114` `UNUSED114`, `115` `UNUSED115`, `140` `DisallowPvP`, `141` `GoMap`, `147` `ReturnMap` (`150` absent) `[code][table]`.

---

## 3. Damage & Heal Number Types, Missile Delay, Multi-Hit, & Gibs `[code][table][lua]`

### 3.1 Wire Delivery of Combat Numbers (`DamageDescription`) `[code]`

Ordinary floating combat numbers **never** come from `0x0937`/`0x092F` health updates (except fall/suffocation) or from `0x0247 CombatLog` `[code]`. Instead:

1. **Initial hit / direct heal:** [0x07F4-SpellGo.md](../protocol/0x07F4-SpellGo.md) (or [0x0818-SpellTargetAdded.md](../protocol/0x0818-SpellTargetAdded.md)) carries a `SpellEffectInfo` whose `spell4_effect_id` has `effectType` in `{8, 12, 33, 138}` (damage) or `{10, 118}` (heal) and `body_type == 1` ([DamageDescription](../protocol/_STRUCTS.md#damagedescription)) `[code]`.
2. **Periodic DoT / HoT ticks:** [0x07F8-SpellEffectDamageList.md](../protocol/0x07F8-SpellEffectDamageList.md) delivers `DamageDescription[damage_count]` against the existing `(casting_id, spell4_effect_id, target_unit_id)` effect object, invoking the exact same `vtable + 0x08` handler (`FUN_1405d79f0` / `FUN_1405d8350`) `[code]`.
3. **Reflected damage:** [0x07F6-SpellReflectedDamage.md](../protocol/0x07F6-SpellReflectedDamage.md) (`FUN_1405a5800` -> `FUN_14053f3f0`) delivers `DamageDescription` outside the cast's target list and emits `CombatLogReflect` locally `[code]`.
4. **Fall & suffocation damage:** [0x092F-PlayerHealth.md](../protocol/0x092F-PlayerHealth.md) (`FUN_1403da0b0`) emits `DamageOrHealingDone` directly with `damage_type = 6` (`Fall`, flag `0x40`) or `7` (`Suffocate`, flag `0x200`) `[code]`.

### 3.2 Missile Flight & Impact-Event Floater Delay (`FUN_140543460`, `FUN_140563930`) `[code][table]`

When `FUN_1405d79f0` or `FUN_1405d8350` processes a `DamageDescription`, it does **not** always show the number immediately `[code]`:
- For a spell with a missile it waits for the impact, by `FUN_140543460(cast, unit, other)`, in ms `[code]`:
  1. If `0x07F4.missiles[]` sent the unit a missile, that one's whole flight, `clientDelay + SpellMissileInfo.delay_offset_ms` (the map `cast + 0x1f8`, which
     `FUN_1405450f0` fills; the first of a unit stays).
  2. Else by the row in the spell's **first** missile slot (`spell4ClientMissileId00`, whatever its type), 0 without one:
     `clientDelay + (castStage 0 ? birthDuration : 0) + flight`, where `flight = distance / speedMps * 1000 + Spell4.minMissileSpeed` (0 with a speed of 0;
     the minimum speed is added to the ms as it is). The distance is between the feet (`+0x11e0`) of the two units; with one of them missing or both the same it is
     the caster's and the cast's target's. Two units in one place give 0 altogether; an unknown `other` leaves only the first two terms.
  The visuals and sounds of a `Spell4Visual` row with `stageFlags` 0x10 wait as long on top of their own delays (`FUN_140543630`; 3747 of the 47283 rows `[table]`),
  `unit` being the one they play on. Telekinetic Strike's impact on five units came after 252 to 315 ms, later the farther off (real-client capture of
  2026-12-25). Openstar: `openstar-rules`' `missile.rs` (`arrival_ms`) and `spell_visual.rs`; the damage numbers do not wait yet.
- `FUN_140563930(world, delay_ms, payload)` schedules `FUN_140563ad0` after `delay_ms` (or calls it immediately when `delay_ms <= 0`), synchronizing the floating number, target flinch animation, and sound with visual projectile impact `[code]`.
- **Relevance filter (`FUN_140563ad0`):** fires Apollo event `DamageOrHealingDone(unitCaster, unitTarget, eDamageType, nDamageAmount, nShieldDamaged, nAbsorptionAmount, bCritical)` (`FUN_140429630`) **only** when the caster, target, or either unit's pet owner (`unit + 0x2b0`) is the local player (`*(world + 0x78)`) or locally controlled unit (`*(world + 0x6490)`), and `combat_result != 0` (`Avoid`) `[code]`.

### 3.3 Damage & Heal Subtypes, Shield-Heal Split, & `FloatText.lua` Presentation `[code][lua]`

| `eDamageType` | Enum Name | Producer on Client | `FloatText.lua` Colour & Format (`[lua]`) |
|---:|---|---|---|
| `1` | `Physical` | `DamageDescription.damage_type = 1` on `effectType` `8, 12, 33, 138` | Outgoing: white `0xffffff` (crit yellow `0xfffb93`, vulnerable purple **`0xf5a2ff`**); Incoming: red `0xff6d6d` (crit `0xff2828`). Appends `"(nShieldDamaged)"` in cyan and `"(nAbsorptionAmount absorbed)"` when `> 0`. |
| `2` | `Tech` | `DamageDescription.damage_type = 2` on `effectType` `8, 12, 33, 138` | Same outgoing/incoming/crit/vulnerable palette as Physical (`CombatLog.lua` prints `"Tech"`). |
| `3` | `Magic` | `DamageDescription.damage_type = 3` on `effectType` `8, 12, 33, 138` | Same outgoing/incoming/crit/vulnerable palette (`CombatLog.lua` prints `"Magic"`). |
| `4` | `Heal` | Forced to `4` by `FUN_1405d8350` when `effectType == 10` (`Heal`) | Green **`0x20ff20`** (`+nDamageAmount`; larger font/pop animation when `bCritical == true`). Suppressed if `adjusted_damage == 0` and `absorbed_amount == 0`. |
| `5` | `HealShields` | Forced to `5` by `FUN_1405d8350` when `effectType == 118` (`HealShields`) or bonus shield-heal split | Cyan/blue **`0x42d4f4`** (`+nShieldRestored`). |
| `6` | `Fall` | Emitted by `0x092F` (`flags & 0x40`) | Red incoming loss on player. |
| `7` | `Suffocate` | Emitted by `0x092F` (`flags & 0x200`) | Red incoming loss on player. |

Special client-side rules in `FUN_1405d79f0`, `FUN_1405d8350`, and `FUN_140563ad0`:
- **`138 DamageShields`:** `FUN_1405d79f0` zeroes health damage (`payload.adjusted_damage = 0`) before calling `FUN_140563930`, so only `nShieldDamaged` / `nAbsorptionAmount` are displayed `[code]`.
- **`10 Heal` bonus shield-heal split (`UnitProperty2[111]`):** if the target has `UnitProperty2[111]` (`unit + 0x93c`) $\neq 0$, `FUN_1405d8350` computes $\min(\text{MaxShield} - \text{CurShield}, \lfloor \text{adjusted\_heal} \times \text{prop}[111] \rfloor)$ and schedules a **second** `DamageOrHealingDone` floater with `eDamageType = 5` (`HealShields`) `[code]`.
- **`118 HealShields` clamp & Shield Overload failure:** `FUN_1405d8350` clamps the displayed shield heal to `GetShieldCapacityMax() - GetShieldCapacity()`. If `unit + 0x1604 != 0` (`ShieldOverload` active), `FUN_140563ad0` suppresses the floater and fires `SpellCastFailed` with `Spell4CastResult` `326` (`0x146`) `[code]`.
- **Combat log:** every damage or heal effect also makes its own combat-log entry (`FUN_140563a00` -> `FUN_140563dc0`, kinds 3 / 4 / 12; [0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md), "The entries the client makes itself") `[code]`.
- **Multi-Hit & Multi-Heal floaters (`DamageDescription.components[]`):** `FUN_140563dc0` iterates `DamageComponent` entries (`multi_hit_result`: `1` `Critical`, `2` `Hit`, `0` `Avoid`):
  - Non-avoided multi-hits emit `CombatLogMultiHit` + **`FloaterMultiHit`** (or `CombatLogMultiHeal` + **`FloaterMultiHeal`** for heals; `CombatLogMultiHitShields` for `effectType 138`) when the local player is caster or target `[code][lua]`.
  - Avoided multi-hits (`multi_hit_result == 0`) emit `CombatLogDeflect` with `bMultiHit = true` `[code]`.
- **Normal Deflect / Miss & Immunity floaters:**
  - A full deflect/dodge/miss on a cast target is **not** sent as a `DamageDescription`; the server sends [0x07FB-SpellTargetResults.md](../protocol/0x07FB-SpellTargetResults.md) with `result = 0` (which draws the `"Deflect"` floater above the target) plus [0x0247-CombatLog.md](../protocol/0x0247-CombatLog.md) kind `17` (`CombatLogDeflect`) `[code][lua]`.
  - A spell blocked by `SpellImmunity` (`effectType 32`/`79`) sends [0x0247](../protocol/0x0247-CombatLog.md) kind `18` (`CombatLogImmunity`), which `FloatText.lua` renders as an `"Immune"` floater `[code][lua]`.
- **Critical-Kill Gibs (`FUN_1405d8110`):** when `DamageDescription.killed_target == 1`, `combat_result == 1` (`Critical`), and `adjusted_damage / target:GetMaxHealth() > GameFormula[487].f0` (`0.05` = 5% of max HP), the client plays a `FinishingMoveDeathVisual.tbl` gore/disintegration effect and fires `UnitGibbed` `[code][table]`.

---

## 4. Auras, Buffs & Debuffs, Visibility, Dispel Classes, & Stacks `[code][table][lua]`

### 4.1 Target-Node-Backed Buff Model (`FUN_140717990`, `FUN_140453d90`) `[code][table]`

WildStar has **no standalone buff/aura wire message**: every buff or debuff on a unit is a running spell cast (`casting_id`) that currently owns a target node (`node`, `0x68` bytes) in `unit + 0x15c8` `[code]`. When `FUN_140717990` attaches a target node during `0x07F4` or `0x0818`, it decides whether to allocate or merge a `CBuff` (`0x60` bytes, linked in `unit + 0x15f0`, newest first) using the spell descriptor's flags at `+0x10c` `[code][table]`. `FUN_140568540` fills those bits from the tables: `+0x10c` bits `0, 1, 2, 3, 4` are `Spell4.uiFlags` bits `2, 5, 6, 7, 4`, and bit `0x04000000` (beneficial) is `Spell4TargetMechanics.flags & 1` of the base spell's `spell4TargetMechanicId`. *(Corrected 2026-12-14 from the decompilation of `FUN_140568540`: an earlier reading took the low bits as `uiFlags` bits `0..3` and the beneficial bit from `Spell4HitResults`.)* `[code][table]`

1. **Visibility gates (`Spell4.uiFlags`):** no `CBuff` is created if:
   - `(uiFlags & 0x04) != 0`: never a buff (e.g. *Sprint* `1316`, `uiFlags = 6`);
   - `(uiFlags & 0x20) != 0` and the node's unit is the caster (`cast + 0x154`);
   - `(uiFlags & 0x40) != 0` and the node's unit is the cast's target (`cast + 0x158`);
   - `(uiFlags & 0x80) != 0` and the node's unit is neither caster nor target;
   - the spell object's `+0x50` is 0 **and** the node's `+0x48 + +0x4c` is 0 (no effect lasts). **`[unproven]`**: where the spell object's `+0x50` is set was not found (it is not written in `FUN_14055e180`); Openstar takes it as `Spell4.spellDuration != 0` `[code]`.
2. **Beneficial vs. Harmful (`Unit:GetBuffs`, `FUN_1406538a0`):**
   - `FUN_140717990` sets `buff + 0x14` low bits to **`1`** (`arBeneficial`) when descriptor `+0x10c & 0x04000000` (`Spell4TargetMechanics.flags & 1`, also `Spell:IsBeneficial`, `FUN_1405eb710`), else **`2`** (`arHarmful`) `[code][table]`. Checked against build 16042's tables: *Sprint* `1316` and *Purify* `38881` are beneficial, *Arcane Shock* `46160` is harmful `[table]`.
   - `Unit:GetBuffs()` (`FUN_1406538a0`) returns `{ arHarmful = {...}, arBeneficial = {...} }` (built in that order) by filtering `unit + 0x15f0` on `buff + 0x14` bit `2` vs bit `1` (`FUN_1404692d0`) `[code][lua]`.
3. **Dispel & Right-Click Cancel Flags (`Spell4Base.spellClass`, `Spell.CodeEnumSpellClass` at `0x140c2e730`):**

   | `Spell4Base.spellClass` | `Spell.CodeEnumSpellClass` | `buff + 0x14` Bit | Client / UI Meaning (`[code][lua]`) |
   |---:|---|---:|---|
   | `14` (`0x0e`) | `BuffNonDispelRightClickOk` | `0x40` | Beneficial, immune to standard `db3 = 36` purges, **player can right-click `BuffWindow` to cancel** (`FUN_1405ba010 -> FUN_14039cda0` -> sends C2S [0x0802-CancelBuff.md](../protocol/0x0802-CancelBuff.md)). |
   | `36` (`0x24`) | `BuffDispellable` | `0x04` | Beneficial, dispellable by enemy purge (`SpellDispel` `db3 = 36`, e.g. *Arcane Shock* `46160`; shows `"Dispellable"` in `ToolTips.lua`), **and player can right-click `BuffWindow` to cancel** (`0x0802`). |
   | `37` (`0x25`) | `BuffNonDispellable` | `0x08` | Beneficial, not dispellable. |
   | `38` (`0x26`) | `DebuffDispellable` | `0x10` | Harmful, dispellable by friendly cleanse (`SpellDispel` `db3 = 38`, e.g. *Purify* `38881`, *Catharsis* `36806`); highlighted with cleanse border in `TargetFrame`/`RaidFrameBase`. |
   | `39` (`0x27`) | `DebuffNonDispellable` | `0x20` | Harmful, not dispellable. |

4. **Buff Icon & Tooltip Text Selection (`FUN_140717990`):**
   - Icon (`buff + 0x38`): `Spell4Base.icon` (`FUN_1405645b0`), falling back to `"UI_Temp_Quest"` if empty `[code][table]`.
   - Tooltip text ID (`buff + 0x18`): the spell record's `+0x24` (`Spell4.localizedTextIdCasterIconSpellText`) when the node's unit is the caster, else `+0x28` (`localizedTextIdPrimaryTargetIconSpellText`) when it is the cast's target, else `+0x2c` (`localizedTextIdSecondaryTargetIconSpellText`); a text that resolves empty falls through to the next (the record is filled from those `Spell4` columns in `FUN_14055e180`) `[code][table]`.
5. **Merging:** `FUN_1404693c0(unit, spell4_id, caster)` finds an entry of the same spell whose first cast (`buff + 0x40[0]`) still exists and has the same caster. The node then joins it: its `casting_id` is appended to `buff + 0x40` and `FUN_140717f00` adds `node stacks - old node stacks` to `buff + 0x1c` (an entry whose count drops below 1 is removed) `[code]`.
6. **Timing (`FUN_1405d6880`, `FUN_140718120`, `FUN_1407180c0`):** each effect's duration `effect + 0xbc` is the server's `SpellEffectInfo.duration_ms` when non-zero; else `delay_ms + Spell4Effects.durationTime`, or `max(delay_ms, durationTime)` when descriptor `+0x108 & 0x10000000` (`Spell4.propertyFlags` bit 13); `-1` (forever) when `Spell4Effects.flags & 2`. The effect record that `FUN_140567950` builds holds `durationTime` at `+0x38` and `flags` at `+0x3c`, and the default effect class's `vtable + 0x48` (`0x1405da950`) returns `+0x38`. The node's `+0x48` is the maximum over its effects. A new buff starts at the current clock (`buff + 0x20`) with `buff + 0x24 = node + 0x48`. For `castMethod == 10` it is `cast start + Spell4.spellDuration - now` instead, unless that is 0 or the node's time is longer and finite `[code][table]`.
7. **Lua table (`FUN_1405bc680`):** `idBuff` (`buff + 0x10`, a global counter `DAT_140c1e664` starting at 1 and incremented by the constructor `FUN_140453d90`), `unitCaster` (`+0x58`) and `unitTarget` (`+0x54`) when the client knows the unit, `splEffect` (`Game.Spell` of `+0x50`), `strTooltip` (text `+0x18` through the tooltip formatter with `CasterItemLevel`), `fTimeRemaining` (`FUN_140453ee0` × 0.001: 0 when descriptor `+0x10c & 0x10`, when the duration is `-1` or when it has run out, else `duration - (now - start)`), `nCount` (`+0x1c`) `[code]`.

### 4.2 Stack, Duration, & Removal Lifecycle Messages `[code]`

- **Initial application:** [0x07F4-SpellGo.md](../protocol/0x07F4-SpellGo.md) or [0x0818-SpellTargetAdded.md](../protocol/0x0818-SpellTargetAdded.md) (`SpellTargetInfo.stack_count`, per-effect `duration_ms`) -> fires `BuffAdded` `[code][lua]`. For persistent auras present before the client entered range (or across zone login), the server must still create the cast ([0x07FF](../protocol/0x07FF-SpellStart.md)) and attach the target ([0x07F4](../protocol/0x07F4-SpellGo.md) / [0x0818](../protocol/0x0818-SpellTargetAdded.md)) `[code]`.
- **Stack updates:** [0x0810-SpellTargetStacks.md](../protocol/0x0810-SpellTargetStacks.md) sets `stack_count` (`FUN_140717df0`: adds the change to the buff's count, which goes below 1 to removal; a node without a buff joins its spell and caster's existing one but never creates one; it does not touch the timer) `[code]`; [0x0813-SpellTargetStackRemoved.md](../protocol/0x0813-SpellTargetStackRemoved.md) decrements `stack_count` by 1 `[code][lua]`.
- **Detaching (`FUN_140717fa0`):** a node that goes removes its `casting_id` from `buff + 0x40`; with none left the entry is unlinked (`FUN_1405bbef0`), otherwise its start becomes the first remaining cast's node `+0x30` on that unit `[code]`.
- **Duration updates:** `fTimeRemaining` is computed from the longest active `CSpellEffect` timer on the node (or `Spell4.spellDuration` for `castMethod == 10`). [0x0812-SpellEffectDuration.md](../protocol/0x0812-SpellEffectDuration.md) updates one effect's remaining ms (`FUN_14053f620`: sets `effect + 0xbc`, raises the node's `+0x48` to it when the buff's remaining time is shorter, then restarts the buff's timer at the current clock with the node's time and the `castMethod == 10` rule above); [0x080F-SpellTargetDurationReset.md](../protocol/0x080F-SpellTargetDurationReset.md) recomputes the buff timer `[code]`.
- **Removal:** [0x07F5-SpellEffectRemoved.md](../protocol/0x07F5-SpellEffectRemoved.md) / [0x07F7-PlayerEffectRemoved.md](../protocol/0x07F7-PlayerEffectRemoved.md) ends one effect instance; [0x0811-SpellTargetsRemoved.md](../protocol/0x0811-SpellTargetsRemoved.md) detaches the unit's target node and fires `BuffRemoved`; [0x0819-SpellTargetEffectsExpired.md](../protocol/0x0819-SpellTargetEffectsExpired.md) expires `castMethod == 10` target effects; [0x07FE-SpellFinish.md](../protocol/0x07FE-SpellFinish.md) destroys the cast object and cleans up all remaining target nodes `[code][lua]`.
- **Buff events (`FUN_1405bbc70` `BuffAdded`, `FUN_1405bc0d0` `BuffUpdated`, `FUN_1405bbef0` `BuffRemoved`):** each fires `"UT"` = the unit and the buff's table (`FUN_1405bc680`, the same keys as `Unit:GetBuffs`), on the buff manager singleton `DAT_140c65b88` (`FUN_1405bbbb0`). They fire only for a unit the manager's map at `+0x30` holds, which is the units a `BuffContainerWindow` shows (`SetUnit` = `FUN_1405bac80` registers the window under its unit with `FUN_1405bc390`, the destructor `FUN_1405bab80` unregisters it with `FUN_1405bc5a0`), or else for a unit whose group (`unit + 0x18a0`) is the local player's and not 0. A buff on any other unit changes `Unit:GetBuffs` silently. `BuffRemoved`'s table is built before the entry is freed `[code]`. The local player's own buffs are re-announced through `FUN_1403a0b80` / `FUN_1403a0c50` (`world + 0x6828`, a buff entry on the player's list fired with `BuffAdded` / `BuffRemoved`) `[code]`; what that entry is (`+0x54` = the player's id) is `[unproven]`.

---

## 5. Crowd Control (`CCStates 0..27`), Rendezvous, & Breakouts `[code][table][lua]`

### 5.1 Mandatory Two-Sided Wire Rendezvous (`unit + 0x498[cc_state]`) `[code]`

Activating any crowd-control state on a client `CUnit` requires **both** messages with the **same `effect_instance_id`** (`effect + 0x64`) `[code]`:

1. **[0x07F4-SpellGo.md](../protocol/0x07F4-SpellGo.md) or [0x0818-SpellTargetAdded.md](../protocol/0x0818-SpellTargetAdded.md)** carrying a `SpellEffectInfo` whose `spell4_effect_id` has `effectType == 4` (`CCStateSet`, `FUN_1405d86a0` / `FUN_1405d8730`), supplying `dataBits00` (`cc_state`), `dataBits02` (flags), `dataBits04..06` (VFX overrides), and `dataBits07` (`CCStateAdditionalData.tbl` row ID) `[code][table]`.
2. **[0x087F-UnitCCStateSet.md](../protocol/0x087F-UnitCCStateSet.md)** (`FUN_14045d310`) carrying `{ unit_id, cc_state, effect_instance_id }` `[code]`.

Arrival order is flexible (`0x087F` first queues a pending entry in `unit + 0x498[cc_state]` via `FUN_14045d890`; `0x07F4` first registers `effect + 0x64` on `unit + 0x15d0` and waits for `0x087F`), **but neither message executes `FUN_14045d440` (`ApplyCCState`) without the other** `[code]`.

**Removal:** [0x0880-UnitCCStateRemove.md](../protocol/0x0880-UnitCCStateRemove.md) (`FUN_14045d9c0`) clears matching entries (`casting_id == 0` = any cast; `effect_instance_id == 0` = all instances of `cc_state`; `unknown_10 == 1` skips active effects with `Spell4Effects.dataBits02 & 0x04`) and, once the last cause of `cc_state` leaves `unit + 0x498[cc_state]`, runs `FUN_14045e1d0` (`RemoveCCState`) and fires Apollo event `RemoveCCState(eState, unit)` `[code][table][lua]`.

### 5.2 Complete `CCStates.tbl` (`0..27`) & Client Flags `[code][table][lua]`

| ID | Engine Name (`0x140c38870`) | `flags` | DR ID | Default VFX (`00, 01`) | P1 Rows | Client Restrictions & Special Mechanics (`FUN_14045d440` / `FUN_14045e1d0`) |
|---:|---|---:|---:|---|---:|---|
| `0` | `Stun` | `0x1e` | `3` | `55, 5372` | 33 | Blocks movement/casting/turning; fires `ActivateCCStateStun`; **WASD tap breakout** (`0x00C4` / `0x00C3`). |
| `1` | `Sleep` | `0x1e` | `0` | `56, 5372` | 1 | Blocks movement/casting (`defaultBreakProbability = 1.0` on server damage). |
| `2` | `Root` | `0xc3` | `4` | `18277, 0` | 25 | Locks translation and jumping (`0x02`, §5.4); `0x40` also suppresses `VectorSlide` (`142`). Allows rotation/casting. |
| `3` | `Disarm` | `0x00` | `0` | `244, 805` | 1 | Hides weapon visual slot `20` (`0x14`, saved in `unit+0x504`); restored by `FUN_14045e1d0` (`0x14045e266`). |
| `4` | `Silence` | `0x00` | `0` | `162, 18654` | 0 | Blocks spell-casting (`Spell4CCConditions`). |
| `5` | `Polymorph` | `0x00` | `0` | `0, 0` | 0 | Paired with `Disguise` (`31`) / `ActionBarSet` (`23`). |
| `6` | `Fear` | `0x04` | `0` | `0, 0` | 0 | Server drives random flee path via `0x0639` + `0x0638` + `0x0636` (or `VectorSlide`). |
| `7` | `Hold` | `0x57` | `0` | `18280, 0` | 1 | Locks position & movement (`0x40` suppresses `VectorSlide`). |
| `8` | `Knockdown` | `0x1e` | `8` | `55, 6501` | 70 | Blocks actions; **Dash-to-recover breakout** after `CCStateAdditionalData.dataInt00` / `GF[614]` (`900` ms) -> C2S `0x015C`. |
| `9` | `Vulnerability` | `0x25` | `0` | `6901, 6305` | 6 | **Moment of Opportunity (MoO):** stuns NPC + purple HP/cast bar + purple damage floaters (`0xf5a2ff`). |
| `10` | `VulnerabilityWithAct` | `0x01` | `0` | `6901, 0` | 2 | MoO visual/damage state (`0xf5a2ff`) while allowing unit to keep acting. |
| `11` | `Disorient` | `0x80` | `11` | `91, 0` | 18 | `FUN_1403a8080` shuffles `world+0x6378[0..3]` (**local WASD scramble**); restored to `{0,1,2,3}` at `0x14045e30c`. |
| `12` | `Disable` | `0x5f` | `0` | `0, 0` | 18 | Full movement/action lock (`0x40` blocks `VectorSlide`). |
| `13` | `Taunt` | `0x01` | `10` | `0, 0` | 30 | `AD.dataFloat00` = damage-reduction mult against non-taunting targets (server-enforced). |
| `14` | `DeTaunt` (*Pacify*) | `0x01` | `5` | `0, 0` | 9 | `AD.dataFloat00` = outgoing damage penalty mult (server-enforced). |
| `15` | `Blind` | `0x00` | `6` | `16537, 16538` | 16 | Plays `FullScreenEffect.tbl` `AD.dataInt00` (`2` or `7`, fallback `GF[615]=2`) in `unit+0x500`; stopped at `0x14045e2d1`. |
| `16` | `Knockback` | `0x1e` | `14` | `0, 0` | 16 | Paired with `ForcedMove` (`effectType 3`) on local unit or `0x0638` on remote/NPC (`AD.dataInt00` = sub-spell ID). |
| `17` | `Pushback` (*Push*) | `0x16` | `17` | `0, 0` | 5 | Paired with `ForcedMove` (`3`) / `0x0638` (`AD.dataInt00` = push spell ID). |
| `18` | `Pull` | `0x1e` | `13` | `0, 0` | 10 | Paired with `ForcedMove` (`3`, mode `3`) / `0x0638` (`AD.dataInt00` = pull spell ID). |
| `19` | `PositionSwitch` | `0x06` | `16` | `0, 0` | 5 | Paired with `ForcedMove` (`3`, mode `8`) / `0x0638` teleport swap. |
| `20` | `Tether` | `0x81` | `9` | `0, 0` | 10 | Clamps local movement within `unit+0x508` (`AD.dataFloat00` or `GF[988]=10m`) of anchor `unit+0x50c` ([0x0881](../protocol/0x0881-UnitTetherAnchor.md)); zeroed at `0x14045e379`. |
| `21` | `Snare` | `0x81` | `0` | `18265, 0` | 78 | `AD.dataFloat00` = slow fraction (`0.05..0.70`); server also updates `MoveSpeedMultiplier` via `0x093A` (`prop[100]`). |
| `22` | `Interrupt` | `0x08` | `0` | `0, 0` | 15 | Cancels active cast/channel (`0x07F9` + `0x0247` kind `19` `CombatLogInterrupted`). |
| `23` | `Daze` | `0x01` | `0` | `0, 0` | 1 | Movement/sprint slow debuff (`Spell4` proc/snare). |
| `24` | `Subdue` | `0x00` | `12` | `0, 0` | 7 | Hides weapon slot `20` like `Disarm` (`unit+0x504`); server spawns collectible weapon unit (`unit+0x80 == 18`, launched `4..8m`/`14m` by `FUN_14045f080`). |
| `25` | `Grounded` | `0x00` | `0` | `0, 0` | 5 | Prevents jump, dash, and movement-tagged spells (`Spell4CCConditions`). |
| `26` | `DisableCinematic` | `0x5f` | `0` | `27251, 0` | 5 | Cinematic/cutscene full unit lock (`0x40` blocks `VectorSlide`). |
| `27` | `AbilityRestriction` | `0x09` | `0` | `0, 0` | 10 | Restricts casts via `Spell4CCConditions`. |

### 5.3 CC Breakout Mechanics & Exact `GameFormula` Constants `[code][table][lua]`

1. **Stun (`0`) Breakout (`CrowdControlGameplay.lua`, `0x00C4` -> `0x00C3`):**
   - **Ordering requirement:** the server **must** send S2C [0x00C4-StunBreakoutDirection.md](../protocol/0x00C4-StunBreakoutDirection.md) (`u8 direction_mask`: `1`=Forward `W`, `2`=Backward `S`, `4`=Left `A`, `8`=Right `D`) **before** `0x087F` + `0x07F4` so `world + 0x6dc8` already holds the required key mask when `FUN_14045d440` fires `ActivateCCStateStun` `[code][lua]`.
   - Every key press/release while stunned sends C2S [0x00C3-StunBreakoutInput.md](../protocol/0x00C3-StunBreakoutInput.md) (`u8 released_mask, u8 held_mask`) `[code]`.
   - `GameFormula[1108]` (`i0 = 250` ms update tick, `f0 = 0.65`, `f1 = 0.75`) configures stun-breakout progress parameters; the exact server progress increment per valid tap is server-side (`[unproven]`). When progress completes, the server sends [0x0880](../protocol/0x0880-UnitCCStateRemove.md) (`cc_state = 0`) + [0x0811](../protocol/0x0811-SpellTargetsRemoved.md) + [0x0247](../protocol/0x0247-CombatLog.md) kind `2` (`CombatLogCCStateBreak`) (and optional [0x0919](../protocol/0x0919-PlayerCounterUpdate.md) `type = 28` `CCBreak`) `[code][table][lua]`.
2. **Knockdown (`8`) Dash Breakout (`FUN_14039eff0` -> `FUN_14039f600`, C2S `0x015C`):**
   - Upon `Knockdown` application, directional Dash recovery is locked out for `CCStateAdditionalData.dataInt00` ms (`AD[16] = 900` ms standard, `AD[90] = 2000` ms heavy) or fallback `GameFormula[614].i0 = 900` ms `[code][table]`.
   - The timer is `unit + 0x4b8` (`FUN_14045de60`, case 8; running while `+0x4c8` is set). Each knockdown that lands starts it again; `0` in the effect's row leaves none `[code]`.
   - After that lockout expires, pressing double-tap or directional Dash (`1`=Forward, `2`=Back, `3`=Left, `4`=Right) runs local Knockdown Dash (`FUN_14039f600`: speed `GameFormula[481].f0 = 11.6` m/s, duration `GF[482].i0 = 600` ms, post-dash lockout `GF[483].i0 = 500` ms, referencing `GF[477..480]` = `Spell4` `28770..28773`) and sends C2S [0x015C-KnockdownBreak.md](../protocol/0x015C-KnockdownBreak.md) (`3b direction 1..4`) `[code][table]`.
   - The server casts the corresponding recovery spell (`effectType 27` `CCStateBreak` `db0 = 8`) and clears `Knockdown` via `0x0880` `[table]`.
3. **CC Combat-Log & Floater Results ([0x0247](../protocol/0x0247-CombatLog.md) kind `1` `CombatLogCCState`):**
   - `CombatFloater.CodeEnumCCStateApplyRulesResult` (`0x140753940`): `0` `Ok`, `1` `InvalidCCState`, `2` `NoTargetSpecified`, `3` `Target_Immune` (`bHideFloater=true`), `4` `Target_InfiniteInterruptArmor` (`bHideFloater=true`), `5` `Target_InterruptArmorReduced`, `6` `Target_InterruptArmorBlocked`, `7` `Stacking_DoesNotStack`, `8` `Stacking_ShorterDuration`, `9` `DiminishingReturns_TriggerCap` `[code]`.

### 5.4 What the Flags Stop: Moving, Jumping, Turning `[code]`

A unit is under a state while the state has a cause: `unit + 0x2d8 + state * 0x10` counts them. Four functions walk the
28 states and answer whether any active one has a bit in its `CCStates.tbl` `flags` (row `+0x10`):

| Function | `flags` | What it stops |
|---|---:|---|
| `FUN_14045e630` | `0x02` | moving and jumping |
| `FUN_14045e5e0` | `0x04` | dealing with a vendor (`FUN_1403d3a60`); `FUN_1403add00` also refuses with it (`0x3c`, `0x3d`) |
| `FUN_14045e6d0` | `0x10` | turning |
| `FUN_14045e680` | `0x40` | `VectorSlide` (§6.2) |

So `Root` and `PositionSwitch` (`0x02` without `0x10`) hold the unit in place and let it turn; every other state with
`0x02` also has `0x10`.

**The controlled unit** (`FUN_1403a25c0`, `unit = world + 0x6490`), each frame:

1. `no_move` is flag `0x02` and `no_turn` flag `0x10`; both are lifted while `world + 0x70a8` is set, the GM free-fly
   toggle ([0x0634](../protocol/0x0634-MovementControlMode.md)), which is not the knockdown break dash
   (`world + 0x78ec`).
2. With both, as for a dead unit (`unit + 0x250`), no input is read: the direction weights (`world + 0x78fc..0x7910`)
   and the double-tap state (`+0x70b4..+0x7130`) are reset, the jump flag (`+0x75d8`) is cleared and the facing stays
   (`local_428` keeps unit `+0x12c0`).
3. Otherwise the keys are read. A move key or autorun moves only without `no_move`. The turn keys (actions 28 and 29)
   and the mouse turn (`FUN_1404daeb0`) set the facing to the camera's only without `no_turn` (`local_454`).
4. With `no_move`, late in the update (`0x1403a5649..0x1403a566d`), the controller's horizontal velocity (`+0x40`,
   `+0x48`) and move (`+0x50`, `+0x58`) are zeroed and "jumping" and "double jumped" (`+0xa0`, `+0xb0`) cleared. The
   vertical velocity (`+0x44`) stays: a unit caught in the air goes on falling.

Around it:

- **Jump.** `FUN_1404d9f20(world, down)`, whose only caller is action 36 (Jump, `0x1404d80cd`), leaves the jump flag as
  it is under flag `0x02`. So a rooted unit does not jump.
- **Autorun** (`DAT_140c89aa0`) is not touched by crowd control: action 40 flips it under any state, and it moves the
  unit again when the state ends. So do keys still held, whose state is the input manager's.
- **Sprint.** `FUN_140398360` asks for the sprint while a move key or autorun is down, held in place or not.
- **Dashes.** `FUN_1403a6590` ends an evade dash (`world + 0x78d8`) under flag `0x02`; `FUN_14039eff0` starts none, but
  tries the knockdown break (§5.3) when `Knockdown` is active.
- `FUN_14039daf0` (face a unit) does nothing under flag `0x10`.

**Every unit's animation** (`FUN_14046cdc0`): the double jump, jump and fall states are told first; then flag `0x02` puts
the state `unit + 0x1344` at `0x27` (idle) whatever the gear, past the landing and the stop. The state's own visual
effect plays its animation over that. Flag `0x10` also turns off the twist toward the target (`unit + 0x1354`).

**PROVISIONAL**: whether the camera turns with the mouse and the turn keys while flags `0x02` and `0x10` hold the unit
(its update was not read for this). The break dash is no exception to step 4: it moves the unit only once the server has
ended `Knockdown` ([forced-movement.md](forced-movement.md) §3.4.3). In Openstar the rule is `openstar-rules` `cc_state`; the headless walk, which has no
counterpart in the client, is dropped under flag `0x02`.

---

## 6. Knockback, Pull, Charge, Leap, Blink, & Vortex Movement `[code][table]`

Client movement authority hinges on `*(int *)(unit + 0xd50)` (`!= 0` on the locally controlled unit, `0` on all remote players and NPCs):
- **`effectType 3` (`ForcedMove`) and `effectType 142` (`VectorSlide`) execute ONLY when `unit + 0xd50 != 0`** (and not seated in a taxi vehicle `type == 9`), streaming the resulting `EntityCommand`s to the server via `FUN_14057a190` -> C2S [0x0637-ClientUnitCommands.md](../protocol/0x0637-ClientUnitCommands.md) `[code]`.
- **S2C [0x0638-UnitCommands.md](../protocol/0x0638-UnitCommands.md) executes ONLY when `unit + 0xd50 == 0`**, driving all NPCs, pets, and remote players (plus the local player while `0x0639 ControlRevoked` has cleared `unit + 0xd50`) `[code]`.

### 6.1 Local `ForcedMove` (`effectType 3`, `FUN_1405d6c10`) `[code][table]`

*(Full parameter derivations, observer recipes, and ability reference are in [forced-movement.md](forced-movement.md).)*

`Spell4Effects` parameters read by `FUN_1405d6c10` (`0x1405d6ce2..0x1405d6e18`):
- `dataBits00` (`int32`, `0..15`): movement mode (geometry jump table `0x1405d7720`, execution jump table `0x1405d7760`).
- `dataBits01` / `dataBits02` (`f32`): `min_distance` / `max_distance` in meters (`FUN_1401ae760(db1, db2)`).
- `dataBits03` (`int32`): `duration_ms` ($T = \text{db3} \times 0.001\,\text{s}$).
- `dataBits04` (`f32`): `arc_gravity` $g_{\text{arc}}$ ($\text{m/s}^2$, used when `db6 == 0`, giving apex height $H = \frac{1}{8} g_{\text{arc}} T^2$).
- `dataBits05` (`uint32` flags): `0x01` = anchor `caster` vs `primary_target`; `0x02` = skip bounding-radius subtraction; `0x04` = face caster; `0x08` = face travel direction (or push source on `modes 1, 4, 12`); `0x10` = force parabolic arc (`bHasArc = 1`); `0x20` = emit `SetVelocityDefaults`/`SetMoveDefaults` (`10, 13`) instead of zero `SetVelocity`/`SetMove` (`8, 11`).
- `dataBits06` (`f32`): `arc_height` $H$ (m; when `!= 0`, overrides `db4` with $g_{\text{arc}} = 8 H / T^2$; clearance height clamped to $\max(H, 2.0\,\text{m})$).
- `dataBits07` (`f32`): yaw offset in degrees (`modes 0, 1, 3, 4, 11, 12` self-facing).
- `dataBits08` (`f32`): yaw spin revolutions over $T$ (`SetRotationTimed` `type 20`, $\omega = \text{db8} \cdot 2\pi / T$).

The 16 modes dispatch to three local movement generators `[code][table]`:

| Modes (`db0`) | Generator Function | Kinematics & Local `EntityCommand`s Sent in C2S `0x0637` | Phase-1 / STL Examples |
|---|---|---|---|
| `0, 1, 2, 7, 8` | `FUN_14039fb30` (**Instant Blink / Teleport**) | Sweeps/snaps immediately to destination (`0` forward blink, `1` backward/offset blink, `8` target snap). Emits `{ SetPlatform(0), SetPosition(dest, blend=0), SetVelocity(0), SetMove(0), [SetRotation] }`. | SS *Gate* (`34355`, mode `0`, `20m`), Medic *Restrictor* (`38279`, mode `1`, `12m`), Medic *Urgency* (`41551`, mode `0`, `20m`) |
| `3, 4, 5, 6, 9, 10` | `FUN_14039fff0 -> FUN_1407bbf40` (**Simulated Path / Parabolic Arc**) | Simulates ground slide or parabolic arc ($g_{\text{arc}} = 8 H / T^2$) through world collision over `db3` ms and locks WASD (`unit+0xdf4 = 1`). Emits `{ SetPlatform(0), SetPositionKeys(3), SetStateKeys(25), SetVelocity(0)/Defaults, SetMove(0)/Defaults, [SetRotationTimed(20) or SetRotation(14)], SetMode(0) }`. | Warrior *Leap* (`48251->48279`, mode `3`, `20m`, `500ms`, `H=4m`), Stalker *Pounce* (`42677`, mode `9`, `250ms`), Engi *Blitz* (`35504`, mode `9`, `H=3m`), STL *Debris Smash* (`26546`, mode `4`) |
| `11, 12, 13, 14, 15` | `FUN_1403a0670` (**Ballistic Jump / Leap**) | Launches live physics controller (`g = 32 m/s^2`, $T = 0.5\sqrt{H}$ when `bHasArc`, $v_{0,y} \mathrel{+}= 16 T$, `+0x88 = 1`). Emits `{ SetPlatform(0), SetPosition(start, blend=0), SetVelocity(v0), SetMove(0), [SetRotation] }` + continuous `0x0637` ticks. | Stormtalon *Storm Leap* (`35347`, mode `11`, `H=37m`), Engi *Urgent Withdrawal* (`34522`, mode `12`, `H=2.5m`), STL Aethros *Twister* (`39648`, mode `13`) |

### 6.2 Continuous Vortex / Wind (`effectType 142` `VectorSlide`, `FUN_1405da630`) `[code][table]`

Active `VectorSlide` effects link into the local controlled unit and are evaluated every physics step in `FUN_1403a25c0` unless the unit has an active CC with `(CCStates.flags & 0x40) != 0` (`Root`, `Hold`, `Disable`, `DisableCinematic`) `[code][table]`:
- `dataBits00 == 0` (**Radial Point Suction / Push**): adds `speed * normalize(p_ref - p_self)` m/s (`dataBits01 > 0` pulls inward toward reference unit; `dataBits01 < 0` pushes radially outward) `[code][table]`.
- `dataBits00 == 1` (**Directional Wind**): adds `speed * forward_vec(ref_unit + 0x1140)` m/s along the reference unit's facing `[code][table]`.
- `dataBits02`: `0` = `caster` is the reference unit; `1` = `primary_target` (or spawned proxy creature, e.g. Engineer *Portable Black Hole* `88034`, `db0=0, db1=4.0 m/s, db2=1`) `[code][table]`.

### 6.3 Remote Units, NPCs, & Server-Forced Local Movement (`0x0638 UnitCommands`) `[code]`

- **NPCs & remote players:** when an NPC leaps, charges, or is knocked back/pulled, the server sends [0x0638-UnitCommands.md](../protocol/0x0638-UnitCommands.md) using the newly resolved [EntityCommand](../protocol/_STRUCTS.md#entitycommand) track bodies:
  - **`CommandPositionPath` (`type 4`):** linear ground charge, pull, or knockback slide along `points[]` at binary16 `speed_half` (`FUN_140781300`).
  - **`CommandPosition7` (`type 7`, `SetPositionBallistic`):** parabolic jump/leap/knockback arc from `start_pos` to `{end_x, end_y, end_z}` over `duration_ms` with vertical `gravity` (`FUN_1407820a0`).
  - **`CommandPosition` (`type 2`):** instant blink/teleport snap.
  - **Rotation commands:** `CommandRotationUnit` (`type 18`, face `target_unit_id`), `CommandVector` (`type 19`, face world position), `CommandRotation20` (`type 20`, timed turn).
- **Server-controlled local player movement:** if the server moves the player without `effectType 3` (e.g. `Fear`, scripted spline, same-zone `Teleport` `65`), it sends [0x0639-ControlRevoked.md](../protocol/0x0639-ControlRevoked.md) -> [0x0638-UnitCommands.md](../protocol/0x0638-UnitCommands.md) (`server_controlled = 1`) -> [0x0636-SetControlledUnit.md](../protocol/0x0636-SetControlledUnit.md) (acknowledged by C2S [0x0635-ControlAck.md](../protocol/0x0635-ControlAck.md), plus C2S `0x063A` when `unit + 0xd58 != 0`) `[code]`.
- **Normal Player Evade Roll:** sends C2S [0x00DE-Dash.md](../protocol/0x00DE-Dash.md) (`GF[419..422]` -> `Spell4 25293..25296`), spending `DashMeter` (`0x0935` `stat = 9`, `UnitProperty2[169..170]`) `[code][table]`.

---

## 7. Shields, Absorbs, Vital Clamping, & Spell Immunity `[code][table][lua]`

### 7.1 Shields & `ShieldOverload` (`effectType 64`) `[code][table][lua]`

- **Shield capacity:** current value via [0x0938-UnitStatInteger.md](../protocol/0x0938-UnitStatInteger.md) (`stat = 20`, fires `RefreshHealthShieldBar` on local player); max capacity & mitigation/regen timings via [0x093A-UnitProperties.md](../protocol/0x093A-UnitProperties.md) (`UnitProperty2[41, 175..179]`; see [regen-and-resources.md](regen-and-resources.md)) `[code][table]`.
- **`effectType 64` (`ShieldOverload`, `FUN_1405da570`):** sets `unit + 0x1604 = 1` (`Unit:IsShieldOverloaded()`) and fires `ShieldsOverloaded(unit, true)` on apply, and `0` / `ShieldsOverloaded(unit, false)` on removal `[code][lua]`. While overloaded, UI frames (`TargetFrame.lua`, `Nameplates.lua`) flash/dim the shield bar, `118 HealShields` floaters are suppressed with `SpellCastFailed(326)`, and the server holds `0x0938(stat=20)` at `0` `[code][lua]`.

### 7.2 Damage Absorption (`effectType 29` `Absorption`) — Two-Message UI Rule `[code][lua]`

`effectType 29` is a base no-op on the client (`0x140b6e240`). Stock UI addons (`TargetFrame.lua:1208`, `Nameplates.lua:1000`, `RaidFrameBase.lua:358`) gate absorb-bar rendering on **`if unit:GetAbsorptionMax() > 0`** before reading `unit:GetAbsorptionValue()` `[code][lua]`:

1. **On absorb grant / stack / refresh:** the server **must** send **both**:
   - S2C [0x093D-UnitStatMax.md](../protocol/0x093D-UnitStatMax.md) with `stat = 22` (`0x16`), `base_value = max_absorb`, `value = max_absorb` (`unit + 0xc9c` -> `Unit:GetAbsorptionMax()`, `FUN_140466510` / `FUN_14064fbe0`) `[code][lua]`; **and**
   - S2C [0x0938-UnitStatInteger.md](../protocol/0x0938-UnitStatInteger.md) with `stat = 22` (`0x16`), `value = current_absorb` (`Unit:GetAbsorptionValue()`, `FUN_14064fb40`), plus optional [0x0247](../protocol/0x0247-CombatLog.md) kind `0` (`CombatLogAbsorption`) `[code][lua]`.
2. **As hits are absorbed:** report `absorbed_amount` in `DamageDescription` (`0x07F4`/`0x07F8`) and update remaining `current_absorb` via `0x0938(stat = 22)` `[code]`.
3. **When all absorb effects expire or break:** send `0x0938(stat = 22, value = 0)` **and** `0x093D(stat = 22, base_value = 0.0, value = 0.0)` (along with `0x0811`/`0x07FE` to remove the buff) `[code][lua]`.

### 7.3 Healing Absorption (`effectType 144`) & Vital Clamping (`effectType 143`) `[code][lua]`

- **Healing Absorption (`effectType 144`):** pairs S2C [0x093D-UnitStatMax.md](../protocol/0x093D-UnitStatMax.md) (`stat = 26`, `unit + 0xcbc` -> `Unit:GetHealingAbsorptionMax()`) with S2C [0x0938-UnitStatInteger.md](../protocol/0x0938-UnitStatInteger.md) (`stat = 26`, `unit + 0x50` -> `Unit:GetHealingAbsorptionValue()`) and [0x0247](../protocol/0x0247-CombatLog.md) kind `35` (`CombatLogHealingAbsorption`); absorbed healing on `10 Heal` is reported in `DamageDescription.absorbed_amount` `[code][lua]`.
- **Vital Clamping (`effectType 143` `ClampVital`):**
  - Upper health clamp: S2C [0x093F-UnitHealthCeiling.md](../protocol/0x093F-UnitHealthCeiling.md) (`unit + 0x248` -> `Unit:GetHealthCeiling()`, fires `RefreshHealthCeiling`; `0` restores `GetMaxHealth()`) `[code][lua]`.
  - Lower health clamp: S2C [0x0940-UnitHealthFloor.md](../protocol/0x0940-UnitHealthFloor.md) (`unit + 0x24c` -> `Unit:GetHealthFloor()`, fires `RefreshHealthFloor`; `0` clears) `[code][lua]`.
- **Spell Immunity (`effectType 32`):** school/beneficial/harmful immunity and invulnerability counters (`unit + 0x510..+0x56f`) are synchronized via S2C [0x08F4-UnitIndexedValue.md](../protocol/0x08F4-UnitIndexedValue.md) (`index 3..5` all spells of school `0..2`, `index 6` invulnerable + target clear, `index 7..9` harmful spells of school `0..2`, `index 10..12` beneficial spells of school `0..2`) `[code][table]`.

---

## 8. Interrupt Armor (`effectType 52` & `UnitProperty2[44]`) `[code][table][lua]`

- **Innate IA threshold:** `UnitProperty2[44]` (`InterruptArmor_Threshold`, `unit + 0x724`, updated via `0x0262` / `0x093A`). Value **`-1`** means **infinite Interrupt Armor** (immune to interrupt/CC armor removal) `[code][table]`.
- **Dynamic bonus max IA (`effectType 52` `ModifyInterruptArmor`):** updated via S2C [0x093D-UnitStatMax.md](../protocol/0x093D-UnitStatMax.md) (`stat = 21`, `unit + 0xc94`). `FUN_14045e720` and `Unit:GetInterruptArmorMax()` (`FUN_140653fc0`) compute `[code]`:
  $$\text{MaxIA} = \begin{cases} -1 & \text{if } \lfloor\text{prop}[44].fValue\rfloor == -1 \\ \lfloor\text{prop}[44].fValue\rfloor + \lfloor\text{*(float *)(unit + 0xc94)}\rfloor & \text{otherwise} \end{cases}$$
- **Current IA value:** updated via S2C [0x0938-UnitStatInteger.md](../protocol/0x0938-UnitStatInteger.md) (`stat = 21`, `unit + 0x4b0` -> `Unit:GetInterruptArmorValue()`). In `FUN_1403d9a60` case `0x15`, incoming values are clamped to `[0, MaxIA]` whenever `MaxIA >= 0` `[code]`.
- **UI & Floater Feedback:**
  - `TargetFrame.lua`, `Nameplates.lua`, and `CastBar.lua` hide the IA badge when `GetInterruptArmorMax() == 0` or `GetInterruptArmorValue() <= 0` (unless `MaxIA == -1`, which draws the infinity symbol), and display the numeric IA count inside the shield badge when `> 0` (turning purple during `Vulnerability` `CCState 9/10`) `[lua]`.
  - Granting IA logs [0x0247](../protocol/0x0247-CombatLog.md) kind `14` (`CombatLogModifyInterruptArmor`); stripping/blocking a CC with IA sends [0x0247](../protocol/0x0247-CombatLog.md) kind `1` (`CombatLogCCState` with `nInterruptArmorHit > 0` and `cc_result = 5` `Target_InterruptArmorReduced` or `6` `Target_InterruptArmorBlocked`, drawn by `FloatText.lua`) `[code][lua]`.

---

## 9. Stealth & Invisibility (`effectType 83/84`, `0x08F5`, `0x08AC`, `0x019F`) `[code][table][lua]`

1. **Wire Messages:** `effectType 83` (`Stealth`) and `84` (`RemoveStealth`) are client no-ops (`0x140b6e240`). The server drives stealth transitions via S2C [0x08F5-UnitStealth.md](../protocol/0x08F5-UnitStealth.md) (`{ unit_id, stealthed }`), plus S2C [0x019F-StanceChanged.md](../protocol/0x019F-StanceChanged.md) when Stalker innate stealth stance changes `[code][table]`. For completely undetected hostile players/creatures outside detection range, the server may also despawn the unit ([0x0355](../protocol/0x0355-UnitDestroy.md)) and re-register ([0x0262](../protocol/0x0262-RegisterWorldUnit.md)) on reveal.
2. **Client Stealth State Machine (`FUN_14047dcf0`, `FUN_140459330`):**
   - `unit + 0x54` holds stealth state: `0` = visible, `1` = fading out (`1000` ms `GF[468].i0` -> `0`), `2` = fading in (`1000` ms `GF[468].i0` -> `3`), `3` = stealthed (`unit + 0x210` = transition start tick) `[code][table]`.
   - Entering stealth (`stealthed = 1`) emits local `CombatLogStealth(bExiting = false)`, auto-clears the local player's target if `unit` is hostile (`GF[771].i0 == 0`, `FUN_14055b0e0` -> C2S `0x0185`), and fires `UnitDestroyed(unit)` for hostile remote units `[code][table][lua]`.
   - Exiting stealth (`stealthed = 0`) emits local `CombatLogStealth(bExiting = true)` and fires `UnitCreated(unit)` for remote units `[code][lua]`.
3. **Render Opacity & Shimmer (`FUN_140459330`, `FUN_14045e9e0`):**
   - Own (the player or the controlled unit): opacity `GameFormula[748].f0 = 0.30`, distortion `GF[753].f0 = 0.50` once in, 0 while it fades. Other units that are not hostile: `GF[466].f0 = 0.50` and `GF[754].f0 = 0.20` `[code][table]`.
   - The opacity is the model's `+0xc8`, which every render state builds on, those of what hangs on it too, so held effects fade with it. A model below 254/255 is drawn translucent and casts no shadow. Its nearest surface alone shows, as in the client's translucent G-buffer. The distortion (the model's `+0xcc`, state `[9]`, [spell-animation.md](spell-animation.md) §5.1) is not drawn by Openstar.
   - Hostile stealthed units present on client: base alpha `GF[467].f0 = 0.30`, modulated by movement speed above `GF[752].f0 = 2.0` m/s via $\text{clamp}((\text{speed} - 2.0) \times 0.10,\; 0.30,\; 0.99)$ (`GF[470]`, `GF[471]`) and hit-damage shimmer (`FUN_14045e9e0`, `GF[954]` / `GF[956]`) `[code][table]`.
4. **Forced Model Invisibility (`0x08AC`):** S2C [0x08AC-UnitVisibility.md](../protocol/0x08AC-UnitVisibility.md) (`unit + 0x214 = 1`) forces model opacity to `0.0` in `FUN_140459330` without stealth refraction/shimmer and refreshes `UnitMiniMapMarkerChanged` if `Creature2.minimapMarkerId != 0` `[code][lua]`.

---

## 10. Client Modifiers vs. Server-Only (`[unproven]`) Boundaries `[code][unproven]`

### 10.1 Summary of Client-Computed vs. Server-Reported Responsibilities `[code]`

| Mechanic | Computed / Applied by Client (`[code]`) | Must Be Sent by Server (`[code]`) |
|---|---|---|
| **Damage / Heal Floaters** | `0x07F4`/`0x07F8` `DamageDescription` -> missile delay (`FUN_140543460`), `138` HP zeroing, `10` `prop[111]` shield split, `118` overload check, crit gibs (`GF[487]`). | `DamageDescription` amounts & `combat_result`; `0x07FB` deflects; `0x092F`/`0x0937`/`0x0938` vitals; `0x0247` log entries. |
| **Auras / Buffs** | `CBuff` creation (`FUN_140717990`), `uiFlags` hiding, `arBeneficial`/`arHarmful`, `CodeEnumSpellClass` dispel/cancel flags, countdown display, `Spell4Visual` model attachment (`FUN_140541130`, `FUN_140578460`; see [spell-visuals-and-beams.md](spell-visuals-and-beams.md)). | `0x07FF`+`0x07F4` (both naming `target_unit_id` for Bucket-1 `targetTypeFlags & 0x02` visuals, **no** `0x07FE` while `VE.flags & 0x04` aura visual lives!) or `0x0262.entries_c8` (`UnitActiveSpell`) on late spawn; `0x0818` (`flags & 0x04`, Bucket-2 `& 0x04` only); `0x0810`/`0x0813` stacks; `0x0812`/`0x080F` timer changes; `0x0811`+`0x07FE` removal. |
| **Crowd Control** | `unit+0x498` rendezvous, VFX/icons, Disarm/Subdue weapon hide, Disorient WASD shuffle, Blind screen FX, Knockdown Dash physics (`GF[481..483]`), Tether clamp (`unit+0x508/+0x50c`). | **Both** `0x087F` and `0x07F4` (`effectType 4`); `0x00C4` before Stun; `0x0881` for Tether; `0x0880` on end/break; `0x093A` snare speed. |
| **Forced Movement** | Local unit (`unit+0xd50 != 0`): `effectType 3` (`ForcedMove` modes `0..15`) & `142` (`VectorSlide`), streaming C2S `0x0637` (`SetPosition` `2`, `SetPositionKeys` `3` + `SetStateKeys` `25`). | Remote/NPC units: `0x0638` (`SetPositionKeys` `3`, `CommandPositionPath` `4`, `SetPositionSpline` `5` + `0x081A`/`0x081B`, `CommandPosition7` `7`); server-forced local moves: `0x0639` + `0x0638` + `0x0636` (see [forced-movement.md](forced-movement.md)). |
| **Absorbs & IA** | UI bar rendering & `0x0938(stat=21)` clamping against `prop[44] + (unit+0xc94)`. | **Both** `0x093D` (`stat 21/22/26` max) and `0x0938` (`stat 21/22/26` current); reset both to `0` on expiry. |
| **Stealth** | `1000` ms fade (`GF[468]`), refraction/speed/damage shimmer, hostile target drop (`GF[771]`), `UnitDestroyed`/`UnitCreated`. | `0x08F5` (`stealthed 1/0`), `0x019F` stance, and `0x0355`/`0x0262` when out of detection range. |
| **Cooldown / Spell Mods** | Local prediction for `55`, `56`, `73`, `90`, `108` and visual overrides `18`, `36`, `75`, `76`, `82`, `95`, `99`. | Authoritative enforcement + `0x0804` / `0x080E` / `0x0914` / `0x0885` when server state diverges. |

### 10.2 Server-Only Spell-Effect Rules (`[unproven]`)

The following decisions are never evaluated in `WildStar64.exe` and must be calibrated on the server from retail logs/captures `[unproven]`:
1. **`Proc` (`14`) & `ForcedAction` (`24`) evaluation:** exact server event-bitmask meanings in `dataBits00`, internal cooldown (ICD) per-caster vs per-target tracking, and RNG roll order `[unproven]`.
2. **`Proxy` (`26`), `ProxyLinearAE` (`19`), `ProxyRandomExclusive` (`96`), & `SummonTrap` (`106`):** server sub-cast scheduling precision, trap arming/proximity tick rate, and target-forwarding flags `[unproven]`.
3. **`SpellDispel` (`53`) tie-break order & power-tier mapping:** while `db2 = 1` (random), `db2 = 2` (most powerful first), and `db5 = 1..3` (low/medium/high power ceiling) are `[table]`-proven, the exact server ordering for `db2 = 0`, `Spell4.stackPriority` -> `db5` tier mapping, `db4`/`db6` flags, and multi-stack count consumption remain server-only (`[unproven]`; see [dispels.md](dispels.md)).
4. **CC Diminishing Returns & Stun Breakout progress:** per-application DR duration step curve (e.g. 100% -> 50% -> 25% -> immune) and reset timer for `CCStateDiminishingReturns.tbl` categories, plus exact stun-breakout progress gained per `0x00C3` tap `[unproven]`.
5. **Multi-absorb consumption priority:** order in which multiple active `effectType 29` (`Absorption`) or `148` (`SharedHealthPool`) effects absorb incoming damage `[unproven]`.
6. **Range/target damage curves (`12`, `33`):** exact distance interpolation curve for `DistanceDependentDamage` (`12`) and per-target split falloff for `DistributedDamage` (`33`, Warrior *Rive*) `[unproven]`.
7. **Ravel encounter scripts (`81` `RavelSignal`, `13` `Script`):** server-side Ravel state machines in open-world quests and Stormtalon's Lair boss scripts `[unproven]`.
