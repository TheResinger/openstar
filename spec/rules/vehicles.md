---
title: Client Vehicle, Mount, Seat, Vehicle Bar, and Phase-1 Vehicle Quest Rules (Including World 3460 Novice Tutorial)
status: derived
date: 2026-11-19
client_functions:
  - FUN_140096750
  - FUN_140096850
  - FUN_1401db470
  - FUN_140200220
  - FUN_14021ad60
  - FUN_140247fe0
  - FUN_140248240
  - FUN_1403988d0
  - FUN_14039ac90
  - FUN_14039de90
  - FUN_14039def0
  - FUN_14039df50
  - FUN_14039dfb0
  - FUN_14039e000
  - FUN_14039e130
  - FUN_14039e1a0
  - FUN_14039e210
  - FUN_14039e260
  - FUN_14039e400
  - FUN_14039e4d0
  - FUN_14039f600
  - FUN_1403a0b80
  - FUN_1403a0c50
  - FUN_1403a1510
  - FUN_1403a1600
  - FUN_1403a25c0
  - FUN_1403c0960
  - FUN_1403ea050
  - FUN_1403ea660
  - FUN_140456960
  - FUN_14045e630
  - FUN_14045e680
  - FUN_14045e6d0
  - FUN_14046cdc0
  - FUN_14046f1c0
  - FUN_140479560
  - FUN_14047b5c0
  - FUN_14047b820
  - FUN_14047b9b0
  - FUN_14047ba70
  - FUN_14047bba0
  - FUN_14047bc60
  - FUN_14047be40
  - FUN_14047bea0
  - FUN_14047bf00
  - FUN_14047bf60
  - FUN_14047bfd0
  - FUN_14047c060
  - FUN_14047c0a0
  - FUN_14047c0e0
  - FUN_14047c120
  - FUN_14047c160
  - FUN_1404ce430
  - FUN_1404d8db0
  - FUN_1404dac20
  - FUN_1404daeb0
  - FUN_14050c260
  - FUN_14057a190
  - FUN_14057a2c0
  - FUN_14057a450
  - FUN_14057a630
  - FUN_14057a830
  - FUN_1403968b0
  - FUN_1405b45e0
  - FUN_1405b4780
  - FUN_1405c8040
  - FUN_1405c9b90
  - FUN_1405da180
  - FUN_140649e20
  - FUN_140659010
  - FUN_140661880
  - FUN_140661900
  - FUN_140661980
  - FUN_140661a30
  - FUN_140661ae0
  - FUN_140661b90
  - FUN_1406f6700
  - FUN_1406f6780
  - FUN_1406f7140
  - FUN_1406f7190
  - FUN_1406f71e0
  - FUN_1406f7230
  - FUN_1406f73c0
  - FUN_140702890
  - FUN_140718120
  - FUN_14077fc00
  - FUN_14077fc70
  - FUN_1403a6590
  - FUN_1403c9500
  - FUN_1403c95e0
tables:
  - ActionBarShortcutSet.tbl
  - Challenge.tbl
  - Cinematic.tbl
  - Creature2.tbl
  - Creature2DisplayGroupEntry.tbl
  - Creature2DisplayInfo.tbl
  - GameFormula.tbl
  - InputAction.tbl
  - ModelBone.tbl
  - ModelSequenceBySeatPosture.tbl
  - PathMission.tbl
  - Prerequisite.tbl
  - PublicEvent.tbl
  - Quest2.tbl
  - QuestObjective.tbl
  - Spline2.tbl
  - Spline2Node.tbl
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4ClientMissile.tbl
  - Spell4Effects.tbl
  - Spell4TargetMechanics.tbl
  - SpellEffectType.tbl
  - TargetGroup.tbl
  - Tutorial.tbl
  - TutorialPage.tbl
  - UnitProperty2.tbl
  - UnitVehicle.tbl
  - VirtualItem.tbl
  - World.tbl
  - WorldLocation2.tbl
  - WorldZone.tbl
supporting_opcodes:
  - 0x0096
  - 0x00FB
  - 0x00FC
  - 0x016B
  - 0x016C
  - 0x0174
  - 0x01AF
  - 0x01B0
  - 0x0262
  - 0x0355
  - 0x0634
  - 0x0635
  - 0x0636
  - 0x0637
  - 0x0638
  - 0x0639
  - 0x063A
  - 0x07EA
  - 0x07F4
  - 0x086F
  - 0x087F
  - 0x089B
  - 0x08C7
  - 0x093A
---

# Client Vehicle, Mount, Seat, Vehicle Bar, and Phase-1 Vehicle Quest Rules

This document specifies how `WildStar64.exe` (Build 16042) represents, boards, seats, drives, flies, aims from, and exits vehicles across the **World 3460 Novice Tutorial** (both factions) and **all Phase-1 (L1–20) quests, Path missions, Challenges, and Shiphand expeditions**.

For low-level packet bit layouts, cross-reference [../protocol/_VEHICLES.md](../protocol/_VEHICLES.md), [../protocol/_MOUNTS.md](../protocol/_MOUNTS.md), and [../protocol/_TAXI.md](../protocol/_TAXI.md). Confidence tags follow [README.md](README.md) (`[code]`, `[table]`, `[lua]`, `[candidate]`, `[unproven]`).

> **Protocol Audit Result (`[code]`):** Every vehicle, mount, seat, control-handoff, movement, spline, and vehicle-bar opcode registered in `FUN_14006c290` / `FUN_1403ec6a0` (`0x0096`, `0x00FB`, `0x00FC`, `0x016B`, `0x016C`, `0x01AF`, `0x01B0`, `0x0262`, `0x0355`, `0x0634`–`0x063A`, `0x07EA`, `0x086F`, `0x089B`, `0x08C7`, `0x093A`) already has a verified protocol spec under `protocol/`. Three binary-level client rules uncovered during this derivation (`kind == 7` `0x0262` `owner_unit_id` offset `+0x2b0` & `mount + 0x190` requirement for `prop 191`, and `0x0096` ground-reticle `reticle_mode` dispatch on `kind == 3` vs `kind == 9`) were corrected in place in `protocol/0x0262-RegisterWorldUnit.md`, `protocol/0x0096-CastIndexedAction.md`, `protocol/_VEHICLES.md`, `protocol/_MOUNTS.md`, `protocol/0x086F-VehiclePassengerAdd.md`, and `protocol/0x08C7-VehiclePassengerRemove.md`.

---

## 1. World 3460 Novice Tutorial Vehicles (`Map\NewPlayerExperience` — Both Factions) `[code][table][lua]`

In Build 16042, **both Exile (`faction = 0`) and Dominion (`faction = 1`) new characters** start in **World `3460`** (`assetPath = "Map\\NewPlayerExperience"`, root `WorldZone 4961` *"Nexus Virtuality"*), which replaced the older faction-specific Arkship tutorial maps (`World 1537` `Map\ExileArkShipTutorial` / `World 1019` *The Gambler's Ruin* and `World 1634` `Map\DominionArkShipTutorial` / `World 1060` *The Destiny*, where legacy quests `Q6735`, `Q6993`, `Q6994` used scripted trams) (`[table]`).

World `3460` is divided into **five sequential simulation/docking zones** shared by both factions (`161` `WorldLocation2` rows, `0` `TaxiNode` rows) (`[table]`):

| Stage | `WorldZone` IDs | Zone Name | Exile Quests (`fac = 0`) | Dominion Quests (`fac = 1`) | Vehicle Used? (`[table]`) |
|---|---|---|---|---|---|
| **Part 1** | `4962`, `5966`, `6009`, `6010` | **Rider's Reef** | `Q10513` -> **`Q10527`** (*Navigating Nexus*) | `Q10521` -> **`Q10532`** (*Navigating Nexus*) | **YES (Mandatory)** — **Provisional Hoverboard (`C2=58424`, `UV=411`)** summoned from `Hoverboard Projector` (`C2=73419`) for the ring course |
| **Part 2** | `4963`, `5967` | **Warfare Woods** | `Q10529` -> `Q10518` (*The Face of the Enemy*) | `Q10533` -> `Q10524` (*The Face of the Enemy*) | No (only hostile NPC `Sim-Turret` `C2=73494`/`74862`, `CreationTypeEnum = 13`) |
| **Part 4** *(visited 3rd)* | `4965`, `5969` | **Protostar's Model Skyplot** | `Q10525` (*A Claim to Stake*) -> `Q10540` (*Lots in Store!*) | `Q10526` (*A Claim to Stake*) -> `Q10541` (*Lots in Store!*) | **YES (Optional)** — **Provisional Hoverboard (`C2=58424`, `UV=411`, `1.6x` speed)** from `Hoverboard Dispenser` (`C2=74780`) |
| **Part 3** *(visited 4th)* | `4964`, `5968` | **Solitude of Secrets** | `Q10519` (*Servicing Circuitry*) -> `Q10520` (*Deconstruct the Construct*) | `Q10522` (*Servicing Circuitry*) -> `Q10523` (*Deconstruct the Construct*) | No (on-foot `Primal Manifestation` jump/low-gravity buffs `Spell 85708/86888/86889`) |
| **Part 5** | `5997`, `5998` (Ex), `5999` (Dom) | **Arkship Docking Bay** | `Q10528` (*Bon Voyage*) | `Q10530` (*Bon Voyage*) | No (Departures Terminals `C2=73605/73606/74772/74773` -> Yes/No CSI -> `Cinematic 104`/`103` -> Nexus transfer) |

---

### 1.1 Mandatory Tutorial Vehicle #1 — Part 1 (*Rider's Reef*): `Q10527` / `Q10532` *Navigating Nexus* Hoverboard Course `[code][table]`

After completing the WASD/camera walk tutorial (`Q10513` Exile / `Q10521` Dominion), both factions receive *Navigating Nexus* (`Q10527` Exile, `Q10532` Dominion; `conLevel = 1`, `prereqLevel = 1`, `WorldZone = 4961`) (`[table]`):

| Seq | Exile `Obj` | Dom `Obj` | `type` | `data` | `flags` | `WorldLocation2` (`pos`) | Objective Text (`[table]`) |
|---|---|---|---|---|---|---|---|
| `0` | `21321` | `21352` | `22` (`EnterArea`) | `8540` | `0x00` | `WL 51703` | *"Use 'Space' to jump onto the high platform"* |
| `1` | `21322` | `21353` | `22` (`EnterArea`) | `8540` | `0x21` | `WL 51703` | *"Press 'Space' again while in mid-air to perform a double-jump"* |
| `2` | `21324` | `21354` | `12` (`Interact`) | **`73419`** | `0x03` | `WL 51738` `(1998.06, -989.11, -7812.16)` | *"Right-click the **Hoverboard Projector** or press 'F' to activate it"* |
| `3` | `21323` | `21355` | `22` (`EnterArea`) | **`8560`** | `0x03` | `WL 51734` `(1666.09, -996.95, -7294.75)` | *"Ride your hoverboard through the rings and reach the finish line"* |
| `4` | `21325` | `21356` | `12` (`Interact`) | `73735` | `0x03` | `WL 51734` `(1666.09, -996.95, -7294.75)` | *"Right-click the **Combat Projector** or press 'F' to continue to the Combat Simulation"* |

*(Spinning decorative hologram `C2=73619 'Hoverboard'` `CreationTypeEnum = 10` floats above `C2=73419`, and `C2=73707 'Start Arrow'` / `C2=73610 'Barrier'` mark the start gate; `Tutorial 335` / `TutorialPage 405` displays the *"Provisional Mounts"* popup (`[table]`).)*

#### A. Summon & Aura Chain (`C2=73419` -> `Spell 86744` -> `Spell 85562` + `Spell 85563`) `[code][table]`

1. **Player interaction (`Obj 2`):** Right-clicking or pressing `Interact` (`F`) on **`C2=73419 'Hoverboard Projector'`** (`CreationTypeEnum = 20`, `displayGroupId = 34814`, `spell4IdActivate00 = 86744`, `prerequisiteIdAnimState = 41799`, `flags = 0x11`) casts **`Spell4 = 86744` (*"Summoning Hoverboard"*, `Spell4Base = 61874`)** (`castTime = 1500 ms`, `targetMaxRange = 5.0 m`, `targetMechanicId = 5` single-target) (`[table]`).
2. **Completion of `Spell 86744`:**
   - `Eff 226436` (`order = 0`, `effectType = 7` `Activate`, `targetFlags = 2`): credits `Obj 21324` / `21354` (`type = 12`, `data = 73419`) (`[table]`).
   - `Eff 226437` (`order = 1`, `effectType = 26` `Proxy`, `targetFlags = 1`): casts **`Spell4 = 85562` (*"Hoverboard"*, `Spell4Base = 60704`)** on the player (`[table]`).
3. **Provisional Hoverboard Mount Buff (`Spell4 = 85562`):**
   - **`Eff 224965`** (`order = 0`, `effectType = 36` `SummonMount`, `flags = 0x2` persistent aura, `dataBits = [58424, 411, 0, 62426, 8581, 0]`):
     - On the client, `CSpellEffect_SummonMount::OnApply` (`FUN_1405da180`) reads `dataBits00 = 58424`, writes **`*(u32 *)(player + 0xcc) = 58424`**, and (when `player + 0xd50 != 0` on the local player/controlled unit) writes **`*(u32 *)(world + 0x67b0) = 58424`** (`[code]`). It does **not** spawn a `CUnit` locally — the server spawns and links the mount over the wire (`[code]`).
     - **`dataBits00 = 58424` (`Creature2`):** `'Hoverboard Mount'` (`CreationTypeEnum = 7` **`"Mount"`**, `description = "[PMOUNT] Hover Board Mount - CANNOT CUSTOMIZE"`, `displayGroupId = 29842` -> **`Creature2DisplayInfo 27492`**: `walkLand = 3.0`, `walkWater = 2.25`, `walkHover = 3.0`, `walkAir = 9.0`, **`runLand = 12.8`**, `runWater = 7.5`, **`runHover = 12.8`**, **`runAir = 12.8` m/s**) (`[table]`).
     - **`dataBits01 = 411` (`UnitVehicle` override):** Note that `Creature2[58424].unitVehicleId` defaults to `536` (`flags = 0x84c40`, non-customizable bit `0x4000`), whereas `Eff 224965` explicitly specifies **`unit_vehicle_id = 411`** (`vehicleTypeEnum = 4` **Hoverboard**, `numberPilots = 1`, `pilotPosture00 = 4` HoverBoard, `flags = 0x80c40` = `0x80000` water-skimming `| 0x800 | 0x400 | 0x40`, `waterSurfaceEffectIdMoving/Standing/JumpIn/JumpOut = 9 / 10 / 13 / 14`). Send `unit_vehicle_id = 411` in `0x0262` (both `411` and `536` have identical movement physics; `411` matches `Eff 224965`) (`[table]`).
   - **`Eff 224969`** (`order = 2`, `effectType = 26` `Proxy`, `delayTime = 1 ms`): casts **`Spell4 = 85563` (*"Ability Disable"*, `Spell4Base = 60705`)** on the player (`[table]`):
     - `Eff 224967` (`effectType = 4` `CCState`, `flags = 0x2`, `dataBits00 = 27`): applies **`CCState 27` (`DisableAbilities`)** (`0x087F` + `0x07F4`) so pressing player LAS ability keys `1`–`8` during the hoverboard course is blocked instead of triggering cast auto-dismount (`FUN_14047bfd0`) (`[code][table]`).
     - `Eff 224968` (`effectType = 11` `UnitPropertyModifier`, `flags = 0x2`, `dataBits00 = 134`, `dataBits01 = 1`): sets **`UnitProperty2[134]` (`SafeFall`) = `1.0`** (`0x093A`) so big drops off the reef cliffs deal zero fall damage (`[code][table]`).

#### B. Mandatory Wire Invariant for Tutorial Hoverboard Speed Boosts (`mount + 0x190`, `[code]`)

> **CRITICAL CLEAN-ROOM SERVER RULE (`FUN_1405b45e0`, `[code]`):**
> When spawning the tutorial hoverboard (`C2=58424`, `kind = 7`), the server **MUST** populate the mount's passenger list (`mount + 0x190`) with `(seat_type = 0, seat_index = 0, rider_unit_id = player_id)` — either by sending **[0x086F VehiclePassengerAdd](../protocol/0x086F-VehiclePassengerAdd.md) `{ vehicle_unit_id = mount_id, seat_type = 0, seat_index = 0, passenger_unit_id = player_id }`** after `0x0262` (recommended, as `0x086F` sets **both** `mount + 0x190` and `player + 0xc0..+0xc8` and fires Lua `"Mount"`), or by encoding `(0, 0, player_id)` in `0x0262`'s inline `passengers` array followed by `0x089B` — and **MUST** hand movement control to `mount_id` via **[0x0636 SetControlledUnit](../protocol/0x0636-SetControlledUnit.md) `{ token, mode = 1, unit_id = mount_id }`**.
>
> **Why:** In `FUN_1405b45e0`, when the client computes movement speed for the controlled `kind == 7` mount (`CreationTypeEnum == 7`), it looks up the rider's `MountSpeedMultiplier` (`rider + 0xbbc`, `UnitProperty2[191]`) **only** by calling `FUN_14047b5c0(mount, 0, 0)` on **`mount + 0x190`**! `0x089B UnitMountLink` (`FUN_14045e680`) writes `player + 0xc0 = mount_id` on the rider, **not** `mount + 0x190` on the mount. If `mount + 0x190` is empty, `FUN_14047b5c0` returns `0` and **every Holoring (`84387..85482`), Extra Booster (`85424`), and Skyplot (`86778`) `prop 191` speed boost is silently ignored by the client!**

#### C. Ring Course Physics, Boosters, Premature Dismount, and Finish Line `[code][table]`

1. **Hoverboard (`vehicleTypeEnum == 4`) Movement Capabilities (`[code]`):**
   - **Base speed:** `12.8 m/s` (`DI 27492` `runLand` / `runHover` / `runAir`); out-of-combat sprint (`GF 1072` `datafloat01 = 1.07`) raises unboosted sprint speed to **`13.696 m/s`** (`FUN_1403a25c0`) (`[code][table]`).
   - **Water-skimming:** `UV 411` has `vehicleTypeEnum = 4` and `flags & 0x80000`, so `FUN_14047bf60` returns `1` (skims across Rider's Reef water with surface VFX `9/10/13/14`). No mount is got off by the water itself ([swimming.md](swimming.md) §7) (`[code][table]`).
   - **Airborne double-jump while mounted:** `FUN_1403a25c0` calls `FUN_14039e210(mount)` (`vehicleTypeEnum == 4 || (flags & 0x40000) != 0`), allowing the player to press `Jump` (`Space`) a **second time in mid-air** (`*(u8 *)(world + 0x7984)`) to double-jump between elevated Holorings (`[code]`).
2. **Course Speed Boosts (Applied via `0x093A UnitProperties` on `player_unit_id`, `[code][table]`):**
   - **`C2=73416 'Holoring'`** (`CreationTypeEnum = 0`, `displayGroupId = 33310`, `flags = 0x2031`): flying/riding through a ring triggers **`Spell4 = 85483` (*"Power Boost"*, `maxRange = 20.0 m`)**, which evaluates caster prerequisites (`Prereq 39067, 41732, 41733, 41735`) to apply tiered **`"Accelerate"` (`Spell4Base = 59546`)** for **`6000 ms`** (`[table]`):
     - **Tier 1 (`Spell4 = 84387`):** `Eff 223339` sets `prop 191` (`MountSpeedMultiplier`) = **`1.30x`** (`0x3fa66666` -> `16.64 m/s` run, `17.80 m/s` sprint) + `Eff 224510` casts `Spell4 = 82860` (*"Holoring Safe Fall Proxy"*, `prop 134 SafeFall = 1` for `8800 ms`).
     - **Tier 2 (`Spell4 = 85479`):** `Eff 224683` sets `prop 191` = **`1.50x`** (`0x3fc00000` -> `19.20 m/s` run, `20.54 m/s` sprint) + `Spell 82860`.
     - **Tier 3 (`Spell4 = 85480`):** `Eff 224685` sets `prop 191` = **`1.70x`** (`0x3fd9999a` -> `21.76 m/s` run, `23.28 m/s` sprint) + `Spell 82860`.
     - **Tier 4 (`Spell4 = 85482`):** `Eff 224689` sets `prop 191` = **`2.00x`** (`0x40000000` -> `25.60 m/s` run, `27.39 m/s` sprint) + `Spell 82860`.
   - **`C2=73461 'Extra Booster'`** (`CreationTypeEnum = 10`, `displayGroupId = 39031`, `flags = 0x13031` ground boost pad): triggers **`Spell4 = 85424` (*"Extra Gas"*)**, setting `prop 191` = **`1.50x`** for **`1000 ms`** (`Eff 224499`) + `Spell4 = 82501` (*"Big Speed Boost Safe Fall Proxy"*, `prop 134 = 1` for `3000 ms`) (`[table]`).
3. **Premature Player Dismount (`0x01AF` -> `Spell 85574`):**
   - Because `C2=58424` has `kind == 7` and `UV 411` has `vehicleTypeEnum == 4` (`!= 7`), pressing the `Dismount` keybind (`InputAction 0x25`) or the `Mount` toggle keybind (`InputAction 0xC5`, `GCBar 26` `FUN_14077fc70 -> FUN_14039a040`) sends `C2S 0x01AF VehicleDisembarkRequest` (`FUN_14039e400`) (`[code]`).
   - On premature `0x01AF` before the Finish Line, the server casts **`Spell4 = 85574` (*"Hoverboard"*, `desc = "Hoverboard dismounted - NPEU - Part 1"` -> `Eff 225008` `RavelSignal 29458`)**, removes auras `85562` and `85563`, detaches the player via `0x08C7`, restores control to `player_unit_id` via `0x0636`, destroys `mount_id` via `0x0355`, and leaves `Hoverboard Projector` (`C2=73419`) active so the player can summon a fresh hoverboard (`[code][table]`).
4. **Reaching `Finish Line` (`C2=73595` at `WL 51734`) -> `Spell 86877 'Fanfare'` & Dismount:**
   - Entering the `Finish Line` volume (`C2=73595`, `WL 51734` `(1666.09, -996.95, -7294.75)`) completes `Obj 3` (`21323` Exile / `21355` Dominion), casts **`Spell4 = 86877` (*"Fanfare"*, `Spell4Base = 61984`)**, strips `85562` and `85563`, and dismounts the player (`0x08C7` -> `0x0636(player_id)` -> `0x0355(mount_id)`) (`[table]`):
     - `Eff 226856`: `5000 ms` celebratory visual (`effectType = 17`).
     - `Eff 227325`: `SpellDispel` (`effectType = 80`) stripping up to `5` stacks of `Spell4Base 59546` (*Accelerate*).
     - `Eff 227328` + `Eff 227329` + `Eff 227330`: `1000 ms` `prop 100` (`MoveSpeedMultiplier`) = `0.0`, `ForcedMove` (`effectType = 3`, mode `11` brake), and `1000 ms` `prop 180` (`GravityMultiplier`) = **`10.0`** so an airborne player drops cleanly onto the finish platform (`[table]`).
   - The player then activates `C2=73735 'Combat Projector'` (`Obj 4`, `Spell4 = 87061`: `effectType = 7` + `1000 ms` `effectType = 95` screen/holo transition `14`) to teleport to Part 2 (*Warfare Woods*) (`[table]`).

---

### 1.2 Optional Tutorial Vehicle #2 — Part 4 (*Protostar's Model Skyplot*): `C2=74780 'Hoverboard Dispenser'` `[code][table]`

In Part 4 (`WorldZone 4965 / 5969` *Protostar's Model Skyplot*, visited by both Exiles on `Q10525` -> `Q10540` and Dominion on `Q10526` -> `Q10541`), Carbine placed a Mount Showroom containing static `CreationTypeEnum = 10` display props (`74781` *Woolie*, `74782` *Trask*, `74783` *Equivar*, `74784` *Grinder*, `74785` *Uniblade*, `74786` *Warpig*, `74787` spinning *Hoverboard*, `74788` *Orbitron*, `74789` *Velocirex*) alongside an interactive **`C2=74780 'Hoverboard Dispenser'`** (`CreationTypeEnum = 20`, `desc = "NPEU - Part 4 - BOTH - Hoverboard Dispenser Mount Projector - KLW"`, `spell4IdActivate00 = 86778`, `flags = 0x13093`) (`[table]`):

1. **Activation (`Spell4 = 86778` *"Hoverboard"*, `Spell4Base = 61908`):** Instant cast (`castTime = 0`), `targetMaxRange = 5.0 m` (`[table]`):
   - **`Eff 226541`** (`order = 0`, `effectType = 36` `SummonMount`, `flags = 0x2`, `dataBits = [58424, 411, 0, 62426, 8581, 0]`): spawns the same **`C2=58424 'Hoverboard Mount'`** (`kind = 7`) with **`unit_vehicle_id = 411`** (`vt = 4` Hoverboard, `DI 27492`, base run `12.8 m/s`).
   - **`Eff 226542`** (`order = 1`, `effectType = 7` `Activate`).
   - **`Eff 226559`** (`order = 2`, `effectType = 11` `UnitPropertyModifier`, `flags = 0x2` persistent while aura `86778` is active, `dataBits = [191, 1, 1070386381]`): sets **`UnitProperty2[191]` (`MountSpeedMultiplier`) = `1.60x`** (`0x3fcccccd`) -> **`20.48 m/s` run** (`21.91 m/s` sprinting) across the skyplot (`[code][table]`).
2. **Differences from Part 1:**
   - **No `Spell 85563` (`Ability Disable`)** is applied in Part 4 (`[table]`), so pressing any LAS combat ability (`FUN_14047bfd0`) or `Dismount` (`0x25` / `0xC5`) sends `0x01AF` and dismounts normally (`[code]`).
   - Remember the **`mount + 0x190` invariant** (§1.1.B): `0x086F {mount_id, 0, 0, player_id}` + `0x0636 {token, 1, mount_id}` is required so the `1.60x` `prop 191` modifier takes effect (`[code]`).
   - Activating `C2=73743 'Mission Projector'` (`Spell 87061`, `Obj 21373` Exile / `21376` Dominion) strips `86778`, dismounts, and teleports the player to Part 3 (*Solitude of Secrets*, `WorldZone 5968`) (`[table]`).

---

## 2. Client Vehicle, Mount & Seat Data Tables `[code][table][lua]`

### 2.1 `CUnit` & `CWorld` Vehicle Fields (`[code]`)

| Structure + Offset | Type | Field | Written By | Read By (`[code]`) |
|---|---|---|---|---|
| `rider + 0xc0` | `u32` | `vehicle_unit_id` (`0` when unmounted) | `0x086F`, `0x089B`, `0x08C7`, `0x0262` | `FUN_14039de90..dfb0`, `FUN_14047b5c0..bc60`, `FUN_1405c9b90` |
| `rider + 0xc4` | `u32` | `seat_type` (`0`=Pilot, `1`=Passenger, `2`=Gunner, `3`=Unmounted) | `0x086F` (`FUN_14047b820`), `0x08C7` (`FUN_14047b9b0`) | `FUN_14047bba0` (posture), `FUN_14047bc60` (bone) |
| `rider + 0xc8` | `u32` | `seat_index` (`0..7`) | `0x086F` (`FUN_14047b820`), `0x08C7` (`FUN_14047b9b0`) | `FUN_14047bba0`, `FUN_14047bc60` |
| `rider + 0xcc` | `u32` | Active `SummonMount` `creature2Id` | `CSpellEffect_SummonMount` (`FUN_1405da180`) | Mount spell aura tracking |
| `vehicle + 0x80` | `i32` | `unit_kind` (`Creature2.CreationTypeEnum`: `3`, `7`, `9`) | `0x0262` (`FUN_140456960`) | All `IsInVehicle` / `IsMounted` / `IsTaxi` predicates |
| `vehicle + 0xb8` | `UnitVehicle*` | Resolved `UnitVehicle.tbl` row pointer | `0x0262` (`unit_vehicle_id`, fallback `Creature2.unitVehicleId`) | Seat counts, postures, `vehicleTypeEnum`, `flags` |
| `vehicle + 0x190` | `CArray<12B>` | Passenger entries `{u32 seat_type, u32 seat_index, u32 rider_id}` | `0x0262` inline loop, `0x086F`, `0x08C7` | `FUN_14047b5c0` (`prop 191` lookup in `FUN_1405b45e0`), `FUN_14047ba70` |
| `vehicle + 0x2b0` | `u32` | `owner_unit_id` (**`kind == 7` only** in `0x0262`) | `0x0262` (`0x14045732d`) | Mount owner tracking |
| `world + 0x6490` | `CUnit*` | `controlled_unit` | `0x0636` (`FUN_1403ea660`) | `FUN_1403a25c0` movement tick, `0x0637` sender |
| `world + 0x66e4` | `i32` | Last disembark timestamp (`ms`, `3000 ms` debounce) | `FUN_14039e400`, reset in `FUN_14039e4d0` | `FUN_14039e400` (`0x01AF` sender) |
| `world + 0x67b0` | `u32` | Local player's summoned mount `creature2Id` | `FUN_1405da180` | Mount UI state |
| `world + 0x7040` | `u8` | Local movement authority flag (`1` granted, `0` revoked) | `0x0636` (`=1`), `0x0639` (`=0`) | Suppresses `0x0637` when `0` |

### 2.2 `UnitVehicle.tbl` Schema (`FUN_140247fe0` / `FUN_140248240`, `466` Rows, `ID 1..609`) `[code][table]`

| Offset | Column | Type | Client Usage (`[code][table]`) |
|---|---|---|---|
| `+0x00` | `ID` | `u32` | 14-bit row ID (`0x0262` `unit_vehicle_id`; fallback `Creature2.unitVehicleId` at `Creature2 + 0x168`) |
| `+0x04` | `vehicleTypeEnum` | `u32` | Archetype `0..9` governing physics domain, banking, water-skimming, and disembark lock (§2.3) |
| `+0x08` | `numberPilots` | `u32` | Pilot (`seat_type = 0`) count (`0..1` across all `466` rows) |
| `+0x0c..+0x10` | `pilotPosture00..01` | `u32[2]` | Seat posture enum `0..6` for pilot seats `0..1` |
| `+0x14` | `numberPassengers` | `u32` | Passenger (`seat_type = 1`) count (`0..6`) |
| `+0x18..+0x2c` | `passengerPosture00..05` | `u32[6]` | Seat posture enum `0..6` for passenger seats `0..5` |
| `+0x30` | `numberGunners` | `u32` | Gunner (`seat_type = 2`) count (`0..1` in Build 16042; schema holds `6` postures) |
| `+0x34..+0x48` | `gunnerPosture00..05` | `u32[6]` | Seat posture enum `0..6` for gunner seats `0..5` |
| `+0x4c..+0x58` | `vendorItemPrice`, `localizedTextIdName`, `localizedTextIdTooltip`, `buttonIcon` | `u32`, `u32`, `u32`, `wstring` | Mount collectible / UI tooltip metadata |
| `+0x60` | `flags` | `u32` | Bitmask (§2.4) |
| `+0x64` | `soundEventIdTakeoff` | `u32` | Played by `FUN_14039e4d0` when boarding a `kind == 9` taxi |
| `+0x68` | `soundEventIdLanding` | `u32` | Landing sound event ID |
| `+0x6c..+0x78` | `waterSurfaceEffectIdMoving/Standing/JumpIn/JumpOut` | `u32[4]` | Water surface VFX IDs (e.g. `9, 10, 13, 14` on hoverboards `UV 411, 536, 587`) |

### 2.3 `UnitVehicle.vehicleTypeEnum` (`0..9`) — Complete Client Dispatch `[code][table]`

| Enum | Rows | Archetype | Exact Client Code Predicates & Physics Effects (`[code]`) | Phase-1 / Representative Examples (`[table]`) |
|---|---|---|---|---|
| `0` | `323` | **Ground / Walker / Turret** | Standard ground physics; default `Medium` posture unless overridden. | `Protostar Cloner Probe` (`UV 385`), `Projectionbot` (`UV 389`), `Spirit Vind` (`UV 417`), `Copperworth Farmbot` (`UV 396`), `Runt` (`UV 413`), `Exile Stinger` (`UV 288`), `Standard Equivar` (`UV 1`) |
| `1` | `75` | **Bike / Speeder** | `FUN_14046cdc0` (`(0x10a >> vt) & 1 != 0`) blends bike turn-banking sequences `0xa4`/`0xa5`. | `Mark IX Rocket Bike` (`UV 317`), `Explosive Mammodin` (`UV 352`), `Maintenance Probe` (`UV 400`), `Exile Precession Bomber` (`UV 258`), `Lifty the Lifter` (`UV 597`), `Uniblade`/`Grinder` (`UV 167`) |
| `2` | `32` | **Air / Flyer** | `FUN_14039e130` returns `1` (`vt` in `{2, 3, 7}`) -> **3D air movement domain** (`uVar27 = 3` in `FUN_1403a25c0`, reading `walkAir`/`runAir` and pitch/vertical thrust). | `Fire Suppressor` (`UV 397`), `Wings of a Gribbon` (`UV 402`), `Maintenance Drone` (`UV 488`) |
| `3` | `1` | **Flying Hoverbike** | Passes **both** `FUN_14039e130` (3D air domain) and `(0x10a >> vt) & 1` (bike banking `0xa4`/`0xa5`). | `Chua Modified Hoverbike` (`UV 409`, `C2=32530` Ellevar Settler payoff) |
| `4` | `16` | **Hoverboard** | `FUN_14047be40`/`14047c060` (`L"bIsHoverboard"`); **water-skimming** (`FUN_14047bf60`); sends no `0x01AF` when wedged, as other `kind 7` do (`FUN_1403a25c0`); **airborne double-jump** (`FUN_14039e210`); skips indoor mount capsule expansion (`FUN_14039e4d0`); hoverboard jump/lean sequences (`0x1526`/`0x1527`/`0xf5`/`0xf6`). | Tutorial/personal `Hoverboard Mount` (`UV 411, 536, 587`), Ellevar `Ikthian Crawler Disc` (`UV 434..441`) |
| `5` | `10` | **Shuttle / Dropship** | `GameLib.CanDisembarkVehicle()` (`FUN_140702890`) returns `false`; shuttle pitch/roll blends `0xf8`/`0xf9` (`FUN_14046cdc0`, `FUN_14046f1c0`). | `DTA Dropship` (`UV 335`), `Shiphand Shuttle` (`UV 168..170`) |
| `6` | `1` | **Glider** | `FUN_14047bf00`/`14047c0e0`: forces attachment bone `0` (`FUN_14047bc60`); W/S keys adjust glide throttle `world + 0x7914`; skims water (`FUN_14047bf60`); **touching ground (`local_410 != 0`) auto-sends `0x01AF`** (`FUN_1403a25c0`). | `UV 487` (`C2=49192`) |
| `7` | `3` | **Starship / Airship (Locked Flight)** | `FUN_14039e1a0`/`14047c120`: **blocks `0x01AF` disembark** (`FUN_14039e400`), **blocks spell-cast auto-dismount** (`FUN_14047bfd0`), **forces continuous mouse-look steering** (`FUN_1404dac20`, `FUN_1404daeb0`), 3D air domain (`FUN_14039e130`), water-skim (`FUN_14047bf60`). | Housing Helipad `Dominion/Exile Airship` (`UV 491`, `UV 557`), Zero-G Ship (`UV 470`) |
| `8` | `3` | **Tank / MechWalker** | `(0x10a >> vt) & 1` blends tank banking sequences `0x10b`/`0x10c` (`FUN_14046cdc0`). | Winterfest `Protostar Snowtron 9000` (`UV 583`, `C2=70611/70852/70853`) |
| `9` | `2` | **Special Creature Mount** | `FUN_14047bea0`/`14047c0a0` special idle transition in `FUN_14046cdc0`. | `Kroggenbull` / `Snarfelynx` (`UV 578`, `UV 586`) |

### 2.4 `UnitVehicle.flags` (`+0x60`) — Client-Tested vs. Server-Only Bits `[code][table]`

| Bit / Mask | Provenance | Client Reader / Meaning |
|---|---|---|
| `0x00100` (bit 8) | **`[code]`** | `FUN_1403a25c0` (`line 5188`): **Disables jumping** while controlling the vehicle (`Mark IX Rocket Bike` `UV 317`, `Explosive Mammodin` `UV 352`, `Maintenance Probe` `UV 400`, `Copperworth Farmbot` `UV 396`, `Wings of a Gribbon` `UV 402`, `Maintenance Drone` `UV 488`, `Defense Turret` `UV 482`). |
| `0x00400` (bit 10) | **`[code]`** | `FUN_1403a6590` -> `FUN_1403c95e0` -> `FUN_1403c9500`: **Subzone mount/vehicle restriction check** on zone/subzone transitions — walks enclosing `WorldZone.flags` (`0x10`/`0x100` for `vt` in `{0, 1, 4, 8, 9}`, `0x40`/`0x200` for `vt == 6` Glider, `0x80`/`0x400` for `vt == 7` Starship) and auto-sends `0x01AF` when disallowed (`UV 1, 167, 411, 536, 568, ...`). See [mounts-and-taxis.md](mounts-and-taxis.md). |
| `0x00800` (bit 11) | **`[code]`** | `FUN_14047c160` predicate (`flags & 0x800`; unreferenced in Build 16042 `.text`). Present on `UV 317, 352, 385, 397, 398, 400, 402, 411, 413, 417, 508`. |
| `0x02000` (bit 13) | **`[code]`** | `FUN_14047b820` / `FUN_14047b9b0`: marks `vehicle + 0xd00 = 1` (visual/model dirty) whenever **any** seat (`0`, `1`, or `2`, not just pilot) adds or removes a passenger (`UV 317, 407, 414, 418, 419, 541, 571..577`). |
| `0x04000` (bit 14) | **`[code]`** | `FUN_1404ce430`: disables mount flair customization in UI (`bCanCustomize = (~flags >> 14) & 1`, e.g. `UV 536` vs `UV 411`). |
| `0x40000` (bit 18) | **`[code]`** | `FUN_14039e210`: grants **hoverboard movement & airborne double-jump** in `FUN_1403a25c0` even when `vehicleTypeEnum != 4` (e.g. `w1627` Shiphand *Rage Logic* speeders `UV 407, 471, 472` and personal mounts `UV 1, 167, 597`). |
| `0x80000` (bit 19) | **`[code]`** | `FUN_14047bf60` / `FUN_1403a25c0`: **Water-skimming** — keeps the vehicle riding on top of water surfaces (`UV 411, 536, 587, 597, 608, 609`). |
| `0x00001..0x00080`, `0x00200`, `0x01000`, `0x08000`, `0x20000`, `0x100000` | **`[unproven]`** | Never masked by client `.text` functions (`[code]`). Server-side flags governing rider visibility/hiding (note disguise/probe vehicles `UV 352, 400, 402, 417, 508, 588` share `0x01 | 0x04 | 0x08 | 0x40 | 0x80`), combat/damage forwarding, and despawn-on-exit policy. Note: to hide a rider visually on the client when seated inside an enclosed probe/creature, the server either omits attaching a visible rider or applies a disguise/scale/visibility state; `0x086F` itself always attaches the rider model to the bone returned by `FUN_14047bc60` (`[code]`). |

### 2.5 Seat Postures (`ModelSequenceBySeatPosture.tbl`, `30` Rows) & Attachment Bones (`ModelBone.tbl`) `[code][table]`

1. **Seat Posture Lookup (`FUN_14047bba0` -> `FUN_1401db470`):**
   - `FUN_14047bba0(rider)` returns `7` when unmounted (`rider + 0xc0 == 0`), else looks up `pilotPosture[seat_index]`, `passengerPosture[seat_index]`, or `gunnerPosture[seat_index]` on `vehicle + 0xb8` (returning `0` if `seat_index` exceeds `numberPilots`/`numberPassengers`/`numberGunners`) (`[code]`).
   - `FUN_1401db470` loads all `30` rows of `ModelSequenceBySeatPosture.tbl` (`ID 1..30`, remapping base stand/jump/walk/cast sequences such as `150` Idle, `156` Mounted Idle -> `1572` Narrow/Med/Wide, `1894` Bike, `5400` HoverBoard, `7708` Glider, `7837` Tank; `157`/`1283`/`1472..1475` -> `7586` Narrow/Med/Wide, `7564` Bike, `7557` HoverBoard, `7840` Tank).
   - **Column Swap in `FUN_1401db470` (`lines 293–298`, `[code]`):** `lVar5 + 8` (`modelSequenceIdNarrow`) is stored into posture slot **`1`** (`DAT_140d2ecf4`), while `lVar5 + 0xc` (`modelSequenceIdMedium`) is stored into posture slot **`0`** (`DAT_140d2ecf0`)! Slots `2..6` map in table order (`2 = Wide`, `3 = Bike`, `4 = HoverBoard`, `5 = Glider`, `6 = Tank`) (`[code][table]`).
2. **3D Attachment Point Selection (`FUN_14047bc60` + `ModelAttachment.tbl`, `[code][table]`):** the rider's model is hung (model `+0x380`, `FUN_140459330`) from an attachment point of the vehicle's, by its `ModelAttachment.tbl` ID. *(Correction: an earlier reading took the ids for `ModelBone.tbl`'s, gave every seat a point, and misread the passengers' table at `0x140b670d8`.)*

| Vehicle | `seat_type` | `seat_index` | `ModelAttachment.tbl` ID |
|---|---|---|---|
| `vehicleTypeEnum == 6` (Glider) | any | any | none: the vehicle's own place |
| `kind == 7` | `0` (**Pilot**) | `0` | **`66`** `MOUNT_PLAYER` |
| `kind == 7` | any other | any | none |
| `kind == 3`, `9` | `0` (**Pilot**) | `0` | **`19`** `PILOT` if the vehicle's model has it, else `66` |
| `kind == 3`, `9` | `1` (**Passenger**) | `0`..`5` | `20` `PASSENGER01`, `129`, `130`, `131`, `132`, `133` |
| `kind == 3`, `9` | `2` (**Gunner**), or an index past these | any | none |

3. **What a rider plays (`FUN_14046cdc0`, `[code]`):**
   - On a **hoverboard** (`unit + 0x1390`) the rider's state, gear (`+0x1320`) and lean (`+0x1328`) are its platform's (`FUN_1405b5070`, its end), so it picks the sequences the board would, each then replaced by its posture's column (`150 -> 5401`, `152 -> 7553`, `166 -> 7550`, `167 -> 7549`, `1589 -> 7554`, ...). Getting on plays `5414` `Board_Mount` once (state 4), getting off `5415` `Board_Dismount` (state 5), and coming to a stand `5419` `Board_Stand_Stop` (state `0x28`). A run starts at once and cuts the jump on short; standing it plays out. The board under its feet comes and goes with 0x0905 in the middle of these, which changes the model's items and not what it plays.
   - On **anything else** it sits (state 0, `FUN_14046ee00`) until the vehicle moves (`+0x1070 & 2`) in gear 3 or more, sets off once (state 1, `FUN_14046ef40`) and rides (state 2, `FUN_14046f080`). By `vehicleTypeEnum`: `0` by posture, medium `1579 / 1608 / 1582`, narrow `1578 / 1609 / 1581`, wide `1580 / 1610 / 1583`; `1` and `3` `1894`; `5` `7592`; `6` `7715`; `8` `7837`; `9` `167 / 166 / 167`; the others the medium ones. Off it, `1611` `Default_Mount_Dismount` once (state 3).

---

## 3. Entering and Leaving a Vehicle: Messages, Control Handoff, Seats & Vehicle Action Bar `[code][table][lua]`

### 3.1 Four Client Entry Patterns `[code][table]`

1. **Direct World Click on a Vehicle (`ActivationType 0x1B` `"Vehicle"` -> `C2S 0x01B0`):**
   - `FUN_140479560` enables `ActivationType 0x1B` on a target unit when: (a) `IsVehicleUnit` (`kind` in `{3, 7, 9}`), (b) **`kind != 7`** (personal mounts cannot be click-boarded), (c) unit is non-hostile to `local_player`, and (d) `FUN_14047ba70(vehicle)` finds at least one unoccupied Pilot, Passenger, or Gunner seat in `vehicle + 0x190` vs `UnitVehicle` (`[code]`). (The server can also force bit `27` = `0x08000000` via [0x07EA SetInteraction](../protocol/0x07EA-SetInteraction.md).)
   - Right-clicking / pressing `F` invokes `FUN_14039e260(vehicle_id)`, which validates `vehicle != NULL`, `local_player != NULL`, `IsVehicleUnit(vehicle)`, and `*(u32 *)(local_player + 0xc0) == 0` (not already mounted), then sends **[0x01B0 VehicleBoardRequest](../protocol/0x01B0-VehicleBoardRequest.md) `{ vehicle_unit_id = vehicle_id, seat_type = 3, seat_index = 0 }`** (`seat_type = 3` means *"server chooses best open seat"*) (`[code]`).
2. **Activatable Controller / Prop / Quest NPC (`ActivationType 0x00` `"Generic"` / `0x02` `"Spell"` / Quest Giver):**
   - Used by most Phase-1 quests (`Q10527/10532` `Hoverboard Projector` `73419` -> `Spell 86744`; `Q4670` `Mark IX Rocket Bike` prop `17195` -> `Spell 39310`; `Q6673` `Fire Suppressor` `30875` -> `Spell 1817`; `Q6346/6440` `Projectionbot Supply` `29491/28231` -> `Spell 1817`; `Q6889` `Spiderbot Controller` `32564` -> `Spell 36063`; `Q5444` dialog with `Engineer Biba` `10749`; `Ch511` `Runt` `33486` -> Yes/No CSI `Spell 54654`) (`[table]`).
   - Client sends normal interaction/cast (`0x0174` / `0x022F`), and on cast completion the server spawns (or reuses) the vehicle and seats the player (`[code][table]`).
3. **Spell-Driven Vehicle/Mount Summon (`SpellEffectType 6` vs `SpellEffectType 36`):**
   - **`SpellEffectType 6` (`SummonVehicle`):** `FUN_140718120` binds base no-op `CSpellEffect` (`vtable 0x140ac98d8`) — **100% server-driven** (`dataBits00 = creature2Id`, `dataBits01 = unitVehicleId`, `dataBits02 = autoBoard`, e.g. `Spell 39310` & re-summon `Spell 29420` -> `[22404, 317, 1]`) (`[code][table]`).
   - **`SpellEffectType 36` (`SummonMount`):** `FUN_1405da180` records `dataBits00` (`creature2Id`) at `unit + 0xcc` and `world + 0x67b0`; server spawns the `kind == 7` (or `kind == 3` in legacy `Spell 30768`) mount and links the rider (`[code][table]`).
4. **Pseudo-Vehicle Player Disguise + Action Bar (`SpellEffectType 31` + `SpellEffectType 23`):**
   - Used by stationary cannons, suits, and shared-body probes (`Q4761` `Spell 28129` -> `ABSS 165`; `Q6794` `Spell 35271` -> disguise `31377` + `ABSS 334`; `Q7618` `Spell 40526` -> disguise `37734` + `ABSS 354/355`; `Q10034/10035` `Spell 80397/83529` -> `ABSS 1639/1646`). No separate `CUnit`, `0x086F`, or `0x0636` swap occurs; `player + 0xc0` remains `0`, and `0x016C` (`bar_index = 0`, `unit_id = player_id` or `0`) displays `VehicleBar` with `shortcutType = 6` player-cast spells (`[code][table]`).

### 3.2 Canonical Server Enter Packet Sequences `[code][lua]`

#### Case A — Player-Piloted Vehicle (`kind == 3`, e.g. `Q4670` Rocket Bike, `Q5444` Mammodin, `Q6346/6440` Probe, `Q7023` Spirit Vind)

1. **`S2C 0x0262 RegisterWorldUnit`** (`unit_kind = 3`, `creature2_id`, `unit_vehicle_id`, **`maxHealth > 0` and `health > 0`**, initial position/yaw).
   - **Mandatory `TargetFrame.lua` Rule (`[lua][code]`):** When `Unit:IsInVehicle()` is `true` (`vehicle->kind == 3`), `TargetFrame.lua:479–503` swaps the primary player unit frame to `vehicle` and hides the entire frame if `maxHealth == 0 && health == 0`! Always send `maxHealth > 0` on `kind == 3` vehicles.
2. **`S2C 0x086F VehiclePassengerAdd`** `{ vehicle_unit_id, seat_type = 0, seat_index = 0, passenger_unit_id = player_unit_id }`.
   - Inserts `(0, 0, player_unit_id)` into `vehicle + 0x190`, sets `player + 0xc0..+0xc8`, resets `world + 0x66e4 = clock - 3000` (`FUN_14039e4d0`), and fires Lua `"Mount"(1)` (`[code]`).
3. **`S2C 0x0636 SetControlledUnit`** `{ token, mode = 1, unit_id = vehicle_unit_id }`.
   - Sets `world->controlled_unit = vehicle` (`world + 0x6490`) and `world + 0x7040 = 1`; client replies `C2S 0x0635 ControlAck { token }` and immediately streams `C2S 0x0637 ClientUnitCommands` for `vehicle_unit_id` (`[code]`).
4. **`S2C 0x016C ActionBarShortcutBar`** `{ bar_index = 0, shortcut_set_id = <ABSS_ID>, unit_id = vehicle_unit_id }` (or `0x016B ActionBarShortcutDynamic` with `bar_index = 0`, `count <= 6`).

#### Case B — Spline-Driven Transport or Armed Bomber (`kind == 9` or Spline-Driven `kind == 3`, e.g. `Q6673`, `Q4767`, `Q4930`, `Q6634`)

1. *(If player was mounted on a personal `kind == 7` mount, dismount them first!)*
2. **`S2C 0x0262 RegisterWorldUnit`** (`unit_kind = 9` for unarmed/self-cast transports like `Q6673` `ABSS 294`; **`unit_kind = 3` with `maxHealth > 0` when `ABSS` uses ground-reticle `targetType == 4` spells like `Q4767` `ABSS 161`** — see §3.4!).
3. **`S2C 0x086F VehiclePassengerAdd`** `{ vehicle_unit_id, seat_type = 1 (or 0), seat_index = 0, passenger_unit_id = player_unit_id }`.
4. **`S2C 0x0639 ControlRevoked`** `{}` — clears `world + 0x7040 = 0` so the client stops streaming `0x0637` for the carried player (`[code]`).
5. **`S2C 0x0638 UnitCommands`** on `vehicle_unit_id` carrying `EntityCommand` `5` / `6` / `16` / `17` (`CommandPositionSpline` referencing `Spline2.tbl` ID or inline waypoints) (`[code]`).
6. *(If armed, e.g. `Q4767` `ABSS 161` or `Q6673` `ABSS 294`):* **`S2C 0x016C ActionBarShortcutBar`** `{ bar_index = 0, shortcut_set_id, unit_id = vehicle_unit_id }`.

#### Case C — Personal / Provisional Mount (`kind == 7`, e.g. Tutorial `C2=58424`, `Q5552` Lucy `C2=13054`, `Q10611/10613` Cargo Racer `C2=75735`)

1. **`S2C 0x0262 RegisterWorldUnit`** (`unit_kind = 7`, `creature2_id`, `unit_vehicle_id`, `owner_unit_id = player_unit_id` -> `mount + 0x2b0`).
2. **`S2C 0x086F VehiclePassengerAdd`** `{ vehicle_unit_id = mount_id, seat_type = 0, seat_index = 0, passenger_unit_id = player_unit_id }` (populates `mount + 0x190` for `prop 191` speed!).
3. **`S2C 0x0636 SetControlledUnit`** `{ token, mode = 1, unit_id = mount_id }`.
   - **Post-Mount Indoor Space Check (`FUN_14039e4d0`, `[code]`):** On receiving the mount link for `kind == 7`, `FUN_14039e4d0` immediately tests whether the mount's collision capsule fits at the current world position (skipping capsule expansion when `vehicleTypeEnum == 4` Hoverboard) and auto-sends `0x01AF` if blocked by a low ceiling/wall!

### 3.3 The Vehicle Action Bar (`VehicleBar`, `bar_index = 0`) `[code][table][lua]`

In `ActionBarFrame.lua` (`lines 193–204, 307–336, 408–428`) and `ActionBarFrame.xml` (`lines 125–183`) (`[lua][code]`):
- `bar_index = 0` is the **6-slot `VehicleBar`** (`ActionBarButton` slots `0..5`, bound to hotkeys `1`–`6` via `GCBar` `28..33`).
- Whenever `0x016C` (`shortcut_set_id != 0`) or `0x016B` (`count > 0` with nonzero `object_id`) populates `bar_index = 0`, `ActionBarFrame` hides the player's normal `ActionBarContainer` (LAS + innate + gadget/potion) and shows `VehicleBar`. Clearing `bar_index = 0` (`0x016C` with `shortcut_set_id = 0` or `0x016B` with `count = 0`) restores the player's normal LAS (`[code][lua]`).
- **Hidden XML Dismount Button Trap (`[lua]`):** In `ActionBarFrame.xml:174`, `VehicleBar`'s dedicated `<Window Name="Dismount" ... Visible="0">` button is hardcoded `Visible="0"` and never shown by `ActionBarFrame.lua`! Therefore, a rider can only click-exit from the bar if one of the 6 `ActionBarButton` slots contains an exit shortcut (`GCBar 8` or an exit spell like `1527`/`77161`/`36826`), or by pressing their `Dismount` keybind (`InputAction 0x25`). For 1-slot sets that omit `GCBar 8` (such as `Q4670` `ABSS 320`), the server may optionally send `0x016B` adding `{ shortcut_type = 3, object_id = 8 }` in slot `1` if a clickable exit button is desired (`[lua][table]`).

| `shortcutType` | `object_id` | Caster Unit (`FUN_1405c9b90`, `[code]`) | Wire Packet Sent on Click / Hotkey (`[code]`) |
|---|---|---|---|
| **`7`** (`VehicleBar` spell) | `Spell4.tbl` ID | `attached_vehicle` (`local_player + 0xc0`) iff `kind == 3` or `kind == 9` (`0x016C` **must** pass `unit_id = vehicle_unit_id` so `FUN_14057a190` copies shortcuts!) | **[0x0096 CastIndexedAction](../protocol/0x0096-CastIndexedAction.md)** (`bar_group = 0`, `slot_index = 0..5`) |
| **`6`** (Player spell) | `Spell4.tbl` ID | `local_player` (`world + 0x78`) | **[0x0096 CastIndexedAction](../protocol/0x0096-CastIndexedAction.md)** (`bar_group = 0`, `slot_index = 0..5`) |
| **`3`** (`GCBar`) | **`8`** (`Disembark`) | Local client action (`FUN_1405c9b90` -> `FUN_14039e400`) | **[0x01AF VehicleDisembarkRequest](../protocol/0x01AF-VehicleDisembarkRequest.md)** directly (**never sends `0x0096`**; blocked if `vehicle->kind == 9` or `vehicleTypeEnum == 7`!) |

### 3.4 Ground-Targeted (`Spell4TargetMechanics.targetType == 4`) Caster & `reticle_mode` Invariant `[code][table]`

When a `VehicleBar` spell uses ground reticle targeting (`Spell4Base.spell4TargetMechanicId` -> `Spell4TargetMechanics.targetType == 4`, such as `TargetMech 10` on **`Q4670` `Spell 36177` *Rocket Barrage*** and **`Q4767` `Spell 26747` *Bomber Fire* / `27686` *Missile Barrage***):

1. First press/click enters ground-reticle placement in `FUN_14039ac90`, storing `(bar_group, slot_index)` at `world + 0x6ce0..0x6ce4` and setting `reticle_mode` (`*(u32 *)(world + 0x6cf4)`):
   - **`reticle_mode = 2`** if `caster == local_player` (`shortcutType = 6`).
   - **`reticle_mode = 3`** (storing `caster_id` at `world + 0x6cf0`) if `FUN_1403c0960(world, caster_id)` finds `caster_id` in `world + 0x6fa8` (active player pets).
   - **`reticle_mode = 4`** if `caster == FUN_14039df50(world)` (**`kind == 3` vehicle ONLY!** `FUN_14039df50` rejects `kind == 9`!).
   - **`reticle_mode = 6`** otherwise (including when `caster` is a **`kind == 9` taxi** not in `world + 0x6fa8`!).
2. Second left-click on world terrain (`FUN_1404d8db0`) resolves `caster` from `reticle_mode` (`2` -> `local_player`, `3` -> `world + 0x6cf0`, `4` -> `FUN_14039df50`) and sends `0x0096` (`has_ground_pos = 1`, `ground_pos = {x, y, z}`). **If `reticle_mode == 6`, `FUN_1404d8db0` resolves `caster = NULL`, cancels the reticle, and NEVER sends `0x0096`!** (`[code]`)
3. **Clean-room server rule (`[code]`):** Any armed spline vehicle whose `ActionBarShortcutSet` contains `shortcutType = 7` + `targetType == 4` GTAE spells (**specifically `Q4767` `Exile Stinger` `ABSS 161`**, which also has `GCBar 8` in slot `2`) **must** be spawned on the wire with `0x0262` **`unit_kind = 3`** (`maxHealth > 0`, `0x0639 ControlRevoked`, `0x0638` spline — note `FUN_140456960` `case 3` and `case 9` are byte-for-byte identical and never check `Creature2.CreationTypeEnum`!), or else have its bar sent via `0x016B` with `shortcutType = 6`. Conversely, self-cast (`targetType == 0`) `shortcutType = 7` spells (such as **`Q6673` `Fire Suppressor` `ABSS 294`** `35293` *Repair* & `35409` *Spray Water*) skip `FUN_14039ac90` and fire `0x0096` immediately on `unit_kind = 9` (`[code][table]`).

### 3.5 Canonical Server Exit / Dismount Sequence `[code]`

1. *(If `VehicleBar` was shown):* **`S2C 0x016C ActionBarShortcutBar`** `{ bar_index = 0, shortcut_set_id = 0, unit_id = 0 }` — hides `VehicleBar` and restores player LAS.
2. **`S2C 0x08C7 VehiclePassengerRemove`** `{ vehicle_unit_id, passenger_unit_id = player_unit_id }` — removes rider from `vehicle + 0x190`, clears `player + 0xc0 = 0`, `player + 0xc4 = 3`, resets `world + 0x66e4`, and fires Lua `"Mount"(0)`.
3. **`S2C 0x0636 SetControlledUnit`** `{ token, mode = 1, unit_id = player_unit_id }` — restores `world->controlled_unit = local_player` and `world + 0x7040 = 1`.
4. **`S2C 0x0638 UnitCommands`** on `player_unit_id` placing the dismounted player cleanly on safe ground (`EntityCommand 0`/`1` position+yaw).
5. *(If temporary/summoned/destroyed):* **`S2C 0x0355 UnitDestroy`** `{ unit_id = vehicle_unit_id }` (**always AFTER `0x08C7` and `0x0636`**).

---

## 4. What the Client Sends While Driving or Flying, and What Ends the Ride `[code][table]`

### 4.1 C2S Messages Sent While Seated (`[code]`)

| Opcode | Message | Piloted `kind == 3` (`0x0636` -> vehicle) | Personal/Tutorial `kind == 7` Mount (`0x0636` -> mount) | Spline `kind == 9` / `3` (`0x0639` revoked) |
|---|---|---|---|---|
| [0x0635](../protocol/0x0635-ControlAck.md) | `ControlAck` | Sent once per `0x0636` (`{token}`) | Sent once per `0x0636` (`{token}`) | Sent only when `0x0636` restores player on exit |
| [0x0637](../protocol/0x0637-ClientUnitCommands.md) | `ClientUnitCommands` | **Continuous stream for `vehicle_unit_id`** (3D pos, velocity, yaw, pitch, move state, timestamps) | **Continuous stream for `mount_unit_id`** | **None** (`world + 0x7040 == 0` suppresses `0x0637`) |
| [0x063A](../protocol/0x063A-ZoneChanged.md) | `ZoneChanged` | Sent (`{old_zone_id, new_zone_id}`) when `vehicle + 0x17e8 != world + 0x7150` | Same | Sent only when `0x0636` restores player on exit (`{zone, zone}` when `player + 0xD58 != 0`); **no C2S spline-end packet exists** (`FUN_140781860` detaches locally at `progress >= 1.0`) |
| [0x0096](../protocol/0x0096-CastIndexedAction.md) | `CastIndexedAction` | Sent when firing `VehicleBar` (`bar_group = 0, slot_index = 0..5`) or `FloatingSpellBar` (`7/8`) | Not used (player LAS uses normal `0x022F` after auto-`0x01AF`) | Sent when firing armed `VehicleBar` (`bar_group = 0`, e.g. `Q4767`, `Q6673`) |
| [0x00FB](../protocol/0x00FB-FallReport.md) | `FallReport` | Sent on hard landing (`FUN_1403a25c0` sends when `controlled_unit == local_player \|\| controlled_unit == FUN_14039df50` `kind 3`) | Sent on hard landing (`FUN_1403a25c0` checks `SafeFall` `prop 134`) | Not sent |
| [0x00FC](../protocol/0x00FC-BelowWorldReport.md) | `HazardTrigger` | Sent if controlled unit enters lava/breath/hazard volume | Same | Not sent |
| [0x01AF](../protocol/0x01AF-VehicleDisembarkRequest.md) | `VehicleDisembarkRequest` | Sent on `GCBar 8`, `Dismount` key, LAS cast, craft, `/stuck`, glider ground-touch (unless `vt == 7`) | Sent on `Dismount`/`Mount` key, LAS cast, craft, `/stuck`, indoor collision, deep water (unless `vt == 4`) | **Never sent** (`FUN_14039e400` blocks `kind == 9`) |

### 4.2 Movement Speed, Sprint, Gravity, and Flight Physics (`FUN_1405b45e0`, `FUN_1405b4780`, `FUN_1403a25c0`) `[code][table]`

1. **Effective Vehicle / Mount Speed Formula (`FUN_1405b45e0` + `FUN_1405b4780` + `FUN_1403a25c0`, `[code]`):**
   - `FUN_1405b4780(unit, domain, isRun)` selects the base speed float from `Creature2DisplayInfo.tbl` (`walkLand` / `walkWater` / `walkHover` / `walkAir` when walking, `runLand` / `runWater` / `runHover` / `runAir` when running):
     - Domain `0` = Land (`+0x24` walk / `+0x34` run), `1` = Water (`+0x28` / `+0x38`), `2` = Hover (`+0x2c` / `+0x3c`), `3` = Air (`+0x30` / `+0x40`).
   - `FUN_1405b45e0` multiplies by:
     - **`unit->MoveSpeedMultiplier`** (`*(float *)(unit + 0x8e4)`, `UnitProperty2[100]`, default `1.0`).
     - **`GF 747` (`0x2eb`)** stealth/movement-mode scalar (`f0 = 0.9` or `f1 = 0.6` when stealthed without override).
     - **If and only if `Creature2.CreationTypeEnum == 7` (`kind == 7` Mount)** and `mount + 0x190` has pilot `(0, 0, rider)`: multiplies by **`rider->MountSpeedMultiplier`** (`*(float *)(rider + 0xbbc)`, `UnitProperty2[191]`, default `1.0`) (`[code]`).
       *(Consequently: to buff/snare a **`kind == 3`** vehicle's speed, modify **`UnitProperty2[100]` (`MoveSpeedMultiplier`) on `vehicle_unit_id`**; to buff a **`kind == 7`** mount's speed, modify **`UnitProperty2[191]` (`MountSpeedMultiplier`) on `player_unit_id`**!)*
   - **Mounted vs. On-Foot Sprint Multiplier (`GF 1072` / `0x430`, `FUN_1403a25c0:5069–5113`, `[code][table]`):**
     - On foot (`!IsVehicleUnit(controlled_unit)`): out-of-combat sprint multiplies speed by `GF[1072].datafloat0` = **`1.12x`** (+ `SprintSpeedMultiplier`).
     - In a vehicle or mount (`IsVehicleUnit(controlled_unit)`): out-of-combat sprint multiplies speed by `GF[1072].datafloat01` = **`1.07x`** (+ `SprintSpeedMultiplier`).
   - *(Note: `GF 1279` / `0x4ff` `datafloat0 = 1.0` scales `kind 24/25` pet follow speed; `GF 267` `f0=20.0, f1=18.0` and `GF 268/283` `500 ms` govern directional evade dash speed/duration on foot — dashing is suppressed while `IsVehicleUnit` (`[code][table]`).)*
2. **Combined Gravity Product (`FUN_1403a25c0:5143`, `[code]`):**
   $$\text{effectiveGravity} = 32 \times \text{controlled\_unit}.\text{prop}[130] \times \text{local\_player}.\text{prop}[130]$$
   where `GravityMultiplier` is `UnitProperty2[130]` (`unit + 0x9d4`, default `1.0`, `[table]`), the second factor only when the controlled unit is not the player. *(Correction: an earlier reading took `UnitProperty2[180]` (`unit + 0xb64`) for it. That is `SlowFallMultiplier` `[table]`: it divides the drag of a falling unit, controller `+0x11c` = `+0x118 / prop[180]`.)* The jump height is the controlled unit's own `prop[129]`, and the friction on the ground `tan 50°` times `min(1, prop[110])` over the gravity factor. The server gives a player `prop[130] = 0.8`, so a ride falls at `25.6 m/s²` too `[capture]`.
   - **What holds a fast unit down (`FUN_1407ba940`, `[code][capture]`).** While the unit is on the ground, and for the first half second off it unless it jumped (controller `+0xac < 0.5`, `+0xc0 == 0`), gravity is stronger by `1.33` times the speed across it. That also gives the ground more grip: from 97 pairs of `SetVelocity` in a recorded session, the most the ground gave was `38.1 + 1.98 v` m/s² for a unit at `v` m/s, on foot and on the board alike, which is `tan 50° / 0.8 * (25.6 + 1.33 v)`.
3. **3D Flight (`vehicleTypeEnum` in `{2, 3, 7}`, `FUN_14039e130`) vs. Stationary Turrets (`flags & 0x100`):**
   - **3D Flyers** (`Wings of a Gribbon` `UV 402`, `Maintenance Drone` `UV 488`, `Chua Modified Hoverbike` `UV 409`, `Airship` `UV 491`): `FUN_1403a25c0` enters air domain `3` (`runAir`), pitches velocity along camera pitch when steering with mouse-look, and climbs/descends vertically with `Jump` / `Sit` (`[code]`).
   - **Stationary Turrets / Cannons** (`Defense Turret` `UV 482`, `Marauder Cannon` `UV 489`, `Exile Precession Bomber` control station): set `MoveSpeedMultiplier` (`prop 100`) = `0.0` (or `DI.runLand = 0.0`) and `UnitVehicle.flags & 0x100` (no-jump); the client still streams yaw/pitch facing updates in `0x0637` as the player aims (`[code]`).

### 4.3 Complete Matrix: What Ends the Ride `[code][table]`

| Trigger | Initiator | Condition / Mechanism (`[code][table]`) |
|---|---|---|
| **`GCBar 8` (`Disembark` button on `VehicleBar`)** | Client -> `0x01AF` | Calls `FUN_14039e400`: sends `0x01AF` iff `kind != 9`, `vehicleTypeEnum != 7`, and `clock - *(world + 0x66e4) >= 3000 ms` (`[code]`). |
| **`Dismount` keybind (`InputAction 0x25`) / `GameLib.Disembark()`** | Client -> `0x01AF` | Calls `FUN_14039e400` (same `kind != 9`, `vt != 7`, `3000 ms` debounce rules) (`[code]`). |
| **`Mount` toggle keybind (`InputAction 0xC5` / `GCBar 26`)** | Client -> `0x01AF` | `FUN_14077fc70 -> FUN_1405c9b90 -> FUN_14039a040` checks `FUN_14039e0a0`: dismounts **only `kind == 7` personal/provisional mounts** (ignored on `kind == 3` and `kind == 9`!) (`[code]`). |
| **Subzone mount restriction (`UnitVehicle.flags & 0x400`)** | Client -> `0x01AF` | `FUN_1403a6590 -> FUN_1403c95e0 -> FUN_1403c9500`: auto-sends `0x01AF` on subzone entry when `WorldZone.flags` forbids the vehicle's `vehicleTypeEnum` (`0x10` ground/hoverboard, `0x40` glider, `0x80` starship) (`[code]`). |
| **Casting a player LAS / innate / gadget spell** | Client -> `0x01AF` | `FUN_14047bfd0` auto-sends `0x01AF` when `local_player + 0xc0 != 0`, **`vehicle->kind != 9`**, and **`vehicleTypeEnum != 7`** (unless player abilities are disabled via `CCState 27`, as in tutorial `Spell 85563`) (`[code]`). |
| **Using an object (`FUN_14039c430`)** | Client -> `0x01AF` -> `0x0097` | When the cast check refuses its activation spell only for riding (`Spell4CastResult` `67` or `69`, from `Spell4Conditions` bits `0x20` and `0x40`) and the player steers what they ride, the client sends `0x01AF`, keeps the object at `world + 0x6648` (kind 0), and sends the `0x0097` itself once `0x08C7` has them off (`FUN_14039e4d0` -> `0x14039ea90` -> `0x14039eaf0`). Both rides of the recorded tutorial end this way, at the next projector `[code][capture]`. An ability cast (kind 4) or pressed (kind 10) is held back and sent again alike. |
| **Starting Tradecraft / Salvage / `/stuck`** | Client -> `0x01AF` | `FUN_1403a0b80`, `FUN_1403a0c50`, `FUN_1403a1510`, `FUN_1403a1600` call `FUN_14039e400` (`[code]`). |
| **Tight indoor ceiling/wall on mount (`kind == 7` only)** | Client -> `0x01AF` | `FUN_14039e4d0` capsule/raycast check immediately on mount link (`vt == 4` hoverboard skips capsule expansion) (`[code]`). |
| **Wedged (`kind == 7` non-hoverboard only)** | Client -> `0x01AF` | `FUN_1403a25c0` (`0x1403a6360`) sends `0x01AF` when a `kind == 7` mount with `vehicleTypeEnum != 4` is wedged between what it touches (controller `+0xd4`, set at `0x1407baa18`), not when it swims: [swimming.md](swimming.md) §7 (`[code]`). |
| **Glider touching ground (`vehicleTypeEnum == 6` only)** | Client -> `0x01AF` | `FUN_1403a25c0` auto-sends `0x01AF` when `local_410 != 0` (`[code]`). |
| **Exit / Eject Spell on `VehicleBar` (`shortcutType = 6` or `7`)** | Client -> `0x0096` -> Server | Spells with **`SpellEffectType 132` (`Disembark`)** (`Spell 1527` *Dismount* `d0=3`, `77161` *Sever Connection* `d0=3`, `75017`/`80188` *Eject* `d0=3`, `31490` *Mammodin Detonation* `d0=1`) or `RavelSignal` (`36264`, `36826`, `38190`, `54670`): server runs §3.5 teardown (`[code][table]`). |
| **Environmental / PowerMap Dismount Buff (`SpellEffectType 132` `d0 = 2` or `3`)** | Server | `dataBits00 = 2` strips `kind == 7` personal mounts (used on `30+` Explorer PowerMap jump/speed buffs and hazards like `Spell 35740` *Firefly Flourish*); `dataBits00 = 3` strips **all** mounts & `kind == 3` vehicles (e.g. `Q4945` `Spell 27596` *Security Laser*) (`[table]`). |
| **Spline Flight Arrival (server spline clock)** | Server | One-shot splines (`spline_mode` in `{0, 3, 9, 10}`) detach locally in `FUN_140781860` at `progress >= 1.0` with **no** C2S message; the server times arrival (`arc_length / speed` or authored `frameTime`) and runs §3.5 teardown at destination (`[code]`). |
| **Vehicle HP `== 0`, Objective Complete, Timer Expiry, or Zone Leash** | Server | Server-enforced (`[unproven]` leash radii); server runs §3.5 teardown before `0x0355` (`[code]`). |

---

## 5. Phase-1 (L1–20) Vehicle Quests: Deep-Dives & Complete Catalog `[code][table][lua]`

### 5.1 Galeras `Q4767` — *Pack Your Bags* (L14, Southwestern Galeras): `Exile Stinger` Bombing Flight `[code][table]`

- **Quest Metadata (`Quest2.tbl` row `4767`):** `conLevel = 14`, `prereqLevel = 11`, `prereqQuests = (4950 'Change of Plans', 4766 'Show and Tell')`, Exile (`fac = 0`), `WorldZone = 993` (*Southwestern Galeras*, `World 51` `Map\Eastern`), giver `Commander Kriton` (`C2=17404`) at Kriton's Command Post, turn-in `Captainyar` / `Tempest Refuge` (`C2=17553`, `WL 12912` `(5182.48, -887.74, -2301.96)`) (`[table]`).
- **Objective (`QuestObjective.tbl`):**
  - **`4767.0` (`Obj 6972`):** `type = 12` (`Interact`), `count = 1`, `data = 20169`, `flags = 0x0`, `WL 14423` `(4619.56, -846.47, -2291.06)` — *"Get in the Stinger"* / *"Jump into the Stinger at Kriton's Command Post and travel to Tempest Refuge"*. (Note: bombing Crimson forces during the flight is pure spectacle/XP fun — `Q4767` has **no** kill-count objective; boarding and flying to Tempest Refuge completes `Obj 6972`!) (`[table]`)
- **Vehicle (`Creature2 = 20169` `'Exile Stinger'`):**
  - `CreationTypeEnum = 9`, `description = "Q4767 Revenge From Above - cinematic vehicle - Bombing Vehicle - Galeras - Tract 1"`, `level = 14`, `factionId = 171` (Exile), `modelInfoId = 3502`, `displayGroupId = 26571` -> **`Creature2DisplayInfo 23984`** (`walkLand = 3.0`, `runLand = 10.0`, **`runAir = 30.0 m/s`**), `activateSpellMaxRange = 20.0 m`, `unitVehicleId = 288` (`vehicleTypeEnum = 0`, `numberPilots = 1`, `numberPassengers = 1`, `flags = 0x0`) (`[table]`).
- **Flight Spline (`Spline2.tbl` in `World 51` from `WL 14423` -> Tempest Refuge `WL 12912`):**
  - **`Spline2 = 6560`** (`277` nodes, `start = (4622.03, -846.46, -2288.62)` **`3.5 m` from `WL 14423`**, `end = (5168.90, -882.82, -2279.99)` **`15.8 m` from `WL 12912`**, duration **`46.133 s`**) is the baked 277-node flight path over the Ravaged Front (`Spline2 = 5470` `35` nodes and `Spline2 = 4923` `82` nodes trace the same corridor) (`[table]`).
- **Vehicle Action Bar (`ActionBarShortcutSet = 161`):**
  - **Slot `0` (`shortcutType = 7`, `Spell4 = 26747` `'Bomber Fire'`):** Instant GTAE (`spellCoolDown = 500 ms`, `targetMaxRange = 800.0 m`, `TargetMech = 10` -> **`targetType = 4` ground reticle**, `creature2IdPositionalAoe = 16623`, `aoeConstraintsId = 108`, `ClientMissile = 2373` `speed = 50 m/s` from attachment `21`, `Eff 43950` `damageType = 3` Tech **`10,000` flat damage** `dataBits01 = 10000` to Crimson targets below) (`[table]`).
  - **Slot `1` (`shortcutType = 7`, `Spell4 = 27686` `'Missile Barrage'`):** Instant 4-missile spiraling GTAE (`spellCoolDown = 10000 ms`, `targetMaxRange = 800.0 m`, `TargetMech = 10` -> **`targetType = 4` ground reticle**, `creature2IdPositionalAoe = 16623`, `aoeConstraintsId = 143`, `ClientMissile = 2690..2693` spiraling rockets, `Eff 46670` **`10,000` flat Tech damage**) (`[table]`).
  - **Slot `2` (`shortcutType = 3`, `object_id = 8`):** `GCBar 8` (*Disembark*) (`[table]`).
  - *(Ground-battle flavor along the flight path: Crimson tanks fire `Spell 27451 'Siege Cannon'` at `C2=19051 'Invisible Tank Firing Target'` and carry `Spell 29166 'Self CC Immunity'` (`[table]`).)*
- **Clean-Room Wire Prescription for `Q4767` (`[code][table]`):**
  1. Keep a persistent parked `Exile Stinger` (`C2=20169`) at `WL 14423` with `ActivationType 0x1B` (`0x07EA` `0x08000000` or open `UnitVehicle 288` seats).
  2. When the player clicks it (`C2S 0x01B0`), spawn a personal flight `Exile Stinger` (`C2=20169`, `unit_vehicle_id = 288`) using **`0x0262` `unit_kind = 3`** (`maxHealth = 10000, health = 10000`) — **NOT `unit_kind = 9`** — so **both** `ABSS 161` ground-reticle spells (`26747` & `27686`, which require `reticle_mode = 4` via `FUN_14039df50`, §3.4) **and** slot `2` `GCBar 8` (`FUN_14039e400`) work natively on the unmodified client (`[code]`)!
  3. Seat the player (`0x086F {stinger_id, seat_type = 1, seat_index = 0, player_id}`), send `0x0639 ControlRevoked` (so the player cannot steer off the spline), send `0x016C {bar_index = 0, shortcut_set_id = 161, unit_id = stinger_id}`, and launch `Spline2 = 6560` via `0x0638` on `stinger_id`.
  4. When the server's spline timer (`46.133 s`) reaches Tempest Refuge (`WL 12912`), credit `Obj 6972` (if not already credited on takeoff) and run §3.5 teardown (`0x016C` clear -> `0x08C7` -> `0x0638(SetPlatform(0), ground_pos)` -> `0x0636(player)` -> `0x0355(stinger_id)`). (If the player clicks `GCBar 8` mid-flight, either ignore `0x01AF` until landing or abort back to `WL 14423` without completing `Obj 6972`.)

---

### 5.2 Galeras `Q4670` — *Storm the Gates* (`4670.0`–`4670.2`, L20, Eastern Galeras): `Mark IX Rocket Bike` Barrage `[code][table]`

- **Quest Metadata (`Quest2.tbl` row `4670`):** `conLevel = 20`, `prereqLevel = 17`, `prereqQuests = (4726 'More Firepower Needed', 0)`, Exile (`fac = 0`), `WorldZone = 121` (*Eastern Galeras*, `World 51`), giver `Mechanic Grumshot` (`C2=17051`) at Skywatch Motor Pool (`[table]`).
- **Objectives (`QuestObjective.tbl`):**

| Seq (`4670.x`) | `Obj` ID | `type` | `count` | `data` | `flags` | `WorldLocation2` (`pos`) | Target / Credit Rule (`[table]`) |
|---|---|---|---|---|---|---|---|
| **`4670.0`** | `6492` | `12` (`Interact`) | `1` | `17195` | `0x00` | `WL 25270` `(5845.88, -892.27, -2575.52)` | *"Mount the **Mark IX Rocket Bike** at the Skywatch Motor Pool"* (`Eff 85894` `et=7` on `Spell 39310`) |
| **`4670.1`** | `6424` | `5` (`Scripted`) | `12` | `36176` | `0x03` | `WL 12818` `(6335.72, -906.53, -2666.34)` (`r=170m` *Mudraker Roost*) | *"Use rockets to kill Murgh"* — `TG 2300 = [22373 'Mudraker Smasher', 22374 'Mudraker Berserker', 61710 'Mudraker Flayer']` (`RavelSignal 17467` on `Spell 36177` + roadkill `Spell 29379`) |
| **`4670.2`** | `6540` | `14` (`UnitSetInteract`) | `4` | `8641` | `0x01` | `WL 12818` `(6335.72, -906.53, -2666.34)` (`r=170m` *Mudraker Roost*) | *"Use rockets to destroy Murgh huts"* — `TG 8641 = [17333 'Murgh Hut']` (plus visible prop `17332` / fire `57029`; `Spell 36177` `Eff 74594` `RavelSignal 6171` + `Eff 116754` `et=7` when `Prereq 5222` `target.creature2Id == 17333` matches!) |

- **Summon & Vehicle Data (`C2=17195` -> `Spell 39310` / `29420` -> `C2=22404`):**
  1. **Parked Prop (`C2=17195 'Mark IX Rocket Bike'`):** `CreationTypeEnum = 10` (`Simple`), `spell4IdActivate00 = 39310`, `activateSpellMaxRange = 3.0 m`, `questAnimStateId = 4670`, `flags = 0x11` (`[table]`).
  2. **Activate Spell (`Spell4 = 39310 'Summon Hoverbike'`):** `2000 ms` cast, `5.0 m` range -> `Eff 85892` (`effectType = 6` `SummonVehicle`: **`dataBits = [22404, 317, 1]`**), `Eff 85894` (`effectType = 7` `Activate` crediting `4670.0`), `Eff 85898` (`effectType = 50`). *(If the player dismounts in Eastern Galeras before finishing `4670.1`/`4670.2`, quest/floating spell **`Spell4 = 29420 'Summon Hoverbike'`** `2000 ms` cast, gated by `Prereq 13576` `WorldZone == 973/Eastern Galeras`, re-summons `[22404, 317, 1]` without returning to Skywatch! Note `C2=35622` is marked `[BUG]` in `Creature2.description` — always spawn `C2=22404` (`[table]`).)*
  3. **Piloted Vehicle (`C2=22404 'Mark IX Rocket Bike'`):**
     - `CreationTypeEnum = 3` (**`unit_kind = 3` Vehicle**), `level = 20`, `difficultyId = 6`, `archeTypeId = 28`, `factionId = 171`, `displayGroupId = 27649` -> **`Creature2DisplayInfo 25062`** (`walkLand = 6.0`, **`runLand = 20.0 m/s`**, `runAir = 20.0 m/s`).
     - **`UnitVehicle = 317`:** `vehicleTypeEnum = 1` (**Bike** — turn banking `0xa4`/`0xa5`), `numberPilots = 1`, `pilotPosture00 = 3` (`Bike`), `flags = 0x2900` (`0x0100` **disables jumping** + `0x0800` + `0x2000` visual dirty). Spawn with **`maxHealth > 0`** (§3.2) (`[code][table]`).
  4. **Passive Roadkill Aura (`Spell4 = 29378 -> 29379`, optional flavor/backup):** `Spell 29378` (`tickTime = 500 ms`) pulses `Spell 29379` (`7.0 m` PBAE on `TG 2300`, `2000` Tech damage) while driving over Murgh (`[table]`). *(Deprecated `36175`/`36176` are marked `[DEPRECATE]` in `Spell4.description`, though `Obj 6424.data` still holds `36176` while `Obj 6424.type = 5` is server-scripted.)*
- **Rocket-Bike Barrage Mechanics (`ABSS 320` -> `Spell4 = 36177 'Rocket Barrage'`, `4670.2`):**
  - `0x016C { bar_index = 0, shortcut_set_id = 320, unit_id = bike_unit_id }` populates slot `0` with **`shortcutType = 7`, `Spell4 = 36177` (*"Rocket Barrage"*, `Spell4Base = 21762`)** (`[code][table]`):
    - **Targeting:** `spellCoolDown = 2000 ms` (`0` cast time), `targetMaxRange = 75.0 m`, `worldZoneIdZoneRequired = 29` (*Galeras*), `TargetMech = 10` -> **`targetType = 4` ground reticle** (`creature2IdPositionalAoe = 4064`, `aoeConstraintsId = 124`, `targetGroupIdAoeGroup = 4339 = [22373, 22374, 17333, 17332, 48839, 61710]`) (`[table]`).
    - **Client Wire Flow (`[code]`):** Pressing `1` / clicking slot `0` enters **`reticle_mode = 4`** (`FUN_14039ac90`, since `bike->kind == 3` matches `FUN_14039df50`); left-clicking ground within `75 m` sends **`C2S 0x0096 CastIndexedAction`** (`bar_group = 0`, `slot_index = 0`, `has_ground_pos = 1`, `ground_pos = {x, y, z}`). The client launches 6 spiraling rocket missiles (`ClientMissile 4498..4503`, `75 m/s` from attachments `21`/`22`).
    - **Server Hit Evaluation (`Spell4Effects` on `36177`, `[table]`):**
      - Against Murgh (`Prereq 26653` / `20753`: `22373, 22374, 61710`): `Eff 74589` (`250 ms` delay) deals **`10,000` flat Physical damage** (`dataBits01 = 10000`, `1.5x` + `parameterType 7` `3.0`) and `Eff 116943` fires `RavelSignal 17467` -> increments **`4670.1` (`Obj 6424`)** (`1..12`).
      - Against `Murgh Hut` (`Prereq 5222`: `C2=17333` invisible hut controller paired with visible `C2=17332`): `Eff 74594` fires `RavelSignal 6171` and `Eff 116754` triggers `effectType = 7` (`Activate`) -> increments **`4670.2` (`Obj 6540`)** (`1..4`) and spawns `C2=57029 'Hut Fire'` (`[table]`).
      - Against `Stormwing` gate/barricade (`Prereq 26850`: `C2=48839`): `Eff 160499` fires `RavelSignal 20935`.
  - **Ending the Ride:** `ABSS 320` has only 1 slot (no `GCBar 8`), so the player exits via the `Dismount` keybind (`0x01AF`), LAS ability cast (`0x01AF`), leaving Galeras, or server auto-dismount once both `4670.1` (`12/12`) and `4670.2` (`4/4`) complete (triggering follow-up communicator quest `Q4674` *Clip Their Wings* via `CommunicatorMessages 1726` from `Sergeant Kara` `C2=17063`, or dialog accept at `Corporal Ethan Dax` `C2=17056` at `WL 12630`, where `4674.0` `Obj 6435` `type = 8` kills `10` Stormwing Falkrin in `TargetGroup 1646 = 1643 ∪ 1645 ∪ 1683 ∪ 7754` and turns in at `17056` or via `COMM_TURN_IN` `flags = 0x8`) (`[code][table]`).

### 5.2.1 Server Steered-Seat Movement & Gateway (`Play`) Speed Envelope Rules (`[code][table]` + `BEST GUESS`)

1. **Unit Moved by `C2S 0x0637 ClientUnitCommands` (`FUN_14057a630`, `FUN_1403968b0`, `FUN_14057a450`, `FUN_1403a25c0`, `FUN_14057a2c0`, `[code]`):**
   - `0x0636 SetControlledUnit { token, reset_commands = 1, unit_id = vehicle_unit_id }` clears `player + 0xd50 = 0`, sets `vehicle + 0xd50 = 1`, sets `world + 0x6490 = vehicle` (`controlled_unit`), and seeds `SetPosition(vehicle->pos)` into `world + 0x7088`.
   - Because `0x0637` has no `unit_id` field (`{u32 time, u32 command_count, EntityCommand[]}`), every command in `0x0637` while seated in a steered seat moves **`vehicle_unit_id`**, never `player_unit_id` (whose `player + 0xd50 == 0` and `player + 0xf00 == vehicle_unit_id` keep it attached to the vehicle's seat bone via `FUN_1405b5070` / `FUN_1405b4ef0`, `[code]`).
2. **Speed Envelope Checked by `Play` (`FUN_1405b4780`, `FUN_1405b45e0`, `FUN_14039e130`, `FUN_1403a25c0`, `[code][table]` + `BEST GUESS`):**
   - Checking a steered session against the player's on-foot run speed (`8.0 m/s`) falsely rejects `20.0–30.0 m/s` vehicles (`C2=22404` `Mark IX Rocket Bike` `DI 25062` `runLand = 20.0 m/s`), while a flat `40.0 m/s` ceiling misses overspeed on `10.0 m/s` probes (`C2=25121, 28230, 31377`) and `0.0 m/s` rooted turrets (`MoveSpeedMultiplier = 0.0`).
   - `Play` re-anchors to `vehicle`'s world position on `0x0636(vehicle_unit_id)` (and to the unseat world position on `0x08C7` + `0x0636(player_unit_id)`), and checks `0x0637` against the vehicle's own envelope (`../protocol/_VEHICLES.md` §7.4):
     - Horizontal base speed `v_base` from `Creature2.creature2DisplayGroupId` -> `Creature2DisplayGroupEntry` -> `Creature2DisplayInfo`: `max(runLand, runHover, runWater, runAir)` when `UnitVehicle.vehicleTypeEnum` is in `{2, 3, 7}` (`FUN_14039e130`, fallback `24.0 m/s`), else `max(runLand, runHover, runWater)` (fallback `8.0 m/s`; `runAir` excluded on ground types because ground display rows carry `runAir = 30.0 m/s`).
     - Multiplied by `vehicle.MoveSpeedMultiplier` (`UnitProperty2` `100`, not rider `UnitProperty2` `191` which `FUN_1405b45e0` restricts to `CreationTypeEnum == 7`), vehicle out-of-combat sprint `1.07` (`GameFormula 1072` `datafloat01`), and **`BEST GUESS` gateway tolerance `1.2`**: `max_horizontal_speed = v_base * MoveSpeedMultiplier * 1.07 * 1.2`.
     - Upward vertical cap (**`BEST GUESS`**): `0.0` when `max_horizontal_speed == 0.0` and `(UnitVehicle.flags & 0x100) != 0`; `max_horizontal_speed` when `vehicleTypeEnum` is in `{2, 3, 7}` or `(flags & 0x100) != 0` (up to `45°` uphill terrain slope); `max(max_horizontal_speed, 20.0)` (**`BEST GUESS` `20.0 m/s`** jump floor) when `(flags & 0x100) == 0`. Downward fall cap stays `max_fall_speed` (**`BEST GUESS` `150.0 m/s`**).
     - Closed-zone pull-backs address `vehicle_unit_id`, and map simulation moves `vehicle_unit_id` while carrying all seated passengers (`seat_type` `0..2`) in lockstep.

---

### 5.3 Complete Catalog of Phase-1 (L1–20) Vehicle Quests & Activities `[code][table]`

#### A. Player-Piloted (`kind == 3`) & Armed (`ABSS`-Equipped) L1–20 Quests

| Quest | Lv / Fac / Zone | Entry Trigger | Vehicle `Creature2` (`kind`, `UV`, `vt`, `flags`, Speed) | `VehicleBar` (`ABSS` ID & Slots) | Objective & Exit Rule (`[code][table]`) |
|---|---|---|---|---|---|
| **`Q10527` / `Q10532`** *Navigating Nexus* | L1 Both, World `3460` *Rider's Reef* | Interact `C2=73419` -> `Spell 86744 -> 85562 + 85563` | `C2=58424 'Hoverboard Mount'` (`kind=7`, **`UV 411`**, `vt=4`, `fl=0x80c40`, `12.8 m/s` + `1.3x..2.0x` `prop 191`) | None (`CCState 27` disables LAS) | Ride rings (`85483`) & boosters (`85424`) to `Finish Line` (`73595` `WL 51734`) -> `Spell 86877 'Fanfare'` + dismount (§1.1). |
| **`Q6673`** *Firefighting* | L6 Exile, Western Celestion | `Obj 10422`: Interact `C2=30875` (`Spell 1817`, `2s`) | `C2=30875 'Fire Suppressor'` (`kind=9`, `UV 397`, `vt=2` Air, `fl=0x800`, `30.0 m/s`, `Spline2 9066`) | **`ABSS 294`**: `[0] st=7 35293 'Repair'` (`4s` CD, dispels `35315 'Overheating'`), `[1] st=7 35409 'Spray Water'` (`5s` CD) | Both spells have `TargetMech 1` (`targetType=0` self-cast), so **`unit_kind = 9` works natively**! Extinguish `18` `C2=31645 'Fire'` (`Obj 10462`) & repair `3x` (`Obj 10426`); spline arrival ends ride. |
| **`Q6785`** *Boon of Hydris* | L6 Dom, Western Ellevar | Lake Larallen relic / terminal | `C2=31377 'Maintenance Probe'` (`kind=3`, `UV 400`, `vt=1`, `fl=0x9c8` no-jump, `10.0 m/s`) | None / `ABSS 334` (`[0] st=6 38190 'Destroy Probe'`) | Search Lake Larallen (`Obj 11479`); exits on objective completion or `38190` / `0x01AF`. |
| **`Q5444`** *Explosive Mammodin* | L7 Dom, Western Deradune | `Obj 8008`: Talk to `Engineer Biba` (`10749`) | `C2=25121 'Explosive Mammodin'` (`kind=3`, `UV 352`, `vt=1`, `fl=0x9c9` no-jump, `10.0 m/s`) | **`ABSS 201`**: `[0] st=7 30450 'Trigger Explosives'` (`8s` CD, `TargetMech 2` `tt=0` -> `RavelSignal 8564`) | Drive into Bloodfire Savannah, avoid Stonetusk mammodin (`Obj 8586`), detonate (`Spell 31490 'Mammodin Detonation'` `2s` cast -> kills `7` poachers `Obj 8010` + **`Eff 58606` `et=132 d0=1` auto-dismount after `3300 ms`**). |
| **`Q6889` -> `Q6893`** *Better, Faster, Stronger* / *Egg-Septional Coordination* | L9 Dom, Southern Ellevar | `Obj 12686`: Interact `C2=32564 'Spiderbot Controller'` (`Spell 36063`) | `C2=32563 'Webwood Spiderbot'` (`kind=3`, `UV 0`, `10.0 m/s`) | `Spell 36266/36267` -> **`ABSS 322`** (`[0] st=6 36264 'Release Spiderbot'`) & **`ABSS 323`** (`36259..36263` Lean L/F/B/R) | Pilot spiderbot into Webwood (`Obj 12591`) and balance `7` Webwood Larvae (`Obj 12589`); `36264` or completion dismounts. |
| **`Q7023`** *Sylvan Test of Spirit* | L9 Exile, Central Celestion | Talk `Consort Yaenna` (`33221`) -> `Spell 36424` (`2s`) | `C2=33217 'Spirit Vind'` (`kind=3`, `UV 417`, `vt=0`, `fl=0x84d`, `10.0 m/s`) *(or `et=31` disguise + `et=23`)* | **`ABSS 333`**: `[0] st=7 36715 'Vind Tracking Sense'`, `[1] st=7 38040 'Dig'`, `[2] st=7 37447 'Jump'` (`ForcedMove 3`), `[3] GCBar 8` | Track scent trail (`33496..33499`) and dig `C2=33216/33224/33225` (`Obj 12879, 12896`); `GCBar 8` (`0x01AF`) exits (`Obj 12825` restores form if exited early). |
| **`Q4829`** *Precision Strike* | L13 Exile, Eastern Algoroc | `Obj 6885`: Activate `C2=23464 'Eldan Control Panel'` | `C2=18424 'Exile Precession Bomber'` / `18428` (`kind=3`, `UV 258`, `vt=1`, `fl=0x8`, `30.0 m/s`) | **`ABSS 148`**: `[0] st=7 27033 'Bot Shut Down Laser'`, `[1] st=7 27804 'Bot Painting Laser'` | Fire Eldan weapon / paint Annihilator construct (`Obj 12843`); scripted sequence dismounts on completion. |
| **`Q4767`** *Pack Your Bags* | L14 Exile, SW Galeras | `Obj 6972`: Board `C2=20169` (`0x01B0`) | `C2=20169 'Exile Stinger'` (**spawn `unit_kind=3`**, `UV 288`, `30.0 m/s`, `Spline2 6560`) | **`ABSS 161`**: `[0] st=7 26747 'Bomber Fire'`, `[1] st=7 27686 'Missile Barrage'`, `[2] GCBar 8` | Spline flight to Tempest Refuge (`46.1s`); GTAE spells require `unit_kind = 3` (§5.1). |
| **`Q5552`** *An Equivar Named Lucy* | L15 Dom, NW Auroria | `Obj 8440`: Interact `C2=25455` (`Spell 1817`) | `C2=13054 'Lucy the Equivar'` (`kind=7`, `UV 192`, `vt=0`, `fl=0x2808`, `12.8 m/s`) | **`ABSS 224`**: `[0] st=6 31104 'Calm Your Mount'` (`10s` CD), `[1] st=6 1527 'Dismount'` (`et=132 d0=3`) | Ride panicked Lucy back to Camp Reclamation (`Obj 8571`), calming her with `31104`; dismounts at camp or via `1527` / `0x01AF`. |
| **`Q6346`** *Detonator Duplicates* | L18 Dom, Central Auroria | `Obj 9754`: Interact `C2=29491 'Projectionbot Supply'` | `C2=28230 'Protostar Cloner Probe'` (`kind=3`, `UV 385`, `vt=0`, `fl=0x880`, `10.0 m/s`) | **`ABSS 265`**: `[0] st=7 32888 'Clone Blackheart Detonator'`, `[1] st=7 32900 'Detonate'`, `[2] st=6 77161 'Sever Connection'` | Clone `C2=27456` (`Obj 9723` -> `Eff 62167` disguises probe as `28343`) & detonate at Skeech huts (`Obj 9724`); `77161` (`et=132 d0=3`) dismounts. |
| **`Q6440`** *Dominion Reserves* | L18 Dom, Central Auroria | `Obj 9918`: Interact `C2=28231 'Projectionbot Supply'` | `C2=29059 'Projectionbot'` (`kind=3`, `UV 389`, `vt=0`, `fl=0x80`, `10.0 m/s`) | **`ABSS 271`**: `[0] st=7 33665 'Target Projection Creator'`, `[1] st=6 77161 'Sever Connection'` | Beam-scan `29056`, `29400`, and `3x 29401` (`Obj 9915..9917`); `77161` (`et=132 d0=3`) or completion dismounts. |
| **`Q4670`** *Storm the Gates* | L20 Exile, Eastern Galeras | `Obj 6492`: Interact `C2=17195` (`Spell 39310` / `29420`) | `C2=22404 'Mark IX Rocket Bike'` (`kind=3`, `UV 317`, `vt=1`, `fl=0x2900` no-jump, `20.0 m/s`) | **`ABSS 320`**: `[0] st=7 36177 'Rocket Barrage'` (`2s` CD, `75m` GTAE `tt=4`) | Kill `12` Murgh (`4670.1` `Obj 6424`) & destroy `4` Murgh Huts (`4670.2` `Obj 6540` `C2=17333`) (§5.2). |

#### B. Passive Spline Transport (`kind == 9`) L1–20 Quests

All quests below use unarmed `unit_kind = 9` transports (`0x0262` -> `0x086F` -> `0x0639 ControlRevoked` -> `0x0638(SetPlatform(vehicle))` on rider -> `0x0638` spline on vehicle -> server spline arrival -> §3.5 teardown; `0x01AF` is automatically blocked on the client because `kind == 9`) (`[code][table]`):

| Quest(s) | Lv / Fac / Zone | Entry Objective / Controller | Transport `Creature2` (`UV`, `vt`, `DI` Speed) | Destination / Completion (`[table]`) |
|---|---|---|---|---|
| **`Q6805`** *Journey to Woodhaven* | L6 Exile, W Celestion | `Obj 11577` (`Spell 35424` at `WL 24672`) -> `Obj 11578`: Interact `C2=31734` (`Spell 34512`, `1s`, `Eff 179989` `et=107` `33s`) | `C2=31734 / 47728 'Greenbough Guardian'` (`UV 403`, `vt=0`, `DI 21921` `runLand=10.0`, `Spline2 9447` `676.16 m` / `33 s` = `~20.5 m/s`) | Carries player on Witch Giant's shoulder along `Spline2 9447` (`41` nodes) to `WL 24596` Woodhaven (`Obj 11579`). |
| **`Q3770`** *Finish Him!* | L8 Exile, W Algoroc | `Obj 4871`: Escape Pod trigger after killing `13147` | `C2=13307 'Skull's Eye Escape Pod'` (`UV 196`, `vt=0`, `30.0 m/s`) | Launches escape pod off crashing *Skull's Eye* to Tremor Ridge. |
| **`Q3782`** *Dead Silence* | L8 Exile, W Algoroc | Tremor Ridge transport | `C2=13173 'Exile Mining Transport'` (`UV 193`, `30.0 m/s`), `13191/13193/13551` | Flies player to Jeric's Claim (`Obj 4892`). |
| **`Q6659`** *A Visit to the Doctor* | L8 Exile, W Celestion | Interact `C2=60247` (`Spell 70672` CSI) | `C2=60248 'Hoverbike'` (`UV 541`, `vt=1`, `12.8 m/s`) | Rides from Woodhaven to Grimveil Enclave. |
| **`Q6997` / `Q7055`** *Wayfarer's Passage* | L9 Exile, C Celestion | `Obj 12983` / `12985`: Interact `34026` / `34027` | `C2=34026 / 34027 'Hoverbike'` (`UV 418 / 419`, `vt=1`, `12.8 m/s`) | Rides to Sylvan Glade (`Obj 12984` / `12986`). |
| **`Q7006`** *On to Sylvan Glade* | L9 Exile, C Celestion | `Obj 12987`: Talk `Kurg Caravan Dealer` (`35625`) | `C2=34531 'Caravan Kurg'` (`UV 420`, `vt=0`, `10.0 m/s`) | Rides from Hijunga Village to Sylvan Glade (`Obj 16393`). |
| **`Q6634` / `Q6635` / `Q6641`** *UFO* / *Dead End* / *A Narrow Escape* | L12–13 Dom, E Ellevar | Interact `Ikthian Transport Controls` `34934 / 30844 / 31663` (`Spell 36682`) | `C2=36646, 36682..36685, 36693, 36696, 36697 'Ikthian Crawler Disc'` (`UV 434..441`, `vt=4` HoverBoard posture, `60.0 m/s`) | Flies across Lake Sterling into Sterling Reach (`Obj 13183`), Command Post (`Obj 10395`), and out of neurotoxin cave (`Obj 11557`). |
| **`Q6901`** *The Reaper's Harvest* | L13 Exile, NE Celestion | `Obj 12650`: Embark `C2=32821` | `C2=33812 'Lukov's Speeder'` (`UV 414`, `vt=1`, `12.8 m/s`) | `60 s` timed escape from Grimhold Quarantine Zone blast (`Obj 12933`). |
| **`Q9898`–`Q9900`** *Thayd Tours 1–3* | L14 Exile, Thayd | `Obj 18895 / 18897 / 18899`: Hop on Tour Grinder | `C2=69653 'Jakke's' / 69654 'Beraxa's' / 69655 'Darak's Tour Grinder'` (`UV 571..573`, `vt=1`, `12.8 m/s`) | Guided capital tours (`Obj 18896 / 18898 / 18900`); capital `Protostar Tram` `C2=56215..56234` also uses `kind=9` (`UV 514..519`). |
| **`Q9902`–`Q9904`, `Q9905`** *Illium Tours 1–3* & *Auroria Deployment* | L14 Dom, Illium | `Obj 18912 / 18914 / 18916 / 18949`: Hop on Hot Rod | `C2=69791 'Aexa's' / 69795 'Vector's' / 69796 'Crydax's' / 69943 'Hot Rod to Hycrest'` (`UV 574..577`, `vt=1`, `12.8 m/s`) | Guided Illium tours & optional Hot Rod ride to Hycrest (`Protostar Tram` `C2=56239..56241` `UV 520..522`). |
| **`Q6562`** *Flying South for the War* | L18 Dom, C Auroria | `Obj 10191`: Interact `C2=29977` (`Spell 1817`, `2s`) | `C2=29977 'Dominion Escort Ship'` (`UV 392`, `vt=1`, `30.0 m/s`) | Flies from Hycrest to Gildgrass Airfield. |
| **`Q4649`** *That Boar Means War* | L20 Dom, Auroria | `Obj 6383`: Unlock `C2=17151` | `C2=17151` (*Otis*, `UV 227`, `vt=0`, `12.8 m/s`) | Rides rescued warboar Otis back to Deathwood Ranch. |
| **`Q4930`** *Getting Out Alive* | L21 (`preqL=18`) Exile, E Galeras | `Obj 8156`: Ride `C2=18515` | `C2=18515 'Stinger Transport'` (`UV 260`, `vt=0`, `30.0 m/s`) | Extraction flight from Stormwing Fortress (`WL 27767`) to Skywatch (`WL 27753`). |

#### C. Phase-1 Mount / Hoverboard Race Quests (`kind == 7`), Pseudo-Vehicle Bars, and Path/Challenge/Shiphand Vehicles

1. **L10–15 Capital & Open-World Mount Races (`kind == 7` + `prop 191` Ring Boosts):**
   - **`Q10115` (*zTrack: Celestial River Rush*, Celestion), `Q10116` (*zTrack: Savannah Speedway*, Deradune), `Q10117` (*zTrack: Whitevale Wipeout*, Whitevale)** (`conLevel = 13`, `prereqLevel = 10`, both factions): player rides a hoverboard (`vehicleTypeEnum == 4`) to `Starting Line` (`71711 / 71866 / 71848`, `Spell 82412`), then hits `Checkpoint 1..4` -> `Finish Line` (`Obj 19335..19340`, `19366..19371`, `19359..19364`), using `Holoring` (`71689/71690`), `Hoverboard Speed Boost` (`71695/72038/72039`), and `Knock To` jump ramps (`71910/71950/71951`) (`[table]`).
   - **`Q10611` (Exile, Thayd) / `Q10613` (Dominion, Illium) — *The Greatest Race* (`conLevel = 15`, `prereqLevel = 15`):** `Crankshaft` (`75866`) / `Throttle` (`75867`) grants provisional mount **`Spell4 = 88620 / 88621 'Cargo Racer'`** (`1500 ms` cast, `effectType = 36`, `dataBits = [75735, 1, 0]`) -> spawns **`C2=75735 'Lifty the Lifter'`** (`kind = 7`, `DI 40046` deliberately clunky **`2.25 m/s` base walk/run**!), raced across `Checkpoint 1..4` -> `Finish Line` (`Obj 21494..21499` / `21500..21505`) by chaining `Holoring Speed Boost` Tiers 1–5 (`Spell 88617 -> 88612..88616`, `prop 191 = 1.3x / 1.8x / 2.5x / 3.4x / 4.5x` for `10 s`), `Big Speed Boost` (`Spell 88618`, `prop 191 = 6.0x` for `5 s`), and `Hoverboard Jump` (`Spell 88619`, `ForcedMove 11` + `prop 191 = 5.0x`) (`[table]`).
2. **L1–20 Pseudo-Vehicle Action-Bar Quests (`et=31` Disguise + `et=23` `VehicleBar`, `player + 0xc0 == 0`):**
   - **Algoroc `Q7618` *Small But Effective* (L11):** Interacting with `C2=37346 'XAS Retrofitted Cannon'` casts `Spell 40526 'Entering Cannon'` (`3s` cast -> `CCState 12` root, `et=31` disguise `37734`, `SafeFall = 1`) and shows **`ABSS 354`** (`[0] st=6 40467 'Fire Cannon'`, `[1] GCBar 8`) -> firing launches player (`ForcedMove 3` `350..400` speed) and swaps bar to **`ABSS 355`** (`[0] st=6 40471 'Fire Retrorockets'`, `ForcedMove 4` brake + `prop 180 Gravity = 0.25` to credit `Obj 13884`) (`[table]`).
   - **Galeras `Q4761` *Anti-Air Support* (L14):** `C2=19709 'Automated Targeting Console'` casts `Spell 28129` (`et=23` **`ABSS 165`**: `[0] st=6 28130 'Acquire Target'`, `[1] st=6 28136 'Leave Cannon'` + `CCState 2`) (`[table]`).
   - **Ellevar `Q6794` *The Sunken Temple* (L9 Group 2+):** `C2=31372 'Eldan Terminal'` casts `Spell 35271 'Maintenancebot'` (`et=31` disguise `31377` + `et=23` **`ABSS 334`**: `[0] st=6 38190 'Destroy Probe'`) (`[table]`).
   - **Ellevar `Q6611` (`ABSS 287` `34436 'Missile'`), Celestion `Q6904` (`ABSS 326` `36469 'Inferno Reaper'`), Holiday `Q9758/9759` (`ABSS 1574/1575`), `Q10034/10035` *Snowblower Stoppage* (`Spell 80397/83529` -> `ABSS 1639/1646` `Jet Boost` / `Static Charge` / `Remove Power Suit`)** (`[table]`).
   - *(Unshipped / Cut `WorldZone 1480` / `0` rows present in tables but never reachable in retail zones: `Q3616/3617`, `Q3646`, `Q3828`, `Q3869`, `Q3914`, `Q4048`, `Q4270`, `Q4291`, `Q4299`, `Q4313`, `Q4807`, `Q4841`, `Q6595` (`[table]`).)*
3. **L1–20 Path Missions, Challenges & Shiphand Vehicles (`kind == 3`):**
   - **Scientist `PathMission 1707` (*DIAGNOSTICS: Copperworth Irrigation*, Ellevar L11):** Pilots `C2=30797 'Copperworth Farmbot'` (`kind = 3`, `UV 396`, `fl=0x1c4` no-jump, `10.0 m/s`) with **`ABSS 290`** (`34487 'Wallop'`, `34488 'Clobber'`, `34489 'Haymaker'`, `34490 'Spin Cycle'`, `34491 'Self-Destruct'`, `GCBar 8`) (`[table]`).
   - **Scientist `PathMission 1714` (*ANALYSIS: Hoogle Totems*, Celestion L6):** Raw-scanning totems morphs player into `C2=31754 'Wings of a Gribbon'` (`kind = 3`, `UV 402`, **`vt=2` 3D Flyer**, `fl=0x94d`) or `C2=52407 'Speed of a Dawngrazer'` (`kind = 3`, `UV 508`, `vt=0`, `fl=0x84d`) with **`ABSS 308`** (`[0] st=7 54670 'Return Form'`) (`[table]`).
   - **Ellevar `Challenge 511` (*Ravenok Racer*, L9):** Interacting with `C2=33486 'Runt'` (`kind = 3`, `UV 413`, `Spell 54654` CSI `970`) starts a time-tiered race (`ABSS 335`: `[0] st=6 36826 'Dismount'`), with optional `C2=33559 'Rio's Ravenok'` (`kind = 9`, `UV 421`) return taxi (`[table]`).
   - **L15–20 Shiphand `World 1627` (*Expedition: Rage Logic*, `PE 213/214`):** Pilots armed speeders `C2=32249 'Rocket Launcher Speeder'` (`UV 407`, `ABSS 311`), `C2=43809 'EMP Speeder'` (`UV 471`, `ABSS 398`), and `C2=43810 'Rail Gun Speeder'` (`UV 472`, `ABSS 399`) — all `kind = 3`, `vt = 1`, `flags = 0x42840` (no-jump `0x100` disabled, **`0x40000` hoverboard double-jump enabled**!), `20.0 m/s`, with `GCBar 8` in slot `4` (`[code][table]`).
   - **Shiphand `World 2188` (*Deep Space Exploration*, `PE 447`):** Pilots 3D-flying `C2=49286 'Maintenance Drone'` (`kind = 3`, `UV 488`, `vt = 2`, `fl=0x1c0` no-jump) with `ABSS 444` (`47353`, `47754`, `GCBar 8`) (`[table]`).

---

## 6. Proven vs. Server-Only (`[unproven]`) Boundary

| Aspect | Proven from Client (`[code]` / `[table]` / `[lua]`) | Server-Only (`[unproven]`) |
|---|---|---|
| **Tutorial (World 3460)** | Both Part 1 (`Q10527`/`Q10532`, `C2=73419 -> Spell 86744 -> 85562 + 85563`, `C2=58424` `UV 411`, `Holoring` `85483 -> 84387..85482` `1.3x..2.0x`, `Extra Gas` `85424` `1.5x`, `85574` premature dismount, `86877` Finish Line *Fanfare*) and Part 4 (`C2=74780 -> Spell 86778` `1.6x`) hoverboards, plus `mount + 0x190` requirement. | Exact world spawn coordinates of individual `Holoring` (`73416`) and `Extra Booster` (`73461`) placements along the Rider's Reef canyon between `WL 51738` and `WL 51734`. |
| **Tables, Seats & Bones** | `UnitVehicle.tbl` schema (`466` rows), `vehicleTypeEnum 0..9` physics, client `flags` (`0x100, 0x400, 0x800, 0x2000, 0x4000, 0x40000, 0x80000`), `ModelSequenceBySeatPosture.tbl` (`0`/`1` swap), `ModelBone.tbl` seat bones. | Server-only `UnitVehicle.flags` bits (`0x1..0x80, 0x200, 0x1000, 0x8000, 0x20000, 0x100000`) governing rider-damage forwarding and despawn policy. |
| **Enter / Exit / Bar / Aim** | `0x0262` (`maxHealth > 0` on `kind 3`, `+0x2b0` on `kind 7`), `0x01B0`, `0x086F`, `0x08C7`, `0x0636`/`0x0639`/`0x0638`/`0x063A`, `0x016C`/`0x016B` (`bar_index = 0`), `0x0096` `reticle_mode = 4` (`kind == 3` requirement for `Q4767` GTAE), `0x01AF` triggers & `3000 ms` debounce. | Server Ravel script mappings (`RavelSignal` IDs -> objective increments), server-chosen zone leash boundaries for quest vehicles, incoming-hit daze % on `kind == 7` mounts. |
