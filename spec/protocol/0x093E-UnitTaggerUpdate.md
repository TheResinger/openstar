---
opcode: 0x093E
name: UnitTaggerUpdate
direction: S2C
client_functions:
  read: FUN_140097f70
  handler: world dispatcher case 0x1403ed98f -> FUN_14045bcd0
  uses: FUN_1403d90d0, FUN_1406612c0, FUN_140661360, FUN_140482450, FUN_14045bac0, FUN_14045bd30, FUN_140479560, FUN_140609d70, FUN_14062d3f0, FUN_14046c300
status: derived
date: 2026-11-20
---

# 0x093E UnitTaggerUpdate (S2C)

Updates a non-local-player world unit's primary tagger unit ID (`unit + 0x124`) and tagger party/raid group ID (`unit + 0x128`) via `FUN_14045bcd0`, automatically clearing the per-viewer `tagged_by_me` flag (`unit + 0x130 = 0`) when both tagger IDs are `0`, and marks the unit's activation state dirty (`unit + 0x18a8 = 1`) `[code]`.

**Where in the flow:** in world (Level 1+): broadcast to witnesses in AOI when a creature or world object is tapped on first qualifying hit (`tagger_unit_id != 0` and/or `tagger_group_id != 0`), when the tagger's group state changes mid-fight, or when the unit evades/leashes/resets (`tagger_unit_id = 0, tagger_group_id = 0`). Initial tag state on unit spawn is carried inline in [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) (`tagger_unit_id` at `+0xdc`, `tagger_group_id` at `+0xe0`), and per-viewer co-tag / multi-owner credit without changing the primary tagger is set by [0x0183 UnitTaggedByMe](0x0183-UnitTaggedByMe.md) (`unit + 0x130`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs and the local player (`*(world + 0x78)`) are ignored `[code]` |
| 1 | 32 | u32 | `tagger_unit_id` | primary tagger world unit ID (`+0x04` -> `*(u32 *)(unit + 0x124)`; `0` = no individual unit tagger) `[code]` |
| 2 | 64 | u64 | `tagger_group_id` | primary tagger 64-bit party/raid group ID (`+0x08` -> `*(u64 *)(unit + 0x128)`, matched against `local_player + 0x18a0` from [0x0936 UnitGroupChanged](0x0936-UnitGroupChanged.md); `0` = ungrouped / no group tagger) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `u64` = 64-bit unsigned integer (`FUN_14006c120`). Total payload is `128` bits (`16` bytes, no padding).

## Behaviour

- **World dispatch (`0x1403ed98f..0x1403ed9bd` in `FUN_1403ec6a0`):**
  1. Looks up `unit = FUN_1403d90d0(world, unit_id)` (`0x1403ed98f..0x1403ed99c`); returns immediately if `unit == NULL`.
  2. Guards against the local player (`CMP qword ptr [RSI + 0x78], RAX; JZ 0x1403ec71b` at `0x1403ed9a2..0x1403ed9a6`), ignoring `0x093E` if `unit` is `*(world + 0x78)` `[code]`.
  3. Calls `FUN_14045bcd0(unit, tagger_unit_id, tagger_group_id)` (`0x1403ed9ac..0x1403ed9b6`) `[code]`.
- **`CUnit::SetTagger` (`FUN_14045bcd0`, `0x14045bcd0..0x14045bd23`):**
  - Stores `*(u32 *)(unit + 0x124) = tagger_unit_id` (`0x14045bcd3`) and `*(u64 *)(unit + 0x128) = tagger_group_id` (`0x14045bcd9`) `[code]`.
  - **Untag auto-clear of `+0x130` (`0x14045bce0..0x14045bce9`):** if `tagger_unit_id == 0 && tagger_group_id == 0`, writes `*(u32 *)(unit + 0x130) = 0` (`tagged_by_me`), clearing all three tag fields at once. When either `tagger_unit_id` or `tagger_group_id` is non-zero, `unit + 0x130` is left unchanged `[code]`.
  - Sets `*(u32 *)(unit + 0x18a8) = 1` (`0x14045bcf7`), causing the next frame's `FUN_140459330` -> `FUN_14046c300` pass to recompute the unit's 102-slot activation table (`FUN_140479560`) and emit Apollo event `UnitActivationTypeChanged(unit)` if its primary interaction slot changed `[code][lua]`.
  - Emits no dedicated tag-change Lua event; `Nameplates.lua` (`ColorNameplate`, line 653) and `TargetFrame.lua` (line 613) poll `Unit:IsTagged()`, `Unit:IsTaggedByMe()`, and `Unit:IsSoftKill()` every frame `[code][lua]`.
- **Downstream client readers of `unit + 0x124`, `+0x128`, and `+0x130` (exhaustive across `WildStar64.exe`):**
  1. **Lua `Unit:IsTagged()` (`FUN_1406612c0`, `0x140c5b740`):** returns `false` unconditionally when `unit->creatureDef != NULL && (unit->creatureDef->flags_90 & 0x40000000) != 0` (`Creature2.flags & 0x40000000`, open-tag world boss / public event mob); otherwise returns `tagger_unit_id != 0 || tagger_group_id != 0` (does **not** test `unit + 0x130`) `[code][table][lua]`.
  2. **Lua `Unit:IsTaggedByMe()` (`FUN_140661360`, `0x140c5b750`):** returns `true` iff `unit + 0x130 != 0`, `tagger_unit_id == local_player->unit_id` (`player + 0x08`), or `(tagger_group_id != 0 && tagger_group_id == local_player->group_id)` (`player + 0x18a0`) `[code][lua]`.
  3. **`CUnit::IsTaggedByOther` (`FUN_140482450`):** returns `1` iff `(def == NULL || !(def->flags_90 & 0x40000000))` AND `(tagger_unit_id != 0 || tagger_group_id != 0)` AND `unit + 0x130 == 0` AND `tagger_unit_id != player->unit_id` AND `(tagger_group_id == 0 || tagger_group_id != player->group_id)` `[code]`.
  4. **Nameplate & TargetFrame colours (`FUN_14045bac0` backing `Unit:GetNameplateColor` `FUN_140656630`, `Nameplates.lua:653`, `TargetFrame.lua:613`):** on live `unit_kind == 0` creatures, `FUN_14045bac0` returns hostile red `(1.0, 0.0, 0.0, 1.0)` (`0x140c46b90`) immediately if tagged by me/my group (`0x14045bb1c..0x14045bb56`, even on `Neutral` creatures), or tapped grey `(0.66, 0.66, 0.66, 1.0)` (`0x140c47010`) when `FUN_14045bd30(unit) != 0` (`CUnit::IsHardKill`, i.e. `not unit:IsSoftKill()`) AND `FUN_140482450(unit) != 0` `[code][lua]`.
  5. **World interaction gating (`FUN_140479560` at `0x1404796ec` & `0x1404798ec`):** when `FUN_140482450(unit) != 0`, returns early at `0x1404796f3` before evaluating creature/node/prop activations (`Interact`, `Harvest`, `Collect`, quests, paths, services), blocking non-taggers from interacting with a tapped unit `[code]`.
  6. **Corpse callouts (`FUN_140609d70` at `0x140609e0b..0x140609e65`) & combat loop audio (`FUN_14062d3f0` at `0x14062d423..0x14062d45a`):** `FUN_140609d70` checks `+0x130 / +0x124 / +0x128` on dead units (`unit + 0x250 != 0`) to gate corpse callouts `0x59`/`0x5a` to eligible taggers, and `FUN_14062d3f0` plays `Creature2.soundCombatLoopId` when a live in-combat creature is tagged by the player or the player's group even while targeting another tank `[code][table]`.

See [rules/creature-presentation.md](../rules/creature-presentation.md#34-faction-resolution-disposition-colours-affiliationtitles-and-tagging-codetablelua) and [_COMBAT.md](_COMBAT.md#creature-engagement-and-leaving-combat) for server send timing (first hit, group changes, evade reset, and corpse persistence until [0x0355 UnitDestroy](0x0355-UnitDestroy.md)).

## Confidence and open questions

- **High confidence (`[code][table][lua]`):** S2C registration (`0x140074ffd..0x140075029`), 128-bit `{u32, u32, u64}` wire layout (`FUN_140097f70`), world dispatch (`0x1403ed98f`), `FUN_14045bcd0` writes to `unit + 0x124 / +0x128` plus `+0x130` zero-clear on `{0, 0}`, and all six client readers.
- **Unproven from client binary alone (`[unproven]`):**
  1. Exact server tap trigger (first landed damage / harmful effect application vs. hostile cast start) and whether `tagger_unit_id` is cleared or kept alongside `tagger_group_id` when a solo tagger later joins a party mid-fight (sending both `tagger_unit_id` and `tagger_group_id` satisfies both checks).
  2. Whether retail ever sent `0x093E {unit_id, 0, 0}` on a corpse after all loot/callout eligibility expired, or left the tagger IDs intact until [0x0355 UnitDestroy](0x0355-UnitDestroy.md) despawned the corpse (clearing on death before corpse callouts `0x59`/`0x5a` finish breaks `FUN_140609d70`).

## Evidence

- Registry entry: opcode 2366 (`0x140074ffd..0x140075029`, `struct_size = 16`, `read = FUN_140097f70`) `[code]`.
