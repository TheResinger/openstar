---
title: Spell Animations (VisualEffect types 0, 5 and 6: sequences and models on units and in the world)
status: derived
date: 2026-12-24
client_functions:
  - FUN_140540c10
  - FUN_140541130
  - FUN_140542e20
  - FUN_140543630
  - FUN_14053e5a0
  - FUN_14071a400
  - FUN_14071a6e0
  - FUN_14071aa90
  - FUN_14071ab20
  - FUN_14071acb0
  - FUN_1401db470
  - FUN_1401e0b40
  - FUN_14046c8e0
  - FUN_140472190
  - FUN_140470b80
  - FUN_140471230
  - FUN_140482370
  - FUN_14046e720
  - FUN_14046cdc0
  - FUN_1402eb270
  - FUN_1402f02e0
  - FUN_1402f0c90
  - FUN_1402f7320
  - FUN_1402f8960
  - FUN_1402f8f70
  - FUN_1402f6c40
  - FUN_1402f6fd0
  - FUN_14030dbb0
  - FUN_14054e950
  - FUN_14054e9f0
  - FUN_140578460
  - FUN_140576bf0
  - FUN_14071c0b0
  - FUN_140719ef0
  - FUN_1405620a0
  - FUN_14054eb60
  - FUN_14055e180
  - FUN_14071cc50
  - FUN_14071cd50
  - FUN_14071cfe0
  - FUN_14071c4e0
  - FUN_14071c730
  - FUN_14071c2e0
  - FUN_1401afc20
  - FUN_14047a940
  - FUN_1402f80c0
  - FUN_1402f1780
  - FUN_1402f1f50
  - FUN_140305fc0
  - FUN_140306300
  - FUN_140310730
  - FUN_140327420
  - FUN_140300fd0
  - FUN_140307280
  - FUN_1401b1ee0
  - FUN_1403068b0
  - FUN_140306730
  - FUN_1403069d0
  - FUN_140310f70
  - FUN_1403283c0
  - FUN_140328ba4
  - FUN_140300dd0
  - FUN_140305b60
  - FUN_1402f22e0
  - FUN_1402fb4e0
  - FUN_1402fb7e0
  - FUN_14031bca0
  - FUN_1401e6bf0
  - FUN_1402f6c40
  - FUN_140578770
  - FUN_1405787d0
  - FUN_14045d440
  - FUN_140576e50
  - FUN_14071e3a0
  - FUN_14071e3f0
  - FUN_14071f2b0
  - FUN_14071f450
  - FUN_14071f500
  - FUN_1405767d0
  - FUN_140467ed0
  - FUN_14045c500
  - FUN_140454380
  - FUN_140458140
  - FUN_1403d9a60
  - FUN_14047dcf0
  - FUN_140470650
  - FUN_140471ef0
  - FUN_140471e50
  - FUN_140471ea0
  - FUN_1404718e0
  - FUN_140474660
  - FUN_14045bf30
  - FUN_1401e09e0
  - FUN_1401e23c0
  - FUN_1401e6820
  - FUN_1401e7a30
  - FUN_1401e7c40
  - FUN_140300fd0
  - FUN_140305c20
  - FUN_140566350
  - FUN_14025c730
---

# Spell animations

The same rows play the effects' sounds, of every `visualType`: `spec/rules/audio.md` §8.3.

How a cast makes units play model sequences. The tables' lookup tree is in
[spell-visuals-and-beams.md](spell-visuals-and-beams.md) §2.1; this covers `VisualEffect.visualType` 0, a sequence
played on the unit itself, 2, one of the camera's own model (§6.5), 5, an effect model held at one of the unit's attachment points (§5), and 6, one put in the
world (§6).

## 1. The tables

`Spell4.spell4VisualGroupId` → `Spell4VisualGroup` (`visualEffectIdPrimaryCaster`, `spell4VisualIdVisual00..35`) →
`Spell4Visual` → `VisualEffect` → `ModelSequence` (an M3 animation's `sequence_id`, with the `FallBackID` chain).

| column | use |
|---|---|
| `Spell4Visual.targetTypeFlags` | 1 the caster, 2 the cast's target, 4 each target hit, 8 the cast's position, 0x10 the telegraph `telegraphDamageIdAttach` names (§6.1) |
| `Spell4Visual.stageType` | 1 the cast starts, 2 it goes off, 3 / 6 it finishes / is cancelled |
| `Spell4Visual.stageFlags` | 1 only on critical hits, 2 not on critical hits (`0x14056318f`, `0x140563258`: the first keeps a row out of the list of its stage, the second out of the critical one; Telekinetic Strike has `Default_Wound_Critical` in a row with 1 and `Default_Wound_D2U` in one with 2 `[data]`, and shows the model of its row with 2 on ordinary hits `[capture]`), 0x10 it waits for the cast's missile to reach the unit it plays on (`FUN_140540c10`'s and `FUN_140541130`'s `FUN_140543630`; how long: `spell-effects.md` §3.2), 0x200 on the cast's target even when it was not hit, 0x4000 only for the local player's casts |
| `Spell4Visual.phaseFlags` | the phases of a `castMethod` 8 spell it belongs to; other spells are in phase 0 |
| `Spell4Visual.modelEventIdDelay` | waits for this `ModelEvent` (2 `Hit`) in the caster's sequence |
| `VisualEffect.modelSequenceIdTarget00..02` | the birth, the loop, the death |
| `VisualEffect.duration` | ms, -1 until the cast ends it |
| `VisualEffect.flags` | 4 until the cast ends it, 0x80 the birth fits in the cast's duration, 0x400 / 0x800 forces / forbids channel 4, 0x1000 no weapon remap |

## 2. When they play

- **Start** (0x07FF, 0x07FD; `FUN_140540c10`): the primary effect on the caster, then the stage 1 rows on the caster
  and on the cast's target. For a self spell the target is the caster.
- **Go** (0x07F4; `FUN_14053e5a0`, `FUN_140541130`): the execution counter (`cast + 0x190`) goes up first. Unless the
  spell has a channel record or is `castMethod` 3 or 8, the effects the cast kept going are asked to stop. A spell of
  more than one pulse (`cast + 0x1a0`) plays nothing once the counter reaches its pulses (unless descriptor
  `+0x10c & 0x20`, not modelled). Then the stage 2 rows play: the caster's and the cast target's are the critical
  ones when that target's entry is critical (`0x14053edad`), each hit target's by its own `hit_kind` (1 critical;
  only entries with `flags & 4`). With no critical rows at all the ordinary ones play.
- **End** (0x07F9, 0x07FA, 0x07FE): the effects kept going stop. The stage 3 and 6 rows belong here; Openstar does not play them.

The delay is `startDelay + preDelayTimeMs`, plus the time of `modelEventIdDelay` in the caster's sequence (the last
non-zero one of the primary effect, `cast + 0x58`). A row or effect whose `prerequisiteId` fails does not play:
`VisualEffect.prerequisiteId` is asked of the unit it plays on, `Spell4Visual.prerequisiteId` of the unit it works from (the
caster, for a row on a target), or of the first for a spell on oneself (`0x1405436c2`, `0x140543785`). `[code]` The level-up is
such a cast: the server casts `Spell4` 77398 (and 410, the full restore) on the player as the level changes and again for our
0x07A5, and all its effects ask for the local player (type 63) or a rider (type 84) `[data][capture]`. Nothing in the way of
a visual (`FUN_140543630`, `FUN_140578460`) looks for one of the first cast, so the bursts and the sequence play
for both; the text shows once ([full-screen-effects.md](full-screen-effects.md) §2), the announcer speaks once and the music
does not start over ([audio.md](audio.md) §3.1, §8.3). `[capture]` 2.2 s after the second
cast for level 3, 7.9 s after the first, the falling sparks of a burst are on screen.

**A creature's own.** A cast with `use_target_cast_info` (0x07FF, and every cast of 0x0097, `FUN_14039c430`) takes from the
creature it is made at, when that lists the spell in `spell4IdActivate00..03`: its duration (`activateSpellCastTime`), its
visual group (`spell4VisualGroupIdActivateSpell`) in place of the spell's, each where not 0, and from any such creature the
cast bar's text (`localizedTextIdActivateSpellText`). It has a cast bar whenever it takes time (`FUN_14053d1f0` from
`0x14053d2d4`, `FUN_14054e340`, `FUN_14053dd00`). `[code]` The kneeling, the sounds and the bar of a circuit switch (spell 1817,
which has neither visuals nor a cast time) are the creature's. `[data]`

## 3. Playing one effect

- **Sequences** (`FUN_14071acb0`): 1472 and 1473 become the wound for the attacker's side. With `s` the attacker's
  direction along the unit's right and `f` along its facing, the index is 3 for `s > 0.5`, 2 for `s < -0.5`, else
  1 behind and 0 in front, into `[1472, 1473, 1474, 1475]` (`0x140c593e0`) or `[1473, 1472, 1475, 1474]`
  (`0x140c593d0`). Then `FUN_1401db470` swaps in the weapon's sequence: `ModelSequenceByWeapon.tbl`, the column of
  the weapon class (`FUN_1401e0b40`), 0 keeping the id. Before it come `ModelSequenceByMode.tbl` and the seat posture;
  Openstar asks the first for swimming alone, the second for vehicles alone. An effect with a sequence the model cannot play is dropped.
- **Phases** (`FUN_14071a6e0`): the birth once, the loop while the effect lasts, the death once. An effect with a
  duration of 0 has no loop. One with a duration too short for its birth and death plays both faster, by
  `(birth + death) / duration`. A stop during the birth lets the birth finish (`FUN_14071aa90`).
- **Channels.** 4 for a unit's own spells, 5 for what others' do to it. A play is refused while a stronger one holds
  the channel, except on channel 4 of a unit the client does not control; a looping one waits its turn. When a play
  ends, the one under it resumes (`FUN_14071ab20`), else the channel fades out over 150 ms.
- **Priority** (`FUN_140542e20`): `onCaster + (T[stage] + p * 3) * 2`, `T = [1,1,1,0,2,2,0,0,1,3]`, with `p`
  `Spell4Base.modelSequencePriorityCaster` on the caster and `modelSequencePriorityTarget` on others.
- **Variants** (`FUN_1402f6c40`): among a model's records of one sequence id, `sum * seed >> 16` picks by weight
  (the M3 record's `u16@8`), with one seed for the whole cast. Records for other hours of the day are left out first
  ([model-lights.md](model-lights.md) §2.1); of the spell effects' models only
  `Buff_Hit_YLW.m3` names some, for its one stand, which plays at any hour then `[data]`.

### 3.1 An effect played without a cast

`FUN_1405787d0` (through `FUN_140578770`) starts one `VisualEffect` row on a unit by itself. A crowd-control state's
effects start this way (`FUN_14045d440`, [0x087F](../protocol/0x087F-UnitCCStateSet.md)). Nothing plays when the row's
`prerequisiteId` fails. By `visualType`, against §3 and §5: `[code]`

- **0**: the same record, with the row's own `modelSequencePriority` (row `+0x24`) as its priority instead of
  `FUN_140542e20`'s. The channel is 4 when the unit is moved by the server (unit `+0xd58`, set as a unit is made,
  `FUN_1404586e0`, and by 0x0638's `server_controlled`, `FUN_14057a830`) and the row has no flag 0x800, or with flag
  0x400; else 5. So a creature's stun is on its own channel, the player's own on 5. Flag 0x1000 is as in §1.
- **5**: the record of §5 with the row's own scale and rotation, no offset, no other unit and no attach mode.
- **6** plays only with a place given; a crowd-control state gives none **PROVISIONAL** (the decompiled call has lost
  its arguments), so its rows of type 6 play nothing.
- **2** moves the player's camera ([camera.md](camera.md) §8).
- The other types were not followed. Openstar plays their sounds only.

The server starts and ends such effects by an id of their own with [0x0261](../protocol/0x0261-UnitVisualEffects.md) and its like: a unit's
lasting ones, which wait for the unit's model and for its `prerequisiteId` (`FUN_140575dd0`).

Openstar takes the unit it controls for the one with `+0xd58` 0 (**PROVISIONAL**: that flag is not kept, so the player's
figure while the server moves it stays on channel 5). A state that starts on a unit not drawn yet gets its models once it
is, but not its sequence, as in the client ([0x0880](../protocol/0x0880-UnitCCStateRemove.md)).

## 4. Which bones it moves

Each sequence playing has a class, a `ModelBonePriority.BoneSetID`:

- an action's comes from its M3 record's region (`u16@6`, `FUN_14046c8e0`): `[9,3,17,19,21,22,24,26]` when the model
  has the very sequence asked for, `[13,12,18,20,21,23,25,27]` for a fallback. Region 0 is the whole body, 1 the upper
  body, in every sequence of the human male body;
- the legs' (channel 0) is 1 standing and 2 moving or in the air (`FUN_14046cdc0`). It goes by what the legs do, not by the
  sequence a weapon has for it (`ModelSequenceByWeapon`: 1313 for a Medic's 7673): a landing into a run is 2, one to a
  stand 1. So under an upper body cast (20 on the legs) the first shows on the legs, and the second only once the cast's
  sequence is over: a Medic who casts Urgency (1291, 1200 ms) in a jump and stands sees the end of the landing
  (1312, 1366 ms). **PROVISIONAL**: that the weapon's sequence does not
  count, and the class of the landing to a stand; neither compared with the real client.

`Priority` for (class, `BoneID`) holds for that `ModelBone` and everything under it until another listed bone;
`BoneID` 0 is the rest (`FUN_14030dbb0`, `FUN_1402eb270`). So an upper body cast (class 3: 20, 40 from the spine up)
leaves the legs to a run (30) and takes the whole figure from a stand (10).

How the sequences share one bone `[code]` (`FUN_1402f02e0`, read from its disassembly):

1. **On a channel** each sequence has a share, its fade weight times what the newer ones leave (`+0x48`,
   `FUN_1402f1f50`; a channel being cleared leaves its shares short of 1). The four of the highest (class priority on
   the bone, the play's own priority `+0x18`, share), compared in that order, count. From the strongest down each one
   *takes* `share / left`, `left` being 1 less the shares before it, until less than 1e-5 is left. So what a sequence takes
   is measured against what the stronger ones **of its own channel** leave, and the last of a full channel takes all.
2. **On the bone** the sequences of all channels go in one list by the same order, again the first four. Each run of
   equal (class priority, play priority), whatever the channels, covers as much as the one in it that takes the most:
   its shares are scaled to `most · left / sum`, and `left` is multiplied by `1 − most`.
3. What each takes is worked out again from those shares as in 1, and the last one takes 1, so the bone is always whole.
4. **The blend** starts at the weakest's local transform and slerps each stronger one's rotation in by what it takes
   (`FUN_140307280`, slerp `FUN_1401b1ee0`). A bone with no sequence on it is evaluated at track time 0.

A sequence takes part on every bone, also where its class has priority 0 (the hands' poses, §4.2, off the fingers); it
shows there only if nothing above it holds the bone whole. Step 1 is what keeps it from showing while the legs change class: a
run 50% in over a stand takes 0.5 (30), and the stand (10) all the rest, not half of it.

The function goes on with up to four more channels (`model + 0x388`, `+0x390`), each for the bones with its bit from 8 to
0x40 in the bone's `+4` and each with a weight track of its own, laid over the list. What plays on them was not named, and
Openstar does not have them `[unproven]`.

### 4.1 The ready stance after an action

An action keeps its unit ready to fight for 2 s after it ends. `[code]` unless marked.

- The unit has a mask of reasons to keep its weapon sheathed: the wanted one at `+0x142c`, the applied one at
  `+0x1428` (0x3f: sheathed). Channel 4 owns bit 4 and channel 5 bit 0x10; combat owns bit 2 (`FUN_14045c500`).
- **Playing a sequence** on channel 4 or 5 (`FUN_14046c8e0`) calls `FUN_140470b80` (bit 4) or `FUN_140471230` (bit
  0x10) with `draw = ~flag & 1` and `now = flag & 8`, `flag` being `ModelSequence.flag` of the sequence found
  (`row + 0x14`, copied to the runtime record's `+8` by `FUN_14030dbb0`). Drawing stops the channel's timer and
  clears the bit. Not drawing sets it (with bit 1) when `now`, else starts the timer.
- **When the channel empties** (`FUN_140472190`, the model's sequence-end callback, and `FUN_14046c8e0` with sequence
  0) its timer starts: 2000 ms (`0x7d0`), unit `+0x1398` for channel 4 and `+0x13e0` for channel 5. Its callback
  (`0x140470d80`, `0x140471430`) sets the bit.
- **The legs** read the wanted mask: `FUN_140482370` is true in combat (`+0x2ac`), while the unit twists toward its
  target (`+0x1354`, recomputed by each `FUN_14046cdc0`), or with bit 4 or 0x10 clear. A player (kind 20) then stands
  in 151 `Default_Ready` instead of 150; other units stand in it only in combat or twisting (`FUN_14046e720`). Moving,
  every unit takes the combat sequences (`locomotion.md` §5.2). Both go through `ModelSequenceByWeapon`; 151 has no
  `FallBackID`.
- `[table]` Of the 7287 sequences 590 have a flag: 1 on the plain movement and many `Default_` actions (190), 9 on 118,
  17 on 246. The Esper casts (1355, 1370, 1375) and 151 have none, so they draw.
- The weapon models and the hands follow the applied mask: §4.2.

**PROVISIONAL** in Openstar: the hold counts only for players, moving as well, and `+0x1354` is not modelled.

### 4.2 Drawing and sheathing the weapon

`[code]` unless marked. The mask of §4.1 has six bits, each a reason to keep the weapon sheathed. The weapon is
sheathed only while all six are set (`0x3f`).

| Bit | Owner |
|-----|-------|
| 1 | the server's sheathed state, stat 15: in 0x0262 (`FUN_140458140` case `0xf`: 0 clears it in the applied mask and copies that to the wanted one, any other value makes both `0x3f`), and in 0x0938 `FUN_140470650(unit, value, 0)` (`FUN_1403d9a60` case `0xf`): `(unit, sheathe, now)`, where `sheathe` sets all six, else clears bit 1 |
| 2 | combat (`FUN_14045c500`: cleared when it begins, set when it ends) |
| 4, 0x10 | the sequence channels 4 and 5 (§4.1) |
| 8 | the unit's emote (0x0262's stat 13): `FUN_14045bf30` sets it when the id returns to 0, and `FUN_140474660(unit, id)` clears it for an `Emotes.tbl` row whose sequence is not flagged sheathed (which rows: its fields at `+0x38`, `+0x3c` and `+0x54` were not named, `[unproven]`) |
| 0x20 | stealth (`unit + 0x54`, 0x08F5: `FUN_14047dcf0`, `FUN_140459330`): cleared going into it, set leaving it. So a unit in stealth has its weapon drawn |

A unit starts with the applied mask `0x3e` and the wanted one 0 (`FUN_140454380` writes the 64-bit `0x3e` at `+0x1428`),
until stat 15 sets them. So a unit registered with stat 15 at 0 has `0x3e` wanted, one registered without it has
nothing wanted: both are drawn, and a player of the second kind stands ready (§4.1) until each channel has played.

- **The applied mask** is the wanted one, except for weapon class 0, 8 and 9, which are always `0x3f`
  (`(class & ~9) == 0 && class != 1`). The class is `FUN_140467ed0`: the costume's vtable `+0xd8`
  (`FUN_1401e0b40`, by the weapon's `Item2Type`: 1 one-handed, 2 two-handed, 3 two-handed L, 4 two-handed gun, 5 pistols,
  6 claws, 7 resonators, 9 psyblade, 10 heavy gun), else 8 when `unit + 0xe0`'s `+0x18` is 1. So a Psyblade is never drawn:
  an Esper keeps it on the back in combat.
- **To `0x3f`.** At once: both timers stop, the costume's vtable `+0xa8` is called with `(3, 3)`, and a figure's
  hands are cleared (`FUN_140471ef0(unit, 1, 1)` and `(unit, 1, 0)`). Or, when the caller does not ask for `now`,
  the unit stands (`+0x1b8` and `+0x1bc` are 0) and its model has 6708 `Default_Sheath` by weapon
  (`FUN_140470540(unit, 0x1a34)`): the sequence plays and each model moves at one of its model events: timer `+0x1430`
  (the left model, callback `0x140471db0`) at the earlier of events `0x39` `Sheath_Shield` and `0x37` `Sheath_Lf`, timer
  `+0x1478` (the right one, callback `0x140471e00`) at event `0x38` `Sheath_Rt`. Without `0x38` that is half the
  sequence's length, and without either of the left's the left goes with the right; neither is later than the
  sequence's end.
- **From `0x3f`.** Two timers of 150 ms: `+0x1430` runs `FUN_140471e50` (the costume's `+0xa8` with `(0, 1)`, then
  `FUN_140471ef0(unit, 0, 1)`) and `+0x1478` runs `FUN_140471ea0` (`(0, 2)`, then `FUN_140471ef0(unit, 0, 0)`).
  Or, under the conditions of the sheathing sequence, 6709 `Default_Unsheath` by weapon plays, or 6710
  `Default_Unsheath_Combat` in combat (`FUN_1404705d0(unit, in combat + 0x1a35)`), and both timers take the sequence
  record's `+0x18` instead, at most its length: taken as its blend time, which the human male's 6709 sequences have at
  33 ms (the sheathing ones at 150) `[data]`. **Entering combat** never plays one: `FUN_14045c500` goes straight to the
  150 ms (`0x14045ce2b`). Leaving it plays 6708.
- **The sequences** play on channel 6 with bone set `0x21` (`ModelBonePriority`: 15 at rest, 35 on bones 62, 12 and 38
  `[table]`), flag 2 (over again if it plays already), speed 1 and a random seed. The other callers are
  `FUN_140470650`, `FUN_1404718e0`, `FUN_140474660`, `FUN_14045bf30` and `FUN_14047dcf0`; the actions' `now` is
  `ModelSequence.flag & 8` (§4.1), so an ordinary cast draws with the sequence.
- **A new costume** (`FUN_1404718e0(unit, 0, 0, 1, 1)`) is brought to the mask at once.

**The costume** (`unit + 0xcc0`):

- `+0xc44` holds two bits, set by vtable `+0xa8` (`FUN_1401e09e0(costume, value, mask)`): 1 the left model is
  sheathed, 2 the right one. They stay 0 on a costume whose display names no race (`+0xb34` 0), so a creature model's
  weapon is always at the drawn points. A changed bit re-attaches that model (`FUN_1401e7c40` left, `FUN_1401e7a30` right).
  `+0xc48` says a tool is in the hand (vtable `+0xb0`), `+0xc4c` hides a sheathed weapon (`FUN_1401e0ad0`).
- The weapon slot (`0x14`) attaches its right model at `+0xc58` when bit 2 is clear and no tool is held, else at
  `+0xc50` when `+0xc4c` is 0, else at 0; its left model at `+0xc5c` when bit 1 is clear and no tool is held, else at
  `+0xc54` when `+0xc4c` is 0, else at 0 (`FUN_1401e6820`).
- `FUN_1401e23c0` fills the four points from the weapon's `Item2Type` (jump tables `0x1401e26cc`, `0x1401e278c`):

  | `Item2Type` | Sheathed right (`+0xc50`) | Sheathed left (`+0xc54`) |
  |-------------|--------------------------:|-------------------------:|
  | `0x2e` Psyblade | 4 | 4 |
  | `0x2c`, `0x2f`, `0x33`, `0x34`, `0x3a`, `0x3b` | 36 | 36 |
  | `0x32`, `0x4e` | 41 | 41 |
  | `0x31`, `0x3c`, `0xcc` | 37 | 37 |
  | `0x2d` Pistols | 35 | 34 |
  | `0x4f` Resonators | 165 | 164 |
  | any other (the claws `0x30` and `0x15c` too) | 0 | 0 |

  Drawn, the right model is at 3 and the left at 2; for `Item2Type` `0x15c` alone they are 204 and 203.
- Each point belongs to a group: the back (4, 36, 37, 38, 41), one side (5, 32, 34, 164) or the other (6, 33, 35,
  165). The left model's sheathed point becomes 0 when its group is the right model's, so a weapon of two models
  carried on the back shows one of them sheathed. Point 0 is taken as "not shown" `[unproven]`.

**Where a model sits at its point** `[code]`. Both hands of a paired weapon get the same model (`FUN_1401e6bf0` loads
`objectModel` into both instances when `objectModelL` is set) and are attached alike (`FUN_1401e7a30`,
`FUN_1401e7c40`: the figure's vtable `+0x380`); neither step mirrors anything. A model attached at a point takes the
figure's bone matrix `+0x338[bone]` of that point as its parent matrix (`FUN_140305b60`), and `FUN_140300fd0` writes
that as the **skinning matrix**, inverse bind (bone `+0x110`) × pose × instance. The point queries read the same
matrix (`FUN_1402fb0f0`, its translation; `FUN_1402fb310`). So a point is not its bone's pose: its inverse bind turns,
scales or places what hangs there, and the point moves with its own bone's animation (the hand points have hundreds of
distinct keys `[data]`).

The inverse binds of the weapon points on the playable bodies `[data]`, uniform scales with no translation:

| Body | Inverse bind of the weapon points (3, 2, 204, 203, 35, 34, 165, 164, 4, 36, 37) |
|---|---|
| Human male | **−1 on 3 and 204**, the right hand's; 1 on the others |
| Human female | 1; 0.4 on 4, 0.64 on 164 and 165, 0.75 on 36 and 37 |
| Aurin male; Aurin female | 1; 1 but 0.4 on 4 |
| Draken | 0.925 |
| Mechari, Mordesh | 0.85 |
| Granok | 0.825 |
| Chua | 1.25 |

The Human male's right arm is built mirrored (negative bone scales), so the bones of its right hand points come out
mirrored, and −I at 3 and 204 is what turns them back: without it a right claw points back up the arm and a sword or
a pistol in the right hand the wrong way round. Creature and item models use the same rule; many of
a creature's points (its `NAME` point among them) have their bone at the model's origin and are placed by the inverse
bind's translation alone `[data]`.

**The hands** (`FUN_140471ef0(unit, sheathed, left)`): the figure (`unit + 0x16e8`) is given a sequence through
vtable `+0x248`, on channel 2 with bone set 5 for the left hand and 3 with bone set 6 for the right, dropped when the
model lacks it (vtable `+0x198`). The sets hold the fingers alone, at 32 `[table]`: over running legs, under an upper
body action.

| Class | Right hand, drawn | Left hand, drawn |
|-------|-------------------|------------------|
| 1, 2, 3 | 164 `Default_HandsClosed` | none |
| 4 | 1125 `Default_Hands2HGun` | none |
| 5 | 1124 `Default_HandsPistols` | 1124 |
| 7 | 7524 `Default_HandsShockPaddles` | 7524 |
| others | none | none |

Sheathed, the channel is cleared. For class 6 (claws) a sheathed hand also gets `0xce` (right) or `0xcd` (left)
through vtable `+0x258`, on channel 9 or 8: `ModelPose.tbl` 206 `Claws_Pose_Sheath_R` (sequence 6677) and 205
`Claws_Pose_Sheath_L` (6676) `[table]`.

**In Openstar**: `costume.rs` has the points, `scene/sheath.rs` the masks, timers and moves, for the player, the other
units' figures and (hands and sequences only) creature models; `scene/actions.rs` plays the hands and the sequences. Not built:

- bit 8 (the emotes are not fed to it), a tool in the hand (`+0xc48`), `+0xc4c`, class 8
  from `unit + 0xe0`, the claws' poses, and the previous stand state (`+0x1bc`) in the condition for a sequence;
- the class of what a creature model holds from its outfit or its display, which plays no hand pose.

**PROVISIONAL**: point 0 is not shown; the sequence record's `+0x18` is the blend time; a model without its weapon's own
sequence plays another weapon's it falls back to (`FallBackID`: a heavy gun's 7192 and 7332 to the two-handed gun's 773
and 774), but not one that stands: vtable `+0x198` (`FUN_1402f6e40`) looks an id up in the model's sequence table (150 always
counts), but whether that table is filled along the chain was not read; a sequence played through fades out over 150 ms, as an emptied action channel does; and the seed is always 0.

### 4.3 Poses laid over the sequences

A pose is a change to the figure that the sequences play under: the look of a turned body, the aim, a lean. `[code]`
unless marked.

- **The data.** `ModelPose.tbl` names them, with a type (`modelPoseTypeEnum`) and the pose they are measured from. In
  the M3 they are the 48-byte records of header slot `0x080`: id `u16@0`, blend time `u16@6`, start and end `u32@8`,
  `u32@0xc`. Each bone has a second set of tracks for them, each 0x18 after the sequences' own: scale `0x28`, its
  divisor `0x58`, rotation `0x88`, translation `0xb8`.
- **Playing one** (vtable `+0x258`, `FUN_1402f8960(model, channel, params)`; `+0x260`, `FUN_1402f8f70`, reads the one
  playing; `+0x1c0`, `FUN_1402f7320`, asks whether the model has one). The parameters: id, seed, speed, offset (ms),
  weight (`+0x10`), flags (`+0x14`), bone class (`+0x18`). The id already playing only takes the new weight, speed and
  offset. Another fades in over the ones before it as a sequence does, id 0 clearing the channel over 150 ms. Flag 1:
  at once, with no fade. Flag 2: over again though it plays. Flag 0x10: it holds the pose and no end is told of it (set
  too when the speed is 0).
- **On a bone** (`FUN_1402f0c90`). A pose's part is its fade times its weight, with class 0 on every bone (another class
  leaves out the bones it gives priority 0). A pose of type 1, 2 or 3 is further scaled by what the sequences whose M3
  flags (`u16@2`) have bit 2, 4 or 8 leave of the bone: they keep the aim, the look or the lean off. In the human male
  body 150 `Default_Stand` has flags 3, the ready stances 15 `[data]`.
- **Applied** (`FUN_140300fd0`, `0x14030202d..0x14030269c`), to what the sequences give the bone: the scale is
  multiplied by `1 + w (s − 1)` for each pose, `w · t` is added to the local translation, and the rotations are summed
  by weight (each on the side of the sum so far), normalised, slerped from the identity by the weights' total and
  applied in the bone's own frame, `local · pose`.

**In Openstar** `scene/poses.rs` plays the channels of the body's turn, 1 and 10 (`locomotion.md` §5.2), and holds the body
type's pose, channel 0 (`character-customization.md` §1.3). The others are
not built: 2 to 4 the aim, 5 the lean, 6 the pitch, 8 and 9 the claws. Class 0 alone is supported.

## 5. Effect models on a unit (type 5)

`FUN_140543630` hands a type 5 effect to `FUN_14054e950`, which fills a 0x100-byte record from the merged visual
(`FUN_14054eb60`, `FUN_14054e9f0`), and `FUN_140578460(…, 5, unit, record)` attaches it to the unit. Until the unit's
model is loaded (`unit + 0x16e8`) the record waits in the unit's queue (`unit + 0x5b8`); then `FUN_140576bf0` makes the
effect object (0x260 bytes, vtable `0x140b741a0`). The rows, targets, delays and events are chosen as for type 0 (§2,
§3). `[code]`

The record is filled from the merged visual that `FUN_1405620a0` builds once per `Spell4Visual` row and its
`VisualEffect` row (kept in a hash at the spell manager's `+0x778`, `FUN_14055e180`). `[table]` columns of
`VisualEffect.tbl` unless named `Spell4Visual`:

| Record | From | Use |
|---|---|---|
| `[0]` | `startDelay` with `Spell4Visual.modelEventIdDelay` (`FUN_140542e70`); how `preDelayTimeMs` enters `[unproven]` | delay |
| `[1]`, `[3]` | `duration`; `flags & 0x4` or `duration == -1` | how long; kept until the cast ends (`FUN_140719ef0` keeps the two in step) |
| `[0xd]` | `Spell4Visual.stageFlags & 0x2000` (`FUN_14054eb60`) | the offset is along the model's own axes |
| `[0xe]` | `flags & 0x10` | the effect keeps its own size (below) |
| `[0xf]` | `flags & 0x20` | half a turn about the frame's Y, last (`0x14071dd23`; 21 rows of type 5 `[table]`) |
| `+0x98` | `modelAssetPath` | the model; none, no effect (`FUN_14071c0b0`) |
| `+0xa0` | `modelScale` × `Spell4Visual.modelScale` | the model's size at the point |
| `+0xa4..0xac` | `modelRotationX/Y/Z` × π / 180 | its turn at the point, radians |
| `+0xb0..0xbc` | `Spell4Visual.modelOffsetX/Y/Z`, 0 | its offset |
| `+0xc0` | `modelSequenceIdTarget00` | its sequence, `obj + 0xf4` (150 when 0) |
| `+0xd4`, `+0xd8` | `modelItemSlot`, `modelItemCostumeSide` | the item model the point is on (the parent, below) |
| `+0xdc` | `modelAttachmentId` | the unit's `ModelAttachment` point |
| `+0xe4`, `+0xe8` | `Spell4Visual.stageFlags & 0x80`, `& 0x400` | an attach mode's model faces the other point; mode 0 faces the cast's target |
| `+0xec` | `Spell4Visual.stageFlags & 0x20` → 1, `& 0x40` → 2 | the attach mode: toward, away from the other unit |
| `+0xf0`, `+0xf4` | the other unit (`FUN_140543630`'s 7th argument: 0 on the caster, the caster on a target); the cast's target (`cast + 0x158`) | |
| `+0xf8` | `Spell4Visual.modelAttachmentIdCaster` | the other unit's point |
| `+0xfc` | `particleDiffuseColor` | the instance's tint (below) |

**Placement** (`FUN_14071cd50`, `FUN_14071cfe0`): the unit's model must have the attachment point, or the effect is
dropped. The model's matrix is set relative to the point's (A). It starts as a frame F, then takes the scale (times
`obj + 0x240` when that is not 0, `[unproven]` source) and the three rotations, then the offset. F is:

- by default the point itself;
- with mode 0, `0x400` and a target unit standing (`unit + 0x1230`) apart from the point's position P in x or z by more
  than 1e-5: a world frame at P with +Z = normalize(target − P), +X = normalize(up × Z), +Y = Z × X;
- with mode 1 or 2, the other unit's model having point `+0xf8` at Q: a world frame at T = P ∓ n·D, n =
  normalize(P − Q) (− toward, mode 1; + away, mode 2), facing Q as above with `0x80` (when T and Q differ in x or z),
  else unturned. D is the unit's hit radius R times its size (`unit + 0x12c4`): R is `Creature2DisplayInfo.hitRadius`
  times the model's scale (`FUN_14047a940`) for a unit with a display (`unit + 0xd08`), else `Race.hitRadius`.
  Without the other unit or its point, F is the point.

A world frame is brought into the point's by A's inverse (`FUN_1401afc20`, a full 4×4 inverse). The point's scale s
then decides the size: by default (flag 0x10 clear) the model takes the unit's size, the point's own scale on the
point, and a world frame is scaled by s about P; with flag 0x10 the point's scale is divided out and a world frame is
left as it is, so the effect keeps its own size on any unit. The offset is added last, in the point's frame, so along
its axes at the unit's size, or with `[0xd]` through the model's matrix, so along its turned and scaled own axes.

The three rotations are about Z, then X, then Y, in the model's own axes, each by the column of its name (object `+0x204..+0x20c`;
`0x14071d84a..0x14071da35`), as in §6.2.

Openstar turns so too (`spell_fx.rs` `own_turn`); the order matters for the 472 rows of type 5 with more than one rotation
`[table]`. Not applied there: flag `[0xf]`'s half turn, and the extra offset of the weapon
points (attachments 84, 85, 187), which reads the unit's weapon item. **PROVISIONAL**: the unit's size at `+0x12c4` is taken to be
its model's.

**The parent** (`FUN_14071ccd0`, the effect object's vtable `+0x90`; record `+0xd4` / `+0xd8` are object `+0x234` /
`+0x238`, the point `+0xdc` is `+0x23c`). The unit is looked up from object `+0x230` (vtable `+0x80`). `[code]`

- Without an item slot the parent is the unit's model, `unit + 0x16e8` (`unit + 0x3698` for a unit of type `0x12`,
  `unit + 0x80`).
- With one it is the unit's costume (`unit + 0xcc0`, a `0xc80`-byte object made by `FUN_1401df340`, vtable
  `0x140b60160`, filled by `FUN_1404674c0` from the unit's items and its display's) asked through vtable `+0x70`
  (`FUN_1401e04a0`) for `(slot, side)`: the item object at costume `+0x148 + 8·slot` (slot ≤ `0x47`), then for side 0
  its model `+0x30`, else `+0x48`; for side 1 `+0x38`, else `+0x50`; any other side none. `FUN_1401e6bf0` loads
  those: `+0x30` from `ItemDisplay.objectModel` and, when `objectModelL` is set, `+0x38` from `objectModel` again (the
  right and left hands); `+0x48` / `+0x50` from the display record's `+0x40` / `+0x48` paths when the owner's
  `+0xb34` is set `[unproven]` meaning.

`FUN_14071cd50` then attaches the effect's instance at point `+0x23c` of that parent (parent vtable `+0x380`), which
is the instance's `+0x4C0` that the particles' parent shapes read (`particles.md` §6). With no parent, or a parent
without the point (vtable `+0x350`), it logs and stops the effect (vtable `+0x50`, `FUN_14071c8d0`): an item-slot
effect on a unit that holds no such item plays nothing.

`[data]` Of the 5's: 962 rows name slot 20 (the weapon; 137 of them side 1, the left hand), 22 slot 7, 4 slot 31, 2
slot 5, and slots 26, 30, 43 and 64 one each; side 1 also appears on 1394 rows of all types, most without a slot. The
`WEAPONTRAIL` points 27..31 sit on the weapon models (`WPN_Sword2H_Osun_000.m3` carries 27, 28, 29, 31, 43, 44 and
205) and on no body.

In Openstar a held weapon's point stands where its bone's skinning matrix at rest takes the origin: the `WEAPONTRAIL`
bones have no tracks, and their inverse bind matrices put them on the blade (point 27 at the tip, z = −2.13, where the
mesh ends), their bind matrices on the far side of the pommel (**PROVISIONAL**). The player, the humanoids and the
creature models hold their items' object models; a creature model holds only those, as its costume builds no skin
(`spec/rules/creature-presentation.md` §2.2), so an item-slot effect on a creature with no held item plays nothing, as in
the client. Unit type `0x12`'s other model is not drawn.

**Tint** (`FUN_14071cc50`, vtable `+0x60`, called by `FUN_140576bf0` and again by `FUN_14071cd50` after attaching):
`particleDiffuseColor` is `0xAARRGGBB`, unpacked to (R, G, B, A) / 255 and handed to the model instance (its vtable
`+0x470`, which `[unproven]` writes the instance's `+0x100..0x10C`). The particle draw uses it only when its A is not 0
(`spec/rules/particles.md` §9.3): a colour with a zero alpha byte (`0x00FFFFFF`, 14 type 5 rows, and every row
with no colour, 0) tints nothing. The draw multiplies it by each particle effect's own intensity, a track of the model
(`particles.md` §3 `+0x38`), not by anything of the spell's: no spell-side fade was found.

**Life** (`FUN_14071c4e0` start, `FUN_14071c730` at each sequence's end, `LAB_14071ca00` the timer, `FUN_14071c2e0`
the end):

- When the model carries both 1334 and 165 and `VisualEffect.flags & 0x40` is clear (record `[0x10]`), the effect plays
  1334 (a birth) first, then its sequence, and 165 (a death) at its end; otherwise only its sequence (`obj + 0xec`).
  Whether the row names a sequence does not count: 261 rows of type 5 and 82 of type 6 name one and have a birth `[data]`.
- While it lasts (`obj + 0x140`), its sequence is played again, with a new seed, each time it ends (below). A timed
  effect lasts its `duration`
  from the start; one whose duration is gone within the birth, or is 0, does not last: it plays its sequence once.
- At its end, by its timer or its cast's end, the model is released at once, its particles with it. With a birth it
  plays its death first, and is released when the death ends. The cast's end (`FUN_14053ff40`, the list at
  `cast + 0x218`) ends only the effects kept until it.

Each sequence is played through the model instance's play (vtable `+0x248` of `0x140b63970`, set at `0x1402f22ea`:
`FUN_1402f80c0`) on channel 0, with speed 1.0, the effect's seed and no blend of its own. A sequence other than the one
on top fades in over the ones before it over its own M3 blend time; the layers under one fully in are dropped, and past
four the one with the least share goes (the same rules as a unit's, `docs/WORLD_LOADING.md`). Its particles' animated
tracks sample every layer (`spec/rules/particles.md` §4), and its bones, which carry the emitters, are posed from every
layer as a unit's are (local poses stacked oldest first, each newer one blended in by its weight, before the
hierarchy: `docs/WORLD_LOADING.md`).

**A sequence's end.** The play sets the layer's end time (`+0x34`) to its start plus `(length − offset) / speed`; a
sequence of no length ends when its blend ends (`+0x3c`), and one played at speed 0 (flag 0x10) never ends. The end
comes once per layer:

- each tick the instance's timer (`FUN_140306300` puts it in the manager's heap at `+0x208`, the manager's tick
  `FUN_140310730` pops it) runs `FUN_140305fc0`, which for each channel's top layer whose end has come and not been
  told (`+0x2c` 0) queues an end event (vtable `0x140b644c8`) and sets `+0x2c`;
- the event (`FUN_140327420`) calls the instance's callback (`+0x3b0`, its user data `+0x3b8`, set through vtable
  `+0x288` at `0x1402f93c0`) with the channel, the layer's parameters, reason 0 and the end time. With no callback,
  and the parameters' flag 0x80, the instance plays the sequence again itself with a new seed. The play calls the
  same callback with reason 1 when a new sequence takes the top from one whose end has not come;
- the effect's callback (`LAB_14071c460`) acts on reason 0 only, through `FUN_14071c730` (above). Its death's
  (`LAB_14071c480`) releases the model.

The layer is not removed at its end. Its time (`FUN_1402f1780`) is `offset + (now − start) × speed`; past the
sequence's length it wraps when the M3 sequence loops (flag bit 0 at record `+0x02`), and otherwise holds the last
frame. The play's early return for the sequence already on top (same sequence and parameters `[4]`, `[6]`) applies
only while that layer's end has not come (`+0x2c` 0): played again after its end, the same sequence gets a new layer
that fades in over the old one, which wraps or holds under it until covered. So a lasting effect cross-fades into a
fresh copy of its sequence at each end, over that sequence's own blend time; the new layer starts at the tick the end
is handled, and the time past the end is not carried.

`FUN_1402f1780` gives whole milliseconds: `(now - start) x speed` is cut to an integer (`0x1402f17f4`). Openstar cuts for
every track but the bones', which it poses at the layer's fractional time: at 100 m/s a cut to the millisecond moves a model by
up to 11 cm a frame, uneven steps the eye catches.

### 5.1 The model's own mesh and its render states

2341 of the 4190 effect models the type 5 rows name have triangles of their own (1274 of them particles as well).
`[data]` The model is drawn like any other: its submeshes skinned by its bones, posed from every layer as above, with their
materials (`Generic_Heal_Aura_7M`'s eight submeshes are all additive, blend 3). What an effect adds is the render states
that fade and colour each submesh. `[code]`

**Header slot `0x0F0`** holds `0xB8`-byte records. A submesh's `+0x18` and a bone's `+0x06` each index one. Each frame,
the instance's update (`FUN_140300fd0`) evaluates them in order into the instance's states at `+0x1f0`, `0x60` bytes
(24 floats) each, each record over its parent's state. A record's `+0x02` names the parent; one past the records means
the instance's own state at `+0x190`. That state is the instance's colour `+0xe0` times the frame's parameters, with
opacity `[8]` = parameter 8 × instance `+0xc8`. The record's tracks have the bones' layout (count, key times, values;
`0x18` bytes each), and a track with no keys passes on the parent's value:

| Record | Values | State |
|---|---|---|
| `+0x00` | `u16` flags | bit 4 keeps the submesh out of geoset-limited spawning (`particles.md` §6.1) |
| `+0x02` | `u16` parent | |
| `+0x08` | `u32` colour (`FUN_1403068b0`) | `[0..4]` = it × the parent's |
| `+0x20` | `u32` colour | `[4..8]` = it + the parent's |
| `+0x38` | byte / 255 (`FUN_140306730`) | `[8]`, the opacity, = it × the parent's; skipped when the parent's is 0 |
| `+0x50` | byte / 255 | `[9]` = `a + b − ab` over the parent's `b` |
| — | | `[10]`, `[11]` copied from the parent |
| `+0x68` | byte / 255 | `[12]` = `a + b − ab`; skipped when the parent's is ≥ 1 |
| `+0x80` | byte, stepped (`FUN_1403069d0`) | `[13]` (`u16`), shown = it ≠ 0 and the parent's shown |
| `+0x98` | `u32` colour | `[16..20]`: its RGB × its alpha, with alpha 1, plus the parent's × (1 − that) |
| `+0xB0` | `f32` | `[20]` = the larger of it and the parent's |

The colours' bytes are B, G, R, A over 255. A colour track with a single key is read with its alpha forced to 255.
Tracks with several keys are blended over the instance's playing sequences as the bones are. When the instance has a
tint of its own (`+0x110` set: the effect's `particleDiffuseColor`), its colour (`+0x100`) replaces `[0..4]` outright.

**The draw** (`FUN_140310f70`, the draw-list build) gives each submesh the state its `+0x18` names. It leaves the
submesh out when the state is hidden (`[13]` 0), or when both `[8]` and `[9]` are 0. A submesh whose material blend is
2, or whose state has bit 0 at `+0x36`, goes to a separate list. The draw item keeps the state (item `+0x38`), and
`FUN_1403283c0` hands it to the shaders in two places. `[code]`

**Per instance** (the vertex shader's `cb2`, which `FUN_1403283c0` maps once per batch of instances): each instance
gets one row `([8], [11], [14], [15])` read from its item's state (`+0x20`, `+0x2c`, `+0x38`, `+0x3c`), then its
three world-matrix rows. `ModelVS` passes that row on unchanged as `TEXCOORD5` (`o6`, e.g. variant 0).

**Per draw** (the pixel shader's `cb2`, `0xB0` bytes, by register):

| `cb2` | From | Read by `ModelPS` |
|---|---|---|
| `[0]` | the blend's neutral colour; `.w` 1 below blend 3, else 0 | output `neutral + max(alpha, .w) · (rgb − neutral)` |
| `[1].x` | alpha floor: blend 0 1 when `[8]` ≥ 254/255 (and not the instance flag), else 0; blend 1 1; others 0 | `alpha = sat(max(layer opacity · vertex alpha, .x) · v6.x)` |
| `[1].y` | alpha test: blend 0 0 when `[8]` ≥ 254/255, else 1/255; blend 1 0.5; others 1/255 | discard when layer opacity · vertex alpha < it |
| `[1].z` | `[9]` | the distortion pass (key group `0x7E00`): its strength, `sat(max(…) · .z)` |
| `[1].w` | `[10]` | deferred passes: multiplies the gloss channel written to the G-buffer (`o1.w`) |
| `[2].x` | material flag bit 15 clear | how much fog the forward pass applies |
| `[3]` | the added colour `[4..8]`, zeroed for blends 3 to 6 | added to the emissive colour |
| `[4]`, `[5]` | globals (`+0x30`, `+0x40`), zeroed for blends 3 to 6 | the emissive colour pulled towards its luminance |
| `[6]`, `[7]` | globals (`+0x10`, `+0x20`) × the colour `[0..4]`; 1 for blends 5 and 6 | `.xyz` lerped by the shader channel, multiplies diffuse and emissive; `.w` never read |
| `[8]` | a colour, only with the instance flag (`local_3a4` 1) | `0x3600` group only |
| `[9]` | `[16..19] / [19]`, with `[19]` | rim: `f = (1 − sat(N.z)^[10].x) · .w`; diffuse × `(1 − f)`, emissive lerped to `.xyz` by `f` |
| `[10].x` | `[20]` + 1e-5 | the rim's exponent |

`N.z` is the view-space normal's z, so the rim is a fresnel edge. From the instance row, `v6.x` (the opacity `[8]`)
multiplies the alpha in every forward variant. The deferred `0x2400` variants write `v6.y` (`[11]`) to the G-buffer
(`o2.z`) and read `v6.zw` (`[14]`, `[15]`) as coordinates into `t9`. `[code]` `ModelPS.ps_4_0.sho`, disassembled with
`D3DDisassemble`: forward family 0 (key `0x9D80`), deferred `0x2400` and distortion `0x7E00`. A scan of every variant:
the 6504 forward ones (keys `0x9000..0xD800`) read `cb2[0..7]`, `[9]` and `[10]` and `v6.x` only, never `[1].zw`,
`[6].w`, `[7].w` or `[8]`; the 8871 others read `[1].z` (426), `[1].w`, `[8]` (1626) and `v6.yzw`.

So in the forward pass, the one the effect models' blends draw in:
- the colour's RGB multiplies the lit colour;
- its alpha is never read. The effect models' colour keys carry 0 there; `Shout_360_Dust_BLU`, a shockwave that shows
  in the game, has 0 on every key;
- the opacity `[8]` multiplies the alpha. The additive blends scale their colour by it, `cb2[0].w` being 0;
- `[9]` is the distortion strength, which is why the draw keeps a submesh with no opacity but some distortion.

Openstar applies the forward pass's parts to the effect meshes (`scene.wgsl` `layered`, the state's block in set 3):
- the colour's RGB multiplies diffuse and emissive, the opacity the alpha, after the alpha test and the floor;
- below 254/255 opacity a blend 0 or 1 submesh is drawn alpha-blended, with blend 0's floor 0 and its test 1/255.
  **PROVISIONAL**: it is drawn with the blend 2 submeshes and writes no depth; the client's list for it was not traced;
- the added colour joins the emissive after that, zeroed for blends 3 to 6;
- the rim pulls the emissive towards its colour by `f` and scales the diffuse by `1 − f`, on the normal's z against
  the camera's view axis. The emissive's pull towards its luminance (`cb2[4]`, `cb2[5]`) is left out: its colours
  are globals, zeroed for blends 3 to 6.

**PROVISIONAL**, not applied yet:
- the distortion pass and the deferred values;
- an item model without sequence 150 plays its first sequence, standing in for the play's default entry (lookup
  `+0x1c`, `FUN_1402f6c40`); the replay at its end wraps instead of fading in over the held last frame;
- a record whose parent comes after it reads the instance's state, not the previous frame's value.

`[data]` Of the 2343 effect models with a mesh among those the type 5 rows name, 238 carry an added colour on a
submesh that is not additive (`Ice_Slab_01_BLU`'s crystals among them). Most records hold the rim track's authoring
default, white at alpha 0, so no rim. Only `Explosion_MeteorStrike_01` has a rim strength: white at 255 on records 2
and 4. Record 2 takes exponent 1 from its parent, a fresnel edge on the falling meteor; record 4's exponent is 0, so
its rim covers only the faces turned away.

**The frame parameters.** `[code]` Three callers hand `FUN_140300fd0` its parameters:
- `FUN_140300dd0`, for a model of its own (and one flagged at `+0x4c8`), passes the static block `DAT_140dc0cf0`,
  filled once: colour `[0..3]` = 1, add `[4..7]` = (0, 0, 0, 1), `[8]` = 1, `[9]` = 0, `[10]` = 1, `[11]` = 1,
  `[12]` = 0, shown (`+0x34` = 1), `[15]` = 0, rim `[16..19]` = 0, exponent `[20]` = 0. The instance's constructor
  (`FUN_1402f22e0`) sets `+0xc8` = 1, `+0xcc` = 0, `+0xd0` = `+0xd4` = 1, colour `+0xe0` = 1, add `+0xf0` = 0 and no
  tint (`+0x110` = 0). So a standalone effect starts with no distortion, no rim and exponent 0.
- `FUN_140305b60`, for a model attached to another (parent `+0x4c0`): attached without a point (`FUN_1402fb7e0`
  clears `+0x4b0` / `+0x4b8`) it passes the parent's own state `+0x190`; attached at a point (`FUN_1402fb4e0` keeps
  the point's id at `+0x4b0` and its record at `+0x4b8`) it passes the parent's evaluated state of that point's bone,
  the record named by the bone's `+0x06`. An effect held on a unit thus fades, tints, hides and rims with that bone.
  With the constructor's values the instance's state is then that bone state as it stands (`[9]` = 0 ⊕ p = p, add
  = p + 0). Applied: the scene evaluates the unit model's records with its playing sequences and passes the point's
  bone's state as the effect's root. An item model held by the body is itself attached at a point, so an effect at one of its points
  builds on the item's state on that point's bone, and the item's on the body's state at the point it hangs from.
  The item plays its own sequence for that state: `FUN_1401e6bf0`, after loading each of the costume item's models
  (`+0x30`, `+0x38`, `+0x48`, `+0x50`, `+0x58`), plays `Default_Stand` (150) on it through vtable `+0x248`
  (`FUN_1402f80c0`) on channel 0 at speed 1 from the current time, with flag `0x80`, so that with no callback set the
  instance replays it at each end. The play's sequence lookup (`FUN_1402f6c40`) finds the id in the model's sorted
  table, else takes the table's default entry, and picks among the variants of one id by time of day and weight.
  Each unit's costume loads its own item models, so each plays from when that unit took them. A unit
  drawn with a figure or a creature's held set shared with others keeps its own start time here, when its pose took
  them.

`[data]` Of the 395 `WPN_` weapon models, only `WPN_HeavyGun_Love_000` has anything on its points' bones: a constant
rim, colour (0, 101, 255) at full strength with exponent 0.25, on points 16, 44 and 205.
- `FUN_14031bca0`, for models a particle emitter spawns, passes the emitter's own state.

`[data]` The unit models' bone states are mostly pass-through: `Human_M` has 25 records and `Aurin_F` 24, with only
visibility and `[12]` tracks. Of 735 models under `Art/Creature` and `Art/Character`, five carry a rim strength on a
bone's state (`Pet_Moodie` exponent 0.5, `Pet_Hand` 0, `Pet_Yeti` 1, `Osun_F` 0.5, `WindElemental` 0.2), seven more
only an exponent of 1 (`Grund` and six pets), and none a distortion.

`[data]` `Generic_Heal_Aura_7M` (Heal Aura, spell 6447) colours its records yellow through single colour keys. Its
opacity tracks fade the swirls in over the birth (667 to 1500 ms) and pulse them through the loop. A 4-triangle disc
under them fades to full by 1467 ms and holds until its death.

**Texture animations and addressing.** Many trails that look like ribbons are meshes: a swipe laid along the arc of a
swing, uncovered by its layers' texture animation (header slot `0x1E0`, `ARCHITECTURE.md`). Two things make it work:

- The animation runs on the instance's own sequence time, evaluated with its bones and render states
  (`FUN_140300fd0`), so each play uncovers it from the play's start. `[code]`
- Each texture is read outside 0..1 as its record says. The record's (header slot `0x1C0`, 32 bytes) `u32` at `+0x04`
  holds two bits for each axis, U in bits 0 and 1, V in 2 and 3, W in 4 and 5. The instance's load (`0x1402f5927`)
  hands it on through `0x1402ec8c0` to the device's vtable `+0x88` (`0x1402633e0`), with filter 3 and border colour 0;
  the texture keeps them (constructor `0x1402a0680`, flags at `+0x3C`) and makes its own sampler from them
  (`0x1402a1560` for a 2D texture, `0x1402a45d0` 3D, `0x1402a7490` cube). The table at `0x140ae7e60` gives the
  `D3D11_TEXTURE_ADDRESS_MODE`: `[code]`

| Bits | Mode |
|---|---|
| 0 | clamp |
| 1 | wrap |
| 2 | mirror |
| 3 | border (transparent black) |

`[data]` Of the colour textures of all 34,712 models, 55,256 wrap (`0x5`), 21,605 clamp (`0x0`), 3,154 have a border on
every axis (`0x3F`), 766 wrap along U with a border along V (`0xD`).

`[data]` Relentless Strikes (`Spell4` 32078, 32079, 32080) is
`Art\FX\Model\Spells\Warrior\WTspike_Combo1\OGE\WTspike_Combo1_Stage{1,2,3}_OGE.m3`, which have no effects: neither a
ribbon nor particles. Stage 1 has two additive submeshes whose textures all clamp. The scale of the first one's U
goes 0.05 at 200 ms, 0.45 at 267, 0.90 at 333 and 1 at 367, so that the texture's end runs along the arc; from 400 to
500 ms it shrinks toward the far end. Read through a sampler that wraps, the same scale tiles the swipe 20 times and
shows the whole arc at once.

The playing sequences are mixed as for the bones, at the layers of the bone the record names (`u32` at `+0x00`; a render
state's bone is the `u16` at its `+0x04`), global ones included (§5.6). `[code]`

A **scale of 0** on any axis has no inverse: `FUN_1401afc20` divides by the determinant, every coordinate comes out infinite
or not a number, and the layer is not seen. The long bars of the Medic's Quantum Cascade are hidden that way until their
animation opens them. `[code][data]` **PROVISIONAL**: that the GPU reads such a coordinate as clear was taken from what
the client shows; Openstar gives rows of 0 for it, which its shader draws clear.

Openstar carries the rows with each effect submesh's render state, and holds, mirrors or borders the colour and normal
maps of layered materials. A skin's mask and the materials drawn by the simpler path still wrap.

### 5.2 Skins: dissolves and glows over a submesh

**Header slot `0x560`** holds `0xA0`-byte records, each a masked pass over a submesh. 1273 of the game's 34712 models
have some, 2685 records in all. `[data]` The pixel shader draws one from a mask (`t12`) and a colour ramp (`t13`) with
the constants `cb3`, which `FUN_140328ba4` fills from the record and its evaluated tracks. `[code]`

| Record | Values |
|---|---|
| `+0x04` | `u16` mask texture |
| `+0x06` | `u16` kind: 1 a dissolve, 2 a glow, 3 a glow in the colour of the model light at `+0x0E`, 0 nothing |
| `+0x0A` | `u16` ramp texture |
| `+0x12` | `u16` flags: bit 0 needs a mask of 1/255 or more, bit 1 gates the pass by the mask's alpha |
| `+0x14` | `u16` group |
| `+0x16` | `u16` blend a glow is drawn with |
| `+0x28` | half float track: `value`, how far along the ramp it is |
| `+0x40` | `u16` track: the ramp's row |
| `+0x58` | packed colour track, a glow's (doubled) colour and its strength |
| `+0x70` | four signed bytes: the selector the mask is dotted with |
| `+0x88` | signed bytes: scale and offset of that |

`+0x02` (0 to 2), `+0x08` (0 to 5) and `+0x10` (always 1) are not understood.

**Which count** `[code]` (`FUN_140300fd0`, decompiled at `0x14030440b`; `FUN_140310f70`, at `0x140311cf5`):

- a skin whose value (`+0x28`) is 0 at the time is left out altogether: the submesh is whole and does not glow, whatever its
  ramp has at its start;
- `+0x0C` is what it covers: 3 the submeshes whose `+0x1C` names a skin of its group (that one of `+0x0C` 3 too), any other
  value every submesh. Those of 0 go on the list of the model at the root of what the model hangs on (`+0x4c8`), those of 1 on
  its parent's, so the skin of an effect held on a unit covers the unit's own model;
- a model drawn takes the skins of its own list and of the models above it, up to one whose `+0x28` has bit 0
  (`0x140311306`), which is set when it is made. `FUN_14071c0b0` makes a visual effect's model with that bit, so the glow it
  gives the unit is not on its own submeshes, nor is that of another effect on the same unit;
- of several dissolves the first counts, and every glow is drawn.

`[data]` The level-up's text (`FS_LevelUp_Text.m3`) has a glow at 0 on its second word but for a third of a second.

**The pass** (`ModelPS.ps_4_0.sho`, forward shaders 10025 and 10028, keys `0x9DB0` and `0x9DD0`; deferred 1469)
`[code]`:

- the mask is read at the vertex shader's `o4.zw`, material layer 3's coordinates with that layer's UV set and
  animation, though the material may have fewer layers;
- `m = dot(mask, selector) · scale + offset`, and the ramp is read at `u = 2 · value − m` in its row;
- a dissolve multiplies the opacity by the ramp's alpha when the submesh is blended, and discards the pixel where that
  is under 1/255 when it is opaque;
- a glow is a draw of its own with no light: `gate · ramp alpha · strength · ramp colour · colour`.

`[data]` *Crush*'s hand (`ZombieHand_arm_StartTarget.m3`) ends this way and in no other: its sequence 150 leaves the
hand open and still at full opacity. Its dissolve and its glow share the mask `zombieHandDeath01.tex` and the ramp
`Death_Flux_BLU.tex`, whose row 0 is opaque for half its length and then clear, and whose row 1 is a cyan band at that
edge. The hand turns white from the wrist down as it lifts and is gone about 780 ms into the sequence, as in captures
of the client.

**PROVISIONAL:**
- a glow that covers the model an effect hangs on (`+0x0C` 0 or 1) is drawn over every submesh of the unit, its gear too, as
  blend 3 and by the opacity the unit is drawn with (whether that weighs it was not read). A dissolve of that kind, and a
  glow of `+0x0C` 1 on an item the unit holds, are left out;
- what a track with no keys leaves, set in `FUN_140300fd0`: value and row 0, the mask's red channel at scale 1 and
  offset 0, a neutral colour at full strength;
- the ramp is held at its ends (sampler `s13` was not traced).

Openstar draws them on the spell effect models and, from those, on the units they hang on (`Scene::draw_unit_glows`), and
leaves out kind 3. Props, structures and creatures have skins too.

Stealth is the example: `Stalker_Stealth_Activate_01_GRY.m3` has two such glows, both with row 1 of
`Stealth_Thin_BLU_ramp.tex` `[data]`. Cyan circuits run over the body for the first 0.2 s, fade, and light it whole from
about 0.45 to 0.8 s, in our client and in the real one alike `[capture]`; the real one's are brighter.

### 5.3 Bones that face the camera

`FUN_140300fd0` turns a bone's skinning matrix by its flags (from `0x14030290d`, bone `+0x02 & 0x428f`), the translation
and each axis's length kept. The matrix is in view space there; with `e` the way from the bone to the camera and `U` the
screen's up: `[code]`

| Flag | Axes | Under `Art\FX` `[data]` |
|---|---|---|
| `0x200`, before the others | upright: Y the **world's** up, Z = X × Y, X = Y × Z: only the heading stays | 167 models |
| `0x80` | X = U × e, Y = e × X, Z = e | 727 |
| `0x1` | X = U × e, Y = e, Z = X × Y | 23 |
| `0x2` | about its own X: Y = e × X, Z = X × Y | 9 |
| `0x4` | about its own Y: X = Y × e, Z = X × Y | 266 |
| `0x8`, `0x4000` | not read | 2, 0 |

The last six are tried in this order and the first set wins. A turned bone's own pose is dropped (instance bone `+0x18`
= 0), and the first child that asks takes it back from the skinning matrix (`0x140301e79`, `FUN_1402f15d0`): the turn is
handed down, to emitters and points too.

Openstar does this for the effect models' meshes, emitters and ribbons, not for the points of a missile's anchor models
(their poses are read before it is placed). Units, props and sky models turn only the `0x1` and `0x80` bones themselves
(`billboard_bones`).

### 5.4 What an effect does to the colours of its unit

An effect model can colour the model it hangs on. Its header has a render state of its own, which goes to its parent and
not to itself. `[code]` The red of the Mystwings of Everstar Grove is this: `Pulsing_Waves_RED.m3`, held on them by
[0x0261](../protocol/0x0261-UnitVisualEffects.md), has 41 colour keys between (229, 66, 66) and (230, 128, 128) `[data]`, and their blue
and white is black and red in the real client `[capture]`.

| Header | Track, as in §5.1 | Into the overlay |
|---|---|---|
| `+0x100` | colour (`FUN_1403068b0`) | `[0..4]`, multiplied |
| `+0x118` | colour | `[4..8]`, added |
| `+0x130` | byte / 255 (`FUN_140306730`) | `[8]`, the opacity, multiplied |
| `+0x148` | byte / 255 | `[9]`, the distortion, `a + b − ab` |
| `+0x160` | colour (`FUN_140306b90`) | the rim's, its RGB × its alpha |
| `+0x178` | `f32` | the rim's exponent |

- **Each frame** (`FUN_140300fd0`, `0x1403018db` on) an instance clears its own overlay (`+0x200..+0x240`: white, nothing added, opaque)
  and then puts these tracks, at its sequence's time, into the overlay of the model it hangs on (`+0x4c0`), or into its own when it
  hangs on none. So several effects on a unit multiply.
- **Then** (`FUN_140305c20`), from the root down, a model that hangs on another takes its parent's overlay into its own, unless its
  `+0x28` has bit 0, as a visual effect's model has (§5.2): what a unit holds is coloured with it, and the ring under a
  target ([unit-highlight.md](unit-highlight.md) §5), but not the effects themselves. The overlay goes over the instance's own state and
  every evaluated render state: colour and opacity multiplied, the added colour added, `[9]` `a + b − ab`, the rim laid
  under the state's own, the larger exponent.
- An effect held at a point builds on that point's state (§5.1) from before the overlay.

`[data]` 323 of the 34712 models have the colour, 291 the added one, 12 the opacity, 5 the distortion and 7 a rim; 37 and
28 of the first two are not under `Art\FX`: holograms, turrets, ships, which hang on nothing and colour themselves.

Openstar: `FxModel::overlay`, `SpellEffects::overlay`; the scene multiplies the unit's lit colour by it as it does a building's prop's,
from the frame after. **PROVISIONAL**, not done: the distortion and the rim on a unit, and an effect on an item model (it colours only
that item).

### 5.5 Decals: materials of type 2

A material's `+0x08` is its type, and `FUN_140310f70` sorts the submeshes by it, not by the blend: 2 (or a render state whose
`+0x36` has bit 0) goes to a renderer of its own (`0x14032af00`, which hands it to `FUN_14025c730`), as a **decal**
`[code]`. 793 submeshes of the 4305 models under `Art\FX` are of that type `[data]`.

The submesh is not drawn. Its first three vertices give the frame `[code]`:

- they are flat in the model's x and z; the box is what they and the submesh's others span there, by -4 to 4 along y, placed
  by the bone of its first vertex. One of a determinant under 1e-5 is left out;
- for each pixel of the box `DecalPS.ps_4_0.sho` rebuilds from the depth the point in view there, and reads the first two
  layers at the texture coordinates the three vertices give its x and z (each layer with its set and animation);
- the opacity is layer 0's, times the state's, times `sat((4 - |y|) / 2)`, times the weights the material's flags give the
  surface's slope: `0x400` what faces up, `0x800` the sides, `0x1000` what faces down;
- the glow goes to the G-buffer's emissive and the rest to its colour, both by that opacity.

**What it lies on** is in the flags (`+0x0C`) `[code]`: the opaque pass wants one of `0x20`, `0x80`, `0x100` and `0x200`, the
translucent one `0x20`, the water's `0x40`, and the stencil is compared with the ones set. Most have `0x1ca0`. **PROVISIONAL**:
`0x200` is the units: `Shadow_Smoke_PlayerDecalOnly_PPL.m3` has `0x1e00` `[data]`; what writes the stencil was not read, nor
which of the other bits is the land, the props or the creatures.

The two quads of `Stalker_Stealth_Activate_01_GRY.m3` have `0x1e00` as well `[data]`: a light that sweeps over the character
while it is still opaque, and no sheets in the air; the real client shows none `[capture]`.

**PROVISIONAL**, Openstar: decals on units alone (`0x3a0` masked is `0x200`) are not drawn at all, so the light they throw on
the unit is missing. All others are drawn as the flat meshes they are in the file: right on level ground, but they do not
follow a slope or a step.

### 5.6 Global sequences

Up to four sequences of a model play for as long as it is there, whatever else it plays. `[code]` unless marked.

- **Which.** Header track `0x20 + g × 0x18` (`g` 0 to 3; `u8` values / 255) has keys when the model has global sequence `g`. The
  instance's set-up (`FUN_1402f53ad`) makes an animator for each such, and `FUN_1402f9480` plays the sequence in it that
  the table at `0x140b63958` names: 7504, 7505, 7506, 7507. It starts at a random place in it (`rand × 65536 % length`; at 0
  with entity flag 0x10) and over again when it ends. `FUN_1402f1f50` and `FUN_1402f1780` move it on.
- **On what.** A bone takes sequence `g` when the render state it names (slot `0xF0`) has bit `8 << g` in its `u16` flags at `+0x00`
  (`FUN_14030dbb0`), and with it its tracks, those of the state and of the texture animations that name the bone (§5.1).
- **How much** (`FUN_1402f02e0`). For the bones of each set of such bits, the header track is sampled at the group's own playing sequences,
  which gives the weight `w_g`. With a sum of 1 or more the own sequences are left out and the global ones share the whole;
  with less the own ones get `1 − sum`. The four largest are used.

`[data]` 133 of the 3,483 models under `Art\FX\Model` have such a track. The Medic's Nullifier field
(`Field_GridNeedleCube`) is one: its cubes' render state has flag 8 and the weight is 1 in the stand, and only sequence 7504 makes
them visible and has them grow and shrink. `[capture]` With it they match the client's at the same time of the cast.

Header tracks `0x90 + g × 0x18` do the same for global **poses** (`ModelPose` 7508 `Global_Pose_1` and on, flags `0x80 << g`), which are
laid over the figure (§4.3).

**In Openstar** (`particles.rs` `FxModel::layers`) effect models play them. Not built: the global poses (`Field_ProbeRibbon` and
`Field_GridDotRotate` have some), and the global sequences of units' figures and of props. **PROVISIONAL**: emitters, ribbons
and lights go by the model's own sequences alone.

## 6. Effect models in the world (type 6)

`FUN_140543630`'s case 6 fills a 400-byte record from the same merged visual as type 5 (§5) and `FUN_140578460(…, 6,
unit, record)` makes the effect (`FUN_140576e50`: a 0x300-byte object, the record at `+0x160`), waiting on the unit's
queue while its model loads, as type 5 does. The model is not attached to anything: it is put at a place when it starts
and stays there. `[code]` unless told otherwise.

The record holds the model, scale, rotation, offset, sequence, duration and tint of §5, no item slot (11 rows name slot
20 for nothing `[data]`), and, by dword:

| Record | Use |
|---|---|
| `[0x34]` | anchored: put at an attachment point of the unit `[0x58]` |
| `[0x38..0x43]`, `[0x44..0x46]` | a turn (three rows) and a position in the world |
| `[0x58]`, `[0x59]` | the unit and its `modelAttachmentId`; not anchored, the unit the position is relative to, or 0 |
| `[0x5a]` | set once the unit has had the point |
| `[0x5b]`, `[0x5c]` | `Spell4Visual.stageFlags & 0x80`, `& 0x400`; the placement reads only the first |
| `[0x5d]`, `[0x60]` | the other unit (§5) and its point, `modelAttachmentIdCaster` |
| `[0x5e]` | the cast's target |
| `[0x5f]` | the attach mode of §5, set only when anchored |

### 6.1 Where it is put

The dispatcher's second argument says what the row is played on, the bit of `targetTypeFlags`: 0 the caster, 1 the cast's target,
2 a unit hit, 3 the cast's position, 4 a telegraph. The rows of 3 and 4 play as the cast goes off, by its stage (2, or 4 when it is
critical and has such rows), with the caster as the other unit: `FUN_140541130` hands those of 3 on with the caster as the unit
(`0x1405423ae`), and those of 4 to `FUN_1405428d0`, which plays the row once for each telegraph the cast placed
(`cast + 0x378`) whose `TelegraphDamage` id is the row's `telegraphDamageIdAttach`, with that telegraph's unit, position, yaw and
platform. The place is chosen in this order:

1. On a telegraph (4): at the position passed in, relative to the platform unit passed with it (the 10th argument);
   without a position, nothing.
2. At the cast's position (3): there (`cast + 0x160`), relative to nothing. This is for the world models (type 6). The other
   types know no position, and with the caster as the unit they play on it: the first of the three cubes of the Medic's
   Fissure (`Spell4` 41844, row 16793, type 5) hangs on the caster `[code][table][capture]`.
3. With `stageFlags & 0x200`: at the position the cast recorded for the unit (`cast + 0x350`, the message's
   `SpellPositionA`), relative to that entry's platform (its `+0x18`). A unit with no entry gets nothing.
4. On the cast's target (1) of a spell whose `Spell4TargetMechanics.targetType` is 4, 7 or 8 (cast at a place): at the
   cast's position, turned as the unit stands (`unit + 0x11b0`) when there is one. It needs no unit.
5. Otherwise anchored to the unit's point.

The turn is about Y, by the yaw that goes with the position (the cast's at `cast + 0x170`, the entry's at its `+0x14`, or the
telegraph's) **plus half a turn** in 1 to 3 (`0x140544417`, `0x1405444db`, `0x14054460b`), so that +Z looks the way the yaw does; what
stands in for the point in 5 has the cast's yaw alone (`0x14054432c`). With `0x80` the turn faces the other unit instead, else with
`0x400` the cast's target: +Z toward where that unit stands (`unit + 0x11e0`), +X = up × Z, +Y = Z × X, when the two are
more than 1e-5 apart in x or z. An anchored effect also gets a turn and position, the cast's, but they stand in for the
point only (below), so `0x400` does nothing for it.

The unit's turn in 4 needs no half turn: its +Z is the way the unit faces already. The missiles tell
([spell-visuals-and-beams.md](spell-visuals-and-beams.md) §6.4.1): the ground's normal × the X axis at `unit + 0x11b0` has to
be negated to give the facing, so that X axis is the unit's left and Z = X × Y its facing.

Openstar (`cast_anim.rs` `world_place`) does the same: a yaw of 0 faces −Z there, so 1 to 4 turn by the yaw and half a turn, and 5
by the yaw alone. Until 2026-12-27 it left the half turn out, and the field of the Medic's Annihilation
(`Spell4` 41624, `stageFlags & 0x200`) lay behind the caster, outside its telegraphs. **PROVISIONAL**: whether the rows at
`unit + 0x11b0` hold the unit's size too is not traced, and they are taken as a turn alone.

**On a channel's pulses.** Nothing moves what is laid at a recorded position (§6.3), but each pulse is a Go of the same
cast that plays the stage 2 rows again (§2), at the places its own `positions_a` give: nothing keeps a row out while the
copy of an earlier pulse still lasts. `[capture]` The Medic's Annihilation (`Spell4` 41624: 3000 ms with a pulse every 500,
rows 42389 and 42390 of 3000 ms each) in the client: its squares grow denser for the 3 s of the channel and thin out over
the 3 s after it. Until 2026-12-31 Openstar laid it with the first pulse alone.

So the messages decide whether such a field stays or moves. Annihilation's should stay: its telegraphs
(`TelegraphDamage` 8928 and 8929, `telegraphDamageFlags` 0x4200, `targetTypeFlags` 8) are locked to the ground where the
cast put them ([telegraphs.md](telegraphs.md) §3, mode 4) for the whole channel `[table]`, so its pulses have to repeat the
place of the start, which lays each copy on the last `[inferred]`. Where they give the caster's place of the moment
instead, the field spreads along the way walked, in the client as in Openstar `[capture]`.

Those two telegraphs have no end of their own, so they last as long as the channel, 3 s `[table]`. They need an entry each
in `positions_b` (unit 0): with that list empty the client draws only the 500 ms ones of the spell that starts the channel
(`Spell4` 42892, `TelegraphDamage` 8920 and 8921) `[capture]`.

### 6.2 The placement (`FUN_14071e3f0`)

1. Anchored, and the unit's model has the point: the point's matrix in the world, the unit's size in it. With `0x80` and
   the other unit there it faces that unit's point, or where that unit stands if its model lacks the point, as above,
   keeping its size. Not anchored: the record's turn and position, the position (only) carried by the matrix of the unit
   `[0x58]`.
2. When the other unit exists, the turn is scaled by the **other** unit's size (`+0x12c4`). The size s is the length of
   the first row now.
3. The scale, then the rotations about Z, then X, then Y, in the model's own axes, each by the column of its name (`+0x204..+0x20c`
   from `0x14071ea73`).
4. With `VisualEffect.flags & 0x10` it is divided by s, so that the effect is `modelScale` in size, as in §5.
5. The offset, along the axes the model now has: at their size with `stageFlags & 0x2000`, in metres without.
6. With an attach mode and the other unit's model having its point at Q: moved by normalize(P − Q) times the unit's reach
   D (§5), toward Q (mode 1) or away (2). D leaves the unit's size out with flag 0x10. It is not turned again.

An anchored effect whose unit has no such point is dropped when it is due (`FUN_14071f2b0`): it plays nothing. One whose
unit had the point when it was made (the placement runs once then) and has gone since plays where the cast was.

**On a slope** (`FUN_14071f500`): the sequence's `groundAlignMode` (the M3 record's `u16` at `0x04`,
[launch-pads-and-model-poses.md](launch-pads-and-model-poses.md) §3.2) tilts it on the normal N of the ground looked for
from 0.5 above it, straight up when there is none. 2 keeps its X and makes Y the part of N square to it; 3 makes Y = N and
X = N × Z. Either way Z = X × Y, and each axis keeps its length. 0 and 1 leave it upright.

With flag 0x20 everything, place included, is turned by half a turn about the world's Y (`0x14071ed60`), before the offset. Openstar
does not do that: one row has it, `VisualEffect` 46304 of `Spell4Visual` 49792, on a telegraph `[table]`.

### 6.3 Its life

`FUN_14071f450` runs each frame. It waits for the delay and the model, then `FUN_14071f2b0` places the model, starts it as
§5's life tells, stands it on the slope and tints it. After that only one that is not anchored and has a unit `[0x58]` is
placed again, so that it goes with a platform; nothing else moves it, whatever its unit does. It ends as in §5. Its render
states are those of a model of its own (§5.1), with no parent for its particles.

**The opacity of a cast's visuals** (`cast + 0x1a4`, handed to type 5 too; vtable `+0x58`, `FUN_14071e3a0`) is 1 while the console
variable `spell.visualSuppression` is 0, its default. Above it only so many casts keep theirs (`FUN_1403f9d30`, each frame): first
those the player has a part in, whose caster is no player, the player, or one that hits the player (`FUN_140542f80`), then the others,
those with the lowest `cast + 0x1a8` first (`0x140542f50`); what is left goes to `spell.visualSuppressedAlpha`, 0 by default (`FUN_1403f9c60`, `FUN_140543240`). How the number follows
from the variable was not worked out `[unproven]`. Openstar has neither.

### 6.4 The data

`[data]` 4714 rows are of type 6. `modelAttachmentId` 9, `BASE` in `ModelAttachment.tbl`, is the point of 2944 of them:
the ground under the unit. Of the 1403 creature displays with a model under `Art\Creature` or `Art\Character`, 44 lack
it (sigils, swarms, invisible helpers), as do half of the other displays, mostly props. 618 rows name no point (0). By
`targetTypeFlags`, their `Spell4Visual` rows are on telegraphs (2784), the caster (2024), the target (1927), units hit
(1475) and the cast's position (404).

Crush (`Spell4` 32812) shows nothing of its own: its proxy 42297, which the server casts as a spell of its own at the
target, has the hand (`VisualEffect` 5749), a wave on the ground (7287) and the broken rock (7334), all on the target's
point 9, with flag 0x10. The hand stays upright (mode 1), the other two lie on the slope (3).

**Not built in Openstar**: the rows on telegraphs; the bones that follow the ground (bone flags `0x2100`,
[launch-pads-and-model-poses.md](launch-pads-and-model-poses.md) §3.3), which the three models of Crush have.

### 6.5 Type 2

Not a model: `FUN_1405767d0` makes it only for the unit the player controls, the vehicle it rides, or, when `data04` is
set, a player between `data03` and `data04` metres away. It plays `modelSequenceIdTarget00` on the camera's own model
([camera.md](camera.md) §8). `[code]`

## 7. Compared with the real client

- The ready stance (§4.1) against a recording of the real client: a Human male Esper with a psyblade casting
  Telekinetic Strike (32893, 1.25 s) with no target, on the same test server. The real client leaves the stance 4.3 to
  4.5 s after the cast starts, Openstar after 4.38 and 4.30 s (two casts). The stance in combat, moving in it and other
  units' were not compared.
- The weapon points' matrices (§4.2): the real client's screenshot of a Mordesh Medic on character select shows its
  resonators on the back at the size their point's 0.85 gives them.
- Telekinetic Strike (32893), Mind Burst (32809) and Crush (42297), offline on the client's own test map at the hour of
  the client's screenshots (`OPENSTAR_WORLD="1346 -3629.148 -910.995 -6216.758 -1.427"`): the swords' colours and the
  glow around them match within a few levels, the bird is gone at 0.95 s (0.9 in the client) and the hand at 0.9 s
  (before 1.1). The bird's rows name no sequence and play 150 once (`FUN_14071c0b0`: 0 becomes `0x96`; neither the unit's
  sequence nor the model's 1356 is looked at). Not matched: in the screenshots, each of its own cast, the swords are also
  rolled about their length by different amounts, which nothing in the model or the code read so far explains.
- Sequence ends `[data]`, over every `VisualEffect` type 5 row's model under `Art\FX` that carries particle effects
  (2606 models; 3823 of the 3999 distinct type 5 paths parse, 176 are missing): of the (model, sequence) pairs the
  rows play, 1030 play a sequence with the loop flag and 2240 one without (90 name one the model lacks), and 2668
  carry a blend time (150 ms in most), 602 none. Among the rows that last, 860 pairs loop with a blend (the old
  layer wraps under the new one at each end) and 1387 hold with one (the new one fades in over a held last frame).
  Of 262 birth paths, 261 have neither the birth nor the death looping.

Not compared with it: the change from a stand to a run (§4), drawing and sheathing but for the above (§4.2), the placement of §6.1,
the opacity tracks of an effect's own mesh (§5.1) and the crowd-control states' effects (§3.1).

Implemented in `openstar-rules` (`spell_visual`, `cc_visual` for the crowd-control states' effects, and
`locomotion` for the ready sequences), `openstar-client` (`cast_anim.rs`, `scene/actions.rs`, `scene/sheath.rs`, and
`spell_fx.rs` for types 5 and 6, with `particles.rs` for the effect models' particles).
