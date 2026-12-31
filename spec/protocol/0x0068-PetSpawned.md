---
opcode: 0x0068
name: PetSpawned
direction: S2C
client_functions:
  read: FUN_14008ce70
  handler: FUN_1403c08d0 (world dispatcher case 0x1403f0b50)
  uses: FUN_1403a8000, FUN_1405a4b80, FUN_14008cdf0, FUN_14050a030, FUN_14050a130
status: derived
date: 2026-11-18
---

# 0x0068 PetSpawned (S2C)

Registers a newly spawned combat/class pet in the client's active pet map (`world + 0x6fa0`) with its valid stance mask and initial stance, then fires Apollo event `PetSpawned(pet_unit_id)`.

**Where in the flow:** in world (Level 1+ Engineer bots & class/summoned pets): sent when a pet controlled by the local player spawns (paired with [0x077F PetDespawned](0x077F-PetDespawned.md) and [0x068F PetStanceChanged](0x068F-PetStanceChanged.md)).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `pet_unit_id` | world unit ID of the spawned pet (`+0x00`, key of `world + 0x6fa0` and argument to `PetSpawned`) |
| 1 | 18 | bits | `pet_spell_or_object_id` | `Spell4` id, at its tier, of the spell that summoned the pet (`+0x04`, stored at `entry + 0x00`) |
| 2 | 5 | bits | `valid_stances_mask` | bitmask of stances supported by this pet (`+0x08`, stored at `entry + 0x04`; exposed via `Pet_GetValidStances` `FUN_14050a030`) |
| 3 | 5 | bits | `stance_mask` | initial active stance bit (`+0x0c`, read via `FUN_14006be30`, stored at `entry + 0x08`; exposed via `Pet_GetStance` `FUN_14050a130`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Readers

- `GameLib.GetPlayerPets` (`FUN_1406f80e0`) walks this map in key order and returns the `Unit` of each pet the client knows (`FUN_1403d90d0`), as a list with no gaps `[code]`.
- `FUN_1403a8000(_, spell4_id)`: the first pet whose `entry + 0x00` is `spell4_id`. `FUN_1405a4b80` asks it with the
  ability's `Spell4` at its tier, to show and cast the pet's ability instead
  ([action-bar-button.md](../rules/action-bar-button.md) §1a) `[code]`.
- `Pet_GetStance(nPetId)` (`FUN_14050a130`): pet id 0 takes the map's first entry; the stance is `DAT_140b6a860[i]` = `{4, 5, 3, 2, 1}` for `i` the lowest set bit of `entry + 0x08` (no bit in 0..4 set gives `i = 0`, so 4); nothing is returned without the pet. `Pet_GetValidStances(nPetId)` (`FUN_14050a030`) returns `entry + 0x04` as is `[code]`.
- The event's format is `"U"` (`DAT_140b66548`): the pet's `Unit`, or nil when the client has no such unit `[code]`. The insert (`FUN_140055f80`) keeps an existing entry for the same id, and the event fires either way `[code]`.

## Confidence and open questions

- Wire layout (`32 + 18 + 5 + 5 = 60` bits via `FUN_14008ce70` -> `FUN_14008cdf0`), `world + 0x6fa0` insertion (`FUN_1403c08d0`), Lua getters (`Pet_GetValidStances`, `Pet_GetStance`), and `PetSpawned` emission are `[code][lua]`-proven.
- `pet_spell_or_object_id` is a `Spell4.tbl` id: `FUN_1405a4b80` compares it with the row id `FUN_1403bad30` gives `[code]`.
