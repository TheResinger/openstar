# Combat: what the server must send for a fight to work and be seen

Derived 2026-11-13 from the client binary (world dispatcher cases, their handlers, the
Lua getters and Apollo event emitters), the client tables (`Spell4`, `Spell4CastResult`, `Spell4Effects`, `SpellCoolDown`) and the
client UI Lua. Capture verification is pending for all of it.

Status marks: **derived** = read from the client code path named; **candidate** = inferred from shape or position, not from a
consumer; **unknown** = not traced.

## The model the client runs

- **Cast object.** One per running spell (0x390 bytes, `FUN_14053c500`; manager `DAT_140c65b70`). A cast the client asked for is
  *pending* under its `client_cast_id` (cast+0x60, the counter the client sends in 0x009A / 0x009B / 0x009D) until the server answers;
  an acknowledged cast lives in a map under the server's `casting_id` (cast+0x5c). Every S2C spell message names the `casting_id`,
  and the client's 0x0801 (cancel) sends it back. States at cast+0x150: 2 casting, 3 executing, 5 finished, 6 results-only.
- **Target node.** Per (cast, unit) the client keeps a node with the stack count, the effect objects and the unit's **buff entry**.
  There is no separate "aura" object and no buff message: *a buff is a cast that still has a target node on the unit.*
- **The UI polls.** Unit frames, cast bars, buff bars and the action bar read unit state through Lua getters every frame
  (`GetHealth`, `IsCasting`, `GetBuffs`, `GetCooldownRemaining`, `IsInCombat`, `IsDead`, ...). Messages only have to put the state
  into the unit; few of them need to fire an event.
- **The client predicts** the global cooldown at cast start and the spell cooldown at execution from its own tables. The server
  corrects with 0x0804.

## One cast, from key press to damage shown

| # | dir | message | status | what happens in the client |
|---|---|---|---|---|
| 1 | - | key press on a bar slot | derived | action executor `FUN_14039eaf0`; client-side checks (`FUN_1403988d0`, `FUN_1403ae8c0`: range, facing, resources, the cooldown list). A failed check fires `SpellCastFailed` locally and nothing is sent. The slot's content comes from [0x019D](0x019D-ActionSet.md), the ability's spell from [0x01A0](0x01A0-AbilityBook.md) |
| 2 | C2S | [0x009A](0x009A-CastAbilitySlot.md) {client_cast_id, slot, target_unit_id, flag} (or 0x009B / 0x009D) | derived | a pending cast object exists; the movement batch was flushed first, so the server has the caster's position |
| 3a | S2C | [0x07FD](0x07FD-SpellStartOwn.md) {client_cast_id, **casting_id**, target, position, yaw, placements} | derived | **accepted.** The pending cast gets its `casting_id` and starts: cast animation and visuals, cast bar (caster's unit+0x1600 = casting_id when the spell has a cast time), and the predicted **global cooldown** (cooldown entry type 0) |
| 3b | S2C | [0x07FC](0x07FC-SpellCastResult.md) {client_cast_id, spell4_id, reason} | derived | **refused.** Pending cast dropped, predicted global cooldown removed, `SpellCastFailed` fires with the `Spell4CastResult` row's text (FloatText prints it) |
| 3c | S2C | [0x07FF](0x07FF-SpellStart.md) {casting_id, spell4_id, root / parent spell, caster, target, position, yaw, placements, 2 flags} | derived | what **other clients** get for the same cast (and what this client gets for casts it did not request): creates and starts the cast object |
| 4 | - | cast time runs | derived | no message. `GetCastElapsed` = client clock - creation time, `GetCastDuration` = cast+0x50 (from `Spell4.castTime`). Threshold abilities get [0x0816](0x0816-SpellThresholdStart.md) / [0x0817](0x0817-SpellThresholdUpdate.md) / [0x0814](0x0814-SpellThresholdClear.md) / [0x0815](0x0815-SpellThresholdCancel.md) (layout derived, arguments partly candidate) |
| 5 | C2S | [0x0801](0x0801-CancelCast.md) {casting_id, reason, flag} | derived | optional: the player cancels. The server answers with step 6b |
| 6a | S2C | [0x07F4](0x07F4-SpellGo.md) {casting_id, flag, position, **targets[]** {unit, flags, stack_count, hit_kind, **effects[]** {effect row, instance id, delay, duration, body}}, placements, missiles, phase} | derived (missile and placement records: layout only) | **the spell executes.** Cast bar ends. Per target a node is created; per effect an effect object. An effect with a [DamageDescription](_STRUCTS.md#damagedescription) body fires the **floating number** (`DamageOrHealingDone`: damage type, amount, shield, absorb, crit) when the local player, controlled unit or a pet is caster or target, and plays the hit reaction. A spell that shows as a buff adds the **buff entry**. The predicted **spell cooldown** (types 1 and 2) starts for the caster |
| 6b | S2C | [0x07F9](0x07F9-SpellFinishWithReason.md) {casting_id, reason, unit, flag} or [0x07FA](0x07FA-SpellFailed.md) {casting_id, reason, u32} | derived | **interrupted / cancelled / failed** instead of executing: visuals stop, cast bar ends, an unexecuted cast gives the global cooldown back. No text by itself |
| 6c | S2C | [0x07FB](0x07FB-SpellTargetResults.md) {casting_id, entries {unit, result, u32}} | derived (result enum beyond 0 unknown) | units the cast did **not** hit: result 0 shows the miss floater |
| 7 | S2C | [0x0937](0x0937-UnitHealth.md) {unit, health, dead_at_zero} for other units, [0x092F](0x092F-PlayerHealth.md) {unit, health, flags} for the local player | derived | **health bars move.** Shield, absorption, interrupt armor: [0x0938](0x0938-UnitStatInteger.md) (stats 20, 22, 21); class resources and focus: [0x0935](0x0935-UnitStatFloat.md); maxima: [0x093A](0x093A-UnitProperties.md) |
| 8 | S2C | [0x0247](0x0247-CombatLog.md) kind 3 `Damage` (4 shields, 6 / 7 multi-hit, 12 heal, 17 deflect, ...) | derived (kind 3 header quirk: capture check) | **combat log window** line. Changes no state; a fight works without it |
| 9 | S2C | [0x089A](0x089A-UnitCombatState.md) {unit, in_combat} for both units | derived | combat stance, `UnitEnteredCombat`; the bars switch to their in-combat look |
| 10 | S2C | [0x07FE](0x07FE-SpellFinish.md) {casting_id} | derived | **the cast object is removed** (result 8 `SpellRemoved`). For a buff spell the server sends this only when the buff is over |
| 11 | S2C | [0x0804](0x0804-SpellCooldown.md) {type, spell4_id, cooldown_id, duration_ms} | derived | optional correction of a cooldown; required for cooldowns the client cannot predict (resets, reductions, cooldowns of spells cast for the player) |

Ordering the client needs: 3a (or 3c) before anything else that names the `casting_id` (unknown ids are silently ignored);
6a before 0x07F8 / 0x07F5 / 0x0812 for its effects; 10 last. Steps 7, 8 and 9 are independent of the cast object and can come at any
time. A minimal visible hit on a creature is: 0x07FD, 0x07F4 (one target, one effect with a damage body), 0x0937, 0x07FE.

## While a spell stays on a unit (buffs, damage over time, auras)

| dir | message | status | purpose |
|---|---|---|---|
| S2C | [0x0818](0x0818-SpellTargetAdded.md) {casting_id, SpellTargetInfo} | derived | the cast starts affecting one more unit: buff appears (`BuffAdded`) |
| S2C | [0x0810](0x0810-SpellTargetStacks.md) {entries {casting_id, unit, stack_count}} | derived | refresh the buff's timer and set its stack count (`BuffUpdated`) |
| S2C | [0x0813](0x0813-SpellTargetStackRemoved.md) {casting_id, unit} | derived | one stack less |
| S2C | [0x0812](0x0812-SpellEffectDuration.md) {casting_id, effect_instance_id, duration_ms, unit} | derived | change an effect's remaining time |
| S2C | [0x080F](0x080F-SpellTargetDurationReset.md) {entries} | derived | recompute buff time from the effect timers |
| S2C | [0x07F8](0x07F8-SpellEffectDamageList.md) {casting_id, effect row, unit, DamageDescription[]} | derived | **ticks** of an effect already on the unit: floaters and hit reactions like an initial hit |
| S2C | [0x07F6](0x07F6-SpellReflectedDamage.md) {casting_id, effect row, target, caster, DamageDescription} | derived | damage outside the target list; the client logs it as `CombatLogReflect` itself |
| S2C | [0x07F5](0x07F5-SpellEffectRemoved.md) {casting_id, unit, effect_instance_id}, [0x07F7](0x07F7-PlayerEffectRemoved.md) | derived | one effect ends early |
| C2S | [0x0802](0x0802-CancelBuff.md) {casting_id} | derived | player right-clicks a `BuffWindow` icon (`spellClass` `14` `BuffNonDispelRightClickOk` or `36` `BuffDispellable`); server replies with `0x0811` (+ `0x07FE` if cast ends; see [dispels.md](../rules/dispels.md)) |
| S2C | [0x0811](0x0811-SpellTargetsRemoved.md) {casting_id, unit ids} | derived | the buff ends on those units (`BuffRemoved`, including dispels & right-click cancels); ends the cast when no target is left |
| S2C | [0x0819](0x0819-SpellTargetEffectsExpired.md) {unit, casting_id} | derived | cast method 10 only: timed effects ran out |
| S2C | [0x087F](0x087F-UnitCCStateSet.md) / [0x0880](0x0880-UnitCCStateRemove.md) | derived | crowd-control state on / off (names of the 28 states in the spec) |

Buff bar fields: `idBuff`, `splEffect` (the spell), `nCount` (= `stack_count`), `fTimeRemaining` (from the longest effect duration,
or for cast method 10 the spell duration). Icon and tooltip come from the spell's own table rows. Beneficial vs. harmful is a spell
property flag, not a message field. A spell with no duration, or with the hide flags, gets no buff entry even though it has a node.

## Unit state a fight changes

| what | message | status |
|---|---|---|
| health | 0x0937 (others), 0x092F (local player); clamped ceiling / floor: [0x093F](0x093F-UnitHealthCeiling.md) / [0x0940](0x0940-UnitHealthFloor.md) | derived |
| shield, absorption, healing absorption, interrupt armor, level | 0x0938 stat 20, 22, 26, 21, 10, 11; max absorb / max healing absorb / bonus max IA: [0x093D](0x093D-UnitStatMax.md) stat 22, 26, 21 | derived (see [spell-effects.md](../rules/spell-effects.md)) |
| focus and class resources | 0x0935 stat 1, 2..9, 23..25 | derived |
| maximum health, shield capacity, ratings | 0x093A | derived |
| stealth, invisibility, tether anchor | [0x08F5](0x08F5-UnitStealth.md), [0x08AC](0x08AC-UnitVisibility.md), [0x0881](0x0881-UnitTetherAnchor.md) | derived |
| in combat | [0x089A](0x089A-UnitCombatState.md) | derived |
| target and primary aggro entry | [0x0908](0x0908-UnitTargetThreat.md) | derived |
| secondary aggro entry (map-only) | [0x090A](0x090A-UnitThreatEntry.md) | derived |
| active target's threat list | [0x0909](0x0909-TargetThreatList.md) | derived |
| unit tag state (tagger unit/group & personal co-tag) | [0x093E](0x093E-UnitTaggerUpdate.md) (`unit+0x124`, `+0x128`, auto-clears `+0x130` on `{0,0}`), [0x0183](0x0183-UnitTaggedByMe.md) (`unit+0x130`), [0x0262](0x0262-RegisterWorldUnit.md) (`+0xdc`, `+0xe0`) | derived |
| dead / alive | 0x088C (and 0x0937 `dead_at_zero`) | derived (two fields candidate) |
| death window & resurrection | [0x01B3](0x01B3-PlayerControlState.md) opens `ShowResurrectDialog`; [0x01AB](0x01AB-ResurrectOptions.md) updates options (`0x01` `WakeHere`, `0x02` `Holocrypt`, `0x04` `SpellCasterLocation`, `0x20` `ExitInstance`, `0x40` `WakeHereServiceToken`); [0x00E4](0x00E4-TargetPlayerResurrectCast.md) starts ally revive; [0x015B](0x015B-CasterResurrectedPlayer.md) offers caster revive; C2S [0x015A](0x015A-ResurrectRequest.md) submits choice | derived / `0x015A` verified (see [death-and-resurrection.md](../rules/death-and-resurrection.md)) |
| experience | [0x01AC](0x01AC-ExperienceGained.md) | derived (one bonus field and the reason list partly unnamed) |
| level-up | 0x0938 stat 10; the client fires `PlayerLevelChange` itself 2 s later | derived |
| a unit's flag words (untargetable, vitals hidden) | [0x0889](0x0889-UnitDisplayFlags.md) | derived layout, few bits named |
| evade | [0x0897](0x0897-UnitEvaded.md) | derived |
| cooldowns | 0x0804, [0x080E](0x080E-SpellCooldownsCleared.md), [0x0914](0x0914-AbilityCharges.md) | derived |
| ability book, action sets, stance | 0x01A0, [0x017B](0x017B-AbilityUpdate.md), 0x019D, [0x00B2](0x00B2-ActionSetCacheClear.md), [0x0169](0x0169-AbilityPoints.md), [0x019F](0x019F-StanceChanged.md) | derived (shortcut type and location enums unknown) |
| momentum floaters | [0x0919](0x0919-PlayerCounterUpdate.md) | type split only |

**What lets a slot be pressed** (the client's own pre-checks before step 2): the slot must hold a shortcut (0x019D), the ability must
be in the book (0x01A0 / 0x017B), no matching cooldown entry may run (0x0804 or predicted), and resources must cover the cost
(0x0935 / 0x0938). The server never has to "enable" a slot.

## Hit results as the UI sees them

- **Hit / critical:** `DamageDescription.combat_result` 2 / 1. Critical makes `bCritical` true in `DamageOrHealingDone` and the crit
  wording in the log. Result 0 (`Avoid`) suppresses the floater and the log line.
- **Deflect:** not a result value. The log has its own entry (0x0247 kind 17 `CombatLogDeflect`); on the unit the miss floater comes
  from 0x07FB result 0.
- **Shield and absorb:** separate amounts in the same DamageDescription (`shield_absorbed_amount`, `absorbed_amount`); the floater
  shows them next to the health damage.
- **Heals:** the same body on a heal effect (`Spell4Effects` effect type 10, or 0x76 for shield heals); the client passes damage
  type 4 / 5 to Lua.
- **Kill:** `killed_target`; with a critical result and enough damage relative to maximum health the target gibs (`UnitGibbed`).
- **Fall and suffocation:** 0x092F flags 0x40 / 0x200 (the only damage numbers that come from a vitals message).

## Telegraphs

Derived 2026-11-21 (`FUN_140542d90`, `FUN_140546e60`, `FUN_140549b90`, `FUN_140549e10`, `FUN_14054b1b0`, `Spell4Telegraph.tbl`, `TelegraphDamage.tbl`; full specification in [telegraphs.md](../rules/telegraphs.md)):

- There is no standalone S2C telegraph message: the client builds and ticks active telegraphs (`world + 0x6340` in `FUN_1403e85d0`) directly from running `CSpellCast` objects (`0x07FF` / `0x07FD` -> `0x07F4` -> `0x07FE` / `0x07F9` / `0x07FA`).
- `FUN_140542d90` skips server-only hit volumes (`(telegraphDamageFlags & 0x140) != 0`), requires `(displayFlags & 0x04) != 0` during `0x07FF`/`0x07FD` (`cast+0x150 == 2`), and requires `(displayFlags & 0x08) != 0` during `0x07F4` (`cast+0x150 == 3`).
- `FUN_140546e60` selects one of four anchoring modes:
  1. **Live unit-following (`FUN_140549b90`):** `(telegraphDamageFlags & 0x5000) == 0` with `targetTypeFlags` `0x01` (caster), `0x00`/`0x02` (primary target), or `0x04` (secondary hit targets) — follows the unit's live position and yaw every frame.
  2. **Cast-start world-locked (`FUN_140549e10`):** `(telegraphDamageFlags & 0x5000) == 0` with **`targetTypeFlags & 0x08`** — locked permanently at `0x07FF.position` (`cast+0x160`) and `0x07FF.yaw` (`cast+0x170`, radians; `0` = `-Z`), never following caster movement or `0x07F4.position` (e.g. Blade-Wind's *Thunder Cross* `Spell4 38786`).
  3. **[SpellPositionA](_STRUCTS.md#spellpositiona)-locked (`FUN_140549e10`):** `telegraphDamageFlags & 0x1000` — locked at `(position, yaw)` in `cast+0x350` matching `SpellPositionA.flags & targetTypeFlags`.
  4. **[SpellPositionB](_STRUCTS.md#spellpositionb)-locked (`FUN_140549e10`):** `telegraphDamageFlags & 0x4000` — locked at `(position, yaw)` in `cast+0x370` keyed by `(telegraph_damage_id = TelegraphDamage.ID, unit_id)`.

## Creature engagement and leaving combat

Derived 2026-11-18 from `WildStar64.exe` (`FUN_1403db7f0`, `FUN_14045bdc0`, `FUN_14045a950`, `FUN_14045bac0`, `FUN_14045c500`, `FUN_14055bac0`, `FUN_14055c0f0`, `FUN_14042e1f0`, `FUN_1403db920`, `FUN_14045ec90`), stock UI Lua (`TargetFrame.lua`, `Nameplates.lua`, `FloatText.lua`), and retail threat addons (`Threat`, `ZThreat`, `ThreatMeter`).

### 1. When a creature engages a player

| # | message | client effect (all **High confidence**, derived from binary) |
|---|---|---|
| 1 | [0x0908](0x0908-UnitTargetThreat.md) `{unit_id = creature, target_unit_id = player, aggro_value = non_zero}` | Inserts `player -> aggro_value` into `creature+0x148` (`FUN_14045bdc0`), forcing `creature:GetDispositionTo(player) == Hostile (0)` even when `creature`'s faction is `Neutral (1)` (hostile nameplate color, tab-targeting, blocked vendor interaction), refreshes the ground selection ring (`world+0x6630`) to `Selection_Hostile_*` if `player` already targets `creature` (`FUN_14055bac0`), or fires `TargetedByUnit` if `player` does not target `creature`. Sets `creature+0x108 = player` (`creature:GetTarget()`, driving `TargetFrame.lua` Target-of-Target and `FUN_14046cdc0` creature facing) and `creature+0x10c = 0`. |
| 2 | [0x089A](0x089A-UnitCombatState.md) `{unit_id = creature, in_combat = 1}` and `{unit_id = player, in_combat = 1}` | Sets `unit+0x2ac = 1` on each (`FUN_14045c500`), unsheathes weapons / enters combat stance, fires `UnitEnteredCombat(unit, true)` (plus `EnteredCombat` for the local player via `FUN_14042e120`), and clears any sit/emote state on the controlled unit via C2S [0x037E](0x037E-Emote.md) (`FUN_1403a2550`). |
| 3 | [0x090A](0x090A-UnitThreatEntry.md) `{unit_id = creature, other_unit_id = playerB, aggro_value = non_zero}` *(multi-player only)* | Adds a secondary combatant (`playerB`) to `creature+0x148` so `creature` turns `Hostile` to `playerB` **without** overwriting `creature+0x108` (`creature:GetTarget()` stays on the tank). Send `0x0908 {creature, new_target, non_zero}` instead whenever `creature` switches primary target. |
| 4 | [0x0909](0x0909-TargetThreatList.md) `{unit_id = creature, threat_unit_ids[5], threat_values[5]}` | Accepted **only** when `creature` equals the viewer's current target (`ctrl+0x108`, reported to the server by C2S [0x0185](0x0185-TargetUnitChanged.md)). Pins `creature+0x108` to slot 0, appends up to four remaining non-zero wire entries, and fires `TargetThreatListUpdated`. Send `0x0908` *before* `0x0909` on target acquisition/switch so `FUN_14055c0f0` sees the updated `creature+0x108`, and send an initial `0x0909` whenever `0x0185` selects an already-engaged creature. |
| 5 | [0x093E](0x093E-UnitTaggerUpdate.md) `{unit_id = creature, tagger_unit_id = player, tagger_group_id = group_or_0}` *(first tap)* | Sets `creature+0x124` and `creature+0x128` (`FUN_14045bcd0`), making `creature:IsTagged()` true (`FUN_1406612c0` unless `Creature2.flags & 0x40000000`), `creature:IsTaggedByMe()` true for `player` and `player`'s party (`FUN_140661360`), `SoundCombatLoop` audible for the tagger's party (`FUN_14062d3f0`), and hard-kill nameplates (`not IsSoftKill()`, `FUN_14045bd30 != 0`) tapped grey for other parties (`Nameplates.lua:653`, `TargetFrame.lua:613`, `FUN_14045bac0`). Secondary players granted co-tag credit without replacing the primary tagger receive unicast [0x0183](0x0183-UnitTaggedByMe.md) `{creature, 1}`. |

### 2. When a creature leaves combat

**Why `0x089A {creature, 0}` alone is insufficient (High confidence, derived from `FUN_14045c500`):** `FUN_14045c500(creature, 0)` sets `creature+0x2ac = 0` and wipes the RB-tree at `creature+0x148` (`FUN_140008410`), **but does not clear `creature+0x108`, does not fire `UnTargetedByUnit`, does not call `FUN_14055bac0` (ground selection ring), and does not clear `world+0x66e8` (`TargetThreatListUpdated`)**. If `creature+0x108` is left pointing at `player`, `creature:GetTarget()` stays stuck on `player` (stale Target-of-Target), a `Neutral` creature's `GetNameplateColor` (`FUN_14045bac0` at `0x14045bc57`) stays hostile red, and `FUN_14046cdc0` keeps facing `player`.

**Order-sensitive sequence when a creature evades / leashes / resets out of combat:**

| # | message | why this order is required by the client handlers (**High confidence**) |
|---|---|---|
| 1 | [0x0897](0x0897-UnitEvaded.md) `{unit_id = creature, kind = 4}` *(evade / leash only)* | Fires `UnitEvaded` (`FUN_1403db920`; `FloatText.lua` shows the evade floater; other `kind` values are ignored). |
| 2 | [0x0908](0x0908-UnitTargetThreat.md) `{unit_id = creature, target_unit_id = 0, aggro_value = 0}` | **Must precede steps 3–5.** Clears `creature+0x108 = 0` and `creature+0x10c = 1`. Because `player` is still non-zero in `creature+0x148` when this arrives, `FUN_14045bdc0` (`0x14045be38..0x14045be70`) fires `UnTargetedByUnit(creature)` if `player` was `creature`'s target and has `creature` selected; if `0x090A` or `0x089A` cleared `creature+0x148` first, `FUN_14045bed0` would return `0` and suppress `UnTargetedByUnit`. |
| 3 | [0x090A](0x090A-UnitThreatEntry.md) `{unit_id = creature, other_unit_id = player, aggro_value = 0}` | Erases `player` from `creature+0x148` and — because `other_unit_id == ctrl->id` (`0x14045be9a..0x14045beab`) — calls `FUN_14055bac0(world)` to switch the ground selection ring (`world+0x6630`) back from `Selection_Hostile_*` to `Selection_Neutral_*` while `player` keeps `creature` targeted (neither `0x0908 {creature, 0, 0}` nor `0x089A {creature, 0}` calls `FUN_14055bac0`). |
| 4 | [0x089A](0x089A-UnitCombatState.md) `{unit_id = creature, in_combat = 0}` | Sets `creature+0x2ac = 0`, exits combat stance, wipes any remaining entries in `creature+0x148` (`FUN_140008410`), and fires `UnitEnteredCombat(creature, false)`. (Also restore vitals via [0x0937](0x0937-UnitHealth.md) / [0x0938](0x0938-UnitStatInteger.md) when resetting.) |
| 5 | [0x0909](0x0909-TargetThreatList.md) `{unit_id = creature, [0,0,0,0,0], [0,0,0,0,0]}` *(to viewers targeting `creature`)* | **Must follow step 2.** Clears `world+0x66e8` and fires `TargetThreatListUpdated(nil, 0, ...)` while `creature` stays selected (if sent before step 2 cleared `creature+0x108`, slot 0 would still emit `(old_target, 0)`). |
| 6 | [0x093E](0x093E-UnitTaggerUpdate.md) `{unit_id = creature, tagger_unit_id = 0, tagger_group_id = 0}` | Clears `creature+0x124 = 0`, `creature+0x128 = 0`, and `creature+0x130 = 0` (`FUN_14045bcd0` at `0x14045bce9`) and sets `creature+0x18a8 = 1`, untagging the live creature and restoring untagged nameplate colors and world activations (`FUN_140482450 == 0`). |
| 7 | [0x089A](0x089A-UnitCombatState.md) `{unit_id = player, in_combat = 0}` *(when `player` has no remaining combat)* | Sets `player+0x2ac = 0` and fires `UnitEnteredCombat(player, false)`. |

- **Single player dropping threat mid-fight (fade / vanish / player death while `creature` stays engaged with others):** send `0x0908 {creature, next_target, non_zero}` (if the dropped player was `creature+0x108`), `0x090A {creature, dropped_player, 0}`, updated `0x0909` to viewers targeting `creature`, updated `0x093E` if tap ownership transfers to the remaining combatant/group, and `0x089A {dropped_player, 0}` if that player has no other engagements.
- **Creature death ([0x0937](0x0937-UnitHealth.md) `dead_at_zero = 1` or [0x088C](0x088C-UnitDeathState.md) `dead = 1`):** `FUN_14045ec90` -> `FUN_14055afc0` automatically deselects/cycles the local player's target (which clears `world+0x66e8` and `world+0x6630` locally), **but does not clear `creature+0x108`, `creature+0x2ac`, `creature+0x148`, or `player+0x2ac`**. Still send `0x0908 {creature, 0, 0}`, `0x089A {creature, 0}`, and (once out of all combat) `0x089A {player, 0}`, **but do NOT send `0x093E {creature, 0, 0}` on death**: dead nameplates/target frames already use dead grey via `unit+0x250 != 0`, whereas `CCalloutManager` (`FUN_140609d70` at `0x140609e0b..0x140609e65`) still reads `creature+0x124 / +0x128 / +0x130` on dead units to gate corpse callouts `0x59`/`0x5a` until [0x0355](0x0355-UnitDestroy.md) despawns the corpse.
- **Unproven without a retail capture:** (1) whether retail servers sent non-zero `aggro_value` as `1` or as raw threat points (client only tests `0` vs non-zero); (2) whether `0x0908` / `0x090A` were area-broadcast or per-viewer; (3) whether retail servers explicitly sent steps 3 and 5 on evade or relied on `0x0908 {creature, 0, 0}` + `0x089A {creature, 0}` alone (leaving a neutral creature's ground ring / threat meter stale until target change).

## Still unknown

1. *(Resolved 2026-11-19 / 2026-11-21)* [SpellPositionA](_STRUCTS.md#spellpositiona) (`cast+0x350`, `telegraphDamageFlags & 0x1000` in `FUN_140546e60`), [SpellPositionB](_STRUCTS.md#spellpositionb) (`cast+0x370`, keyed by `(TelegraphDamage.ID, unit_id)` for `telegraphDamageFlags & 0x4000`), and [SpellMissileInfo](_STRUCTS.md#spellmissileinfo) (`FUN_1405450f0` -> `Spell4ClientMissile.tbl`); trailing `SpellPositionA.unknown_18` (`+0x18`) and `SpellPositionB.unknown_1c` (`+0x1c`) remain `[unproven]` when non-zero (see [telegraphs.md](../rules/telegraphs.md)).
2. `SpellTargetInfo.hit_kind` beyond value 1, `flags` beyond bit 2, `unknown_4`; `SpellTargetResult.result` beyond 0.
3. 0x07FF `unknown_14`, `unknown_48`; the exact roles of `root_spell4_id` / `parent_spell4_id` (named from two uses each).
4. 0x07F4 `unknown_4` (candidate: more executions follow).
5. Which of 0x07F9 / 0x07FA the retail server used for which end of a cast; whether the client sends 0x0801 by itself on movement.
6. Threshold messages 0x0814..0x0817: argument meanings of 0x0816. *(Resolved 2026-11-21: C2S [0x0802](0x0802-CancelBuff.md) is right-click player buff cancellation from `FUN_1405ba010 -> FUN_14039cda0`.)*
7. Stat indices 11, 15, 17, 19 of 0x0935 / 0x0938; the unit-property id list of 0x093A.
8. 0x0247 kind 3's header quirk (a player-involved `CombatLogDamage` loses spell and result): needs a capture check before choosing the
   kind a server sends for ordinary damage.
9. *(Resolved 2026-11-18)* Unit target and threat S2C path: [0x0908](0x0908-UnitTargetThreat.md) sets `unit+0x108` (`Unit:GetTarget()`), `unit+0x10c`, and `unit+0x148` aggro-map entries; [0x090A](0x090A-UnitThreatEntry.md) updates `unit+0x148` without changing `unit+0x108`; [0x0909](0x0909-TargetThreatList.md) populates `world+0x66e8` and fires `TargetThreatListUpdated`.
10. *(Resolved 2026-11-20)* Resurrection: C2S [0x015A](0x015A-ResurrectRequest.md) carries `(unit_id, resurrection_type, option_value)` answering [0x01B3](0x01B3-PlayerControlState.md) / [0x01AB](0x01AB-ResurrectOptions.md); ally revive uses C2S [0x00E4](0x00E4-TargetPlayerResurrectCast.md) -> S2C [0x015B](0x015B-CasterResurrectedPlayer.md); revive completes with `0x092F` + `0x088C(dead = 0, revive_health)` + `0x01B3(is_dead = 0)` (see [death-and-resurrection.md](../rules/death-and-resurrection.md); trailing `0x015B` fields `1..8` remain unread on the client).
11. The reply to 0x0097 (activate / interact casts).

## Evidence

- Event -> opcode map: callers of an event-name string walked up to the functions the dispatcher cases call, and the strings
  reachable from each case (method in [_MACHINERY.md](_MACHINERY.md) section 7); Lua name -> native function: the client's 3492
  luaL_Reg entries (`docs/lua_api_catalogue.md`).
- Structs in `_STRUCTS.md` (SpellTargetInfo .. UnitPropertyValue, CombatLog*).
