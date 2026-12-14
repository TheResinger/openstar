# Non-Taxi Vehicles (`kind == 3`): Enter/Exit, Seats, Vehicle Bar, and Control

Derived 2026-11-18 from `WildStar64.exe` (via read-only Ghidra), client `.tbl` tables (`UnitVehicle.tbl`, `ModelSequenceBySeatPosture.tbl`, `Creature2.tbl`, `Creature2DisplayGroupEntry.tbl`, `Creature2DisplayInfo.tbl`, `ActionBarShortcutSet.tbl`, `Spell4.tbl`, `Spell4Base.tbl`, `Spell4Effects.tbl`, `SpellEffectType.tbl`, `Spell4CastResult.tbl`, `InputAction.tbl`, `Quest2.tbl`, `QuestObjective.tbl`), stock UI Lua/XML (`ActionBarFrame.lua`, `ActionBarFrame.xml`, `ActionBarShortcut.lua`, `TargetFrame.lua`). ``.

Confidence markers used throughout:
- **`[code]`**: proven directly from `WildStar64.exe` decompilation/disassembly.
- **`[table]`**: proven from client `.tbl` schemas and row data.
- **`[lua]`**: proven from stock client UI `.lua` / `.xml` addons.
- **`[inferred]`**: logical consequence of client code + table constraints; server-side pairing not yet packet-captured.
- **`[unproven]`**: server-authored mapping or runtime policy not recoverable from client assets alone.

---

## 1. Architectural Overview: Vehicle (`kind 3`) vs Mount (`kind 7`) vs Taxi (`kind 9`)

The WildStar client attaches a rider to any world vehicle through three fields on `CPlayerUnit` / `CWorldUnit` (`[code]`):
- **`unit + 0xc0`** (`u32`): attached `vehicle_unit_id` (`0` when unmounted).
- **`unit + 0xc4`** (`u32`): `seat_type` (`0` = Pilot, `1` = Passenger, `2` = Gunner; reset to `3` when unmounted).
- **`unit + 0xc8`** (`u32` / `u8`): `seat_index` (`0..7`).

Although personal mounts ([_MOUNTS.md](_MOUNTS.md)), quest/world vehicles, and taxis ([_TAXI.md](_TAXI.md)) share `unit + 0xc0..+0xc8` and the virtual `IsVehicleUnit` predicate (`vtable + 0x20`), the client distinguishes them strictly by `vehicle->kind` (`*(int *)(vehicle + 0x80)`, `Creature2.CreationTypeEnum`, `[code]`+`[table]`):

| Aspect | `kind == 3` (`"Vehicle"`) | `kind == 7` (`"Mount"`) | `kind == 9` (`"Taxi"`) |
|---|---|---|---|
| `Creature2.tbl` rows | `141` rows (`Matilda`, `Mark IX Rocket Bike`, `Defense Turret`, `Exile Precession Bomber`, etc.) (`[table]`) | `176` rows (collectible/provisional mounts) (`[table]`) | `220` rows (dropships, shuttles, quest/flight-path vehicles) (`[table]`) |
| `0x0262` spawn tail (`FUN_140096750`, `FUN_140096850`, `FUN_140456960`) | `18b creature2_id`, `14b unit_vehicle_id`, `3b passenger_count`, `{2b, 3b, 32b}[count]` (`[code]`) | `18b creature2_id`, `14b unit_vehicle_id`, `32b owner_unit_id` (`+0x2b0`), `3b passenger_count`, `{2b, 3b, 32b}[count]` (`[code]`) | Identical to `kind == 3` (`[code]`) |
| Seating / link packet | [0x086F](0x086F-VehiclePassengerAdd.md) / [0x08C7](0x08C7-VehiclePassengerRemove.md) (updates **both** `vehicle + 0x190` and `rider + 0xc0..+0xc8`) (`[code]`) | [0x086F](0x086F-VehiclePassengerAdd.md) / [0x08C7](0x08C7-VehiclePassengerRemove.md) (or `0x0262` inline passenger + [0x089B](0x089B-UnitMountLink.md); **`mount + 0x190` must hold `(0, 0, rider)`** for `prop 191` speed in `FUN_1405b45e0`) (`[code]`) | [0x086F](0x086F-VehiclePassengerAdd.md) / [0x08C7](0x08C7-VehiclePassengerRemove.md) (`[code]`) |
| World click-to-board (`ActivationType 0x1B`) | **Supported** -> sends [0x01B0 VehicleBoardRequest](0x01B0-VehicleBoardRequest.md) (`FUN_140479560`, `FUN_14039e260`) (`[code]`) | Explicitly excluded (`kind != 7` in `FUN_140479560`) (`[code]`) | Allowed by `vtable+0x20` only if `UnitVehicle` has open seats and friendly (`[code]`) |
| Disembark via [0x01AF](0x01AF-VehicleDisembarkRequest.md) (`FUN_14039e400`) | **Allowed** unless `UnitVehicle.vehicleTypeEnum == 7` (`FUN_14039e1a0`) (`[code]`) | **Allowed** (`[code]`) | **Blocked** (`vehicle->kind == 9` returns immediately) (`[code]`) |
| Movement authority | Pilot/turret: [0x0636](0x0636-SetControlledUnit.md) -> `vehicle_unit_id`; passive passenger: [0x0639](0x0639-ControlRevoked.md) (`[code]`+`[inferred]`) | [0x0636](0x0636-SetControlledUnit.md) -> `mount_unit_id` (or rider-driven in buff-only mode) (`[code]`) | [0x0639](0x0639-ControlRevoked.md); spline driven by [0x0638](0x0638-UnitCommands.md) (`[code]`) |
| Rider `MountSpeedMultiplier` (`+0xbbc`, prop `191`) | **Not applied** (`FUN_1405b45e0` gates on `CreationTypeEnum == 7`) (`[code]`) | **Applied** (`[code]`) | Not applied (`[code]`) |
| Deep-water auto-`0x01AF` (`FUN_1403a25c0`) | **Not triggered** (only `vehicleTypeEnum == 6` glider ground-touch sends `0x01AF`) (`[code]`) | **Triggered** when swimming unless `vehicleTypeEnum == 4` (Hoverboard) (`[code]`) | Not triggered (`[code]`) |
| Vehicle action bar (`bar_index = 0`) | Populated via [0x016C](0x016C-ActionBarShortcutBar.md) / [0x016B](0x016B-ActionBarShortcutDynamic.md) (`shortcutType = 7`, `3`, `6`) (`[code]`+`[lua]`) | None (normal player LAS remains active) (`[code]`) | Optional (e.g. armed bomber flights using `shortcutType = 7` where `caster = vehicle` accepts `kind 3` or `9`) (`[code]`) |
| Unit-frame swap (`TargetFrame.lua`) | **Swaps primary player frame to `vehicle`**, puts player in secondary cluster (`[lua]`+`[code]`) | Keeps player on primary frame; shows secondary mount HP bar (`[lua]`+`[code]`) | Keeps player on primary frame (`Unit:IsInVehicle()` is `false` for `kind 9`) (`[lua]`+`[code]`) |

### 1.1 Lua Vehicle / Mount / Control Inspection Matrix (`[code]`)

| Lua API | Client C++ Function | Exact Return Condition (`[code]`) |
|---|---|---|
| `GameLib.GetPlayerVehicleUnit()` | `FUN_1406f71e0` -> `FUN_14039df50` | Attached unit (`local_player + 0xc0`) iff **`vehicle->kind == 3`** (`nil` for `7` and `9`) |
| `GameLib.GetPlayerMountUnit()` | `FUN_1406f7140` -> `FUN_14039de90` | Attached unit iff **`vehicle->kind == 7`** |
| `GameLib.GetPlayerTaxiUnit()` | `FUN_1406f7190` -> `FUN_14039def0` | Attached unit iff **`vehicle->kind == 9`** |
| `GameLib.GetPlayerGenericVehicleUnit()` | `FUN_1406f7230` -> `FUN_14039dfb0` | Attached unit iff `vtable+0x20(vehicle) != 0` (`3`, `7`, or `9`) |
| `IsInVehicle()` (global) | `FUN_14050c260` | `true` iff `local_player + 0xc0` resolves and `vtable+0x20(vehicle) != 0` (`3`, `7`, or `9`) |
| `GameLib.GetControlledUnit()` | `FUN_1406f6700` | `world->controlled_unit` (`world + 0x6490`) |
| `GameLib.IsControlledUnit(u)` | `FUN_1406f6780` | `true` iff `u == world->controlled_unit` |
| `GameLib.Disembark()` | `FUN_1406f73c0` -> `FUN_14039e400` | Sends `C2S 0x01AF` if `vtable+0x20 != 0`, `kind != 9`, `vehicleTypeEnum != 7`, and 3000 ms debounce expired |
| `GameLib.CanDisembarkVehicle()` | `FUN_140702890` | `true` iff `vehicle->kind == 3` and `(vehicle->unit_vehicle == NULL \|\| vehicleTypeEnum != 5)` |
| `Unit:GetVehicle()` | `FUN_140659010` | Attached unit at `unit + 0xc0` regardless of `kind` (`3`, `7`, or `9`) |
| `Unit:IsInVehicle()` | `FUN_140661880` | `true` iff attached unit has **`vehicle->kind == 3`** |
| `Unit:IsMounted()` | `FUN_140661900` | `true` iff attached unit has **`vehicle->kind == 7`** |
| `Unit:GetUnitMount()` | `FUN_140661b90` | Attached unit iff **`vehicle->kind == 7`** |
| `Unit:GetMountHealth()` / `GetMountMaxHealth()` | `FUN_140661a30` / `FUN_140661980` | Reads `vtable+0x40` / `vtable+0x48` iff `((vehicle->kind - 3U) & 0xfffffffb) == 0` (**both `kind 3` and `kind 7`**) |
| `Unit:ShouldDisplayMountHealth()` | `FUN_140661ae0` | For `kind 3` or `7`, returns `false` when `(*(u8 *)(vehicle + 0x28) & 1) != 0`, else `true` |
| `Unit:GetType()` | `FUN_140649e20` | `"Vehicle"` (`3`), `"Mount"` (`7`), `"Turret"` (`12`), `"Player"` (`20`) |

### 1.2 Unit Frame Swap Trap (`TargetFrame.lua`, `[lua]`+`[code]`)

In `TargetFrame.lua` (`lines 479–503, 917–919, 1007–1009`):
1. When `unitTarget:IsInVehicle()` (`vehicle->kind == 3`), `TargetFrame` replaces `unitPlayer = unitPlayer:GetVehicle()` as the **primary unit frame** (displaying the vehicle's name, health, shield, absorb, and spell cast bar!) and pushes the player into the secondary cluster frame (`spr_TargetFrame_FrameVehicle`).
2. Immediately afterward (`TargetFrame.lua:502`), `if unitTarget:GetMaxHealth() == 0 and unitTarget:GetHealth() == 0 then self.wndMainClusterFrame:Show(false); return end`.
3. **Mandatory server rule (`[lua]`+`[code]`):** Every `kind == 3` vehicle that seats a player **must** spawn in [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) with **`maxHealth > 0`** (`health > 0` while alive), or the player's entire primary unit frame and cast bar disappear while seated!

---

## 2. Protocol Message Map

| Opcode | Dir | Name | Role in Non-Taxi Vehicles |
|---|---|---|---|
| [0x0262](0x0262-RegisterWorldUnit.md) | S2C | `RegisterWorldUnit` | Spawns the `kind == 3` vehicle (`creature2_id`, `unit_vehicle_id`, `display_info_id`, `health`/`maxHealth`, `faction`, transform, inline `passengers`) (`[code]`) |
| [0x0355](0x0355-UnitDestroy.md) | S2C | `UnitDestroy` | Despawns temporary/summoned/destroyed vehicles **after** [0x08C7](0x08C7-VehiclePassengerRemove.md) (`[code]`) |
| [0x07EA](0x07EA-SetInteraction.md) | S2C | `SetInteraction` | Optional override for interaction mask (`bit 27 = 1 << 0x1B = 0x08000000` `"Vehicle"`, `bit 0 = 0x1` `"Generic"`) (`[code]`) |
| [0x01B0](0x01B0-VehicleBoardRequest.md) | C2S | `VehicleBoardRequest` | Sent when the player clicks a world vehicle via `ActivationType 0x1B` (`{32b vehicle_unit_id, 2b seat_type=3, 3b seat_index=0}`) (`[code]`) |
| [0x01AF](0x01AF-VehicleDisembarkRequest.md) | C2S | `VehicleDisembarkRequest` | Empty-body request to exit the current vehicle (`GCBar 8`, `Dismount` key, `GameLib.Disembark()`, cast/craft/stuck) (`[code]`) |
| [0x086F](0x086F-VehiclePassengerAdd.md) | S2C | `VehiclePassengerAdd` | Seats a rider (`{32b vehicle_unit_id, 2b seat_type, 3b seat_index, 32b rider_unit_id}`), updates `vehicle + 0x190` and `rider + 0xc0..+0xc8`, fires Lua `"Mount"(1)` (`[code]`) |
| [0x08C7](0x08C7-VehiclePassengerRemove.md) | S2C | `VehiclePassengerRemove` | Removes a rider (`{32b vehicle_unit_id, 32b rider_unit_id}`), clears `vehicle + 0x190` entry and `rider + 0xc0`, fires Lua `"Mount"(0)` (`[code]`) |
| [0x0636](0x0636-SetControlledUnit.md) | S2C | `SetControlledUnit` | Hands movement/aiming authority (`world + 0x6490`) to `vehicle_unit_id` on enter, and back to `player_unit_id` on exit (`[code]`) |
| [0x0635](0x0635-ControlAck.md) | C2S | `ControlAck` | Client acknowledgement `{u32 token}` answering `0x0636` (`[code]`) |
| [0x0637](0x0637-ClientUnitCommands.md) | C2S | `ClientUnitCommands` | Client movement/yaw/pitch command stream emitted for `vehicle_unit_id` while `controlled_unit == vehicle` (`[code]`) |
| [0x0638](0x0638-UnitCommands.md) | S2C | `UnitCommands` | Server movement/spline/placement commands for NPC-driven vehicles and post-exit player ground placement (`[code]`) |
| [0x0639](0x0639-ControlRevoked.md) | S2C | `ControlRevoked` | Revokes local movement (`world + 0x7040 = 0`) for passive passengers so they do not stream `0x0637` while carried (`[code]`+`[inferred]`) |
| [0x0634](0x0634-MovementControlMode.md) | S2C | `MovementControlMode` | GM/debug `Control`-toggleable free-fly (`1`) / noclip (`2`); **not** used for normal vehicles (`0`) (`[code]`) |
| [0x016C](0x016C-ActionBarShortcutBar.md) | S2C | `ActionBarShortcutBar` | Populates or clears `VehicleBar` (`bar_index = 0`) from an `ActionBarShortcutSet.tbl` row (`unit_id = vehicle_unit_id`) (`[code]`+`[lua]`) |
| [0x016B](0x016B-ActionBarShortcutDynamic.md) | S2C | `ActionBarShortcutDynamic` | Populates `VehicleBar` (`bar_index = 0`) from an ad-hoc list (`count <= 6`, nonzero `object_id`) (`[code]`+`[lua]`) |
| [0x0096](0x0096-CastIndexedAction.md) | C2S | `CastIndexedAction` | Casts a spell shortcut on `VehicleBar` (`bar_group = 0`, `slot_index = 0..5`) or `FloatingSpellBar` (`bar_group = 7/8`) (`[code]`) |
| [0x00FB](0x00FB-FallReport.md) | C2S | `FallReport` | Sent by `FUN_1403a25c0` on hard landings even when `controlled_unit` is a `kind == 3` vehicle (`[code]`) |

---

## 3. Client Data Tables: `UnitVehicle`, Seat Postures, and Attachment Bones

### 3.1 `UnitVehicle.tbl` Schema (`FUN_140247fe0` / `FUN_140248240`, `466` rows, `[code]`+`[table]`)

Resolved at spawn (`0x0262` `unit_vehicle_id`, fallback `Creature2.unitVehicleId`) and stored at **`vehicle + 0xb8`** (`plVar[0x17]`):

| Offset | Column | Type | Meaning |
|---|---|---|---|
| `+0x00` | `ID` | `u32` | 14-bit row ID (`1..609` in retail data) |
| `+0x04` | `vehicleTypeEnum` | `u32` | Physics/camera/disembark/lean archetype `0..9` (Section 3.2) |
| `+0x08` | `numberPilots` | `u32` | Pilot seat count (`0..1` in all 466 rows) |
| `+0x0c..+0x10` | `pilotPosture00..01` | `u32[2]` | Seat posture enum `0..6` for pilot seats `0..1` |
| `+0x14` | `numberPassengers` | `u32` | Passenger seat count (`0..6`) |
| `+0x18..+0x2c` | `passengerPosture00..05` | `u32[6]` | Seat posture enum `0..6` for passenger seats `0..5` |
| `+0x30` | `numberGunners` | `u32` | Gunner seat count (`0..1` in retail data; schema supports up to `6` postures) |
| `+0x34..+0x48` | `gunnerPosture00..05` | `u32[6]` | Seat posture enum `0..6` for gunner seats `0..5` |
| `+0x4c..+0x58` | `vendorItemPrice`, `localizedTextIdName`, `localizedTextIdTooltip`, `buttonIcon` | `u32`, `u32`, `u32`, `wstring` | Mount collectibles / vendor metadata |
| `+0x60` | `flags` | `u32` | Bitmask controlling jump, water-skim, visual dirty, customization (Section 3.3) |
| `+0x64` | `soundEventIdTakeoff` | `u32` | Played in `FUN_14039e4d0` when boarding a `kind == 9` taxi |
| `+0x68` | `soundEventIdLanding` | `u32` | Landing sound event ID |
| `+0x6c..+0x78` | `waterSurfaceEffectIdMoving/Standing/JumpIn/JumpOut` | `u32[4]` | Water surface VFX overrides |

### 3.2 `UnitVehicle.vehicleTypeEnum` (`0..9`) — Complete Client Semantics (`[code]`+`[table]`)

| Value | Rows | Archetype | Client Predicates & Exact Runtime Effects (`[code]`) | Representative `kind == 3` / `7` / `9` Examples (`[table]`) |
|---|---|---|---|---|
| `0` | `323` | **Ground / Turret / Walker** | Standard ground physics; default seat animation. | `Matilda` (`UV 158`), `Suction-O-Matic` (`UV 217`), `Radiant Legion Stealthbot` (`UV 322`), `Defense Turret` (`UV 482`), `Flank Tank` (`UV 449`) |
| `1` | `75` | **Bike / Speeder** | `FUN_14046cdc0` (`(0x10a >> vt) & 1`) blends bike banking sequences `0xa4`/`0xa5` from turn rate. | `Mark IX Rocket Bike` (`UV 317`), `Dominion Speeder` (`UV 176`), `Corpse Rider` (`UV 346`), `Exile Precession Bomber` (`UV 258`), `Explosive Mammodin` (`UV 352`) |
| `2` | `32` | **Air / Flyer** | `FUN_14039e130` returns `1` (`vt` in `{2, 3, 7}`) -> 3D air movement domain (`uVar27 = 3` in `FUN_1403a25c0`). | `Maintenance Drone` (`UV 488`), `Buzzbing Morph` (`UV 538`), `Air Elemental Morph` (`UV 540`), `Surveillance Camera` (`UV 565`) |
| `3` | `1` | **Flying Hoverbike** | Passes **both** `FUN_14039e130` (3D air domain) and `(0x10a >> vt) & 1` (bike banking `0xa4`/`0xa5`). | `Chua Modified Hoverbike` (`UV 409`, `C2=32530`) |
| `4` | `16` | **Hoverboard** | `FUN_14047be40` / `FUN_14047c060` (`L"bIsHoverboard"` in `FUN_1404eeec0`); skims over water (`FUN_14047bf60`); suppresses `kind 7` deep-water dismount (`FUN_1403a25c0`); hoverboard jump/idle sequences (`0x1526`/`0x1527`/`0xf5`/`0xf6`). | `Hoverboard Mount` (`UV 411`, `C2=34341` `kind 3` & `C2=58978` `kind 7`), `Ikthian Crawler Disc` (`UV 434..441`) |
| `5` | `10` | **Taxi / Shuttle** | `GameLib.CanDisembarkVehicle()` (`FUN_140702890`) returns `false`; `FUN_14046cdc0`/`FUN_14046f1c0` apply shuttle pitch/roll blends (`0xf8`/`0xf9`). | `DTA Dropship` (`UV 335`), `Protostar Taxi` (`UV 473`), `Shiphand Shuttle` (`UV 168..170`) |
| `6` | `1` | **Glider** | `FUN_14047bf00` / `FUN_14047c0e0`: attachment bone forced to `0` (`FUN_14047bc60`); forward/back keys modulate glide throttle `world + 0x7914` (`FUN_1403a25c0`); skims water (`FUN_14047bf60`); touching ground (`local_410 != 0`) auto-sends `0x01AF`! | `UV 487` (`C2=49192`) |
| `7` | `3` | **Starship / Airship (Locked Flight)** | `FUN_14039e1a0` / `FUN_14047c120`: **blocks `0x01AF` disembark** (`FUN_14039e400`), **blocks cast auto-dismount** (`FUN_14047bfd0`), **forces continuous mouse-look steering** (`FUN_1404dac20`, `FUN_1404daeb0`), enables 3D air domain (`FUN_14039e130`) and water-skim (`FUN_14047bf60`), and uses ship pitch blends (`FUN_14046f1c0`). | `Dominion Airship` / `Exile Airship` (`UV 491`, `C2=49898/49901`), `Dominion/Exile Attack Ship` (`UV 557`, `C2=65614/65615`), `UV 470` (`C2=43697/44110`) |
| `8` | `3` | **Tank / MechWalker** | `(0x10a >> vt) & 1` blends tank banking sequences `0x10b`/`0x10c` (`FUN_14046cdc0`). | `Protostar Snowtron 9000` (`UV 583`, `C2=70611`), `Protostar Spider-Rider` (`UV 579`) |
| `9` | `2` | **Snarfelynx / Special Mount** | `FUN_14047bea0` / `FUN_14047c0a0` special idle transition in `FUN_14046cdc0`. | `Snarfelynx` / `Kroggenbull` (`UV 578`, `UV 586`) |

### 3.3 `UnitVehicle.flags` (`+0x60`) Bits Tested by the Client (`[code]`)

| Bit / Mask | Client Function(s) | Client Effect (`[code]`) |
|---|---|---|
| `0x00100` (bit 8) | `FUN_1403a25c0` (`line 5188`) | **Disables jumping** while controlling the vehicle (`uVar27 = ((flags & 0x100) == 0)`). Set on turrets, cannons, stealthbots, and rocket bikes (`UV 317, 352, 448, 449, 482, 486`). |
| `0x00400` (bit 10) | `FUN_1403a6590` -> `FUN_1403c95e0` -> `FUN_1403c9500` | **Subzone mount/vehicle restriction check:** on zone/subzone change, tests enclosing `WorldZone.flags` (`0x10`/`0x100` for `vehicleTypeEnum` `0, 1, 4, 8, 9`; `0x40`/`0x200` for `vt == 6` Glider; `0x80`/`0x400` for `vt == 7` Starship) and auto-sends [0x01AF](0x01AF-VehicleDisembarkRequest.md) when forbidden. Set on all personal mounts (`UV 1, 167, 411, 536, 568, ...`). |
| `0x00800` (bit 11) | `FUN_14047c160` | Vehicle predicate helper returning `flags & 0x800` (no active callers in retail `.text`). |
| `0x02000` (bit 13) | `FUN_14047b820`, `FUN_14047b9b0` | Sets `vehicle + 0xd00 = 1` (visual/model dirty) when **any** seat (including passenger/gunner, not just `seat_type == 0`) adds or removes a rider. |
| `0x04000` (bit 14) | `FUN_1404ce430` | Blocks mount customization (`bCanCustomize = ~flags >> 14 & 1`). |
| `0x40000` (bit 18) | `FUN_14039e210` | Enables hoverboard-style movement handling in `FUN_1403a25c0` even when `vehicleTypeEnum != 4` (e.g. `Rocket Launcher Speeder` `UV 407`, `EMP/Rail Gun Speeder` `UV 471/472`). |
| `0x80000` (bit 19) | `FUN_14047bf60`, `FUN_1403a25c0` | **Water-skimming:** keeps the vehicle hovering across water surfaces instead of submerging (`UV 411, 536, 587, 608, 609`). |

Other bits present in `UnitVehicle.tbl` (`0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80, 0x200, 0x1000, 0x8000, 0x20000, 0x100000`) are not masked by client `.text` functions (`[code]`) and represent server-side or editor flags (e.g. damage/combat/despawn/visibility policies, `[unproven]`). Notice `UV 448, 482` (`Defense Cannon`, `Defense Turret`) carry `flags = 0x9140` (`0x100` no-jump + `0x8000 | 0x1000 | 0x40`), and `UV 449, 455` (`Flank Tank`) carry `0x1940` (`[table]`).

### 3.4 Seat Posture Enum (`0..7`) and Attachment Bones (`[code]`+`[table]`)

`FUN_14047bba0(rider)` reads `rider + 0xc4` (`seat_type`) and `rider + 0xc8` (`seat_index`) against `UnitVehicle` (`vehicle + 0xb8`) and returns the rider's posture enum (`7` when unmounted; `0` if `seat_index` exceeds the configured count for that `seat_type`). `FUN_1401db470` remaps every rider animation sequence through `ModelSequenceBySeatPosture.tbl` (`30` rows) — **note that indices `0` and `1` swap `Medium` and `Narrow`** (`[code]`):

| Posture Enum | `ModelSequenceBySeatPosture.tbl` Column | Offset in `.tbl` | Rider Lean Sequences (`FUN_14046f1c0`) |
|---|---|---|---|
| `0` (default) | `modelSequenceIdMedium` | `+0x0c` | `0x70` / `0x71` |
| `1` | `modelSequenceIdNarrow` | `+0x08` | `0x70` / `0x71` |
| `2` | `modelSequenceIdWide` | `+0x10` | `0x70` / `0x71` |
| `3` | `modelSequenceIdBike` | `+0x14` | `0xa4` / `0xa5` |
| `4` | `modelSequenceIdHoverBoard` | `+0x18` | `0xf5` / `0xf6` (air) |
| `5` | `modelSequenceIdGlider` | `+0x1c` | `0x102` / `0x103` |
| `6` | `modelSequenceIdTank` | `+0x20` | `0x10b` / `0x10c` |
| `7` | *(unmounted — no remap)* | — | — |

`FUN_14047bc60(rider)` selects the 3D model bone on the vehicle to which the rider's world transform is locked (`[code]`):
- `vehicleTypeEnum == 6` (`Glider`): returns bone **`0`** (root).
- `seat_type == 0, seat_index == 0` (**Pilot 0**):
  - If `vehicle->kind == 7` (Mount): bone **`0x42`** (`66`).
  - Otherwise (`kind == 3` or `9`): queries `vehicle_model->HasBone(0x13)` (`vtable + 0x350`); uses bone **`0x13`** (`19`) if present, else falls back to **`0x42`** (`66`).
- `seat_type == 1, seat_index in 0..5` (**Passengers 0..5**): reads `DAT_140b670d8[seat_index]` = **`[0x14, 0x81, 0x82, 0x83, 0x84, 0x85]`** (`[20, 129, 130, 131, 132, 133]`).
- `seat_type == 2` (**Gunners**) or any higher index: returns **`0`** (attaches at model origin unless driven by sub-object/turret rig).

---

## 4. Entering a Vehicle: Three Authored Paths & Exact S2C Sequence

### 4.1 Path A — Clicking a World-Interactive Vehicle (`ActivationType 0x1B` -> `C2S 0x01B0`, `[code]`)

World vehicles placed in a zone (`Flank Tank`, `Defense Turret`, `Grimvoid Speeder`, `Darkspur Hoverbike`, `DRED Parcel Delivery Chute`, etc.) become directly clickable without needing a custom quest spell:
1. **Automatic client enable (`FUN_140479560`, `[code]`):** sets `ActivationType 0x1B` (`"Vehicle"`, `unit + 0x20ac`, cursor/tooltip `L"Vehicle"`, default range `5.0 m`) whenever:
   - `vehicle->kind != 7` and `vtable+0x20(vehicle) != 0`,
   - `vehicle` is alive (`FUN_140482450 == 0`), interactable (`(unit_flags & 0x4000) == 0`), and non-hostile (`FUN_14046c6a0 == 0`),
   - Local player is either unmounted **or** on a `kind == 7` personal mount (`FUN_14039e0e0 == 0 || FUN_14039e0a0 != 0`),
   - **`FUN_14047b5c0(vehicle) != 0`**: `vehicle + 0xb8` (`UnitVehicle*`) is **non-null** and has at least one unoccupied seat across `numberPilots`, `numberPassengers`, or `numberGunners` in `vehicle + 0x190`, and
   - Local player is not already in `vehicle + 0x190`.
   *(Note: if `Creature2.unitVehicleId == 0` — `7` `CreationTypeEnum == 3` rows in `Creature2.tbl`, including `32563` *Webwood Spiderbot*, `42385`, and `42412` — and `0x0262` sends `unit_vehicle_id = 0`, `vehicle + 0xb8` is `NULL`: `FUN_14047b5c0` returns `0`, and `0x086F` (`FUN_14047b820` @ `0x14047b820`) / `0x08C7` (`FUN_14047b9b0` @ `0x14047b9b0`) dereference `*(vehicle + 0xb8) + 0x60` without a null check when `seat_type != 0`! Always populate a valid `unit_vehicle_id` in `0x0262` for boardable or scripted `kind == 3` units, `[code]`+`[table]`.)*
2. **Client click -> [0x01B0 VehicleBoardRequest](0x01B0-VehicleBoardRequest.md) (`[code]`):**
   - Right-clicking or pressing `Interact` (`InputAction 0x0C`) runs `FUN_14039d600 -> FUN_14039e260`, validating range (`5.0 m` default, or `Creature2.spell4IdActivate*` min/max range when authored, e.g. `Spell 1817 'Placing'` on `C2=1599, 20193, 24295, 26377, 38378`) and sending **`C2S 0x01B0 {vehicle_unit_id, seat_type = 3, seat_index = 0}`**.
   - Note the distinction between `ActivationType 0x1B` (`"Vehicle"`) and `ActivationType 0x00` (`"Generic"`, `FUN_14039d4a0`): `0x1B` sends `0x01B0` immediately and only uses `spell4IdActivate00` for range bounds, whereas if a server explicitly sets `0x07EA` bit `0` (`Generic`) on a unit with `spell4IdActivate00` (such as `Spell 1817` 2000 ms cast or `Spell 80238` `SummonVehicle`), `FUN_14039d4a0` casts that spell via the spell pipeline instead (`[code]`+`[table]`).

### 4.2 Path B — Summon / Embark Spells (`C2S 0x0096` / `0x009D` / `0x0175` / `0x0943`, `[table]`+`[code]`)

Quest items, objective shortcuts (`0x0176` -> `0x009D`), floating-bar spells (`0x0096`), or world gadget interactions trigger server-side vehicle creation and boarding through spell effects in `Spell4Effects.tbl` (`[table]`):
- **`SpellEffectType 6` (`SummonVehicle`):**
  - `dataBits00` = `Creature2.ID` (`CreationTypeEnum == 3`),
  - `dataBits01` = override `UnitVehicle.ID` (when nonzero, overrides `Creature2.unitVehicleId` in `0x0262`; e.g. `Spell 29420 'Summon Hoverbike'` for Q4670 spawns `C2=22404` with `UnitVehicle 317`; `Spell 76063` spawns `C2=67461` with `UnitVehicle 563`),
  - `dataBits02` = `1` (auto-board caster `[inferred]`).
- **`SpellEffectType 36` (`Mount`):** while 237 rows spawn `kind == 7` personal mounts, 2 quest spells use `effectType == 36` with **`CreationTypeEnum == 3`** vehicles (`Spell 30768` for Q5535 *Road Kill* -> `C2=24340 'Corpse Rider'`, `UV 346`; `Spell 26616` -> `C2=10890 'Bloodfire Alpha'`, `UV 41`) (`[table]`). Because `Creature2.CreationTypeEnum == 3`, the spawned unit is a `kind == 3` vehicle (`Unit:IsInVehicle() == true`) and must follow the `kind == 3` enter sequence below (`[code]`+`[table]`).
- **`SpellEffectType 21` (Deployable / Proxy Unit) & `SpellEffectType 97`:** used by deployable turrets/rovers (e.g. `Spell 80238` combining `effectType 6` + `97`) (`[table]`).

### 4.3 Path C — Server-Forced / Quest-Scripted Seating (`[inferred]`)

Accepting a quest, selecting a dialog option, stepping into a quest trigger volume, or completing a ClientSideInteraction can spawn (or reuse) a `kind == 3` vehicle and seat the player directly without `0x01B0` (`[inferred]`).

### 4.4 Canonical S2C Enter Sequence (`[code]`+`[lua]`+`[inferred]`)

Regardless of whether entry started from `0x01B0` (Path A), a spell (Path B), or a quest script (Path C), the server sends the following ordered S2C sequence:

1. **Dismount existing `kind == 7` personal mount if active (`[code]`+`[inferred]`):**
   - Because `FUN_14039e260` allows boarding a `kind == 3` vehicle while mounted on a `kind == 7` mount, detach any active personal mount (`0x089B {player_unit_id, 0, 3, 0}` + `0x0355` if a mount unit was spawned) before seating in the new vehicle.
2. **Spawn (or ensure AOI registration of) the `kind == 3` vehicle via [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) (`[code]`+`[lua]`):**
   - `kind = 3` (`Vehicle`),
   - `creature2_id` = `Creature2.ID`,
   - `unit_vehicle_id` = `UnitVehicle.ID` (**must be nonzero** for seat postures, flags, and `0x1B` occupancy),
   - `display_info_id` = valid `Creature2DisplayInfo.ID` from `Creature2DisplayGroupEntry.tbl` (supplies model + `walk*`/`run*` speeds in `FUN_1405b4780`),
   - `health > 0` and **`maxHealth > 0`** (required so `TargetFrame.lua:502` does not hide the primary unit frame!),
   - `passenger_count = 0` on fresh spawn so step 3 (`0x086F`) fires Lua `"Mount"(1)` (for observers entering AOI *later* while the rider is already seated, include active riders inline in `0x0262`'s `passengers` array!).
3. **Seat the player via [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md) (`[code]`):**
   - Send `0x086F {vehicle_unit_id, seat_type, seat_index, rider_unit_id = player_unit_id}`.
   - Updates `vehicle + 0x190`, marks `vehicle + 0x18a8 = 1` (hiding `ActivationType 0x1B` if all seats are now full), writes `player + 0xc0/+0xc4/+0xc8`, refreshes posture/camera (`FUN_14039e4d0`), and fires Lua **`"Mount"(1)`**.
4. **Update movement/control authority and rider platform (`[code]`+`[inferred]`):**
   - **Pilot or aimable stationary turret (`seat_type == 0`):** send **[0x0636 SetControlledUnit](0x0636-SetControlledUnit.md)** `{token, reset_commands = false, unit_id = vehicle_unit_id}`. Client replies [0x0635 ControlAck](0x0635-ControlAck.md) `{token}`, switches `world + 0x6490` to `vehicle`, copies `player->target_id` to `vehicle->target_id` (`FUN_1403968b0`), and streams [0x0637 ClientUnitCommands](0x0637-ClientUnitCommands.md) for `vehicle_unit_id`.
   - **Passive passenger (`seat_type == 1` or non-steering `2`, e.g. multi-seat transport or NPC-piloted bomber):** send **[0x0639 ControlRevoked](0x0639-ControlRevoked.md)** so `rider + 0xD50 == 0` and the rider stops sending `0x0637` for their own unit (`[code]`).
   - **Bind the rider's platform channel to `vehicle_unit_id` (`FUN_1407135f0` & `FUN_1405b5070`, `[code]`):** send **[0x0638 UnitCommands](0x0638-UnitCommands.md)** on `player_unit_id` (`reset_commands = true, server_controlled = true`) carrying `[SetTime(server_ms), SetPlatform(vehicle_unit_id), SetPosition({0, 0, 0}, blend = false), SetRotation({0, 0, 0}, blend = false)]` (**after** `0x0636` / `0x0639`, since `FUN_14057a830` ignores `0x0638` on a locally controlled unit). `FUN_1405b5070` (`unit + 0xf00 = platform`) transforms the rider's local `{0, 0, 0}` into `vehicle`'s world matrix while `FUN_140459330` attaches the character skeleton to the seat bone (`FUN_14047bc60`).
5. **Show the vehicle's action bar (when applicable) via [0x016C ActionBarShortcutBar](0x016C-ActionBarShortcutBar.md) (`[code]`+`[lua]`):**
   - Send `0x016C {bar_index = 0, shortcut_set_id, unit_id = vehicle_unit_id}` (or [0x016B](0x016B-ActionBarShortcutDynamic.md) on `bar_index = 0` with `<= 6` slots).

---

## 5. Seats, Multi-Seat Vehicles, and Seat Switching

### 5.1 Seat Categories and `vehicle + 0x190` Layout (`[code]`+`[table]`)

- Each `UnitVehicle.tbl` row defines three independent seat pools (`[code]`+`[table]`):
  - `seat_type = 0` (**Pilot**): `0 .. numberPilots - 1` (`0..1` in retail data; `188` rows have `1` pilot).
  - `seat_type = 1` (**Passenger**): `0 .. numberPassengers - 1` (`0..6` in retail data; `302` rows have `1` passenger, `1` has `2`, `11` have `5`, `1` has `6` — `UV 513` *DRED Parcel Delivery Chute* / *XAS-press Delivery Cannon*). `39` rows have **both** `1` pilot and `1` passenger (e.g. `UV 258` *Exile Precession Bomber*, `UV 385` *Protostar Cloner Probe*, `UV 389` *Projectionbot*, `UV 434..441` *Ikthian Crawler Disc*).
  - `seat_type = 2` (**Gunner**): `0 .. numberGunners - 1` (`UV 187` has `1` gunner; several quest/prototype turrets instead model a single gunner-operator as `seat_type = 0, numberPilots = 1` with `MoveSpeedMultiplier = 0` and a `VehicleBar`).
- On the client, `vehicle + 0x190` (`count` at `vehicle + 0x198`) stores 12-byte `{u32 seat_type, u8 seat_index (+3 pad), u32 rider_unit_id}` entries (`FUN_140456960`, `FUN_14047b820`, `FUN_14047b9b0`, `[code]`).
- **Always use `0x086F` / `0x08C7` (never `0x089B`) for `kind == 3` vehicles (`[code]`):** `FUN_14047b5c0` inspects `vehicle + 0x190` to decide whether open seats remain for `ActivationType 0x1B`. `0x089B` does not touch `vehicle + 0x190`, which would leave occupied seats appearing empty to other players!

### 5.2 Seat Allocation & Mid-Ride Seat Switching (`[code]`+`[inferred]`)

- **On `0x01B0` board (`seat_type == 3`, `[code]`+`[inferred]`):** because the client always sends `seat_type = 3, seat_index = 0`, the server chooses the first unoccupied seat on `UnitVehicle`:
  1. `seat_type = 0` (`0 .. numberPilots - 1`) if `numberPilots > 0`,
  2. else `seat_type = 2` (`0 .. numberGunners - 1`) if `numberGunners > 0`,
  3. else `seat_type = 1` (`0 .. numberPassengers - 1`) (`[inferred]`).
  If a client ever sends an explicit `seat_type` in `0..2` and `seat_index < count(seat_type)`, validate and honor it if unoccupied (`[inferred]`).
- **Mid-ride seat switching (`[code]`+`[inferred]`):** there is **no** dedicated seat-switch C2S opcode or UI seat-picker frame in `WildStar64.exe` or stock UI Lua (`FUN_14039e260` rejects `0x01B0` with error `0x2b` while already in a `kind == 3` vehicle, `[code]`). Any quest or multi-seat vehicle that moves a rider between seats does so server-side (e.g. triggered by a bar spell `0x0096` or when the pilot disembarks) by sending `0x08C7 {vehicle_unit_id, rider_unit_id}` -> `0x086F {vehicle_unit_id, new_seat_type, new_seat_index, rider_unit_id}` and updating `0x0636`/`0x0639` + `0x016C` (`[inferred]`).

---

## 6. The Vehicle's Action Bar

### 6.1 `VehicleBar` (`bar_index = 0`) Storage & Stock UI Quirks (`[code]`+`[lua]`+`[table]`)

Sending [0x016C ActionBarShortcutBar](0x016C-ActionBarShortcutBar.md) `{bar_index = 0, shortcut_set_id, unit_id = vehicle_unit_id}` (or [0x016B](0x016B-ActionBarShortcutDynamic.md) on `bar_index = 0`) populates `world + 0x10e8[0][0..11]`, sets `world + 0x10c0[0] = 1` and `world + 0x1498 = 0`, and fires `ShowActionBarShortcut(0, true, non_empty_count)` (`FUN_1403b9920` / `FUN_1403b9c60`, `[code]`).

In `ActionBarFrame.xml` and `ActionBarFrame.lua` (`ShowVehicleBar`, `lines 569–588`), `VehicleBarMain` replaces the normal player LAS bar using `ActionBarButton` widgets with `ContentType="RMSBar"` and `ContentId="0..5"` (`FUN_1406c5440` handles `"RMSBar"` identically to `"SBar"`, indexing `world + 0x10e8[0][0..5]`, `[code]`+`[lua]`).

**Three stock UI constraints/bugs every server implementation must obey (`[lua]`+`[code]`+`[table]`):**

1. **Hard 6-slot maximum on `bar_index = 0` (`ActionBarFrame.lua:574–576`, `[lua]`):**
   `VehicleBarMain` in `ActionBarFrame.xml` defines **only six** containers (`ActionBarShortcutContainer1` .. `ActionBarShortcutContainer6`), yet `ShowVehicleBar` (`ActionBarFrame.lua:574–576`) iterates `1 .. nNumShortcuts` and unconditionally calls `:Show(true)` on the child named `"ActionBarShortcutContainer" .. idx` without a `nil` check. **If `non_empty_count > 6` on `bar_index = 0`, `FindChild("ActionBarShortcutContainer7")` returns `nil` and crashes `ActionBarFrame.lua`!** (All 63 vehicle rows in `ActionBarShortcutSet.tbl` have `<= 6` non-empty slots, `[table]`.)
2. **`ActionBarShortcut.Dismount` is hidden in XML (`ActionBarFrame.xml:24`, `[lua]`):**
   Although `VehicleBarMain` has a child `<Window Name="ActionBarShortcut.Dismount" ... ContentType="GCBar" ContentId="8" Visible="0"/>`, `Visible="0"` keeps it hidden and `ActionBarFrame.lua` never calls `:Show(true)` on it! Consequently, **a `VehicleBar` has no clickable Exit/Disembark button unless one of its `<= 6` slots explicitly provides one**:
   - Standard disembark slot (`57` rows in `ActionBarShortcutSet.tbl`, e.g. `ABSS 114, 123, 150, 161, 195, 196, 217, 290`): **`shortcutType = 3, objectId = 8`** (`GCBar 8 Disembark`, sends [0x01AF](0x01AF-VehicleDisembarkRequest.md)) (`[table]`+`[code]`).
   - Custom spell-based exit slot (e.g. `ABSS 265/271` `Spell 77161 'Sever Connection'`, `ABSS 449/1559` `Spell 75017 'Eject'`, `ABSS 1584` `Spell 1527 'Dismount'`, `ABSS 1636` `Spell 80188 'Eject'`): **`shortcutType = 6, objectId = spell4_id`** (sends [0x0096](0x0096-CastIndexedAction.md), which works even on `vehicleTypeEnum == 7` vehicles where `0x01AF` is blocked!) (`[table]`+`[code]`).
3. **`OnRestore` typo (`ActionBarFrame.lua:587`, `[lua]`):**
   `ShowVehicleBar` saves `self.tCurrentVehicleInfo = { nBar = nWhichBar, nNumShortcuts = nNumShortcuts }`, referencing undefined global `nWhichBar` (`nil`) instead of parameter `eWhichBar`. After `/reloadui` or reconnect while seated in a vehicle, the server should re-send `0x016C` during world sync so `ShowVehicleBar` runs cleanly (`[lua]`+`[inferred]`).

### 6.2 Keybind Routing While `VehicleBar` Is Active (`FUN_1404da740`, `[code]`+`[table]`)

When `world + 0x1498 == 0` (`VehicleBar` visible):
- Pressing **`LimitedActionSet1..8`** (`InputAction 0x31..0x38`, default keys `1..8`) routes to `world + 0x10e8[0][0..7]` (`VehicleBar` slots `0..7`), completely overriding the player's normal `1..8` LAS abilities (`FUN_1404da740`, `[code]`).
- Pressing auxiliary bar binds (`ActionBar1_Slot1..12` through `ActionBar3_Slot1..12`, `param_2 > 0x0b`) returns immediately without firing (`FUN_1404da740`, `[code]`).
- If a quest simultaneously shows `FloatingSpellBar` (`bar_index = 7` or `8`, e.g. bonus/eject bar alongside or instead of `VehicleBar`), `FloatingActionBar_Slot1..7` (`InputAction 0x86..0x8B, 0xDA`) remain independently bound via `world + 0x149c` (`FUN_1404da4e0`, `[code]`).

### 6.3 Shortcut Type `7` (`VehicleBarSpell`) vs Type `6` (`FloatingSpell`) -> `C2S 0x0096` (`[code]`)

Clicking a spell button or releasing its hotkey (`param_2 == 0`) on `VehicleBar` (`bar_index = 0`) invokes `FUN_1405c9b90` and sends **[0x0096 CastIndexedAction](0x0096-CastIndexedAction.md)** `{client_cast_id, 4b slot_index, 4b bar_group = 0, target_unit_id, Vector3 position}` (`[code]`).

`FUN_1405c9b90` (`lines 3111–3147`) and `FUN_1405c8040` treat `shortcutType == 7` and `shortcutType == 6` differently in one critical way (`[code]`):
- **`shortcutType == 7` (`VehicleBarSpell`, `63` `ActionBarShortcutSet` rows):**
  - Resolves **`caster = FUN_14039dfb0()`** if its `kind` is `3` (`Vehicle`) or `9` (`Taxi`), falling back to `local_player` otherwise (`[code]`).
  - Evaluates spell range, facing cone, prerequisites, cooldowns, ground-reticle targeting (`reticle_mode = 4` in `FUN_14039ac90` + `FUN_1404d8db0` via `FUN_14039df50`, which matches **`kind == 3` only**; on a `kind == 9` taxi not in `world + 0x6fa8`, `Spell4TargetMechanics.targetType == 4` leaves `reticle_mode = 6` so left-clicking terrain cancels the reticle — see [../rules/vehicles.md](../rules/vehicles.md)), and cast-bar ownership (`TargetFrame.lua:1007`) **from the `kind == 3` vehicle unit itself**!
  - **Server validation rule (`[code]`+`[inferred]`):** When handling `C2S 0x0096` for a `shortcutType == 7` slot, the **caster unit** for spell execution, telegraph origin/yaw, S2C cast packets (`0x07FD` / `0x0807` / `0x07FE`), and combat attribution is **`vehicle_unit_id`** (whereas `target_unit_id` comes from `msg.target_unit_id`, initialized from `controlled_unit + 0x108`).
- **`shortcutType == 6` (`FloatingSpell`):**
  - Always resolves **`caster = local_player`** (`world + 0x78`), first copying `local_player->target_id = controlled_unit->target_id` (`*(u32 *)(player + 0x108) = *(u32 *)(controlled_unit + 0x108)`), and uses `reticle_mode = 2` (`[code]`).
  - Used both on `bar_index = 7` (`FloatingSpellBar`) and inside `bar_index = 0` (`VehicleBar`) for player-cast exit/utility spells such as `1527 'Dismount'`, `75017 'Eject'`, `77161 'Sever Connection'`, and `80188 'Eject'` (`[table]`+`[code]`).

*(Note: 60 of the 63 `ActionBarShortcutSet.tbl` rows containing `shortcutType == 7` are **not** referenced by `Spell4Effects.tbl` `effectType == 23`; the server maps `(Creature2 / UnitVehicle / seat)` -> `ActionBarShortcutSet.ID` directly when sending `0x016C`, `[table]`+`[inferred]`.)*

---

## 7. Control, Movement, Physics, Speed, and Camera

### 7.1 Movement Authority, Which Unit `C2S 0x0637` Moves, & Target Handoff (`0x0636` -> `0x0635` -> `0x0637`, `[code]`)

When the server seats a player in a steered vehicle (`0x086F VehiclePassengerAdd` `{vehicle_unit_id, seat_type = 0, seat_index = 0, passenger_unit_id = player_unit_id}`, `0x0638 UnitCommands` on `player_unit_id` setting `SetPlatform(vehicle_unit_id)` and local `SetPosition({0, 0, 0})`, and [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md) `{token, reset_commands = 1, unit_id = vehicle_unit_id}`):

1. **`0x0636` control switch (`FUN_14057a630` @ `0x14057a630` -> `FUN_1403968b0` @ `0x1403968b0` -> `FUN_14057a450` @ `0x14057a450`, `[code]`):**
   - Immediately sends [0x0635 ControlAck](0x0635-ControlAck.md) `{token}` (`[code]`).
   - Clears `*(u32 *)(old_controlled + 0xd50) = 0` on `player_unit_id` (`world + 0x78`) (`[code]`).
   - Copies combat state (`+0x50c`) and `local_player->target_id` (`+0x108`) onto `vehicle->target_id` (`+0x108`), and sets **`*(CUnit **)(world + 0x6490) = vehicle`** (`controlled_unit`) (`FUN_1403968b0`, `[code]`).
   - `FUN_14057a450` sets **`*(u32 *)(vehicle + 0xd50) = 1`**, clears `world + 0x7088`, arms the periodic `0x0637` flush timer `world + 0x7030` (`FUN_14057a2c0`, interval `DAT_140c3a004`), and seeds an initial `SetPosition(vehicle + 0xf70..0xf78)` into `world + 0x7088` (`[code]`).
2. **Which unit `C2S 0x0637` moves (`FUN_1403a25c0` @ `0x1403a25c0` & `FUN_14057a2c0` @ `0x14057a2c0`, `[code]`):**
   - [0x0637 ClientUnitCommands](0x0637-ClientUnitCommands.md) (`{u32 time, u32 command_count, EntityCommand[]}`) carries **no `unit_id` on the wire** (`[code]`).
   - `FUN_1403a25c0` integrates physics exclusively on **`*(CUnit **)(world + 0x6490)` — the `vehicle` unit itself** — and `FUN_14057a2c0` flushes `world + 0x7088` as `0x0637` whenever `*(u32 *)(controlled_unit + 0xd50) != 0` (also comparing `*(u32 *)(vehicle + 0x17e8)` against `*(u32 *)(world + 0x7150)` to emit [0x063A ZoneChanged](0x063A-ZoneChanged.md), `[code]`).
   - Therefore, while a player occupies a steered seat, **every `SetPosition`, `SetVelocity`, `SetMove`, `SetRotation`, `SetState`, `SetMode`, and `SetPlatform` in `C2S 0x0637` describes the world-space motion of `vehicle_unit_id`, NOT `player_unit_id`** (`[code]`).
   - Meanwhile, `local_player` (`world + 0x78`) has `player + 0xd50 == 0` (the client sends **zero** `0x0637` batches for `player_unit_id`), `player + 0xc0 == vehicle_unit_id`, and `player + 0xf00 == vehicle_unit_id`: `FUN_1405b5070` and the platform-child loop `FUN_1405b4ef0` (`vehicle + 0xf08` / `+0xf18`) lock the pilot and every co-passenger (`vehicle + 0x190`) to their seat attachment bones (`FUN_14047bc60`), and the game camera (`FUN_14062b9f0`) tracks `world + 0x6490` (`[code]`).
   - **Spawn collision box (`FUN_1403a25c0` @ `0x1403a25c0` & `FUN_14039e4d0` @ `0x14039e4d0`, `[code]`):** Whenever `IsVehicleUnit(controlled_unit) != 0` (`kind == 3`), `FUN_1403a25c0` switches `CScene` sweep collision from the narrow player capsule (`world + 0x6ff0..0x700f`) to the wide vehicle AABB (`world + 0x7010..0x702f`), while `FUN_14039e4d0` only runs its spawn collision-unstuck check for `kind == 7` personal mounts (not `kind == 3` vehicles). Spawning a steered `kind == 3` vehicle inside a solid `.area` blocker prop therefore wedges all X/Z translation while leaving `A/D` yaw rotation free (`rig12` Q6889 *Webwood Spiderbot* `32563` inside `PRP_GeothermalMonitoringStation_Grey_001.m3`); always spawn steered `kind == 3` vehicles on clear ground outside solid props.

### 7.2 Mobile Vehicles vs Stationary Turrets vs Passive Passengers (`[code]`+`[table]`+`[inferred]`)

- **Mobile player-steered vehicle (`Matilda`, `Mark IX Rocket Bike`, `Suction-O-Matic`, `Corpse Rider`, `Buzzbing Morph`):**
  - Seat as `seat_type = 0, seat_index = 0` (`0x086F`) + grant control (`0x0636` -> `vehicle_unit_id`) + show `VehicleBar` (`0x016C` `bar_index = 0`).
- **Stationary turret / cannon (`Defense Turret` `C2=48357/49063`, `Defense Cannon` `C2=46328`, `Standard Turret` `C2=37958`):**
  - Note that `Creature2DisplayInfo` on turret rows still has default `runLand = 10.0` (`[table]`), while `UnitVehicle.flags` has `0x100` (no-jump, e.g. `UV 448, 482` `flags = 0x9140`, `[code]`+`[table]`).
  - To let the player rotate the turret (`0x0637` yaw updates + directional/ground-reticle `0x0096` casts) **without** walking the turret off its pedestal, grant `0x0636` to `vehicle_unit_id` and set the turret unit's **`MoveSpeedMultiplier` (unit property `100`, `+0x8e4`) = `0.0`** (or root state flag in `0x0262` / property update): `FUN_1405b45e0` multiplies base run/walk speeds by `+0x8e4`, yielding `0.0` linear translation while keeping yaw rotation and `VehicleBar` casting active (`[code]`+`[inferred]`). Ground-aimed cannon shots use `Spell4Base.castMethod` ground reticle -> `0x0096.position` (`Vector3`), so vertical aim requires no extra pitch opcode (`[code]`).
- **Passive passenger (`Exile Precession Bomber` passenger seat `(1, 0)`, multi-passenger `Transport Ship`, `Delivery Cannon`):**
  - Seat via `0x086F` + send `0x0639 ControlRevoked` (`[code]`+`[inferred]`). When an NPC drives the vehicle along waypoints, broadcast [0x0638 UnitCommands](0x0638-UnitCommands.md) for `vehicle_unit_id` (just like [_TAXI.md](_TAXI.md), except `vehicle->kind == 3`); when another player drives it, relay the pilot's `0x0637` as `0x0638` on `vehicle_unit_id` (`[code]`+`[inferred]`).

### 7.3 Client Vehicle Speed Calculation (`FUN_1405b45e0`, `FUN_1405b4780`, `FUN_1403a25c0`, `[code]`+`[table]`)

For a controlled `kind == 3` (or steered `kind == 9`) vehicle:
1. **Base speed from `Creature2DisplayInfo.tbl` (`FUN_1405b4780` @ `0x1405b4780`, `[code]`+`[table]`):**
   - Resolved via `vehicle + 0xd08` (`0x0262` `field_118`, selected from `Creature2.creature2DisplayGroupId` -> `Creature2DisplayGroupEntry.creature2DisplayInfoId`):
     - Domain `0` (Land): `walkLand` (`+0x90`), `runLand` (`+0xa0`)
     - Domain `1` (Water): `walkWater` (`+0x98`), `runWater` (`+0xa8`)
     - Domain `2` (Hover): `walkHover` (`+0x9c`), `runHover` (`+0xac`)
     - Domain `3` (Air): `walkAir` (`+0x94`), `runAir` (`+0xa4`)
   - Built-in fallbacks when `vehicle + 0xd08 == NULL` (`DAT_140b21338` / `DAT_140b21328`): walk `[3.0, 2.25, 3.0, 9.0]` m/s, run `[8.0, 6.0, 8.0, 24.0]` m/s (scaled in combat by `GameFormula 747`: `datafloat0 = 0.9` for `kind` `20`/`23`, `datafloat01 = 0.6` otherwise, `[code]`+`[table]`).
2. **Domain & jump predicates from `UnitVehicle.tbl` (`vehicle + 0xb8`, `[code]`+`[table]`):**
   - `FUN_14039e130` (`0x14039e130`): returns `1` iff `UnitVehicle.vehicleTypeEnum` is in **`{2, 3, 7}`** (`2` Air/Flyer, `3` Flying Hoverbike, `7` Starship/Airship), placing `FUN_1403a25c0` in 3D air domain `3` (`walkAir` / `runAir` for horizontal and vertical pitch/climb/dive, `[code]`).
   - `FUN_14039e210` (`0x14039e210`) / `FUN_14047bf60`: `vehicleTypeEnum == 4` (`Hoverboard`) or `UnitVehicle.flags & 0x80000` skims water (`runHover` / `runLand`); `vehicleTypeEnum == 4` or `UnitVehicle.flags & 0x40000` allows airborne double-jump (`[code]`).
   - `UnitVehicle.flags & 0x100` (`FUN_1403a25c0` @ `0x1403a4761`): suppresses jump takeoff (`uVar27 = ((flags & 0x100) == 0)`, e.g. `UV 317` *Mark IX Rocket Bike* `flags = 0x2900`, `UV 352` *Explosive Mammodin* `0x9c9`, `UV 482` *Defense Turret* `0x9140`, `[code]`+`[table]`).
3. **Property & sprint multipliers (`FUN_1405b45e0` @ `0x1405b45e0`, `FUN_1403a25c0`, `[code]`+`[table]`):**
   - Multiplied by **`vehicle.MoveSpeedMultiplier`** (`unit + 0x8e4`, `UnitProperty2` `100`, default `1.0`).
   - **Not** multiplied by the rider's `MountSpeedMultiplier` (`unit + 0xbbc`, `UnitProperty2` `191`), because `FUN_1405b45e0` explicitly requires `Creature2.CreationTypeEnum == 7` (`kind == 7` Mount) (`[code]`).
   - Out-of-combat vehicle sprint (`FUN_1403a25c0`, `IsVehicleUnit(controlled_unit) != 0`) multiplies speed by **`GameFormula 1072` (`0x430`) `datafloat01 = 1.07`** (vs `datafloat0 = 1.12` on foot, `[code]`+`[table]`). Directional evade dash (`0x00DE`) is disabled while `IsVehicleUnit` (`[code]`).

### 7.4 Server Gateway (`Play`) Speed Envelope & Map Passenger Lockstep (`[code]`+`[table]`+`[inferred]`)

Because `C2S 0x0637` moves `vehicle_unit_id` at the vehicle's `Creature2DisplayInfo` / `UnitVehicle` speeds rather than the player's on-foot run speed (`8.0 m/s`), the server gateway (`Play`) and map simulation must apply four rules while a session controls a steered vehicle:

1. **Re-anchor on control handoff (`[code]`+`[inferred]`):**
   - Boarding a parked or freshly spawned vehicle (`0x0636` naming `vehicle_unit_id`) starts `FUN_14057a450` at **`vehicle`'s world position** (`vehicle + 0xf70..0xf78`), which can stand up to boarding range (`3–20 m`) from the player's last on-foot `0x0637`. `Play` must re-anchor its movement guard to `vehicle`'s world position (resetting the client-time delta) on `0x0636(vehicle_unit_id)`, and re-anchor back to the unseat world position on `0x08C7` + `0x0636(player_unit_id)`.
2. **Vehicle-derived speed envelope in `Play` (`[code]`+`[table]` + `BEST GUESS`):**
   - Let `v_base` be the vehicle's base horizontal run speed from `Creature2` -> `Creature2DisplayGroupEntry` -> `Creature2DisplayInfo` and `UnitVehicle.vehicleTypeEnum`:
     - `vehicleTypeEnum` in `{2, 3, 7}` (3D air domain, `FUN_14039e130`): `v_base = max(runLand, runHover, runWater, runAir)` (fallback `24.0 m/s` when `display_info == NULL`, `[code]`+`[table]`).
     - All other `vehicleTypeEnum` values (`{0, 1, 4, 5, 6, 8, 9}`): `v_base = max(runLand, runHover, runWater)` (fallback `8.0 m/s`; `runAir` is excluded because ground creature display rows default `runAir` to `30.0 m/s` while `runLand` is `10.0 m/s`, `[table]`).
   - Multiply by `vehicle.MoveSpeedMultiplier` (`UnitProperty2` `100`, `0.0` on rooted/stationary turrets), out-of-combat vehicle sprint `1.07` (`GameFormula 1072` `datafloat01`, `[code]`+`[table]`), and **`BEST GUESS` gateway tolerance `1.2`** (matching `mount::SpeedConfig::tolerance` for client frame-time quantization and step-up projection):
     $$\text{max\_horizontal\_speed} = v_{\text{base}} \times \text{MoveSpeedMultiplier}_{\text{vehicle}} \times 1.07 \times 1.2$$
     *(Example: Galeras `Q4670` `Mark IX Rocket Bike` `Creature2 22404`, `UnitVehicle 317`, `DisplayInfo 25062` `runLand = 20.0 m/s` -> `25.68 m/s`, accepting `20.0–21.4 m/s` driving/sprinting while rejecting `> 25.68 m/s` overspeed; `10.0 m/s` walkers/probes -> `12.84 m/s`; stationary `MoveSpeedMultiplier = 0` turrets -> `0.0 m/s`.)*
   - **Vertical & downhill slope-slide envelope (`[code]` + `BEST GUESS`):**
     - Going up (`p.y >= prev.y`, `v.y >= 0.0`): `0.0` when `max_horizontal_speed == 0.0` and `(UnitVehicle.flags & 0x100) != 0`; for 3D flyers (`vt` in `{2, 3, 7}`), `max_horizontal_speed`; for ground/hover vehicles, `max_horizontal_speed` (climbing up to a `45°` slope at full speed), raised to at least **`BEST GUESS` `20.0 m/s`** when jumping is enabled (`(UnitVehicle.flags & 0x100) == 0`).
     - Going down (`p.y < prev.y`, `v.y < 0.0`): vertical speed keeps the world fall envelope (`max_fall_speed`, **`BEST GUESS` `150.0 m/s`**) because `no_jump` vehicles still fall under gravity off ledges (`FUN_1403a25c0`, `[code]`). When a mobile (`max_horizontal_speed > 0`) `kind == 3` vehicle slides down an unwalkable slope or bounces off an angled ledge under gravity (`rig13` Ellevar `Q6889` `32563` *Webwood Spiderbot* `SetVelocity [-12.703125, -22.609375, -8.6015625]`, `vh = 15.34 m/s > 12.84 m/s`), `CScene` sweep-and-slide projects gravitational fall speed along the slope tangent, adding horizontal slide speed on top of `runLand`. `Play` therefore widens horizontal allowance during downward motion (`max_horizontal_speed > 0`) to `min(max_horizontal_speed + 2.0 * (-v.y), max(player_max_horizontal_speed, max_horizontal_speed))` on `SetVelocity` and `min(max_horizontal_speed * dt + 2.0 * (prev.y - p.y), max(player_max_horizontal_speed, max_horizontal_speed) * dt) + slack_m` on `SetPosition` (**`BEST GUESS` `2.0x`** slope-projection factor covering unwalkable slopes down to `~26.6°`, bounded by the world on-foot horizontal cap `40.0 m/s`), while keeping flat/uphill `max_horizontal_speed` and rooted turrets (`max_horizontal_speed == 0`) unchanged.
   - **Closed-zone pull-back target (`[code]`+`[inferred]`):** if a steered batch enters a closed zone, `0x0639` / `0x0638 SetPosition(last_open)` / `0x0636` must address **`vehicle_unit_id`** (the currently controlled unit), not `player_unit_id`.
3. **Map simulation & co-passenger lockstep (`[code]`+`[inferred]`):**
   - Accepted `MoveInput` reports from the pilot update **`vehicle_unit_id`**'s map position, height, yaw, and spatial-grid cell, emitting `0x0638 UnitCommands` for `vehicle_unit_id` to watchers (skipping the pilot's on-foot `MountSide` / dash pull-back check).
   - Every passenger seated on `vehicle_unit_id` (the pilot and all co-passengers in `seat_type` `0..2`, e.g. `Exile Precession Bomber` `UV 258` or `Projectionbot` `UV 389`) has its server-side world position `(x, y, z)`, `yaw`, `platform = vehicle_unit_id`, and spatial-grid cell updated in lockstep with `vehicle_unit_id` on the same step (without emitting redundant world-space `0x0638` moves for passengers, since every viewer already attaches `passenger + 0xf00 = vehicle_unit_id` via `0x086F` + `SetPlatform`).

---

## 8. Exiting a Vehicle: Client Triggers & Mandatory S2C Exit Sequence

### 8.1 All Exit Triggers (`[code]`+`[table]`+`[lua]`)

1. **[0x01AF VehicleDisembarkRequest](0x01AF-VehicleDisembarkRequest.md) (`FUN_14039e400`, `[code]`):**
   - Fired by clicking `GCBar 8` (`shortcutType = 3, objectId = 8`, `FUN_14077eff0`), pressing `Dismount` (`InputAction 0x25`), calling `GameLib.Disembark()` (`FUN_1406f73c0`), touching ground on a `vehicleTypeEnum == 6` glider (`FUN_1403a25c0`), casting a non-mounted player spell while piloting (`FUN_14047bfd0`), starting crafting, or invoking `SupportStuck`.
   - Suppressed on the client when `vehicle->kind == 9` (`Taxi`), when `UnitVehicle.vehicleTypeEnum == 7` (`Starship/Airship`, `FUN_14039e1a0`), or within the 3000 ms debounce (`world + 0x66e4`).
   - *(Note: the `Mount` toggle key `InputAction 0xC5` / `GCBar 26` `FUN_14077fc70 -> FUN_14039a040` does **not** send `0x01AF` on `kind == 3` vehicles, because `FUN_14039a040`'s mount toggle check `FUN_14039e0a0` requires `kind == 7`, `[code]`.)*
2. **Dismount / Eject Bar Spell ([0x0096 CastIndexedAction](0x0096-CastIndexedAction.md), `[table]`+`[code]`):**
   - Clicking/pressing a `shortcutType = 6` exit spell on `VehicleBar` or `FloatingSpellBar` (e.g. `Spell 1527 'Dismount'`, `Spell 75017 'Eject'`, `Spell 77161 'Sever Connection'`, `Spell 80188 'Eject'`). Works even when `vehicleTypeEnum == 7` blocks `0x01AF`!
3. **Server-Driven Exit (`[inferred]`):**
   - Vehicle health reaches `0` (death), quest objective finishes, vehicle duration/leash expires, or player disconnects/dies.

### 8.2 Mandatory S2C Exit Sequence (`[code]`+`[lua]`+`[inferred]`)

When a rider leaves a `kind == 3` vehicle for **any** reason above, send in this exact order:

1. **Clear the vehicle's action bar (`[code]`+`[lua]`):**
   - Send **[0x016C ActionBarShortcutBar](0x016C-ActionBarShortcutBar.md)** `{bar_index = 0, shortcut_set_id = 0, unit_id = 0}` (and clear `bar_index = 7/8` if a supplementary floating bar was granted).
   - Resets `world + 0x10c0[0] = 0` and `world + 0x1498 = 9`, cancels any armed vehicle ground reticle (`FUN_1403a1510`), hides `VehicleBarMain`, and restores the player's normal LAS bar and `1..8` keybinds (`[code]`+`[lua]`).
2. **Detach the rider from the vehicle (`[code]`):**
   - Send **[0x08C7 VehiclePassengerRemove](0x08C7-VehiclePassengerRemove.md)** `{vehicle_unit_id, rider_unit_id = player_unit_id}`.
   - Removes the rider from `vehicle + 0x190`, sets `vehicle + 0x18a8 = 1` (re-enabling `ActivationType 0x1B` if the vehicle remains in the world!), clears `player + 0xc0 = 0` and `player + 0xc4 = 3`, restores `TargetFrame` to the player unit, and fires Lua **`"Mount"(0)`** (`[code]`+`[lua]`).
3. **Clear the rider's platform and place in world coordinates (`[code]`):**
   - Send **[0x0638 UnitCommands](0x0638-UnitCommands.md)** on `player_unit_id` (`reset_commands = true`, `server_controlled = (viewer != rider)`) carrying `[SetTime(server_ms), SetPlatform(0), SetPosition(exit_pos, blend = false), SetRotation({yaw, 0, 0}, blend = false)]`. Without `SetPlatform(0)` + world `SetPosition` before `0x0636`, `FUN_1405b3cf0` leaves Channel `0` (`unit + 0xf40`) pointing at the vehicle and the player reports platform-relative `{0, 0, 0}` upon regaining control (`[code]`).
4. **Restore movement authority to the player (`[code]`):**
   - Send **[0x0636 SetControlledUnit](0x0636-SetControlledUnit.md)** `{token, reset_commands = false, unit_id = player_unit_id}` (required both when the player controlled the vehicle via `0x0636` **and** when control was revoked via `0x0639` as a passenger!).
5. **Handle vehicle unit lifecycle (`[code]`+`[inferred]`):**
   - **Summoned / quest-temporary / destroyed vehicle:** send **[0x0355 UnitDestroy](0x0355-UnitDestroy.md)** `{vehicle_unit_id}` **after** `0x08C7` and `0x0636` (never before `0x08C7`, so `FUN_14047b9b0` and `FUN_14047bac0` detach cleanly).
   - **Persistent world vehicle:** keep spawned in world (or reset to home spawn if empty after timeout `[unproven]`).

---

## 9. Verified Client Data Tuples (Representative Quest & World Vehicles)

All IDs and speeds below are read directly from `Creature2.tbl`, `UnitVehicle.tbl`, `Creature2DisplayGroupEntry.tbl`, `Creature2DisplayInfo.tbl`, `Spell4.tbl`, `Spell4Effects.tbl`, `ActionBarShortcutSet.tbl`, and `Quest2.tbl` (`[table]`):

| Vehicle (`Creature2.ID`) | `UnitVehicle` (`vt`, Seats `P/Pa/G`, `flags`) | `DisplayInfo` (`runLand` / `runAir`) | Entry Mechanism | Verified `ActionBarShortcutSet` / Spells |
|---|---|---|---|---|
| `Matilda` (`9870 / 9896 / 9919`) | `UV 158 / 159 / 160` (`vt=0`, `1/0/0`, `0x2004`) | `DI 22543` (`12.8` / `12.8`) | Quest/world board (`0x01B0` or script) | `ABSS` vehicle spells (`type 7`) + `GCBar 8` (`type 3, id 8`) |
| `Dominion Speeder` (`12221`, Q3646) | `UV 176` (`vt=1` Bike, `1/0/0`, `0x2000`) | `DI 27560` (`12.8` / `12.8`) | Quest/world board | Bike lean `0xa4/0xa5`, `posture=3` (`Bike`) |
| `Suction-O-Matic` (`15517`, Q4313) | `UV 217` (`vt=0`, `1/0/0`, `0x4`) | `DI 21436` (`10.0` / `30.0`) | Quest/world board | `VehicleBar` (`bar_index = 0`) |
| `Exile Precession Bomber` (`18424`, Q4829) | `UV 258` (`vt=1`, **`1/1/0`** multi-seat, `0x8`) | `DI 23984` (`10.0` / `30.0`) | Quest/world board (`1` pilot + `1` passenger) | Bomber abilities (`type 7`) |
| `Mark IX Rocket Bike` (`22404` / `35622`, Q4670) | `UV 317` (`vt=1` Bike, `1/0/0`, `0x2900` no-jump) | `DI 25062` (`20.0` / `20.0`) | `Spell 29420 'Summon Hoverbike'` (`effectType 6`: `d0=22404, d1=317, d2=1`) | No-jump (`0x100`), `posture=3` (`Bike`) |
| `Radiant Legion Stealthbot` (`22527`, Q5393) | `UV 322` (`vt=0`, `1/0/0`, `0x80d`) | `DI 21322` (`10.0` / `30.0`) | Quest/world board (*Bot's Eye View*) | Stealthbot `VehicleBar` (`type 7` + `GCBar 8`) |
| `Explosive Mammodin` (`25121`, Q5444) | `UV 352` (`vt=1`, `1/0/0`, `0x9c9` no-jump) | `DI 25090` (`10.0` / `30.0`) | Quest/world board (*Explosive Mammodin*, Deradune lvl 7) | Detonate/charge `VehicleBar` (`type 7`) |
| `Corpse Rider` (`24340`, Q5535) | `UV 346` (`vt=1` Bike, `1/0/0`, `0x2800`) | `DI 25244` (`12.8` / `12.8`) | `Spell 30768` (`effectType 36` Mount -> spawns `kind 3` `C2=24340`) | Road Kill hoverbike |
| `Projectionbot` (`29059`, Q6440) | `UV 389` (`vt=0`, **`1/1/0`**, `0x80`) | *(from `C2` display group)* | Quest *Dominion Reserves* | `ABSS 265` `[(0,7,32888), (1,7,32900), (2,6,77161 'Sever Connection')]` / `ABSS 271` |
| `Flank Tank` (`38378` / `40233`) | `UV 449 / 455` (`vt=0`, `1/0/0`, `0x1940` no-jump) | `DI 24662 / 28065` (`10.0` / `30.0`) | World click (`0x1B` -> `0x01B0`, `act0=1817` range) | Tank `VehicleBar` (`type 7` + `GCBar 8`) |
| `Defense Turret` (`48357 / 49063`) / `Cannon` (`46328`) | `UV 482` (`vt=0`, `1/0/0`, `0x9140` no-jump) | `DI 24458 / 23838 / 32718` | World click (`0x1B` -> `0x01B0`); stationary (`MoveSpeedMultiplier=0`) | Turret `VehicleBar` (`type 7` + `GCBar 8`) |
| `Dominion / Exile Airship` (`49898 / 49901`) | `UV 491` (`vt=7` Starship, `1/0/0`, `0x29c40`) | *(3D air domain `FUN_14039e130`)* | Quest script; `0x01AF` blocked, forced mouse-look | Exit only via script or `type 6` eject spell |

---

## 10. What Remains Unproven (`[unproven]`)

1. **Server-side `(Creature2 / UnitVehicle / Seat) -> ActionBarShortcutSet.ID` mapping (`[unproven]`):** client `.tbl` files contain both `Creature2.tbl` / `UnitVehicle.tbl` and all 541 `ActionBarShortcutSet.tbl` rows, and spell names/descriptions in `Spell4.tbl` identify most quest vehicles (e.g. `ABSS 150` Imperium Warbot, `ABSS 265/271` Q6440 Projectionbot, `ABSS 449/1559` Housing Helipad, `ABSS 1636` Winterfest), but the foreign-key column linking a `Creature2` or `UnitVehicle` seat directly to an `ActionBarShortcutSet.ID` is server-only data (60 of 63 `shortcutType == 7` sets have no `Spell4Effects` `effectType == 23` referrer).
2. **Server-only `UnitVehicle.flags` bits (`[unproven]`):** bits `0x1, 0x2, 0x4, 0x8, 0x10, 0x20, 0x40, 0x80, 0x200, 0x1000, 0x8000, 0x20000, 0x100000` are never read by `WildStar64.exe` `.text` functions; whether specific server bits represent stationary/rooted turrets (e.g. `0x8000` or `0x1000` on `UV 448/449/482`), invulnerability, rider-hiding, or despawn-on-exit must be authored per encounter or confirmed from packet captures.
3. **Damage forwarding & leash rules on vehicle destruction (`[unproven]`):** when a `kind == 3` vehicle dies (`health == 0`) or crosses a quest zone leash, whether excess damage carries over to the rider and how long empty world vehicles wait before respawning/resetting are server-side encounter policies.
