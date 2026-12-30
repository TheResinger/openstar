---
opcode: 0x0262
name: RegisterWorldUnit
direction: S2C
client_functions:
  read: FUN_140096fa0
  handler: FUN_1403d9760
  setup: FUN_140456960
  uses: FUN_1404586e0, FUN_14079ab90, FUN_140458fe0, FUN_14053da80, FUN_140480ed0, FUN_1404697a0, FUN_140459330, FUN_14045bcd0, FUN_1403dffa0, FUN_14047dcf0, FUN_14045ad90
  sub_readers: FUN_140095fb0, FUN_140080d30, FUN_140096750, FUN_140096850, FUN_1400966e0, FUN_140095ed0, FUN_140096c50, FUN_140096cc0, FUN_140096540, FUN_1400962d0, FUN_1400965c0, FUN_140096970, FUN_140096b50, FUN_140096be0, FUN_1400807f0, FUN_140096d30, FUN_140096db0, FUN_140096e20, FUN_140096e80, FUN_140096230, FUN_1400af930, FUN_1400961d0, FUN_1400ab890, FUN_140094bf0, FUN_140094aa0, FUN_140094890, FUN_1400946c0, FUN_1400945e0, FUN_140094970, FUN_140094a00, FUN_1400853f0, FUN_140096f80, FUN_140096f30, FUN_140080e80
status: partial
date: 2026-11-22
---

# 0x0262 RegisterWorldUnit (S2C)

Creates a unit when the first field is absent from the world index (`FUN_1403d9760` at `0x1403d9770` silently ignores `0x0262` if `unit_id` is already registered; always send [0x0355](0x0355-UnitDestroy.md) on AOI exit before re-registering a unit). For initial player entry and relogs, send the local player's `0x0262` before [0x019B](0x019B-AssignLocalPlayer.md) (using the same `unit_id`) and [0x025E](0x025E-CharacterInitialize.md), then send parent platforms/vehicles/mounts (`kinds 11, 3, 7, 9`) before attached riders/units; see [nameplate-placement.md](../rules/nameplate-placement.md) for the full spawn/relog/AOI ordering contract.

The table gives the top-level wire order. Variable bodies still require separate codec traces before generating a complete encoder.

| Bits | Name | Meaning |
|---|---|---|
| 32 | `unit_id` | World index key |
| 6 | `unit_kind` | Selects reader from table at `0x140c1ea30` |
| variable | `kind_body_08` | Kind-specific reader output |
| 8 | `unit_flags_80` | Bit 0 (`0x01`) sets `unit+0x2a8` (plays one-shot spawn/birth sequence `0x536`/`0x452` on `unit+0x16f0` in `FUN_140467f50` at `0x14046888c`, then cleared at `0x140468d5d`); bit 1 (`0x02`) zeroes the `0x0638` clock-estimator sample count (`*(u32 *)(unit+0xd5c) = 0`) in `FUN_1404586e0` after applying `entries_98` (does **not** set `unit+0x1070` movement state); bit 2 (`0x04`) enables vendor interaction (`unit+0x36d4`); bit 3 (`0x08`) unread by `FUN_140456960`; bit 4 (`0x10`) sets initial stealth via `vtable+0xb0` (`FUN_14047dcf0`, same state as [0x08F5](0x08F5-UnitStealth.md)); bit 5 (`0x20`) sets initial forced-hidden opacity flag (`unit+0x214` at `0x140457913`, same state as [0x08AC](0x08AC-UnitVisibility.md), ignored when `unit+0x16f0 == NULL`); bit 6 (`0x40`) sets `unit+0x1b0` (skips `1000 ms` spawn fade-in on `unit+0x16f0` in `FUN_140467f50` at `0x14046887b`); bit 7 (`0x80`) sets `unit+0x1b1` (skips `1000 ms` `GameFormula 485` despawn fade-out on `unit+0x16f0` in `FUN_1404550d0` at `0x1404552e1`; does **not** skip `0x140455b75` `CWorldProp` unbind) `[code]` |
| 5 | `count_81` | Count for entries read by `FUN_140096230` |
| variable | `entries_88` | |
| 32 | `spawn_server_time_ms` (`unknown_90`) | Initial `u32` server clock timestamp in ms (`pkt+0x90`), passed by `FUN_140456960` (`0x140457a28`) to `FUN_1404586e0` -> `FUN_14079ab90(unit + 0xd5c, spawn_server_time_ms, client_tick_ms)` (`0x14045871e`) **before** decoding `entries_98`. Seeds sample `#0` of the unit's [0x0638](0x0638-UnitCommands.md) clock-offset estimator (unless `unit_flags_80 & 0x02` resets `*(u32 *)(unit + 0xd5c) = 0` afterward). Must match the server's `SetTime` / `0x0638.server_tick` clock domain so in-process relogs do not skew movement/nameplate interpolation; see [nameplate-placement.md](../rules/nameplate-placement.md#61-mechanism-1-primary-relog-culprit-0x0262unknown_90-spawn_server_time_ms-clock-estimator-skew-across-in-process-relog-code) `[code]`. |
| 5 | `count_94` | Count for entries read by `FUN_1400af930` |
| variable | `entries_98` | |
| 8 | `count_a0` | Count for entries read by `FUN_1400961d0` |
| variable | `entries_a8` | |
| 7 | `count_b0` | Count for entries read by `FUN_1400ab890` |
| variable | `entries_b8` | |
| 9 | `count_c0` | Count of active aura / buff / cast records (`pkt+0xc0`), read by `FUN_140094bf0` (`0..511`) `[code]` |
| variable | `entries_c8` | `UnitActiveSpell[count_c0]` (`pkt+0xc8` -> `FUN_140458fe0` at `0x140457b39`): registers active auras/casts in `DAT_140c65b70+0x7a0`, creates `CBuff`/`CSpellEffect` target nodes (`FUN_14053da80`), and queues deferred stage-`2` `Spell4Visual` replay in `unit+0x16d8` until `unit+0x16e8` (`IModel*`) finishes loading (`FUN_140459330`); see [UnitActiveSpell](_STRUCTS.md#unitactivespell) and [spell-visuals-and-beams.md](../rules/spell-visuals-and-beams.md) `[code]` |
| 32 | `active_casting_id` (`unknown_d0`) | Active cast-bar `casting_id` (`pkt+0xd0` -> `FUN_1404697a0(unit, active_casting_id)` at `0x140457b45`, writing `unit+0x1600`; `0` = not currently showing a cast bar). Must match an `entries_c8` entry with `is_casting = 1` when spawning mid-cast `[code]` |
| 14 | `faction_id` | Effective faction; exposed by Lua `Unit:GetFaction()` |
| 14 | `initial_faction_id` | Used first when initializing the unit's two faction references |
| 32 | `tagger_unit_id` | Initial primary tagger world unit ID (`+0xdc` -> `unit+0x124` via `FUN_14045bcd0` at `0x1404578f0`; `0` = untagged; updated live by [0x093E](0x093E-UnitTaggerUpdate.md)) |
| 64 | `tagger_group_id` | Initial primary tagger 64-bit group ID (`+0xe0` -> `unit+0x128` via `FUN_14045bcd0` at `0x1404578f0`; `0` = none; updated live by [0x093E](0x093E-UnitTaggerUpdate.md)) |
| 2 + variable | `variant_e8` | Tag 0 (`FUN_1400853f0`) or 1 (`FUN_140096f80`), codec table at `0x140c1eb78` (vendor `Prerequisite.tbl` ID -> `unit+0x36d0`) |
| 2 + variable | `variant_f0` | Tag 0 (`FUN_1400853f0`) or 1 (`FUN_140096f30`), codec table at `0x140c1eb68` (world static-prop override -> `unit+0x1708` / `+0x1710`, **not** tag state) |
| 2 + variable | `variant_108` | Tag 0 (`FUN_1400853f0`) or 1 (`FUN_140080e80`), codec table at `0x140c1eb58` (`FUN_14045ad90` `unit+0x138` & `unit+0x140`) |
| 14 | `minimap_marker_id` | Explicit MiniMapMarker row ID; zero leaves the normal marker lookup in effect. Stored at unit+0x360C. |
| 17 | `display_info_id` | Creature2DisplayInfo row; zero clears the explicit display pointer |
| 15 | `outfit_info_id` | Creature2OutfitInfo row; zero clears the explicit outfit pointer |

## Nested records traced

Widths below are in wire order. A named reader identifies a nested body whose field layout is still open.

| Container | Bits or nested reader |
|---|---|
| `entries_88` | 5-bit `stat_id`, 2-bit tag (`FUN_140458140`). Tags 0, 1, 2 select `FUN_14007ab50` (32), `FUN_140080c60` (32), `FUN_14007a040` (32, 32). Key tag-`0` `stat_id`s: `0` = current health (`unit+0x40`), `10` = base level (`unit+0x38`), `11` = effective level (`unit+0x3c`), **`12` (`0x0c`) = initial posture/state (`unit+0x1b8 = unit+0x1bc = value`, e.g. `3` = Closed / `AP_State0_Idle` `1118` OFF, `4` = Open / `AP_State1_Idle` `1120` ON on `Door` `4`, `DestructibleDoor` `30`, and interactive `Simple` `10` props like STL Launch Pad `Creature2 31587`; see [0x093C](0x093C-UnitPostureStateUpdate.md), [doors-and-barriers.md](../rules/doors-and-barriers.md) & [launch-pads-and-model-poses.md](../rules/launch-pads-and-model-poses.md))**, `13` (`0x0d`) = initial `visual_or_emote_id` (`unit+0x1cc`), `15` (`0x0f`) = weapon sheath (`FUN_140482370`). |
| `entries_98` | [EntityCommand](_STRUCTS.md#entitycommand), including its 5-bit tag. |
| `entries_a8` | 8, 32, 32 |
| `entries_b8` | 7, 15, 14, 32 |
| `entries_c8` | [UnitActiveSpell](_STRUCTS.md#unitactivespell) (`FUN_140094bf0`): `u32 caster_unit_id`, `u32 target_unit_id`, `u32 casting_id`, `18b spell4_id`, `1b is_casting`, `u32 target_count` + [SpellTargetInfo](_STRUCTS.md#spelltargetinfo)`[]`, `u8 position_a_count` + [SpellPositionA](_STRUCTS.md#spellpositiona)`[]`, `u8 position_b_count` + [SpellPositionB](_STRUCTS.md#spellpositionb)`[]`. |
| `variant_e8` body | Tag 0 reads 1 bit (`FUN_1400853f0`). Tag 1 reads the 17-bit vendor prerequisite (`FUN_140096f80`, stored at `unit+0x36d0`). |
| `variant_f0` body | Tag 0 reads 1 bit (`FUN_1400853f0`). Tag 1 reads 64, 14 bits (`FUN_140096f30`: `u64 world_prop_guid` -> `unit+0x1708`, `14b prop_aux_id` -> `unit+0x1710`; binds a static `CWorldProp` in `CScene` `*(world+0x7248)+0x1410` via `vtable+0x138/+0x140` `FUN_140369aa0` -> `unit+0x16f8`, leaving `unit+0x16f0 == NULL`; see [doors-and-barriers.md](../rules/doors-and-barriers.md)). |
| `variant_108` body | Tag 0 reads 1 bit (`FUN_1400853f0`). Tag 1 reads 32, 18 bits (`FUN_140080e80`: `u32` passed to `FUN_14045ad90` -> `unit+0x138`, `18b` -> `unit+0x140`). |

`FUN_140094aa0` reads 32, 8, 8, 16, 4, then an 8-bit count of `FUN_140094890` records. That reader consumes 19, 32, 32, 32, and a 2-bit tag. Tag 0 reads one bit. Tag 1 calls `FUN_1400946c0`. The other tags are rejected.

`FUN_140094970` reads 32, 8, a vector of three 32-bit values, 32, 32. `FUN_140094a00` reads 16, 32, 8, a vector of three 32-bit values, 32, 32. Both use `FUN_1400a8a30` for the vector.

## Kind dispatch

`0x14009700f` rejects kind values 37 and above. The reader table at `0x140c1ea30` contains 64-bit pointers. Setup dispatch at `0x140456b21` adds the client image base to each 32-bit RVA at `0x1404580a8`. The third column is a branch inside setup, not a separate function.

| Kind (decimal) | Body reader | Setup branch |
|---|---|---|
| 0 | `0x140095fb0` | `0x140457247` |
| 1 | `0x140080d30` | `0x1404574de` |
| 2 | `0x140080d30` | `0x1404574de` |
| 3 | `0x140096750` | `0x14045725a` |
| 4 | `0x140080d30` | `0x1404574de` |
| 5 | `0x140080d30` | `0x1404574de` |
| 6 | `0x140080d30` | `0x1404574de` |
| 7 | `0x140096850` | `0x14045732d` |
| 8 | `0x140095fb0` | `0x140457247` |
| 9 | `0x140096750` | `0x140457414` |
| 10 | `0x140095fb0` | `0x140457669` |
| 11 | `0x140095fb0` | `0x140457247` |
| 12 | `0x140080d30` | `0x1404574de` |
| 13 | `0x140095fb0` | `0x140457247` |
| 14 | `0x140095ed0` | `0x14045767c` |
| 15 | `0x140096c50` | `0x1404576d3` |
| 16 | `0x140080d30` | `0x140457705` |
| 17 | `0x140096cc0` | `0x14045770e` |
| 18 | `0x140096540` | `0x1404574e7` |
| 19 | `0x140080d30` | `0x1404574de` |
| 20 | `0x1400962d0` | `0x140456be5` |
| 21 | `0x140080d30` | `0x140457fa7` |
| 22 | `0x1400965c0` | `0x140457610` |
| 23 | `0x140096970` | `0x140456f63` |
| 24 | `0x140096b50` | `0x140456b2e` |
| 25 | `0x140096be0` | `0x140456b92` |
| 26 | `0x1400807f0` | `0x140457fa7` |
| 27 | `0x140096d30` | `0x1404576a5` |
| 28 | `0x1400807f0` | `0x140457fa7` |
| 29 | `0x140095ed0` | `0x140456bd3` |
| 30 | `0x140080d30` | `0x1404574de` |
| 31 | `0x140096db0` | `0x140456bca` |
| 32 | `0x140095fb0` | `0x140457247` |
| 33 | `0x140080d30` | `0x1404574de` |
| 34 | `0x140096e20` | `0x140457729` |
| 35 | `0x140096e20` | `0x140457729` |
| 36 | `0x140096e80` | `0x14045773b` |

Kind 0 is the basic record-backed creature route: its setup branch forwards packet `+0x08` to the common creature-cache lookup (`0x140457932`). The cache's Creature2 input is established by the table initializer `0x1401f6b00` (literal `Creature2` at `0x140a7c5f0`), the row lookup `0x1401f6d60`, and the cache record builder `0x140483d20 → 0x140485490 → 0x1401f6d60`. Other kinds share parts of the route, so the lookup alone does not identify an exclusive on-wire kind. The simple kind-0 route needs no owner, player identity or custom model data.

## Basic creature candidate, kind 0

Kind 0 selects `FUN_140095fb0` at `0x140c1ea30` and setup branch `0x140457247`. Kinds 8, 11, 13 and 32 share the same body codec and setup branch. Kind 10 uses the same codec and the equivalent assignment at `0x140457669`. The choice of kind 0 for ordinary creature spawns still needs client validation.

| Bits | Type | Name | Evidence |
|---|---|---|---|
| 18 | bits | `creature_record_id` | `0x140095fde` reads it. Setup takes it from packet `+0x08` into R12D and passes it to the cached record lookup at `0x140457932`. The record supplies property defaults (`0x1404584dd`) and feeds model setup (`0x1404579fd`, `FUN_140458a40`). |
| 8 | i8 | `quest_objective_bit_index` | `0x140095fee` uses the byte reader `FUN_14006bec0`; `0x140457247` sign-extends it into unit `+0x35f8`. Use `-1` (`0xff`) for no indexed quest target. |

A nonzero record ID that the client cannot resolve causes the kind-0 setup to fail (`0x140457937..0x1404579dd`). Zero takes the alternate branch at `0x140457a6e`, so zero is unsuitable for testing the record-backed model path.

The constructor initializes unit `+0x35f8` to `-1` at `0x140454dc8`. The spell prerequisite path at `0x140398e73` skips the indexed check for that sentinel. Otherwise it passes the index to `0x140551730`; that resolves the active quest and reaches `0x140611680`, which resolves the objective slot, rejects indexes outside 0–31, and reads the bit `1 << index` from the objective state. Thus zero is a real bit index, not the absent value. S2C 0x093B can replace the index after spawn: its handler `0x1403dc280` writes the second 32-bit field to the same unit offset, ignoring the local player.

- **Kind `10` (`Simple`: Datacubes, Lore Props & Public Event Interactive Props, `0x140457669`) `quest_objective_bit_index` (`unit + 0x35f8`) & Transform Contract:**
  - **Lore / `DatacubeVolume` props (`FUN_1404a8180`):** `758` of `759` lore rows in `Creature2.tbl` (`datacubeId != 0` or `datacubeVolumeId != 0`) have `CreationTypeEnum == 10` and spawn via Kind `10` (`FUN_140095fb0`, storing sign-extended `i8 quest_objective_bit_index` into `unit + 0x35f8` at `0x140457671`) `[code][table]`. Standalone `datacubeTypeEnum == 0` Datacubes (`datacubeId != 0`, e.g. STL `37704..37706`) check `dcMgr + 0x3f0` first (`-1` or `0` both work), whereas partial `Chronicle` placements (`datacubeTypeEnum == 1`, `dcMgr + 0x410`) and **all `DatacubeVolume` Journal props (`datacubeVolumeId != 0`, `dcMgr + 0x430` — including 1-article volumes like STL `Creature2 37147` / `DatacubeVolume 34`)** test **`(1u << (unit->checklistIdx_35f8 & 0x1f)) & progress_bitmask`** (`0x1404a826f`, `0x1404a82db`). Passing `-1` (`0xff`) shifts by `31` and leaves `Activation 0x26` (`Datacube`) permanently enabled after collection; always send `0` on single-entry volumes and `0 .. N-1` on multi-placement rows (see [lore.md](../rules/lore.md)) `[code][table]`.
  - **`PublicEventObjective` checklist props (`PrerequisiteType 119` `FUN_1404a0650`):** Kind `10` props gated by `Creature2.prerequisiteIdAnimState` with `PrerequisiteType 119` (`0x77`, e.g. Stormtalon's Lair Launch Pad `Creature2 31587` under `Prerequisite 11436` -> `PublicEventObjective 559`, `count = 2`) also read **`unit + 0x35f8` (`0 .. count - 1`)** to test each prop's individual checklist bit for the orange pulse of a unit that can be used (`Activation 0x27`, `unit + 0x35c0 = 1`; [unit-highlight.md](../rules/unit-highlight.md)), while `entries_88` `stat_id = 12` (`3` = `AP_State0_Idle` `1118` OFF, `4` = `AP_State1_Idle` `1120` ON) drives the model sequence `[code][table]`.
  - **No client Y-clamp & full 3D `{ x = yaw, y = pitch, z = roll }` `SetRotation` on Kind `10` (`FUN_1405b5070`):** Because `unit_kind = 10` sets `unit + 0x133c = 0` (`0x1405b523d`), the client performs **no** terrain height clamping (`SetPosition.y` is used verbatim; for `CDI 26896` `PRP_Quest_JumpPad_001.m3` with `y_min = -0.5541 m`, send `y = y_floor + 0.5541 m` or `+0.35..+0.5541 m` on uneven sand) and **applies all three `SetRotation` (`type 14`) floats `{ x = yaw, y = pitch, z = roll }`** (`0x1405b5d08`). Always pass **`{ yaw_rad, 0.0f, 0.0f }`** for horizontal props — placing `yaw` in `y` pitches Kind `10` models diagonally into the floor! See [launch-pads-and-model-poses.md](../rules/launch-pads-and-model-poses.md) `[code][table]`.

### Faction

At `0x1404578c7`, setup passes packet `+0xd8` to `FUN_14045ac60`, seeding unit faction references at `+0x110` and `+0x118`. It then passes packet `+0xd4` to `FUN_14045ab70`, which sets or reuses the effective faction object at unit `+0x118`. The Lua binding for `Unit:GetFaction()` (`0x1406533d0`, registration table file offset `0xc593e0`) reads that object's ID at `0x140653421..0x140653433`. For an initial test where no distinction is needed, send the same valid faction ID in both fields.

> **Local-player `initial_faction_id` (`+0xd8`) and map-transfer `entries_98` note:**
> - When [0x019B AssignLocalPlayer](0x019B-AssignLocalPlayer.md) (`FUN_1403b5ad0`) runs on the local player unit, it copies `player + 0x110` (`initial_faction_id`) into `world + 0x1bf0`, which [0x0188 TaxiNodeList](0x0188-TaxiNodeList.md) and [0x0186 TaxiNodeUnlocked](0x0186-TaxiNodeUnlocked.md) read to filter Exile (`167`) vs Dominion (`166`) taxi nodes. Always pass the character's real faction in `initial_faction_id` and send `0x0262` + `0x019B` before `0x0188` `[code]`.
> - `0x019B` (`FUN_1403b5ad0` at `0x1403b5c05`) also **overwrites `world + 0x7260..+0x7268` (the 3D chunk-streaming center seeded by [0x00AD](0x00AD-WorldEntryPrepare.md)) with `player + 0x11e0..+0x11e8`**. On every world entry and map transfer (especially when teleporting out of water), the local player's `0x0262.entries_98` **must** contain `SetTime(spawn_server_time_ms)` (`type 0`), **`SetPosition(dest_pos, blend = 0)` (`type 2`) matching `0x00AD`**, `SetRotation({dest_yaw, 0.0f, 0.0f}, blend = 0)` (`type 14`, zeroing underwater pitch), `SetVelocity({0, 0, 0}, 0)` (`type 8`), `SetMove({0, 0, 0}, 0)` (`type 11`), `SetState(0x00000101)` (`type 24`, `Stationary | Grounded`, clearing `0x200 InWater` and `0x080 Pitch3DMode`), and `SetMode(0)` (`type 27`, `Land`), with no stale `SetPlatform` (`type 1`); see [map-transfers.md](../rules/map-transfers.md) `[code][table]`.

### Tag state (`+0xdc`, `+0xe0`), `Kind 36` (`Lockbox`), and why `variant_f0` is not tag state

- **Common tagger fields (`tagger_unit_id` `+0xdc`, `tagger_group_id` `+0xe0`):** `FUN_140096fa0` reads `32` bits at `+0xdc` (`0x140097355..0x140097365`) and `64` bits at `+0xe0` (`0x140097372..0x14009737c`). In `FUN_140456960` (`0x1404578e0..0x1404578f0`), both values are passed directly to `FUN_14045bcd0(unit, tagger_unit_id, tagger_group_id)`, writing `unit + 0x124` (`tagger_unit_id`) and `unit + 0x128` (`tagger_group_id`) — the exact same helper invoked live by [0x093E UnitTaggerUpdate](0x093E-UnitTaggerUpdate.md) (read by Lua `Unit:IsTagged` `FUN_1406612c0` and `Unit:IsTaggedByMe` `FUN_140661360`). Pass `0, 0` for untagged spawns.
- **`Kind 36` (`Lockbox`) `unit_ids` & ordering invariant with `FUN_14045bcd0`:** in `Kind 36` (`FUN_140096e80` -> setup branch `0x14045773b..0x140457815`), if `unit_count > 0` and `local_player != NULL`, setup searches `unit_ids[0 .. unit_count - 1]` for `local_player->unit_id` (`*(player + 0x08)`) and calls `FUN_1403dffa0(unit, found ? 1 : 0)` at `0x1404577e3`, writing `unit + 0x130` (`tagged_by_me`). However, `0x1404578f0` subsequently calls `FUN_14045bcd0(unit, tagger_unit_id, tagger_group_id)`, which **zeroes `unit + 0x130 = 0` (`0x14045bce9`) whenever `tagger_unit_id == 0 && tagger_group_id == 0`**. Therefore, to preserve `unit + 0x130 == 1` for authorized lockbox owners, the server must either populate a non-zero `tagger_unit_id` / `tagger_group_id` in `0x0262` or follow `0x0262` with [0x0183 UnitTaggedByMe](0x0183-UnitTaggedByMe.md) (`tagged_by_me = 1`).
- **`variant_f0` (`+0xf0`) is the world/dungeon static-prop binding (`CWorldProp`), not tag state `[code][table]`:** when `variant_f0` tag == `1`, `FUN_140096f30` reads `u64 world_prop_guid` (`+0xf8`) and `14b prop_aux_id` (`+0x100`). `FUN_140456960` stores them at `unit + 0x1708` and `unit + 0x1710` (`0x1404577fe..0x140457841`), skips normal `FUN_1404674c0` actor construction when `iVar5 == 0 && unit + 0x1708 != 0` (`0x140457a6e`, leaving `unit + 0x16f0 == NULL`), and binds the matching `CWorldProp` in `CScene` (`*(world + 0x7248) + 0x1410`) via `vtable + 0x138 / +0x140` (`FUN_140369aa0` -> `FUN_14043e900`, setting `unit + 0x16f8 = prop` and `unit + 0x16e8 = prop->GetModel()`; same registry used by [0x0228 CinematicActor](0x0228-CinematicActor.md)):
  - **Top-level `.area` `pORP` prop (`FUN_1403763a0`, `AreaPropDesc` `0x140b63160`)**: `world_prop_guid = (u64)(u32)area_prop_id`, `prop_aux_id = 0` (`AreaPropDesc::vt[+0x20] = 0x140001ba0` returns `0`).
  - **`.dgn` child prop (`FUN_140395240` -> `FUN_1402cd7b0` -> `FUN_140376790`)**: `world_prop_guid = (((u64)(dgn_child_id & 0x00ffffff)) << 32) | (u64)(u32)parent_area_prop_id`, `prop_aux_id = 0` (e.g. Stormtalon's Lair Blade-Wind hex barrier `dgn_child_id = 5485` inside parent `.dgn` `area_prop_id = 49347` -> **`world_prop_guid = 0x00156d0000c0c3`, `prop_aux_id = 0`**).
  - **Door / Boss Barrier Contract (`unit_kind = 4` `Door` / `30` `DestructibleDoor`)**: seed initial posture via `entries_88` **`stat_id = 12` (`0x0c`), tag `0`, `value = 3` (Closed, collision ON) or `4` (Open, collision OFF)**, transition live via [0x093C UnitPostureStateUpdate](0x093C-UnitPostureStateUpdate.md) (`state_enum = 4` to open, `3` to close), and **never send [0x0355 UnitDestroy](0x0355-UnitDestroy.md) on boss kill OR on `176 m` AOI exit**: `scene + 0x1410` stores `{ u32 bound_unit_id, CWorldProp* prop }` (`FUN_140369aa0`, `FUN_1403675c0`, `FUN_140367760`) so `0x0262` can pre-register doors instance-wide even before chunks stream in and seamlessly re-bind across chunk stream-out/in, whereas `0x0355` (`FUN_1404550d0` -> `FUN_140369aa0(..., 0)`) unconditionally re-enables collision (`FUN_1403790a0`) and snaps the barrier back to `0x45e` Closed (`FUN_140379330`) while `.area`/`.dgn` props remain visible out to `CScene`'s `640.0 m+` view distance (`0x140c42a10`). Keep `Door` units registered **instance-wide** in dungeons/raids/instances (and out to `>= 700–1024 m` in open world); see [doors-and-barriers.md](../rules/doors-and-barriers.md) `[code][table]`.

### Minimal kind-0 spawn

The smallest record-backed candidate from static setup is a fresh nonzero unit ID, kind 0, a nonzero resolvable Creature2 ID and objective index `-1`. Set the common flags, unknown scalars and array counts to zero, and encode all three required unions as tag 0 plus a zero body bit. There is no requirement in this setup branch for nonzero faction IDs, a separate display ID, or nonempty position, rotation or stat arrays. This candidate has not been run in the client and is not a demonstrated minimum for a visible model; it also omits health and position.

For a visible, living NPC at a chosen location, supply these fields:

| Needed value | Encoding and client evidence |
|---|---|
| Position & spawn clock | `spawn_server_time_ms` (`+0x90`) + `entries_98`: [EntityCommand](_STRUCTS.md#entitycommand) type 0 `SetTime(spawn_server_time_ms)` followed by type 2 `SetPosition` with the world position vector and **`blend = 0`**. `0x140457a28 → 0x1404586e0` first calls `FUN_14079ab90(unit + 0xd5c, spawn_server_time_ms, client_tick_ms)` at `0x14045871e` and then dispatches `entries_98` at `0x140458761` (starting its cursor at `client_tick_ms`, `0x1404586f6`) before pushing the transform to `sceneObj + 0xb0` (`FUN_1405b4f50 → FUN_1405b5070 → FUN_1405b82a0`). Always set `spawn_server_time_ms` to the same server ms clock sent in `SetTime` and [0x0638](0x0638-UnitCommands.md) `server_tick` (or set `unit_flags_80 & 0x02` on timeless static props) and use `blend = 0` on spawn so units and nameplates do not blend from `{0, 0, 0}` or skew across relogs; see [nameplate-placement.md](../rules/nameplate-placement.md) `[code]`. |
| Rotation | `entries_98`: type 14 `SetRotation` **`{ x = yaw_rad, y = 0.0f, z = 0.0f }, blend = 0`** (`FUN_1401b3170`: `x` is yaw `atan2f(-fx, -fz)`, `y` is X-axis pitch, `z` is Z-axis roll; `y` and `z` are ignored on `unit_kind = 0/20` where `unit + 0x133c == 1` but applied directly on `unit + 0x133c == 0` kinds such as `Simple 10`, `Door 4`, `Platform 11`) — or type 21 `SetRotationDefaults` if spawning mid-path. A nonzero rotation is not required `[code]`. |
| Locomotion defaults (mobile NPCs) | `entries_98`: append `SetVelocityDefaults(0)` (`type 10`), `SetMoveDefaults(0)` (`type 13`), and `SetStateDefault(0)` (`type 26`) — plus `SetMode` (`type 27`) if `mode != 0` (`1` Swim, `2` Hover, `3` Fly). `CUnit::CUnit` (`FUN_140454380`) zeroes `unit + 0x1070 = 0`, so omitting Channel `6` causes later `0x0638` path/spline commands to idle-slide unless `SetState`/`SetStateDefault` is sent; seeding `10, 13, 26` at spawn lets subsequent `0x0638` `SetPositionPath` updates play walk (`3 m/s`) / run (`8 m/s`) and auto-return to idle on arrival. For armed humanoid NPCs patrolling out of combat, also include `entries_88` stat ID `15` (tag `0`, value `1`) to set sheathed bits `unit + 0x1428 = unit + 0x142c = 0x3f` (`FUN_140482370`). See [locomotion.md](../rules/locomotion.md) `[code]`. |
| Current health | `entries_88`: stat ID 0, tag 0, 32-bit positive health. Dispatch at `0x1404581f1` selects `0x1404581fe` and writes unit `+0x40`. Kind 0 checks that field at `0x140457bc5`; zero takes the dead branch. |
| Level | `entries_88`: stat ID 10, tag 0, 32-bit level. The handler stores it at unit `+0x38` (`0x140458295`). ID 11 writes the second level at `+0x3c` (`0x14045829d`); omit it unless overriding the reported level. |
| Max health | Use a health property override if the Creature2-derived defaults differ from server health. `entries_a8` feeds property overrides at `0x1404588b3`; [0x093A](0x093A-UnitProperties.md) can also update them after spawn. |
| Display | Provide a valid common-tail `display_info_id` for a first model test. Kind 0 has no display field in its own body. The lookup at `0x140458a7e` reads **Creature2Difficulty**, not an appearance row; it does not replace the common-tail display input. |
| Faction | Pass the same valid ID in both 14-bit fields unless the spawn needs separate initial and effective factions. Otherwise the client may show the wrong disposition even though the setup proceeds. |

### Reproducible display test candidate

Use Creature2 **24696**, Feraltooth Pumera (levels 8–9, faction
1404). Its display group 24475 resolves via
Creature2DisplayGroupEntry **21901** to Creature2DisplayInfo
**21888**, whose asset path is `Art\Creature\Pumera\Pumera.m3`.
This join distinguishes the ID to send from the display group ID
and the Creature2 record ID. Faction2 row 1404 exists.

With a fresh unit ID and a test position on visible terrain, send
kind 0, creature 24696 and objective index `-1`. Use two
`entries_88` records: health (ID 0, tag 0, value 1) and level
(ID 10, tag 0, value 8). Use one `entries_98` record: type 2
position with blend clear. Set both factions to 1404 and the
explicit display to 21888. Leave the other numbers and counts
zero and include all three tag-0 union bodies. These choices
produce a 529-bit body before any framing or end padding
(349 base bits + 2 × 39 stat bits + 102 command bits).
They are a static test candidate, not observed retail defaults.

For a negative control, send the same specimen under a distinct
unit ID with only `display_info_id = 0`. If the unit is indexed but
the model is absent, that separates acceptance of kind 0 from
the explicit display requirement. The native source alone does not prove whether either specimen renders.
A 2026-11-17 real-client session gives a scoped runtime cross-check
below.

The specimen encodes to a 67-byte unframed body; `display_info_id`
is the 17 bits starting at bit offset 497, and the 7 unused high
bits of the final byte are zero.

### Common display and outfit records

The reader writes the last three fields to packet offsets +0x114, +0x118 and +0x11C at `0x140097461`–`0x1400974a3`. Before selecting the kind-specific setup branch, `0x140456a80`–`0x140456aa7` passes +0x118 to `FUN_14047c210` and +0x11C to `FUN_14047c320`. The setters resolve rows through `FUN_1401f8b20` (Creature2DisplayInfo) and `FUN_1401f93a0` (Creature2OutfitInfo) and store the pointers at unit+0xD08 and +0xD10. The table names are in the lookup descriptors at `0x140a69de8` and `0x140a69e58`.

This is also the source of the display pointer read by the [mount speed calculation](_MOUNTS.md#speed-evidence). The difficulty lookup `FUN_1401f64e0` uses the descriptor at
`0x140a69bf0`, whose name pointer at `0x140adcd68` reads
`Creature2Difficulty`; its output is unit +0x100, not +0xD08.
The presentation builder called from kind-0 setup reads the
explicit display row at `0x14046761f` and its model inputs
starting at row +0xC0. A null display pointer skips that input
array; whether another input suffices for a visible kind-0 model
remains unverified. The movement helper falls back to its built-in
bases when unit +0xD08 is null.

### Death and removal

- To leave a corpse, keep the unit registered. [0x0937](0x0937-UnitHealth.md) with health 0 and `dead_at_zero = 1` marks the non-player unit dead through `FUN_14045ec90`; [0x088C](0x088C-UnitDeathState.md) is the explicit dead/alive update and reaches the same death-state path.
- For despawn or out-of-range removal, send [0x0355](0x0355-UnitDestroy.md): unit ID and a one-bit flag, zero for kind 0. `0x1403d98f0 → 0x1403d9590` drops the unit from the world index and clears targeting as appropriate.
- [0x08A5](0x08A5-UnitDestroyedByEvent.md) is an event-and-removal alternative; `0x1403db050` also calls `0x1403d9590` for a known unit. It does not leave a lootable corpse.

## Vehicles, mounts, and taxis: kinds 3, 7, and 9

### Kinds 3 (Vehicle) and 9 (Taxi): `FUN_140096750`

Kinds `3` and `9` share body reader `FUN_140096750` and use setup branches `0x14045725a` (kind 3) and `0x140457414` (kind 9):

| # | Bits | Type | Name | Evidence |
|---|---|---|---|---|
| 0 | 18 | bits | `creature_record_id` | `Creature2.tbl` ID, forwarded to `0x140457932` (`CreationTypeEnum == 3` for vehicles, `9` for taxis). |
| 1 | 14 | bits | `unit_vehicle_id` | `UnitVehicle.tbl` ID (`FUN_140248240`), stored as row pointer at `unit + 0xb8`. Kind 3 additionally initializes vehicle turret/seat state (`unit + 0x1a8`); kind 9 relies on `unit + 0xb8` (`vehicleTypeEnum == 5`, `soundEventIdTakeoff` `+0x64`, `soundEventIdLanding` `+0x68`). |
| 2 | 3 | bits | `passenger_count` | Number of inline passenger entries (`0..7`). |
| 3 | `count × 37` | array | `passengers` | Per entry (`FUN_1400966e0`): `2` bits `seat_type` (`0` pilot, `1` passenger, `2` gunner), `3` bits `seat_index`, `32` bits `rider_unit_id`. |

Both setup branches insert each passenger entry into `unit + 0x190` (`count` at `unit + 0x198`) and, if `rider_unit_id` is already registered, write `rider + 0xc0 = unit_id`, `+0xc4 = seat_type`, `+0xc8 = seat_index` and call `FUN_14039e4d0(rider, rider)` (without firing Lua `"Mount"(true)`). Spawning with `passenger_count = 0` and attaching the rider via [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md) updates both sides and also fires `"Mount"(true)`.

Verified taxi candidates from `Creature2.tbl` / `UnitVehicle.tbl` (`CreationTypeEnum == 9`, `vehicleTypeEnum == 5`, `numberPassengers == 1`, `seat_type = 1, seat_index = 0`; see [_TAXI.md](_TAXI.md#41-takeoff-packet-sequence-codetableinferred)):
- **DTA Dropship:** `creature_record_id = 6578`, `unit_vehicle_id = 335` (`soundEventIdTakeoff = 60621`, `soundEventIdLanding = 60620`), `faction_id = initial_faction_id = 219`, `display_info_id = 22110`, `outfit_info_id = 7617`.
- **World Taxi Speeder:** `creature_record_id = 37280`, `unit_vehicle_id = 335`, `faction_id = initial_faction_id = 219`, `display_info_id = 27805`, `outfit_info_id = 0`.
- **Settler Hover Taxi:** `creature_record_id = 26671` (or `36244`), `unit_vehicle_id = 473`, `faction_id = initial_faction_id = 219`, `display_info_id = 29207`, `outfit_info_id = 0`.

### Kind 7 (Mount): `FUN_140096850`

Kind `7` selects body reader `FUN_140096850` (`0x140096884..0x140096932`) and setup branch `0x14045732d`:

| # | Bits | Type | Name | Evidence |
|---|---|---|---|---|
| 0 | 18 | bits | `creature_record_id` | `Creature2.tbl` ID (`CreationTypeEnum == 7`, `+0x00`). |
| 1 | 14 | bits | `unit_vehicle_id` | `UnitVehicle.tbl` ID (`FUN_140248240`, `+0x04`), stored at `unit + 0xb8` (wire field 1 precedes `owner_unit_id`). |
| 2 | 32 | u32 | `owner_unit_id` | Mount owner unit ID (`+0x08`), stored at `unit + 0x2b0` (`param_1 + 0x56` in `FUN_140456960` at `0x14045732d`). |
| 3 | 3 | bits | `passenger_count` | Number of inline passenger entries (`0..7`, `+0x0c`). |
| 4 | `count × 37` | array | `passengers` | Same `{2b seat_type, 3b seat_index, u32 rider_unit_id}` entry format (`FUN_1400966e0`, `*(+0x10)`), inserted into `unit + 0x190` (`param_1 + 0x32`) and linked onto `rider + 0xc0..+0xc8` via `FUN_14039e4d0` (required at `(0, 0)` — or via [0x086F](0x086F-VehiclePassengerAdd.md) — so `FUN_1405b45e0` applies the rider's `MountSpeedMultiplier` `prop 191`). |

### Remaining kind body codecs (`0x140c1ea30`)

All remaining entries in the 37-slot reader table (`0..36`) decode as follows:

- **Kinds `1, 2, 4, 5, 6, 12, 16, 19, 21, 30, 33`** (`FUN_140080d30`): `18` bits `creature_record_id`.
- **Kinds `14, 29`** (`FUN_140095ed0`): `18` bits `creature_record_id`, `32` bits `aux_u32` (for kind `14`, remaining lifetime in ms).
- **Kind `15`** (`FUN_140096c50`): `14` bits `world_socket_id`, `15` bits `plug_or_aux_id`, `6` bits `flags`.
- **Kind `17`** (`FUN_140096cc0`): `18` bits `creature_record_id`, `2` bits `field_4`, `14` bits `field_8`.
- **Kind `18` (Loot)** (`FUN_140096540`): `18` bits `creature_record_id`, `32` bits `static_id`, `32` bits `count`, `4` bits `loot_item_type`.
- **Kind `22`** (`FUN_1400965c0`): `wstring` `name`, `8` bits `entry_count`, then `entry_count` entries of `{2b kind, Vector3 pos_a, Vector3 pos_b, f32 param}`.
- **Kind `23` (Humanoid / Non-Player Character)** (`FUN_140096970`): `64` bits `character_id`, `14` bits `realm_id`, `wstring` `name`, `5` bits `race`, `5` bits `class`, `2` bits `sex`, `64` bits `guild_id`, `wstring` `guild_name`, `4` bits `guild_type`, `5` bits `count_54`, `count_54 × 64` bits `words_58`, `6` bits `count_60`, `count_60 × 32` bits `words_68`, `14` bits `title_id`.
- **Kind `24`** (`FUN_140096b50`): `18` bits `creature_record_id`, `32` bits `owner_unit_id`, `15` bits `aux_15b`, `wstring` `custom_name`.
- **Kind `25`** (`FUN_140096be0`): `18` bits `creature_record_id`, `32` bits `owner_unit_id`, `15` bits `aux_15b`.
- **Kinds `26, 28`** (`FUN_1400807f0`): `1` bit `unused_bit`.
- **Kind `27`** (`FUN_140096d30`): `18` bits `creature_record_id`, `32` bits `owner_unit_id`, `wstring` `custom_name`.
- **Kind `31`** (`FUN_140096db0`): `18` bits `creature_record_id`, `32` bits `aux_4`, `32` bits `aux_8`.
- **Kinds `34, 35`** (`FUN_140096e20`): `18` bits `creature_record_id`, `14` bits `aux_14b`.
- **Kind `36` (`Lockbox`)** (`FUN_140096e80`, setup `0x14045773b`): `18` bits `creature_record_id`, `16` bits `unit_count`, `unit_count × 32` bits `unit_ids` (authorized player unit IDs; sets `unit + 0x130 = 1` via `FUN_1403dffa0` if `local_player->unit_id` is listed — requires non-zero `tagger_unit_id`/`tagger_group_id` or post-spawn [0x0183](0x0183-UnitTaggedByMe.md); see above).

Also in `entries_c8` (`FUN_140094bf0` -> `FUN_140094aa0` -> `FUN_140094890`), tag `1` invokes `FUN_1400946c0`, which decodes `32, 32` bits plus an `8`-bit count of `FUN_1400945e0` records (`32, 32, 32` bits each).

## Player candidate, kind 20 (0x14)

Kind 20 selects reader `FUN_1400962d0` and setup branch `0x140456be5`. The setup applies the name, requires nonzero values at packet offsets `0x08` and `0x10`, then calls the character-data and world-registration paths. This is the player candidate. The client copies race and sex into the inputs to its character appearance lookup. Class resolves separately via the Class table. The model load still needs runtime verification.

| # | Bits | Type | Name |
|---|---|---|---|
| 0 | 64 | u64 | `character_key_08` |
| 1 | 14 | bits | `unknown_10` |
| 2 | variable | wstring | `name_18` |
| 3 | 5 | bits | `race` |
| 4 | 5 | bits | `class` |
| 5 | 2 | bits | `sex` |
| 6 | 64 | u64 | `unknown_30` |
| 7 | 8 | u8 | `count_38` |
| 8 | 32 × count_38 | u32[] | `words_40` |
| 9 | variable | wstring | `string_48`: the guild tag, passed at `0x140456e72` to `FUN_14045b940` (`unit + 0x90`, `Unit:GetGuildName`; as [0x04AE](0x04AE-UnitGuildNameplateChanged.md) sets it) |
| 10 | 4 | bits | `unknown_50`: the guild type (`unit + 0x98`, `Unit:GetGuildType`) |
| 11 | 5 | bits | `count_54` |
| 12 | 64 × count_54 | u64[] | `words_58` |
| 13 | 6 | bits | `count_60` |
| 14 | 32 × count_60 | u32[] | `words_68`: the `f32` bits of how the player's face differs from its model, copied to `unit + 0xd28` at `0x140456eeb` ([character-customization.md](../rules/character-customization.md) §4.4) |
| 15 | 3 | bits | `unknown_70`: the unit's PvP flags, stored to `unit + 0x15a8` at `0x140456f3a` (`MOV EAX, [RBX + 0x70]`; the field 0x08BD UnitPvpFlagsUpdate sets: bit 0 flagged, bit 1 forced) |
| 16 | 8 | u8 | `unknown_74`: the unit's premium tier (`unit + 0x1b2`, `Unit:GetPremiumTier` `FUN_140662110`; `0xff` is stored as `0`) |
| 17 | 14 | bits | `title_id` (`unknown_78`) |

The three identifiers are at packet offsets `0x20`, `0x24` and `0x28`. Pass the selected character's actual values. Zero-filled identity fields at `0x08` or `0x10` are rejected. Zero-filled race, class and sex reach their lookup paths, but the trace does not show that this produces a model. The loading gate needs the model at unit offset `0x16e8`.

The same setup also fills the unit's identity: `FUN_14045b030` sets the name from `name_18` (empty: text `0x6c` "Unknown"; shown through text `0x9160f` `$n(unit)` at `unit + 0x10`, `Unit:GetName` `FUN_140651bd0`); `race` goes to `unit + 0xd8` and `+0xe8` (`Unit:GetRaceId` `FUN_14064a080`; above 17 the unit is rejected); `class` to `unit + 0xdc` through `FUN_14045a8b0` (`Unit:GetClassId` `FUN_14064a1a0`); `sex` to `unit + 0x34` and `+0xec` (`Unit:GetGender` `FUN_14064a200`; above 3 the unit is rejected) `[code]`.

Field 17 (`unknown_78`, 14 bits read at `param_3 + 0x70` in `FUN_1400962d0`) is passed at `0x140456be5` (`case 0x14` of `FUN_140456960`) directly to `FUN_14045b6f0(unit, title_id)`, setting `unit + 0x168` (`CharacterTitle.tbl` ID, `0` = no active title) **without** firing Lua `"PlayerTitleChange"`. Always seed an entering player's active title via `unknown_78` rather than sending [0x0189 UnitTitleUpdate](0x0189-UnitTitleUpdate.md) during the world-entry burst (`Nameplates.lua` registers `"PlayerTitleChange"` in `OnDocumentReady()` before `OnRestore(Character)` populates `self.unitPlayer`, so an entry-time `0x0189` crashes `Nameplates.lua:1213`) `[code][table]`.

The setup at `0x14045787b–0x140457881` copies +0x114 to unit+0x360C. The same field is updated by [0x088A](0x088A-UnitMiniMapMarkerChanged.md). `FUN_14047a890` returns this explicit marker when nonzero; the Lua getter resolves it through `FUN_140217440`, whose table descriptor names `MiniMapMarker`.

## Real-client fixture cross-check (2026-11-17)

**PROVISIONAL** (the session's logs and payloads are not kept in this
repository): kind-0 specimens sent to an unmodified client with display 0 registered as named
NonPlayer units with screen positions but drew no model; display
21888 drew the Pumera. The injection log records the first pair
at 11:02:26.611 and 11:02:34.207 and two subsequent pairs.
This is a reported visual result, not an independently repeated
session.

The six payloads sent were all 67 bytes, with the same
Creature2, stat, faction, union and command choices described above;
they differed only in unit ID, position and display. The first pair
had identical positions and differed only in unit ID and display.

This gives an accepted, visible specimen. It does not prove the absolute minimum accepted
packet: the smaller zero-stat/zero-position candidate has not
been exercised. The zero-display unit's successful registration
must not be described as successful rendering.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140074afe`, `FUN_140096fa0`, `0x140c1ea30` [37], `FUN_140456960`) confirmed the top-level layout, nested record readers, Kind 0, Kinds 3/9, and Kind 20, and corrected two errors in place:
1. **Kind 7 (`FUN_140096850`, Mount) wire order:** `14`-bit `unit_vehicle_id` (`+0x04`) precedes `32`-bit `owner_unit_id` (`+0x08`) on the wire (`0x140096884..0x140096932`); the previous draft had those two fields reversed.
2. **Vehicle/mount passenger entry reader address:** corrected `FUN_1400966c0` -> `FUN_1400966e0` in Kinds 3, 7, and 9.
Also documented all remaining kind body readers across `0..36` and `FUN_1400946c0` / `FUN_1400945e0`, and identified `spawn_server_time_ms` (`+0x90` -> `FUN_14079ab90` at `0x14045871e`), `entries_c8` (`UnitActiveSpell` in `FUN_140458fe0` -> `FUN_14053da80` + `unit+0x16d8` deferred `FUN_140541130` visual replay), `active_casting_id` (`+0xd0` -> `FUN_1404697a0` `unit+0x1600`), `tagger_unit_id` (`+0xdc`), `tagger_group_id` (`+0xe0`), `Kind 36` `unit_ids` (`FUN_1403dffa0`), `variant_f0` (`unit+0x1708/+0x1710` world-prop override), and `variant_108` (`FUN_14045ad90` `unit+0x138` + `unit+0x140`). Left `status: partial` because `entries_b8` and several kind-specific subfields remain unproven.
