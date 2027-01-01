---
title: Non-Player & Remote-Player Locomotion, Gears, SetState / SetMode & Minimal Server Commands
status: derived
date: 2026-11-20
client_functions:
  - FUN_1401db470
  - FUN_14030dbb0
  - FUN_14036b8d0
  - FUN_1403a25c0
  - FUN_1403afb10
  - FUN_1403b2240
  - FUN_140454380
  - FUN_140456960
  - FUN_1404586e0
  - FUN_1404674c0
  - FUN_140467f50
  - FUN_14046c8e0
  - FUN_14046cdc0
  - FUN_14046e720
  - FUN_14046ecc0
  - FUN_14046f1c0
  - FUN_140470650
  - FUN_140474400
  - FUN_14047bba0
  - FUN_140482370
  - FUN_14057a830
  - FUN_1405b3b80
  - FUN_1405b3cf0
  - FUN_1405b45e0
  - FUN_1405b4780
  - FUN_1405b4ab0
  - FUN_1405b4f50
  - FUN_1405b5070
  - FUN_1405b82a0
  - FUN_140633cb0
  - FUN_140714120
  - FUN_1407142a0
  - FUN_140714ce0
  - FUN_140715270
  - FUN_1407159b0
  - FUN_1407163d0
  - FUN_1407164d0
  - FUN_140716610
  - FUN_140716640
  - FUN_1407166b0
  - FUN_1407168f0
  - FUN_140781010
  - FUN_1407813d0
  - FUN_140781780
  - FUN_140781860
  - FUN_1407819a0
  - FUN_140781d90
  - FUN_140782420
  - FUN_140782450
  - FUN_1407825e0
  - FUN_1407826c0
  - FUN_140782830
  - FUN_140783030
  - FUN_1407831b0
  - FUN_1407832f0
  - FUN_140783690
  - FUN_140783e10
  - FUN_140787150
  - FUN_1407a3400
  - FUN_1407a37c0
  - FUN_1407a4ce0
  - FUN_1407a5460
  - FUN_1407a5ba0
tables:
  - Creature2DisplayInfo.tbl
  - Emotes.tbl
  - GameFormula.tbl
  - ModelBonePriority.tbl
  - ModelPose.tbl
  - ModelSequence.tbl
  - ModelSequenceByMode.tbl
  - ModelSequenceBySeatPosture.tbl
  - ModelSequenceByWeapon.tbl
  - Race.tbl
  - UnitProperty2.tbl
  - UnitVehicle.tbl
related_opcodes:
  - 0x0262
  - 0x0636
  - 0x0637
  - 0x0638
  - 0x089A
  - 0x08F5
  - 0x093A
---

# Non-Player & Remote-Player Locomotion (`WildStar64.exe` Build 16042)

This document specifies how the WildStar client decides between **idle**, **idle-slide**, **walk**, **run**, **sprint**, **backpedal**, **strafe**, **swim**, **hover**, **fly**, and **jump/fall** animations for creatures, NPCs, pets, mounts/vehicles, and remote players, and gives the minimal `EntityCommand` sets a clean-room server must send in [0x0262 RegisterWorldUnit](../protocol/0x0262-RegisterWorldUnit.md) and [0x0638 UnitCommands](../protocol/0x0638-UnitCommands.md).

For leaps, dashes, knockbacks, pulls, and dynamic splines (`0x081A`/`0x081B`), see [forced-movement.md](forced-movement.md). For static creature presentation, postures (`0x093C`), emotes (`0x037E`), and `ModelSequence` fallback stages, see [creature-presentation.md](creature-presentation.md).

---

## 1. End-to-End Locomotion Pipeline `[code]`

Every world unit (`CUnit`, constructed by `FUN_140454380`) runs the same per-frame movement and animation pipeline regardless of whether it is a creature, a remote player, or the locally controlled player:

1. **Command Ingestion (`FUN_1405b4ab0`):**
   - **Initial spawn:** `0x0262` (`FUN_140456960 -> FUN_1404586e0`) applies `entries_98[0 .. count_94 - 1]` via `FUN_1405b4ab0` `[code]`.
   - **Remote / server-driven units (`*(int *)(unit + 0xd50) == 0`):** S2C `0x0638` (`FUN_14057a830`) feeds server time to clock estimator `unit + 0xd5c` (`FUN_14079ab90`) and applies `commands[]` via `FUN_1405b4ab0` `[code]`.
   - **Locally controlled unit (`*(int *)(unit + 0xd50) != 0`):** `FUN_1403a25c0` simulates WASD/physics each tick, applies commands locally via `FUN_1405b3b80 -> FUN_1405b4ab0`, and queues them (`FUN_14057a190`) for periodic C2S [0x0637 ClientUnitCommands](../protocol/0x0637-ClientUnitCommands.md) (`FUN_14057a2c0`) `[code]`.
2. **Channel Evaluation & Gear Selection (`FUN_1405b4f50` + `FUN_1405b5070`):**
   - Evaluates the 8 `EntityCommand` channels (`0` platform `+0xf40`, `1` position `+0xf60`, `2` velocity `+0xff0`, `3` move `+0x1030`, `4` rotation `+0x10a0`, `5` scale `+0x10e0`, `6` state `+0x1070`, `7` mode `+0x1088`) `[code]`.
   - Transforms world `velocity` (`unit + 0x1120`) into unit-local `unit + 0x1150` and world `move` (`unit + 0x1130`) into unit-local `unit + 0x1160` (`+0x1160` right/strafe $X$, `+0x1164` up $Y$, `+0x1168` forward $Z$) `[code]`.
   - Computes discrete **locomotion gear `0..5`** at `*(u32 *)(unit + 0x1320)` (`param_1 + 0x264`), defaulting to `2` (Idle) and running the per-gear speed search (`FUN_1405b4780` + `0x140b6d840`) **if and only if `(unit + 0x1070 & 0x02) != 0`** `[code]`.
3. **Footsteps, Water Ripples & Fidget Interrupts (`FUN_1405b82a0`):**
   - Emits water ripples/splashes when `(unit + 0x1070 & 0x200) != 0`, updates ground material switch, and cancels idle fidget overlays whenever `gear != 2` or `(unit + 0x1070 & 0x40) != 0` (`0x1405b8b19`) `[code]`.
4. **Animation State Machine & Sequence Resolution (`FUN_14046cdc0` -> `FUN_14046ecc0` -> `FUN_1401db470`):**
   - Advances `unit + 0x1344` (`0x00..0x2b`) from `unit + 0x1070` (state bits), `unit + 0x1088` (mode), and `unit + 0x1320` (gear), selects a base `ModelSequence.tbl` ID (`FUN_14046ecc0` for walk/run/sprint/backpedal/strafe, `FUN_14046e720` for stand/ready/posture), remaps it across mode/seat/weapon/race (`FUN_1401db470`), follows `.m3` `FallBackID` chains, and enables stride-synchronized playback scaling (`local_d4 |= 0x04`) whenever the `.m3` clip defines a non-zero authored locomotion speed (`piVar11[7] != 0.0f`) `[code][table]`.

### 1.1 Command Times, the Clock Estimator and `SetPosition` Easing `[code]`

- **Clock estimator (`FUN_14079ab90`, `unit + 0xd5c`):** each `0x0638` pairs its server `time` with the client's millisecond clock at arrival (`DAT_140c636a8`). A pair is added only when the server time has advanced by at least `DAT_140c3a004 / 2` (`DAT_140c3a004 = 125`) since the newest pair; at most 16 pairs are kept. The fit is least squares relative to the oldest pair `(s0, c0)`: `slope = cov / var`, `intercept = meanC − slope · meanS + 0.5`. `reset_commands` restarts it (`FUN_14057a830`), and `0x0262` seeds it from `unknown_90` (`FUN_1404586e0`) `[code]`.
- **Command times (`FUN_1405b4ab0`):** commands start at the arrival time; a `SetTime` (type `0`) moves the ones after it to `(server − s0) · slope + intercept + c0` `[code]`.
- **`SetPosition` track (`FUN_1407138f0`, `FUN_1407834b0`):** with `blend = 1` the key is appended to the newest channel-1 track of the same kind, its time clamped to no earlier than the last key's; otherwise a new track starts. A track's first key sets its last-evaluated time and shown value `[code]`.
- **Track value (`FUN_140787150`):** one key gives that key; otherwise leading keys are dropped while more than two remain and the time has reached key 1, then the value is key 0 before it, the linear interpolation between keys 0 and 1, and key 1 after `[code]`.
- **Shown position (`FUN_140783690`):** unless `unit + 0xd54` is set (raw value: the unit the player controls, set to 1 where the client takes control of it, `0x1403d9823` in the 0x0262 handler and `0x14057a755`, and cleared when control is given up, `0x14057a7fb`), `shown = (shown − value(last)) · exp(−dt · ln2 · 6.0240965) + value(now)`, then `last = now`: a correction halves every ~0.166 s, and a key that has just arrived moves the unit only by the part of its segment already due `[code]`.
- **`SetPositionSpline` (type `5`, `FUN_140781780`, `FUN_140781860`):** the `Spline2` of the id (`FUN_140633cb0`), gone along by the clock: `progress = (now − command time + elapsed) · 0.001 · rate + start_progress`, with the path's own rate where `speed` is −1 or above 1e-5, else 0. Modes 0, 3, 9 and 10 let go of the path at progress 1, and the unit stays at its end. With a speed the nodes' times are scaled so that the length is covered at it, and their delays kept (`FUN_1407a4ce0`). An offset goes across the path's level direction (right, up, back), its height from the nearest point of the path (`FUN_1407a5460`) `[code]`. These packets had no `SetTime` on the test server, so their commands count from the packet's arrival: two clients then show a lifter at the same place, the ships over Illium (`Creature2` 45564, 45575) keep within 0.1 m of the lines between their splines' nodes, and a taxi (37280) sent along `Spline2` 10458 with speed 30 covers its 753 m in about 25 s `[test server, 2027-01-01]`. **PROVISIONAL**: mode 8 (`FUN_1407a3400`) also waits at the ends as long as their nodes' delays; Openstar takes it for mode 1.
- **`SetPositionSplineChain` (type `6`, `FUN_1407819a0`, `FUN_140781d90`):** several paths made one (`FUN_1407a5ba0`). One is left at its node with `eventId` 99 and the next come onto at its node with 98, else at their ends; the gap takes its length at the pace of the segments beside it. A climb and a landing can be put before and after it (`FUN_1407a6e40`, `FUN_1407a6510`), and a taxi's postures go with it (`FUN_14045bf30`): neither is built in Openstar `[code]`. No chain has been seen live: the test server flies a taxi trip of several legs by a `SetPositionSpline` each, with a `SetPositionPath` from the end of one to the start of the next. At Hycrest (`Spline2` 9512, then 8816) that is a dive of 15.5 m at 30 m/s and a climb back, which the real client shows as Openstar does, within 1 m at the same moment of the dive `[capture, 2027-01-01]`.
- **`SetRotationSpline` and its chain (types `16`, `17`, `FUN_1407825e0`, `FUN_1407826c0`, `FUN_140782830`):** the facing of the nodes at the same kind of progress, as yaw, pitch and roll (`FUN_1401b2fe0`) `[code]`.
- **A new track's blend (`FUN_140714120`, `FUN_1407142a0`):** without the flag the unit is put on the track. With it the gap to where it was closes evenly over `max(gap / max(run speed, 1), 0.5)` s `[code]`.
- **Taking control (`FUN_14057a630`, [0x0636](../protocol/0x0636-SetControlledUnit.md)):** with its reset flag the unit's values of that moment become its commands (`FUN_1405b3cf0`), the position one from the vector at `unit + 0xf60`. `+0xd54` is then set, so the shown position is eased no more, and `FUN_14057a450` (unless `+0xdf4` is 1 or `+0xd50` is set already) issues another `SetPosition`, from the vector at `unit + 0xf70`, before it runs the unit's update (`FUN_1405b4f50`, `FUN_1405b5070`, `FUN_1405b82a0`) `[code]`. While control is revoked the unit's place is the eased one above. **PROVISIONAL**: that the client so takes control from where the easing has got to, somewhere between the old place and a teleport's. A capture of 2026-12-26 fits it: teleported to y -930 in the same world, the figure stood at about -931.47 and fell from there `[capture]`. How far the easing gets hangs on the time between 0x0639 and 0x0636. In two teleports of the headless client on the test server (2026-12-27) 0x0639, the 0x0638 with the new place and 0x0636 came within a millisecond, by the log of 0x0639 and of the 0x0635 that answers 0x0636; 20 ms would ease a twelfth of the way. By this reading the figure would then start next to the old place, however far the teleport. Which of `+0xf60` and `+0xf70` holds the eased place was not read (§2.2 has the reset read `+0xf70`). Openstar puts the player at the teleport's point at once.

### 1.2 Units That Collide, and Platforms `[code]`

- **Which collide:** the movement's and the camera's queries (`FUN_14036b8d0`, masks `0x4041` and `0x4011`, both with bit `0x4000`) take the actors whose `+0xe4` is set. The actor's vtable `+0x128` (`0x14038d520`) sets it for the unit kinds 11 `Platform` and 32 `SimpleCollidable` alone. They are tested by their box, then by their model's collision mesh, where they are in that frame.
- **The platform of a figure** (the end of `FUN_1403a25c0`): on the ground it is the unit hit as ground, if that is of kind 11; a `SimpleCollidable` is stood on, but carries nobody. In the air the last one is kept until a jump has gone on for 0.5 s past its time in the air, or a fall for 0.5 s. A swimmer has none.
- **Being carried:** the platform is channel 0 (`SetPlatform`, `unit + 0xf40`). With one set the unit's position, velocity, move and facing are in the platform's space, and its place in the world is the platform's matrix (`+0x11b0`, its scale in it; inverse `+0x11f0`) times the one in it (`FUN_1405b5070`). So the figure is moved and turned along with it.
- **Leaving it**, for the ground or for another, adds the old platform's velocity (`+0x1120`) to the figure's. Nothing is taken off when it lands on one.
- **What the server is told:** `SetPlatform` with the unit's id, or 0, and the place, velocity, move and facing in its space (the yaw less the platform's, `+0x12c0`). The blend flags are clear in the packet in which the platform changes.

Openstar: `play/platform.rs`, `collision.rs` (`set_units`), `entities.rs` (`solids`, `frame`). **PROVISIONAL**: that the view turns with the platform; that a unit collides with the mesh of its model's first state, whatever it plays; and that the platform is the nearest unit under the shape's middle, where the client has the one of the contact. Checked on the test server on 2027-01-01 with a cargo lifter in Thayd (`Creature2` 19909, `Spline2` 5717): a figure stands on it, is carried and turned, lands on it again after a jump and can walk off, and a second client sees it at the same place on it. A `SimpleCollidable` has not been tried live.

---

## 2. What Sets `unit + 0x1070` (and Why Units Idle-Slide) `[code]`

### 2.1 Exhaustive Binary Audit of `unit + 0x1070` Writers `[code]`

An instruction-level scan across `0x140390000..0x1407a0000` proves that `CUnit + 0x1070` (`uint32` state flags) has **only two write sites** on `CUnit` in the entire client binary `[code]`:

1. **`CUnit::CUnit` (`FUN_140454380` at `0x140454942`):**
   - Initializes `*(u32 *)(unit + 0x1070) = 0` (`param_1 + 0x20e`), active track pointer `*(u64 *)(unit + 0x1078) = 0`, queued track list `*(u64 *)(unit + 0x1080) = 0`, and `*(u32 *)(unit + 0x1088) = 0` (`Land` mode) `[code]`.
2. **`FUN_1405b5070` (`0x1405b52d7` and `0x1405b56b4`):**
   - Calls `FUN_140716640(unit + 0x1070, unit, clock)` **twice per tick** to evaluate the active track on **Channel `6` (`state`, `unit + 0x1070`)**, which is populated **exclusively** by `FUN_1405b4ab0` cases:
     - **`24` (`SetState`, `FUN_1407163d0` -> vtable `0x140b73b80` -> `FUN_140780fb0`):** sets explicit `u32` state flags at the command timestamp `[code]`.
     - **`25` (`SetStateKeys`, `FUN_1407164d0` -> vtable `0x140b73ad8` -> `FUN_140783170`):** evaluates a timed `u32` keyframe curve (`FUN_140786e10`) `[code]`.
     - **`26` (`SetStateDefault`, `FUN_140716610` -> vtable `0x140b73af0` -> `FUN_1407831b0`):** dynamically synthesizes `unit + 0x1070` every frame from the unit's current `velocity`, `move`, `mode`, and ballistic-jump track (Section 2.3) `[code]`.

### 2.2 Things That Do **NOT** Set `unit + 0x1070` `[code]`

- **No `Creature2` or `Creature2DisplayInfo` default:** Neither `FUN_140458a40` (creature definition setup) nor `FUN_1404674c0` (model setup) touches `unit + 0x1070` or `unit + 0x1078` `[code]`.
- **Not `0x0262.unit_flags_80 & 0x02`:** In `FUN_140456960` (`0x140457a28`), `(unit_flags_80 >> 1) & 1` is passed as `param_5` to `FUN_1404586e0(unit, clock, entries_98, count_94, param_5)`. Inside `FUN_1404586e0`, `if (param_5 != 0)` executes `*(u32 *)(unit + 0xd5c) = 0` — resetting the `0x0638` server-clock estimator sample count after applying initial `entries_98`. `FUN_1404586e0` unconditionally sets `*(u64 *)(unit + 0x1320) = 2` (Idle gear) and `*(u32 *)(unit + 0x1344) = 0x27` (Idle state); if `entries_98` contains no Channel `6` command (`24`, `25`, or `26`), `unit + 0x1070` remains `0` `[code]`.
- **Not `0x0638.reset_commands = 1` (`FUN_1405b3cf0`):** When `0x0638` arrives with `reset_commands = 1`, `FUN_1405b3cf0` clears all 8 channels and immediately re-seeds static tracks from the unit's **current** in-memory values (`+0xf70` pos, `+0xff0` vel, `+0x1030` move, **`+0x1070` state via `FUN_1407163d0`**, **`+0x1088` mode via `FUN_1407166b0`**, `+0x10a0` rot, `+0x10e0` scale). Thus `reset_commands = 1` preserves `unit + 0x1070 == 0` if it was `0`, and **replaces any previously active `SetVelocityDefaults` / `SetMoveDefaults` / `SetStateDefault` tracks with static `SetVelocity` / `SetMove` / `SetState` snapshots** `[code]`.

### 2.3 Root Cause of Idle-Slide vs. Walk/Run `[code]`

In `FUN_1405b5070` (`0x1405b70ee`, decompiled lines `7021..7050`):

```c
float horiz_move_speed = sqrtf(local_move_x * local_move_x + local_move_z * local_move_z);
if (IsHoverboard(unit) || IsStarship(unit)) { // FUN_14047c060, FUN_14047c120: UnitVehicle.vehicleTypeEnum 4, 7
    horiz_move_speed *= *(float *)(unit + 0x12c4); // world scale
}
uint32_t gear = 2; // Gear 2 = Idle
if ((*(uint32_t *)(unit + 0x1070) & 0x02) != 0) {
    // Run forward (2 -> 3 -> 4 -> 5) or backward (2 -> 1 -> 0) gear search against horiz_move_speed
}
*(uint32_t *)(unit + 0x1320) = gear;
```

Two independent conditions are therefore **both** mandatory for non-idle locomotion `[code]`:

1. **`(unit + 0x1070 & 0x02) != 0`:** Without bit `0x02` on Channel `6` (`state`), `gear` stays locked at `2` (`Idle`), and `FUN_14046cdc0` plays `Default_Stand` (`150`) or `Default_Ready` (`151`) while world position translates — producing **idle-slide** `[code]`.
2. **Non-zero horizontal `move` vector (`unit + 0x1030` -> local `unit + 0x1160`):** Even when `(unit + 0x1070 & 0x02) != 0`, the gear search tests **`horiz_move_speed` computed from Channel `3` (`move`, `unit + 0x1030`)**, **not** Channel `2` (`velocity`, `unit + 0xff0`)! (The sole exception at `FUN_1405b5070` lines `6982..7000` copies `local_velocity` to `local_move` only when `||move||^2 < 1e-10f`, `(state & 0x10) != 0`, and `(state & 0x80) == 0`.) If `unit + 0x1030` is `{0, 0, 0}`, `horiz_move_speed == 0.0f <= 0.30f`, so `gear` still evaluates to `2` (`Idle`) `[code]`.

### 2.4 How Position Tracks Feed the `Defaults` Commands (`types 10, 13, 21, 26, 29`) `[code]`

Carbine built a dedicated server-side convenience mechanism — the five `CommandFlag` (`*Defaults`) `EntityCommand` types — specifically so a server driving NPCs along paths or splines does **not** have to manually stream `SetVelocity`, `SetMove`, `SetRotation`, and `SetState` packets at every waypoint or stop `[code]`:

1. **Position Channel Evaluation (`FUN_1407142a0`):**
   Every tick, `FUN_1407142a0(unit + 0xf60, unit, clock)` evaluates the active Channel `1` position track (`SetPosition` `2` via `FUN_140781010 -> FUN_140783690 -> FUN_140787150`; `SetPositionKeys` `3` via `FUN_1407811d0 -> FUN_140783e10`; `SetPositionPath` `4` via `FUN_1407813d0 -> FUN_140783e10`; `SetPositionSpline` `5` via `FUN_140781860 -> FUN_1407a37c0`; `SetPositionSplineChain` `6` via `FUN_140781d90 -> FUN_1407a37c0`; `SetPositionBallistic` `7` via `FUN_140782150`), producing three auxiliary outputs on `CUnit` alongside position `unit + 0xf70` `[code]`:
   - **`unit + 0xf90` (`vec3` smoothed velocity, $\text{m/s}$):** exponentially smoothed (`exp(-dt * 4.1756)`) track velocity, zeroed immediately when a `SetPosition` (`blend = 0`) snap occurs (`FUN_1407142a0` line `665`) `[code]`.
   - **`unit + 0xfa0` (`vec3` instantaneous track velocity, $\text{m/s}$):** exact unsmoothed segment velocity `(delta_pos * 1000.0f) / dt_ms` (`FUN_1407813d0` lines `23838..23852` for `SetPositionPath`; `CSpline::Evaluate` derivative `FUN_1407a37c0` lines `1129..1170` for `SetPositionSpline`/`Chain`). **Crucially**, the instant `clock` reaches or passes the final keyframe/waypoint (`FUN_140783e10` sets `*out_dt_ms = 0` at lines `24725`/`24819`, or `CSpline::Evaluate` clamps `fVar29 = 0.0f` at `u >= 1.0` line `1103`), **`unit + 0xfa0` drops immediately to `{0.0f, 0.0f, 0.0f}`** `[code]`.
   - **`unit + 0xfc0` (`vec3` track-tangent Euler angles):** facing orientation derived (`FUN_1401b3170`) from the position track's unit tangent vector (projected onto the XZ plane for `SetPositionPath` whenever `unit + 0x133c != 0` and horizontal displacement $> 10^{-5}\,\text{m}$, `FUN_1407813d0` lines `23854..23907`) `[code]`.

2. **The Five `*Defaults` Track Evaluators (`CommandFlag` 1-bit body):**

| `type` | Name | Channel (`CUnit` offset) | Track VTable / Evaluator | Exact Client Behaviour |
|---|---|---|---|---|
| `10` | `SetVelocityDefaults` | `2` velocity (`+0xff0`) | `0x140b73c40` / `FUN_140782420` | Copies smoothed position-track velocity `*(vec4 *)(unit + 0xf90)` into `unit + 0xff0`. The 1-bit `CommandFlag` is passed as `changed` to `FUN_140714ce0` (not stored on the track) `[code]`. |
| `13` | `SetMoveDefaults` | `3` move (`+0x1030`) | `0x140b73c88` / `FUN_140782450` | Copies instantaneous position-track velocity `*(vec4 *)(unit + 0xfa0)` (`param_2 + 4000`) into `unit + 0x1030`. The 1-bit `CommandFlag` is passed as `changed` to `FUN_140715270` `[code]`. |
| `21` | `SetRotationDefaults` | `4` rotation (`+0x10a0`) | `0x140b73be0` / `FUN_140783030` | Copies position-track tangent Euler angles `*(vec3 *)(unit + 0xfc0)` into `unit + 0x10a0`, making the unit automatically face along its path/spline tangent. When stationary (`dt_ms == 0`), `FUN_1407142a0` preserves the last valid `unit + 0xfc0` facing `[code]`. |
| `26` | `SetStateDefault` | `6` state (`+0x1070`) | `0x140b73af0` / `FUN_1407831b0` | Stores the 1-bit `CommandFlag` at `track + 0x38` (`FUN_140716610`) and recomputes `unit + 0x1070` every tick (including **a second pass at `0x1405b56b4` after position, velocity, and move evaluate**):<br>• `\|\|unit + 0xff0\|\|^2 <= 1e-10f` (`DAT_140c4b928`) $\implies$ `\|= 0x00001` (Stationary)<br>• `\|\|unit + 0x1030\|\|^2 > 1e-10f` $\implies$ `\|= 0x00002` (Moving — enables gear search; auto-clears on stop!)<br>• `mode == 0` $\implies$ `\|= 0x00100`; `mode == 1` $\implies$ `\|= 0x00280`; `mode == 2` $\implies$ `\|= 0x00480`; `mode == 3` $\implies$ `\|= 0x00080`<br>• Active `SetPositionBallistic` (`kind == 6`, `gravity > 0`, `clock < end_time`) $\implies$ `&= ~0x00100; \|= 0x00040` (Jumping)<br>• **`CommandFlag == 0` (`track + 0x38 == 0`)** $\implies$ `\|= 0x40000` (suppresses procedural turn-in-place shuffle & banking lean); **`CommandFlag == 1`** leaves `0x40000` clear `[code]`. |
| `29` | `SetModeDefault` | `7` mode (`+0x1088`) | `0x140b73b38` / `FUN_1407832f0` | Writes `*out_mode = 0` (`Land`); `CommandFlag` is unread by `FUN_1405b4ab0` (`case 29` calls `FUN_1407168f0(unit + 0x1088, *time)`) `[code]`. |

---

## 3. Complete `SetState` (`unit + 0x1070`) & `SetMode` (`unit + 0x1088`) Specification `[code][table]`

### 3.1 `SetState` (`unit + 0x1070`) Bit Map: Creatures vs. Players `[code]`

Every bit written by the local player physics controller (`FUN_1403a25c0`, `FUN_14039eff0`, `FUN_14039f600`) or by `SetStateDefault` (`FUN_1407831b0`) and read across `CUnit`, `CSpellManager`, and animation code:

| Bit (Hex) | Bit # | Name | How Set on Local Player (`0x0637`) | How Set on Creature / NPC (`0x0638` / `0x0262`) | Client Effect on Creatures vs. Players |
|---|---|---|---|---|---|
| `0x00001` | `0` | `Stationary` | `FUN_1403a25c0` (`line 4162`): set when `\|\|vel\|\|^2 < eps` and no input. | Auto-set by `SetStateDefault` when `\|\|unit+0xff0\|\|^2 <= 1e-10f`, or explicit `SetState`. | Tested by `ForcedMove` stationary gate (`FUN_1405d6c10` at `0x1405d7290`). Identical on creatures and players `[code]`. |
| `0x00002` | `1` | `Moving` | `FUN_1403a25c0` (`line 4165`): set when `\|\|move\|\|^2 > eps` (active WASD/autorun/dash input). | Auto-set by `SetStateDefault` when `\|\|unit+0x1030\|\|^2 > 1e-10f`, or explicit `SetState`. | **Master gate for the `unit + 0x1320` gear search (`FUN_1405b5070` line `7027`)**, cast-on-move interruption (`FUN_1403b2240` at `0x1403b2ada`), PathAction/loot/interact/trade movement cancellation (`FUN_1403a6590`, `FUN_14055a3f0`), and mounted rider animation sync (`FUN_14046cdc0` at `0x14046d17c`) `[code]`. |
| `0x00004` | `2` | `Airborne` | `FUN_1403a25c0` (`0x1403a5b04..0x1403a5b1b`), not in modes `1` and `3`: set while the controller has no ground (its `+0xa8`, `FUN_1407ba940`; [key-bindings.md](key-bindings.md) §6.7). | Explicit `SetState` only (`SetStateDefault` never sets `0x04`). | Tested by `Spell4Conditions` bit `0x004` (`FUN_1403afb10` line `494`, error `0x135` "You must be falling" / `0x136` "You are falling") and Path/interaction cancellation (`FUN_140559920` at `0x1405599a4`) `[code]`. |
| `0x00008` | `3` | `Falling` | `FUN_1403a25c0` (`0x1403a5b11`): joins `0x04` once it has lasted `0.5 s` (controller `+0xac`, `DAT_140b79e48`). | Explicit `SetState` only (`SetStateDefault` never sets `0x08`). | In `FUN_14046cdc0` (`line 13068`), when `(state & 0x08) != 0` and `(state & 0x80) == 0`, forces anim state `0x29` (`Default_JumpLoop` `167` fall loop) `[code]`. |
| `0x00010` | `4` | `Sliding` | `FUN_1403a25c0` (`0x1403a5b2c`), not in modes `1` and `3`: set while the unit does not stand firm (controller `+0xb4`, `FUN_1407ba940`): on ground too steep to hold it, after `0.1 s` without ground, or launched by a jump. | Explicit `SetState` only. | In `FUN_1405b5070` (`lines 6986..7000`), if `\|\|move\|\|^2 < 1e-10f` and `(state & 0x80) == 0`, copies `local_velocity` into `local_move` `[code]`. |
| `0x00020` | `5` | `SlidingLong` | `FUN_1403a25c0` (`0x1403a5b39`): joins `0x10` once it has lasted `0.5 s` (controller `+0xb8`). | Explicit `SetState` only. | Blocks jumping ([key-bindings.md](key-bindings.md) §6.7); no separate animation branch `[code]`. |
| `0x00040` | `6` | `Jumping` | `FUN_1403a25c0` (`line 3319`): set on jump takeoff and ballistic launches (`FUN_1403a0670`); cleared on ground contact. | Auto-set by `SetStateDefault` while an active `SetPositionBallistic` (`type 7`) track has `gravity > 0` and `clock < end_time`, or explicit `SetState` / `SetStateKeys`. | Forces `FUN_14046cdc0` (`line 13034`) into `0x16` (`Default_JumpStart` `166`) -> `0x17` (`Default_JumpLoop` `167`), suppresses idle fidgets (`FUN_1405b82a0`), and blocks `Spell4Conditions` `Jumping` (`0x200` in `FUN_1403afb10` line `465`) `[code]`. |
| `0x00080` | `7` | `Pitch3DMode` | `FUN_1403a25c0` (`line 2662`, tested as signed low byte `< 0`): set in `Swim` (`1`), `Hover`? (`0` on local ground-clamped hover unless flying), and `Fly` (`3`). | Auto-set by `SetStateDefault` for `mode == 1` (`Swim`), `mode == 2` (`Hover`), and `mode == 3` (`Fly`). | Tested as `(int8_t)state < 0` in `FUN_1405b5070` (`line 6370`, 3D pitch orientation) and `FUN_14046cdc0` (`lines 13068, 13084, 13159, 13204`), where `0x80` **skips ground jump-land (`0x18..0x23`) and start/stop (`0x25`/`0x28`) one-shots** (except on mounts `FUN_14047c120`), transitioning cleanly between `0x27` (Idle) and `0x24`/`0x26` (Move) `[code]`. |
| `0x00100` | `8` | `Grounded` | `FUN_1403a25c0`: set when standing on walkable ground in `Land` (`0`) or `Hover` (`2`). | Auto-set by `SetStateDefault` when `mode == 0` (`Land`) and not in a ballistic jump. | Required on players for Evade Dash (`FUN_14039eff0` at `0x14039f1f4`), `PathAction` (`FUN_140398470`), and ground-normal alignment (`FUN_1405b5070` line `5567`) `[code]`. |
| `0x00200` | `9` | `InWater` | `FUN_1403a25c0`: set when wading/submerged in water volume. | Auto-set by `SetStateDefault` when `mode == 1` (`Swim`), or explicit `SetState` when wading on `Land`. | Triggers water ripple/splash VFX in `FUN_1405b82a0` (`line 7224`) and blocks mount summon when water depth exceeds `GF 1173` (`1.0m`, `FUN_14039a040` at `0x14039a135`) `[code][table]`. |
| `0x00400` | `10` | `Hovering` | `FUN_1403a25c0`: set when `mode == 2` (`Hover`, e.g. hoverboard or hover buff). | Auto-set by `SetStateDefault` when `mode == 2` (`Hover`). | Adjusts terrain-normal tilt blending in `FUN_1405b5070` (`line 5567`) `[code]`. |
| `0x00800` | `11` | `DoubleJumping` | `FUN_1403a25c0` (`line 3314`): set on second airborne jump press (players & hoverboards `vt == 4`). | Explicit `SetState` only (creatures do not double-jump unless scripted). | Forces `FUN_14046cdc0` (`line 13019`) into `0x14` (`Default_DoubleJump_Start` `5472` -> `166`) -> `0x15` (`Default_JumpLoop` `167`); also counts as `Jumping` (`0x200`) in `FUN_1403afb10` `[code][table]`. |
| `0x01000` | `12` | `EvadeDashFwdSide` | `FUN_1403a25c0`: set during directional evade dash (Forward, Left, or Right; `500 ms`, `18 m/s`, `GF 267/268`). | Explicit `SetState` only. | Forces `FUN_14046cdc0` (`line 13003`) into `6` (`Default_Dash2Front_Start` `7423`), recovering via `7/8` (`7426`/`7674` into run) or `9/10` (`7424`/`7425` into stand/ready) `[code][table]`. |
| `0x02000` | `13` | `EvadeDashBack` | `FUN_1403a25c0`: set during backward evade dash (`500 ms`, `18 m/s`). | Explicit `SetState` only. | Forces `FUN_14046cdc0` (`line 13006`) into `0xb` (`Default_Dash2Back_Start` `7427`), recovering via `0xc/0xd` or `0xe/0xf` (`7428`/`7429`) `[code][table]`. |
| `0x04000` | `14` | `EvadeDashLockout` | `FUN_1403a25c0`: post-dash wait of `GF 283` `dataint01`, 0 in the shipped table, so never set. | Unused on creatures. | Blocks starting a new evade dash on the local controller `[code][table]`. |
| `0x08000` | `15` | `KnockdownRollFwdSide` | `FUN_14039f600`: set during `0x015C` knockdown breakout dash (Fwd/Left/Right; `600 ms`, `11.6 m/s`, `GF 481/482`). | Explicit `SetState` only. | Forces `FUN_14046cdc0` (`line 13013`) into `0x10` (`Default_ProneRoll_Forwards_Start` `6652`) -> `0x11` (`6653`), and suppresses stun/knockdown CC idle override (`FUN_1404674c0` line `6738`) `[code][table]`. |
| `0x10000` | `16` | `KnockdownRollBack` | `FUN_14039f600`: set during backward knockdown breakout roll. | Explicit `SetState` only. | Forces `FUN_14046cdc0` (`line 13015`) into `0x12` (`Default_ProneRoll_Backwards_Start` `6646`) -> `0x13` (`6649`) `[code][table]`. |
| `0x20000` | `17` | `KnockdownRollLockout` | `FUN_1403a25c0`: post-breakout lockout (`GF 483 = 500 ms`). | Unused on creatures. | Also checked during CC visual handoff `[code][table]`. |
| `0x40000` | `18` | `SuppressTurnLean` | Clear (`0`) on local/remote players. | **Auto-set by `SetStateDefault(0)` (`flag = 0` in `FUN_1407831b0` line `1476`); left clear by `SetStateDefault(1)` (`flag = 1`).** | When set (`(state >> 18) & 1 != 0` in `FUN_1405b5070` line `6296` and `FUN_14046f1c0` at `0x14046fd76`), zeroes procedural yaw-turn delta `unit + 0x12c8` (`param_1 + 0x259`) and torso banking lean, preventing pathing NPCs from jittering `Default_ShuffleLeft`/`Right` (`606`/`607`) on sharp waypoint corners `[code]`. |

### 3.2 `SetMode` (`unit + 0x1088`) Values `0..3`: Creatures vs. Players `[code][table]`

Channel `7` (`unit + 0x1088`, set by `SetMode` `27`, `SetModeKeys` `28`, or reset to `0` by `SetModeDefault` `29`) selects one of four locomotion modes `[code][table]`:

| `mode` | Name | Vertical Model Offset (`FUN_1405b5070`) | Speed Columns (`FUN_1405b4780`) | `ModelSequenceByMode.tbl` Stage 1 (`FUN_1401db470`) | Creature vs. Player Differences |
|---|---|---|---|---|---|
| `0` | **Land** | `+0.0 m` | Creature: `CDI.walkLand` (`+0x90`), `CDI.runLand` (`+0xa0`)<br>Player: `Race.walkLand` (`3.0`), `8.0` (`0x140b21328[0]`) | Identity (`modelSequenceId` `+0x04`): `150` Stand, `153` Walk, `152` Run, `282` Sprint | Default on spawn (`0`). When transitioning `2 -> 0` (Hover to Land), `FUN_14046e720` plays one-shot `624` (`Default_HovertoGround`). Blocks `Spell4Conditions` `Swimming` (`0x100`) `[code][table]`. |
| `1` | **Swim** | at least `1.0 m` above the ground below, no offset otherwise ([swimming.md](swimming.md) §6; when it swims: §2) | Creature: `CDI.walkWater` (`+0x98`), `CDI.runWater` (`+0xa8`)<br>Player: `Race.walkWater` (`2.25`), `6.0` (`0x140b21328[1]`) | `modelSequenceIdSwim` (`+0x08`): `150->163` (`Swim_Stand`), `153->1143` (`Swim_Walk`), `152->161` (`Swim_Run`), `154->162` (`Swim_WalkBackwards`) | Tested directly by `Spell4Conditions` `Swimming` (`*(int *)(unit + 0x1088) == 1` at `FUN_1403afb10` line `452`). `SetStateDefault` sets `0x280` (`InWater | Pitch3DMode`) `[code][table]`. |
| `2` | **Hover** | `+max(0, CDI.groundOffsetHover)` (`+0x150` on `Creature2DisplayInfo`; `0` when `-1.0` sentinel or player) | Creature: `CDI.walkHover` (`+0x9c`), `R`: `CDI.runHover` (`+0xac`)<br>Player: `Race.walkHover` (`3.0`), `8.0` (`0x140b21328[2]`) | `modelSequenceIdHover` (`+0x0c`): `150->611` (`Hover_Stand`), `153->613` (`Hover_Walk`), `152->612` (`Hover_Run`), `282->614` (`Hover_Sprint`) | Used by hoverboards (`UnitVehicle.vehicleTypeEnum == 4`) and hovering drones/turrets/blimps (e.g. `CDI 22838` Chua Surveillance Cam `+5.0 m`, `CDI 23798` War Blimp `+45.0 m`). Transition `0 -> 2` plays `623` (`Default_GroundtoHover`) `[code][table]`. |
| `3` | **Fly** | `+max(0, CDI.groundOffsetFly)` (`+0x154` on `Creature2DisplayInfo`; `0` when `-1.0` sentinel or player) | Creature: `CDI.walkAir` (`+0x94`), `CDI.runAir` (`+0xa4`)<br>Player: `Race.walkAir` (`9.0`), `24.0` (`0x140b21328[3]`) | `modelSequenceIdFly` (`+0x10`): `150->594` (`Fly_Stand`), `153->595` (`Fly_Walk`), `152->593` (`Fly_Run`), `282->619` (`Fly_Sprint`) | Full 3D pitch orientation (`SetStateDefault` sets `0x80` without `0x100`); skips ground footstep decals in `FUN_1405b82a0` (`0x1405b8994`). Note `ByMode` rows `1049..1052` (`7669..7672` `*_Combat`) have `modelSequenceIdFly = 0`, so flying combat creatures keep `7669..7672` and fall back via `ModelSequence.FallBackID` -> `152`/`153` unless `unit` is sheathed or remapped `[code][table]`. |

### 3.3 `unit + 0x133c` (`unit_kind` Gate), Ground Clamping (`unit + 0x1324`), 3D `SetRotation`, and `.m3` Ground-Normal Tilt (`unit + 0x1380`) `[code]`

In `FUN_1405b5070`, `0x1405b523d..0x1405b52cf` (jump table `0x1405b8274`) computes **`unit + 0x133c`** (`bIsUprightGroundUnit`):
- **`unit + 0x133c == 1`**: **only** `unit_kind == 27` (`Scanner`), and `unit_kind` in **`{ 0, 3, 5, 6, 7, 20, 23, 24, 25 }`** when `mode == 0` (`Land`) or (`mode == 2` `Hover` with `UnitVehicle.vehicleTypeEnum != 6`) `[code]`.
  1. **Terrain Y raycast & `-2.0 m` clamp (`unit + 0x1324`, `0x1405b54c1..0x1405b55db`)**: raycasts terrain beneath `wire_pos` and, when `SetState` bit `0x100` (`Grounded`) is set, clamps `unit + 0x1324` down to **`-2.0 m` (`DAT_140b7a260`)** (`0.0 m` when airborne) `[code]`.
  2. **Yaw-only `SetRotation` (`0x1405b5c53..0x1405b5cb7`)**: reads **only `rotation.x` (`RSI + 0x00`) as yaw** (`atan2f(-fx, -fz)` per `FUN_1401b3170`, `0` faces `-Z`) and **forces `pitch = roll = 0`** `[code]`.
  3. **`.m3` sequence ground-normal alignment (`unit + 0x1380`, `0x1405b75f0..0x1405b7a50`)**: `FUN_14046cdc0` (`0x14046dc18`) copies `*(u16 *)(m3_seq + 0x04)` (`groundAlignMode`) into `unit + 0x1380` (`0`/`1` = upright / no terrain tilt; `2` = forward slope pitch; `3` = full 2-axis normal align via `unit + 0x1740`, gated on `Grounded` `0x100` / `Hovering` `0x400`) `[code]`. *(Separate per-bone terrain Y-snap `0x0100` and normal-align `0x2000` live in `.m3` `bone.flags` `+0x02`, evaluated in `FUN_140300fd0` `[code]`.)*
- **`unit + 0x133c == 0`**: **all other unit kinds** — including **`10` (`Simple`)**, `4` (`Door`), `11` (`Platform`), `32` (`SimpleCollidable`), plus any unit in `Swim` (`1`) or `Fly` (`3`) `[code]`:
  1. **Zero terrain Y-clamp (`0x1405b5646`)**: `unit + 0x1324 = 0.0f`; `SetPosition.y` is used verbatim `[code]`.
  2. **Full 3D `SetRotation` (`0x1405b5cbc..0x1405b5df5`)**: applies all three floats of `CommandVector` as **`{ x = yaw (Y-axis), y = pitch (X-axis), z = roll (Z-axis) }`**! Putting `yaw` into `y` (`{ 0, yaw, 0 }`) is masked on `unit_kind = 0` (`unit + 0x133c == 1`) but pitches `unit_kind = 10` props diagonally into the floor; see [launch-pads-and-model-poses.md](launch-pads-and-model-poses.md) `[code]`.
  3. **Zero unit-level terrain-normal tilt (`0x1405b798b`)** `[code]`.

---

## 4. Per-Gear Speeds (`FUN_1405b4780`) & Gear Search Thresholds (`FUN_1405b5070`) `[code][table]`

### 4.1 Unbuffed Reference Speeds (`FUN_1405b4780`) vs. Effective Controller Speed (`FUN_1405b45e0`) `[code][table]`

The client has **two** gear-speed functions with a critical distinction `[code]`:

- **`FUN_1405b4780(unit, mode, gear)` — Unbuffed Reference Speed (used by `FUN_1405b5070` gear selection!):**
  1. **Creatures / NPCs / Mounts / Vehicles (`*(unit + 0xd08) != NULL`, `Creature2DisplayInfo.tbl`):**
     Reads `(W, R)` directly from the unit's `Creature2DisplayInfo` row for `mode`:
     - `mode 0` (`Land`): `W = walkLand` (`+0x90`), `R = runLand` (`+0xa0`) `[code][table]`.
     - `mode 1` (`Swim`): `W = walkWater` (`+0x98`), `R = runWater` (`+0xa8`) `[code][table]`.
     - `mode 2` (`Hover`): `W = walkHover` (`+0x9c`), `R = runHover` (`+0xac`) `[code][table]`.
     - `mode 3` (`Fly`): `W = walkAir` (`+0x94`), `R = runAir` (`+0xa4`) `[code][table]`.
     *(Pet in-combat hook: if `unit_kind` is `24` or `25`, `unit + 0x2ac != 0`, and `owner_unit_id` resolves, checks `GameFormula 1279` (`0x4ff`) `datafloat01`/`datafloat02`; both are `0.0` in Build 16042, leaving `Creature2DisplayInfo` speeds unchanged `[code][table]`.)*
  2. **Players & `display_info_id == 0` Units (`*(unit + 0xd08) == NULL`):**
     Loads fallback `R = (&DAT_140b21328)[mode]` (`{8.0, 6.0, 8.0, 24.0}`) and `W = (&DAT_140b21338)[mode]` (`{3.0, 2.25, 3.0, 9.0}`). If stealthed (`*(int *)(unit + 0x54) > 1`), multiplies both by `GameFormula 747` (`0x2eb`: `datafloat0 = 0.9` for `unit_kind` `20` Player / `23` Ghost, `datafloat01 = 0.6` otherwise), **then** overwrites `W` from `Race.tbl` (`FUN_14022d500(*(u32 *)(unit + 0xd8))`: `+0x34` `walkLand = 3.0`, `+0x3c` `walkWater = 2.25`, `+0x40` `walkHover = 3.0`, `+0x38` `walkAir = 9.0` across all 8 races) `[code][table]`.
  3. **Per-Gear Formula (`gear` `0..5`):**
     $$\begin{aligned}
     S_0 \text{ (Run Back)} &= \max(0.5 \cdot R,\; W) \\
     S_1 \text{ (Walk Back)} &= W \\
     S_2 \text{ (Idle)} &= 0.0 \\
     S_3 \text{ (Walk Fwd)} &= W \\
     S_4 \text{ (Run Fwd)} &= \max(R,\; W) \\
     S_5 \text{ (Sprint Fwd)} &= \max(1.5 \cdot R,\; W)
     \end{aligned}$$
- **`FUN_1405b45e0(unit, mode, gear)` — Effective Controller Speed (used by `FUN_1403a25c0` local player movement):**
  Clamps `gear == 5 -> 4` (a road's `GameFormula 1072` `1.12x` foot / `1.07x` mount multiplier in `FUN_1403a25c0` does not change the gear), mirrors owner speed $\times$ `GameFormula 1279` (`datafloat0 = 1.0`) for out-of-combat pets (`unit_kind` `24`/`25`) at gears `0, 4, 5`, multiplies by rider `prop[191]` (`MountSpeedMultiplier`, `rider + 0xbbc`) when `unit_kind == 7` (Mount), and finally multiplies by **`prop[100]` (`Move Speed Multiplier`, `unit + 0x8e4`, `0x5c4 + 100 * 8`)** `[code][table]`.
  - **Implication for snared / hasted units:** Because `FUN_1405b5070` calls **`FUN_1405b4780` (unbuffed)** rather than `FUN_1405b45e0`, a heavily snared player or creature whose actual move speed drops below the `Walk -> Run` cutoff automatically downshifts from `gear 4` (Run) to `gear 3` (Walk), while a heavily hasted unit upshifts into `gear 5` (Sprint)!

### 4.2 Exact Gear Search Algorithm & Speed Cutoffs (`FUN_1405b5070`) `[code][table]`

Given horizontal local move speed $v = \sqrt{m_x^2 + m_z^2}$ (in the unit's own frame, so over its world scale `unit + 0x12c4`; multiplied by that again on hoverboards `vt == 4` and starships `vt == 7`) and the 6-float interpolation weight table at `0x140b6d840` `[code]`:

$$w[0..5] = \{\; 0.75,\; 0.10,\; 0.00,\; 0.10,\; 0.50,\; 0.75 \;\}$$

When `(unit + 0x1070 & 0x02) != 0`, `FUN_1405b5070` (`lines 7028..7049`) branches on local move direction `(m_x, m_z)` (`unit + 0x1160`, `unit + 0x1168`):

- **Forward or Strafe ($m_z \ge 0$ or $|m_z| \le |m_x|$):** starts at $g = 2$ and steps $g \to g + 1$ (up to $5$) while:
  $$v > S_g + w_{g+1} \cdot (S_{g+1} - S_g)$$
- **Backward ($m_z < 0$ and $|m_z| > |m_x|$):** starts at $g = 2$ and steps $g \to g - 1$ (down to $0$) while:
  $$v > S_g + w_{g-1} \cdot (S_{g-1} - S_g)$$

Across all `13,868` rows of `Creature2DisplayInfo.tbl`, **`13,098` rows (`94.4%`, including *Feraltooth Pumera* `21888` and dressed NPC `32799`)** have Land speeds **`(W, R) = (3.0, 10.0)`**, whereas players (`DisplayInfo == NULL`) have **`(W, R) = (3.0, 8.0)`** `[code][table]`:

| Archetype (`mode = 0` Land) | `(W, R)` (m/s) | `gear 2` (Idle) | `gear 3` (**Walk Fwd**) | `gear 4` (**Run Fwd**) | `gear 5` (**Sprint Fwd**) | `gear 1` (Walk Back) | `gear 0` (Run Back) |
|---|---|---|---|---|---|---|---|
| **Standard Creature (`94.4%` of `CDI`, e.g. `21888`)** | `(3.0, 10.0)` | $v \le 0.30$ | **$0.30 < v \le 6.50$**<br>*(3.0 m/s $\to$ Walk)* | **$6.50 < v \le 13.75$**<br>*(8.0 m/s $\to$ Run)* | $v > 13.75$ | $0.30 < v \le 4.50$ | $v > 4.50$ |
| **Player / Null-`CDI` Unit** | `(3.0, 8.0)` | $v \le 0.30$ | **$0.30 < v \le 5.50$**<br>*(3.0 m/s $\to$ Walk)* | **$5.50 < v \le 11.00$**<br>*(8.0 m/s $\to$ Run)* | $v > 11.00$ | $0.30 < v \le 3.75$ | $v > 3.75$ |
| **Fast Creature (`173` `CDI` rows)** | `(3.0, 12.8)` | $v \le 0.30$ | **$0.30 < v \le 7.90$**<br>*(3.0 m/s $\to$ Walk)* | **$7.90 < v \le 17.60$**<br>*(8.0 m/s $\to$ Run)* | $v > 17.60$ | $0.30 < v \le 5.55$ | $v > 5.55$ |
| **Slow Creature (`19` `CDI` rows)** | `(1.0, 4.0)` | $v \le 0.10$ | $0.10 < v \le 2.50$ | $2.50 < v \le 5.50$ | $v > 5.50$ | $0.10 < v \le 1.75$ | $v > 1.75$ |
| **Zero-Speed `CDI` (`164` rows, mostly props + `23629` *Invoker Boss*)** | `(0.0, 0.0)` | $v = 0.00$ | *(skipped: cutoff $0.00$)* | *(skipped: cutoff $0.00$)* | **$v > 0.00$**<br>*(falls back `282 -> 152` Run)* | *(skipped)* | $v > 0.00$ |

> **Important `(0.0, 0.0)` `Creature2DisplayInfo` edge case (`[code][table]`):** When `unit + 0xd08 != NULL` and a `Creature2DisplayInfo` row has `walkLand = 0.0, runLand = 0.0` (164 rows, mostly static world props, plus a few boss rows such as `23629` `High_Priest.m3`), `FUN_1405b4780` does **not** fall back to `0x140b21328`; it returns `0.0f` for every gear `0..5`. In `FUN_1405b5070`, every threshold `(0 - 0) * w + 0 == 0.0f`, so any horizontal move speed $v > 0$ advances `gear` all the way to `5` (`Default_Sprint` `282`, which falls back via `ModelSequence.FallBackID` to `152` `Default_Run`).

---

## 5. Animation State Machine (`FUN_14046cdc0`) & Sequence Resolution (`FUN_14046ecc0`) `[code][table]`

### 5.1 Clarification: States `0x1b..0x20` (Jump-Land) vs. `0x24..0x26` (Normal Locomotion) `[code][table]`

In `FUN_14046cdc0` (`unit + 0x1344`), states `0x1b..0x1d` (at `gear == 4`) and `0x1e..0x20` (at `gear >= 5`) are **airborne jump-landing one-shot transitions**, **not** steady-state ground locomotion (`lines 13206..13239`):

- **Jump-Landing States (`0x18..0x23`, entered ONLY when `prev_state` at `unit + 0x1344` was airborne `3, 5, 0x14, 0x15, 0x16, 0x17, 0x29` and `(state & 0x80) == 0`):**
  - `gear == 2` (Landing to Idle): `0x18` (`159` `Default_JumpLand`), `0x19` (`7802` `Default_Stealth_JumpLand`), `0x1a` (`160` `Default_JumpLand_Combat`) -> returns to `0x27` (`Idle`) when clip finishes `[code][table]`.
  - `gear == 4` (Landing into Run): `0x1b` (`266` `Default_JumpLand_Run`), `0x1c` (`7803` `Default_Stealth_JumpLand_Run`), `0x1d` (`7673` `Default_JumpLand_Run_Combat`) -> advances to `0x24` (`MoveLoop`) `[code][table]`.
  - `gear == 5` (Landing into Sprint): `0x1e` (`7852` `Default_JumpLand_Sprint`), `0x1f` (`7863` `Default_Stealth_JumpLand_Sprint`), `0x20` (`7673` `Default_JumpLand_Run_Combat`) -> advances to `0x24` (`MoveLoop`) `[code][table]`.
  - `gear < 2` (Landing into Backpedal): `0x21` (`7805`), `0x22` (`7804`), `0x23` (`7833`) -> advances to `0x26` (`MoveBackward`) `[code][table]`.
- **Crowd control** with `CCStates.flags` `0x02` puts any unit that is not in the air at `0x27`, whatever its gear ([spell-effects.md](spell-effects.md) §5.4) `[code]`.
- **Normal Ground / Swim / Hover / Fly Locomotion States (`0x24..0x28`):**
  - **`0x27` (`IdleLoop`):** calls `FUN_14046e720` (`150` `Default_Stand` when sheathed/out-of-combat, `151` `Default_Ready` when unsheathed/in-combat, `5642` `Default_Stealth_Stand` when stealthed, or `0x093C` posture override) `[code][table]`.
  - **`0x25` (`MoveStart`, entered from `0x27`/`0x28` when `gear >= 3` and `(state & 0x80) == 0`):** plays one-shot start transition if sheathed (`7851` `Default_Walk_Start` -> fallback `153`; `1589` `Default_Run_Start` -> fallback `152`; `5614` `Default_Sprint_Start` -> fallback `282`), then advances on completion (`param_2 != 0`) to **`0x24` (`MoveLoop`)** `[code][table]`.
  - **`0x24` (`MoveLoop`, `gear >= 3`)**: loops the sequence returned by `FUN_14046ecc0(unit)` `[code]`.
  - **`0x26` (`MoveBackward`, `gear <= 1`)**: loops the backward sequence returned by `FUN_14046ecc0(unit)`. **Reverse-playback fallback (`line 13723`):** during `FUN_1404674c0` (`line 14440`), `*(u32 *)(unit + 0x12fc)` is set to `model->HasSequence(154 /* Default_WalkBackwards */)`. If a creature `.m3` lacks sequence `154` (`unit + 0x12fc == 0`), `FUN_14046ecc0` selects `153` (`Default_Walk`) / `7671` (`Default_Walk_Combat`) and `FUN_14046cdc0` sets playback rate `local_e0 = -1.0f` (`DAT_140b7a23c`), playing the forward walk animation in reverse `[code][table]`.
  - **`0x28` (`MoveStop`, entered from `0x24..0x26` when `gear` drops back to `2` and `(state & 0x80) == 0`):** plays `556` (`Default_Stand_Stop`) if `unit + 0x1300 != 0`, or blends over `GameFormula 270` (`0x10e`, `dataint0 = 250 ms` at `line 13610`) back into `0x27` (`IdleLoop`) `[code][table]`.

### 5.2 Locomotion Sequence Selector (`FUN_14046ecc0`) & Combat/Sheath Rule (`FUN_140482370`) `[code][table]`

When `unit + 0x1344` is `0x24`, `0x25`, or `0x26`, `FUN_14046ecc0(unit)` (`0x14046ecc0`) selects the base `ModelSequence.tbl` ID in priority order `[code][table]`:

1. **Strafing (`*(int *)(unit + 0x138c) != 0`):**
   When `unit + 0x12e8 != 0` (`model->HasSequence(7544) && model->HasSequence(7545)`), `FUN_1405b5070` (`0x1405b7200..0x1405b7340`, and `0x1405b73e0..0x1405b74a5` on its other path) clears `unit + 0x138c` each tick and, while the unit moves with input (state `0x2`) **and is ready to fight or has its facing held** (`FUN_140482370(unit) != 0 || unit + 0x1620 != 0`, with no dash or roll state `0x3000` / `0x18000` and the animation state `+0x1344` outside `6..15`), sets it from the world move (`unit + 0x1130`) taken into the **facing's** frame (`a` = right, `f` = ahead): `7545` (`Default_StrafeRight`) when `a > 1e-5`, `f <= 0.5·|a|` and `a > −2f`; `7544` (`Default_StrafeLeft`) when `−a > 1e-5`, `f <= 0.5·|a|` and `−a > −2f`. That is a strafe only within about 26.6° of sideways (`|f| < |a|/2`), **not** `|a| > |f|`; `FUN_14046ecc0` returns `+0x138c` directly. A unit that is sheathed and out of combat therefore never strafes: its sideways move takes the body turn below in full, a quarter turn toward the move, and it runs (`FUN_1405b5070` decompiled lines `1399..1470`) `[code]`. Most quadruped/monster `.m3` models lack `7544`/`7545` (`unit + 0x12e8 == 0`), so they use normal forward walk/run sequences `[code][table]`.

   **Body turn (`unit + 0x12c8`).** The same code sets a target yaw offset for the body: the move's heading from the facing, plus π when the move is more than 120° from the facing (`dot(+0x1110 facing, movê) <= −0.5`: the body backs along it), minus or plus π/2 when strafing right or left (so the offset is only the deviation from sideways). Standing, the target is 0 (a unit with `+0x12e0` instead holds its offset, `+0x12d4` / `+0x12d8`, not traced). `FUN_1401b3250` eases `+0x12c8` toward the target the short way by `target + (shown − target)·k`. `k` is passed in `xmm3` from `xmm11` (`0x1405b75e8`), loaded at `0x1405b74b1` from the function's `local_3fc`: `exp(−dt·ln2·32)`, or `exp(−dt·ln2·8)` in mode 1 (swim), and 0 on a unit's first update (`+0x1330` clear), with `dt` the time since the unit's last update (`+0x132c`) `[code]`. The turn so halves its gap every 31 ms: it is all but done in a seventh of a second. (The `exp(−dt·ln2·4)` computed beside it, `local_3f4`, eases `+0x1328` instead.) The whole turn is skipped, target and strafe alike, for a unit with state bit `0x40000`, with `+0xfcc` set, or for the controlled unit (`+0xd54` and `+0xd50` set) while its `+0xdf4` is 1, the state in which `FUN_1403a25c0` does not move it either `[code]`.

   **Standing: the held turn.** A unit whose model has both shuffles, 606 and 607 (`+0x12e0`, set by `FUN_140467f50`), keeps its body where it was in the world while its facing turns: each frame `+0x12c8 = wrap(+0x12c8 − the facing's change)`. `+0x12d8` counts the seconds it has been more than 60° (`1.0471976`) off, and is 0 below that. Any other unit, one with a cast (`FUN_1404695e0`: the cast its bar names, `+0x1600`, or its vehicle's), and the controlled unit while `world + 0x6360` is set, take target 0 and clear both timers: the body eases to the facing at the rate above `[code]` (`FUN_1405b5070`, decompiled lines `1092..1142`).

   **The turn back** (`FUN_14046cdc0`, decompiled lines `957..1006`, which runs each frame after `FUN_1405b5070`, `FUN_14045a590`). One is wanted (`+0x1310`) when the offset exceeds π/2 or `+0x12d8` exceeds 2 s, and until its time `+0x12d4` has run out. It is not when the offset is under `1e-5`, the animation state `+0x1344` is not an idle one (`0x27`, `0x28`; `9`, `0xa`, `0xe`, `0xf`, `0x11`, `0x13`), the unit has a cast, `+0x36e4` or `+0x1314` is set, or for the controlled unit while `world + 0x6360` is. When one begins:
   - on land (`+0x1088` 0) and not ready (`FUN_140482370`), sequence `606 + (offset >= 0)` plays on the model's channel 7, in `ModelBonePriority` class 14 (25 on every bone: over the stand's 10, under the actions), and `+0x12d4` is its length. A body to the left of its facing (positive) steps to the right;
   - otherwise nothing plays and `+0x12d4` is 0.15 s.

   While `+0x12d4` runs, the facing's changes are not held and `FUN_1405b5070` scales the offset by `(t − dt) / t`, reaching 0 as it ends. Channel 7 is cleared when no turn back is wanted. A sequence of the unit's own actions (channel 4, `FUN_14046c8e0`) starts the 0.15 s one too, on a unit off by more than `1e-5` with none running; while the unit aims at its target (`+0x1354`) only for a sequence whose M3 flags have bit 2 or a spell with flag `0x400000` `[code]`.

   **The upper body** (`FUN_14046f1c0`). The chest follows the facing by a pose laid over the sequences ([spell-animation.md](spell-animation.md) §4.3), for a model with both poses 2 and 3 (`+0x12e4`). `twist = +0x12c8 + +0x12f0`. On pose channel 1, `twist <= 0` plays the first pose of a pair and `twist > 0` the second, with weight `min(1, |twist| · 2/π)`. The pair is by the pose type of the vehicle's seat (`FUN_14047bba0`):

   | Seat pose type | First, second |
   |---|---|
   | on foot (7), negative, 4 | 2, 3 |
   | 0, 1, 2 | 0x70, 0x71 |
   | 3 | 0xa4, 0xa5 |
   | 5 | 0x102, 0x103 |
   | 6 | 0x10b, 0x10c |

   The channel is cleared at once when `|twist| <= 1e-5`, for a player moving with input (state 0x2), and for any unit in both states 0x80 and 0x2. A new pose appears at once (flags `0x11`) for `|twist| < π/2` and fades in (`0x10`) from there `[code]`.

   Pose 2 is `Default_LookLeft` and 3 `Default_LookRight` `[table]`. In the bodies read (human, Granok, Chua and Mechari) pose 2 turns the head 90° to the figure's own left and the shoulders 45°, 30° at the lowest spine bone, and pose 3 the same to the right; the pelvis and the legs have no track for them `[data]`. So a body left behind to the left of the facing looks right, and the head points exactly along the facing while the shoulders go half the way. Both are of type 2, which a sequence with M3 flag 4 keeps off: the plain stand 150 is without it and every ready stance (151 and the weapons' own) has it. **A ready unit therefore holds its whole figure, chest and all, until it is turned back** `[code][data]`.

   **The diagonal twist (`+0x12f0`).** On a model with poses 0xfa and 0xfb (`+0x12ec`), a unit that meets the strafe's conditions above but whose move is a diagonal (`|a|/2 < |f| < 2|a|`) gets ±π/4 back toward the facing: +π/4 (left) moving ahead to the right or back to the left, −π/4 on the other two. It is 0 otherwise. Pose channel 10 shows 0xfa `Default_StrafeLeft` for +π/4 and 0xfb `Default_StrafeRight` for −π/4, whole and at once, and fades out over 150 ms; they turn the whole upper body 45° to that side, and being of no type no sequence keeps them off `[code][data]`.

   **PROVISIONAL**: `+0x1314` is set with a stand state whose `Emotes.tbl` row has `ChangesStandState` and flag 1 (`FUN_140474400`: sitting) and is not modelled. `world + 0x6360` is set to 1 at `0x1405ca962`, after a spell's telegraphs are placed, and cleared by `FUN_1403bdac0` ([key-bindings.md](key-bindings.md) §6.6), with a spell in `+0x6364`; it is taken to mean that the player is aiming one, and is not modelled. Nor are `+0x1354`, the poses of a seat and `+0x36e4`. The body's rotation includes the offset, and the local move `+0x1160` that the gear search reads is taken in the body's frame, so a forward diagonal runs forward with the body turned 45° and a backward diagonal backpedals turned the other way.
2. **Stealthed (`*(int *)(unit + 0x54) > 1`):**
   - `gear < 2`: `5644` (`Default_Stealth_WalkBackwards`, if `unit + 0x12fc != 0`) else `5643`
   - `gear == 3`: `7796` (`Default_Stealth_Walk` -> fallback `5643 -> 153 -> 152`)
   - `gear == 4`: `5643` (`Default_Stealth_Run` -> fallback `153 -> 152`)
   - `gear == 5`: `7797` (`Default_Stealth_Sprint` -> fallback `5643 -> 153 -> 152`) `[code][table]`.
3. **Sheathed & Out of Combat (`FUN_140482370(unit) == 0`, i.e., `unit + 0x2ac == 0 && unit + 0x1354 == 0 && (unit + 0x142c & 0x14) == 0x14`):**
   - `gear < 2`: `154` (`Default_WalkBackwards`, if `unit + 0x12fc != 0`) else `153`
   - `gear == 3`: `7851` (`Default_Walk_Start` in `0x25`) / **`153` (`Default_Walk` in `0x24`, fallback `152`)**
   - `gear == 4`: `1589` (`Default_Run_Start` in `0x25`) / **`152` (`Default_Run` in `0x24`)**
   - `gear == 5`: `5614` (`Default_Sprint_Start` in `0x25`) / **`282` (`Default_Sprint` in `0x24`, fallback `152`)** `[code][table]`.
4. **Unsheathed or In Combat (`FUN_140482370(unit) == 1`):**
   - `gear < 2`: `7672` (`Default_WalkBackwards_Combat` -> fallback `154`) if `unit + 0x12fc != 0` else `7671`
   - `gear == 3`: **`7671` (`Default_Walk_Combat` -> fallback `153` `Default_Walk` -> `152` `Default_Run`)**
   - `gear == 4`: **`7669` (`Default_Run_Combat` -> fallback `152` `Default_Run`)**
   - `gear == 5`: **`7670` (`Default_Sprint_Combat` -> fallback `282` `Default_Sprint` -> `152` `Default_Run`)** `[code][table]`.

> **Sheath bits 4 and 0x10** are held clear by the actions on channels 4 and 5 and set again 2000 ms after the channel empties, so a player stays ready for 2 s after a cast: [spell-animation.md](spell-animation.md) §4.1 `[code]`. `unit + 0x1354` is set while the unit twists toward its target (`FUN_14046cdc0`, `0x14046da8f`) `[code]`.

> **Note on Creature Sheath Bits (`unit + 0x142c`) `[code][table]`:** `CUnit::CUnit` (`FUN_140454380` line `438`) writes `*(u64 *)(unit + 0x1428) = 0x3e`, setting `unit + 0x1428 = 0x3e` and **`unit + 0x142c = 0`**, unless `0x0262.entries_88` includes stat ID `15` (`0x0f`) with non-zero value (`*(u32 *)(unit + 0x1428) = *(u32 *)(unit + 0x142c) = 0x3f`) or weapon sheath updates (`FUN_140470650`). For unarmed monster models, both branches resolve identically because `7671 -> 153` (`Default_Walk`) and `7669 -> 152` (`Default_Run`) via `ModelSequence.FallBackID`. For **armed humanoid NPCs** (whose weapon item maps `7671`/`7669` via `ModelSequenceByWeapon.tbl` rows `141`/`143` to `1H_Walk_Combat` `7611` / `1H_Run_Combat` `7609` with weapons drawn), send `entries_88` stat ID `15 = 1` in `0x0262` when the NPC should patrol with weapons sheathed (`153` / `152` -> `1H_Walk` `685` / `1H_Run` `679`), and toggle `0x089A` (`in_combat = 1`) when entering combat `[code][table]`.

#### 5.2.1 In Stealth `[code][table]`

A unit is in stealth for its legs while `unit + 0x54 > 1`: from the moment 0x08F5 says so, through the second it fades, until 0x08F5 takes it back ([spell-effects.md](spell-effects.md) §9). Nothing else marks it: no state bit, mode or stand state goes with it. The sequences are asked for by the plain rules each frame, so a unit goes into its crouch and out of it by the ordinary blend of the new sequence (150 ms in the players' models).

| Animation state | In stealth | Which comes first |
|---|---|---|
| stand (`0x27`, `0x28`; `FUN_14046e720`, `0x14046ec2c..0x14046ec6a`) | `5642` `Default_Stealth_Stand` | a posture or an emote, then `151` in combat (`+0x2ac`), aiming (`+0x1354`) or, a player (kind 20) alone, with a sheath bit clear (`FUN_140482370`), then stealth |
| moves (`0x24..0x26`; `FUN_14046ecc0`) | `7796` walk, `5643` run, `7797` sprint, `5644` backwards | a strafe, then stealth, then the combat moves |
| landing to a stand | `0x19`: `7802` | ready (`0x1a`), then stealth |
| landing into a run, a sprint, a backpedal | `0x1c`: `7803`, `0x1f`: `7863`, `0x22`: `7804` | stealth, then ready |

- The start of a move (`0x25`) asks `FUN_14046ecc0` too, which has no start sequence in stealth: the loop begins at once. The 250 ms blend of the stop (`0x28`) is for `150` alone, so stealth has none, nor has a ready stand.
- Jumps, falls, strafes, dashes and rolls have no stealth sequence. A strafe needs a ready unit as ever, so a sideways run in stealth out of combat is the crouched run turned a quarter.
- `ModelSequence.FallBackID`: `5642 -> 150`, `5643 -> 153`, `5644 -> 154`, `7796` and `7797 -> 5643`, `7802 -> 5642`, `7803 -> 5643`, `7804 -> 5644`, `7863 -> 7803`. `ModelSequenceByMode` has the plain swim, hover and fly sequences for the first five; `ModelSequenceByWeapon` has no row for any `[table]`. The players' bodies have all but `7863`, except the Granok's and the Chua's, which have none and stay upright `[data]`.
- Going into stealth draws the weapon ([spell-animation.md](spell-animation.md) §4.2) with `6709` `Default_Unsheath` on channel 6, whose class holds the whole body over the stand (15 over 10). A unit that stood sheathed is therefore upright until that has played, 1.5 s for a human with claws and 0.8 s for an Aurin, and crouches then `[code][data]`. The real client's Aurin does so 0.8 s after the cast `[capture]`.
- **Speed.** A player's run is `GameFormula` 747 `datafloat0` = 0.9 of its own, 7.2 m/s, for the controller and the gears alike (§4.1); the walk is the race's as before. With `prop[100]` at 1.5 that is 10.8 m/s, over the sprint's cut-off of 9.9.

**In Openstar**: `openstar_rules::locomotion::stance_sequence` and `stealth_factor`, for the player (`play.rs`) and the other units (`entities.rs`). Both take the gear, the sequence and the one-shots by the same rules (`gear`, `one_shot`).

### 5.3 Stride-Synchronized Playback Speed Scaling (`.m3` `piVar11[7]`) `[code]`

In `FUN_14030dbb0` (`0x14030dc68`), each `.m3` animation sequence record (`0x70` bytes, returned as `piVar11` by `model->vtable + 0x1a8`) copies `*(float *)(m3_seq + 0x14)` — the clip's authored ground speed in $\text{m/s}$ — into `piVar11[7]` (`+0x1c`). In `FUN_14046cdc0` (`line 13727`), whenever a clip of the legs that is no stand, dash or roll has `(float)piVar11[7] != 0.0f`, the client sets animation playback flag `0x04`, and `0x08` with it unless the clip before has just ended `[code]`.

**The rate.** `FUN_14046cdc0` hands the model each frame the speed its unit goes ahead of its body (`0x14046d082` to `0x14046d0bf`, model vtable `+0x60`, model `+0xc4`): the forward part of the local move, unit `+0x1168`, negative backwards, or while it strafes (`+0x138c`) the length of the move over the ground. The local move is in the unit's own frame, so a unit twice as large has half of it. Each frame a clip with flag `0x04`, one that is fading out as well, plays on at (`FUN_1402f1780`, `0x1402f179f`) `[code]`

    rate = clamp(speed / authored speed, -2, 2)

It goes on from where it is, so its events, the steps among them, come sooner or later with it. A clip at a rate of 0 stands still, and one that plays once counts as ended then (`0x1402f1884`). The rate does not go by the velocity: a unit that is held up by a wall runs on the spot.

**The phase.** With flag `0x08` a clip starts as far into its cycle as the newest one playing with flag `0x04` is into its own (`FUN_1402f80c0`, `FUN_1402f19b0`), so the feet go on where they are from a walk to a run to a sprint. With none playing it starts at its beginning `[code]`.

**In the players' bodies** `[data]` the run 152 and the sprint 282 are both made for 8 m/s and have the same length (0.67 s for a male Aurin, 0.8 for a male human, 0.93 for a male Granok) with a step on each foot; the walk 153 is for 3, the backpedal 154 for -4, the strafes for 8, the stealth run 5643 for 6.4 and sprint 7797 for 9.6. So it is the rate, not the sequence, that makes the steps of a sprint faster: at 12 m/s 1.5 times, for a male Aurin every 0.22 s. The real client's come every 0.23 s at about 11.8 m/s `[capture]`.

**In Openstar**: `m3::stride_rate`, `locomotion::going`, `Animator::keep_step`. Measured 2026-12-26, a male Aurin's steps: every 0.22 s at 11.9 m/s, 0.20 at 13.3 on a road, 0.33 at 7.9, 0.47 backing at 3.9. **PROVISIONAL**: the gear of a scaled unit is taken from its move as it is, where the client has the move in the unit's frame there too (§4.2).

---

## 6. Minimal Server Command Recipes (`0x0262` & `0x0638`) `[code][table]`

### 6.1 Spawn Setup in `0x0262.entries_98` (Mobile Creature / NPC) `[code]`

Include these **5 `EntityCommand` entries** in `0x0262.entries_98` (`count_94 = 5`; `6` if `mode != 0`) when spawning any creature or NPC that may later walk or run `[code]`:

| Order | `type` | Command | Body Fields | Purpose |
|---|---|---|---|---|
| 0 | `2` | `SetPosition` | `x, y, z`, `blend = 0` | Places unit at initial world coordinates (`unit + 0xf70`) `[code]`. |
| 1 | `14` | `SetRotation` | **`x = yaw, y = 0 (pitch), z = 0 (roll)`**, `blend = 0` | Sets initial facing (`FUN_1401b3170` & `FUN_1405b5070` `0x1405b5c53`/`0x1405b5d08`: **`x` is yaw**, `y` is X-axis pitch, `z` is Z-axis roll; non-zero `y` tilts `unit + 0x133c == 0` props like `Simple 10`!) `[code]`. |
| 2 | `10` | `SetVelocityDefaults` | `flag = 0` | Binds `unit + 0xff0` to smoothed position-track velocity `unit + 0xf90` (`FUN_140782420`) `[code]`. |
| 3 | `13` | `SetMoveDefaults` | `flag = 0` | Binds `unit + 0x1030` (`move`) to instantaneous position-track velocity `unit + 0xfa0` (`FUN_140782450`) `[code]`. |
| 4 | `26` | `SetStateDefault` | `flag = 0` *(or `1` for turn-shuffle)* | Synthesizes `0x40101` (`Stationary | Grounded | SuppressTurnLean`) while stopped and **`0x40102` (`Moving | Grounded | SuppressTurnLean`)** automatically whenever `\|\|move\|\| > 10^{-5}\,\text{m/s}` (`FUN_1407831b0`) `[code]`. |
| *(opt)* | `27` | `SetMode` | `value = 1` (`Swim`), `2` (`Hover`), or `3` (`Fly`) | Omit for `Land` (`0`, constructor default); include for swimming, hovering, or flying spawns `[code]`. |

### 6.2 Making a Creature Walk at `3.0 m/s` and Run at `8.0 m/s` via `0x0638` `[code][table]`

Assuming the creature has the `*Defaults` tracks (`10, 13, 26`) active from `0x0262` (if not — or if `reset_commands = 1` is set — include `10, 13, 26` in the same `0x0638` packet), send [0x0638 UnitCommands](../protocol/0x0638-UnitCommands.md) with `reset_commands = 0`, `server_controlled = 0`, and **just 2 commands** (`command_count = 2`; `3` if prefixing `SetTime` `type 0`) `[code][table]`:

1. **`SetPositionPath` (`type 4`, `CommandPositionPath`):**
   - `count = N` (`>= 2`), `points = [current_pos, ..., target_pos]`
   - **`speed_half` (`u16` IEEE-754 binary16 speed in $\text{m/s}$):**
     - **Walk (`3.0 m/s`):** `speed_half = 0x4200` (`3.0f`). Because $0.30 < 3.0 \le 6.50\,\text{m/s}$ (on standard `(3.0, 10.0)` creatures; $0.30 < 3.0 \le 5.50$ on `(3.0, 8.0)`), `SetMoveDefaults` writes `||move|| = 3.0`, `SetStateDefault` sets bit `0x02`, `FUN_1405b5070` selects **`gear = 3`**, and `FUN_14046cdc0` plays **`Default_Walk` (`153` / `7671`)** `[code][table]`.
     - **Run (`8.0 m/s`):** `speed_half = 0x4800` (`8.0f`; or `0x4900` = `10.0f` for full table `runLand`). Because $6.50 < 8.0 \le 13.75\,\text{m/s}$ (and $5.50 < 8.0 \le 11.00$ on `(3.0, 8.0)`), `FUN_1405b5070` selects **`gear = 4`**, and `FUN_14046cdc0` plays **`Default_Run` (`152` / `7669`)** `[code][table]`.
   - `interp_mode = 0` (linear segments; `1` for Catmull-Rom smooth curve), `path_mode = 0` (one-shot clamp at final waypoint), `elapsed_offset_ms = 0`, `blend = 0`.
2. **Facing Command (pick one):**
   - **Patrol / Waypoint Walk (`SetRotationDefaults`, `type 21`, `flag = 0`):** automatically faces along each path segment's tangent (`unit + 0xfc0`) `[code]`.
   - **Combat Chase (`SetRotationUnit`, `type 18`, `target_unit_id = victim_id`, `blend = 0`):** dynamically tracks the chased target's position every frame while running along the path `[code]`.

- **Zero-Packet Automatic Stop at Destination `[code]`:** The instant the client clock reaches the final waypoint's derived timestamp (`times[count - 1]`), `FUN_140783e10` outputs `dt_ms = 0`, `FUN_1407813d0` zeroes `unit + 0xfa0`, `SetMoveDefaults` (`13`) zeroes `unit + 0x1030`, `SetStateDefault` (`26`) clears bit `0x02` (and sets `0x01` once `unit + 0xf90` decays), `FUN_1405b5070` resets `gear = 2`, and `FUN_14046cdc0` transitions `0x24 -> 0x28 -> 0x27` (`Default_Stand` / `Default_Ready`) **without any stop packet**. To abort a path **early** (e.g., root/stun or aggro stop mid-segment), send `0x0638` (`reset_commands = 0`) with `SetPosition(current_pos, blend = 0)` + `SetRotation(current_rot, blend = 0)` `[code]`.

### 6.3 Other Movement Modes (`Splines`, `Relayed Players`, `Intentional Passive Slide`) `[code]`

- **Spline Patrol (`Spline2.tbl` or Dynamic `0x081A`/`0x081B`):**
  With `SetVelocityDefaults(10)` + `SetMoveDefaults(13)` + `SetStateDefault(26)` active, send `SetPositionSpline` (`type 5`, `speed = 3.0f` for Walk or `8.0f`/`10.0f` for Run, or `-1.0f` authored node timing) + `SetRotationSpline` (`type 16`, matching `spline2_id` and `speed_half`; or `SetRotationDefaults` `21` to derive facing from the position spline's `param_6` tangent) `[code]`.
- **Relaying Remote Players (`0x0637` -> `0x0638` & AOI Entry `0x0262`):**
  Remote players do **not** use `*Defaults`; their client streams explicit `SetTime(0)` + `SetPosition(2, blend=1)` + `SetVelocity(8)` + `SetMove(11)` + `SetRotation(14)` + `SetState(24)` + `SetMode(27)` batches in C2S `0x0637`. Relay those commands in `0x0638` (`reset_commands = 0`) to observers, and cache each player's latest `{pos, vel, move, rot, state, mode}` so newly arriving AOI observers receive `SetPosition(2, blend=0)`, `SetVelocity(8)`, `SetMove(11)`, `SetRotation(14)`, `SetState(24)` (e.g. `0x101` idle on land, `0x102` moving on land), and `SetMode(27)` in `0x0262.entries_98` `[code]`.
- **Intentional Passive Slide (Conveyor / Knockback Push Without Leg Cycle):**
  To translate a unit without playing walk/run leg animations, either omit `SetMoveDefaults` (`unit + 0x1030 = {0,0,0}`) or set explicit `SetState` with bit `0x02` clear (e.g. `0x100` Grounded) while running `SetPositionPath` (`type 4`) `[code]`.

---

## 7. Proven vs. Server-Only (`[unproven]`) Summary

| Topic | Client-Proven (`[code]` / `[table]`) | Server-Only (`[unproven]`) |
|---|---|---|
| **`unit + 0x1070` (`state`) writers** | Zeroed in `FUN_140454380`; written solely by Channel `6` (`SetState` `24`, `SetStateKeys` `25`, `SetStateDefault` `26` `FUN_1407831b0` double-pass); untouched by `Creature2*` tables or `0x0262.unit_flags_80 & 0x02` (`unit + 0xd5c` reset) `[code]`. | Whether retail servers seeded `SetStateDefault(0)` vs `SetStateDefault(1)` on specific patrolling NPC archetypes `[unproven]`. |
| **`SetState` (`0x00001..0x40000`) & `SetMode` (`0..3`)** | All 19 `unit + 0x1070` flag bits, all 4 `unit + 0x1088` modes, `CommandFlag` meaning on types `10, 13, 21, 26, 29`, `CDI` hover/fly vertical offsets, and `Spell4Conditions` (`0x004, 0x008, 0x100, 0x200`) `[code][table]`. | Server-side water/terrain navmesh transition hysteresis when switching NPCs between `mode 0` (`Land`) and `mode 1` (`Swim`) `[unproven]`. |
| **Gear speeds & Walk/Run/Sprint cutoffs** | Exact `FUN_1405b4780` vs `FUN_1405b45e0` (`prop 100` `+0x8e4`, `prop 191` `+0xbbc`, `GF 747`, `GF 1279`), weights `0x140b6d840`, standard creature `(3.0, 10.0)` cutoffs (`0.30 / 6.50 / 13.75 m/s`), player `(3.0, 8.0)` cutoffs (`0.30 / 5.50 / 11.00 m/s`), and `(0.0, 0.0)` `CDI` edge case `[code][table]`. | Exact server AI chase speeds per creature family where server speed differs from `Creature2DisplayInfo.runLand` (handled smoothly on client via `.m3` `piVar11[7]` stride scaling) `[unproven]`. |
| **Locomotion sequences & sheath state** | `FUN_14046cdc0` (`0x1b..0x20` jump-land vs `0x24..0x28` locomotion, `GF 270 = 250 ms`, `-1.0f` backpedal fallback at `unit + 0x12fc == 0`), `FUN_14046ecc0`, `FUN_140482370` (`0x0262` stat `15` `0x3f` sheath), and `FUN_1401db470` 4-stage remapping `[code][table]`. | Per-spawn retail server table for armed humanoid NPC `entries_88` stat `15` (`0` drawn vs `1` sheathed) `[unproven]`. |
