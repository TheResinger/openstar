---
opcode: 0x0183
name: UnitTaggedByMe
direction: S2C
client_functions:
  read: FUN_14007c340
  handler: FUN_1403df570 (world dispatcher case 0x1403f1005)
  uses: FUN_1403d90d0, FUN_140661360, FUN_140482450, FUN_14045bac0, FUN_140479560, FUN_140609d70, FUN_14062d3f0, FUN_14046c300
status: derived
date: 2026-11-20
---

# 0x0183 UnitTaggedByMe (S2C)

Sets or clears a world unit's per-viewer `tagged_by_me` flag (`unit + 0x130`) via `FUN_1403df570` and marks activation state dirty (`unit + 0x18a8 = 1`, plus `world + 0x6f98 = 1` if `unit_id` matches the local player) `[code]`.

**Where in the flow:** in world (Level 1+): unicast to an eligible player when a unit's primary tagger (`unit + 0x124` / `unit + 0x128` from [0x093E UnitTaggerUpdate](0x093E-UnitTaggerUpdate.md) or [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md)) belongs to another player or party — or on a multi-owner `Kind 36` (`Lockbox`) unit — so that this recipient's `Unit:IsTaggedByMe()` (`FUN_140661360`) returns `true` and `CUnit::IsTaggedByOther` (`FUN_140482450`) returns `0` without overwriting the unit's broadcast primary tagger `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target world unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 1 | bool | `tagged_by_me` | `1` = unit is personally tagged/owned by the recipient (`*(u32 *)(unit + 0x130) = 1`), `0` = clear personal override (`+0x04`) `[code]` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `bool` = 1 bit, LSB first in the stream (`FUN_14006c090(..., 1)`). Total payload is `33` bits.

## Behaviour

- **Handler (`FUN_1403df570`, `0x1403df570..0x1403df5d1`):**
  - Resolves `unit = FUN_1403d90d0(world, unit_id)`; returns `0` if `unit == NULL` `[code]`.
  - Sets `*(u32 *)(unit + 0x18a8) = 1` (`0x1403df58f`) and `*(u32 *)(unit + 0x130) = tagged_by_me` (`0x1403df599`); if `*(u32 *)(unit + 0x08) == *(u32 *)(local_player + 0x08)`, sets `*(u32 *)(world + 0x6f98) = 1` (`0x1403df5b9`) `[code]`.
- **Interaction with [0x093E UnitTaggerUpdate](0x093E-UnitTaggerUpdate.md) and [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md):**
  - **Lua `Unit:IsTagged()` (`FUN_1406612c0`) ignores `unit + 0x130`:** it returns `true` only when `(def == NULL || !(def->flags_90 & 0x40000000))` AND `(unit->tagger_unit_id != 0 || unit->tagger_group_id != 0)`. Sending `0x0183` alone without a non-zero `tagger_unit_id` or `tagger_group_id` leaves `Unit:IsTagged() == false` `[code][lua]`.
  - **Primary tagger already implies `IsTaggedByMe()`:** when `tagger_unit_id == local_player->unit_id` or `(tagger_group_id != 0 && tagger_group_id == local_player->group_id)`, `FUN_140661360` (`Unit:IsTaggedByMe`), `FUN_140482450` (`CUnit::IsTaggedByOther`), `FUN_14045bac0` (`Unit:GetNameplateColor`), `FUN_140609d70` (corpse callouts), and `FUN_14062d3f0` (combat loop audio) all treat the unit as tagged-by-me even when `unit + 0x130 == 0` `[code]`.
  - **`Lockbox` (`unit_kind == 36`) exception & `0x0262` ordering quirk:**
    1. In `FUN_140479560` (`0x1404798ec..0x140479923`), `Lockbox` `Activation 0x01` (`Interact`) checks `unit + 0x130 != 0 || unit->tagger_unit_id == local_player->unit_id || FUN_14045bd30(unit) == 0` — it does **not** check `tagger_group_id`, so party-shared lockboxes (`Creature2.flags & 0x400`, where `FUN_14045bd30 == 1`) rely on `unit + 0x130 == 1` for non-`tagger_unit_id` party members `[code][table]`.
    2. In `0x0262` setup (`FUN_140456960`), `Kind 36` calls `FUN_1403dffa0(unit, is_in_unit_ids)` at `0x1404577e3` *before* calling `FUN_14045bcd0(unit, tagger_unit_id, tagger_group_id)` at `0x1404578f0`. If both `tagger_unit_id` (`+0xdc`) and `tagger_group_id` (`+0xe0`) are `0` in `0x0262`, `FUN_14045bcd0` (`0x14045bce9`) resets `unit + 0x130` back to `0`! Thus a server spawning a `Kind 36` lockbox must either populate a non-zero `tagger_unit_id` / `tagger_group_id` in `0x0262` or send `0x0183 { unit_id, 1 }` after `0x0262` `[code]`.
  - **Untagging via `0x093E` clears `+0x130` automatically:** sending `0x093E { unit_id, 0, 0 }` zeroes `unit + 0x130` inside `FUN_14045bcd0` (`0x14045bce9`), so a separate `0x0183 { unit_id, 0 }` is only needed when revoking a single player's co-tag while the unit remains tagged by someone else `[code]`.

## Confidence and open questions

- **High confidence (`[code][lua]`):** S2C registration (`0x1400731d5..0x140073201`), 33-bit `{u32, bool}` wire layout (`FUN_14007c340`), world dispatch (`0x1403f1005` -> `FUN_1403df570`), `unit + 0x130` storage, and all downstream client checks.
- **Unproven from client binary alone (`[unproven]`):** exact server rules for granting `0x0183` (`tagged_by_me = 1`) on live creatures (e.g. damage-contribution threshold for secondary groups/players on shared-credit elites or quest targets).

## Evidence

- Registry entry: opcode 387 (`0x1400731d5..0x140073201`, `struct_size = 8`, `read = FUN_14007c340`) `[code]`.
