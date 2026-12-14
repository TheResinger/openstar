---
opcode: 0x01AE
name: VanityPetUnlocked
direction: S2C
client_functions:
  read: FUN_140080d30
  handler: FUN_1403a9510 (world dispatcher case 0x1403f0ed8)
  uses: FUN_1407a0fd0, FUN_140767e50
status: derived
date: 2026-11-18
---

# 0x01AE VanityPetUnlocked (S2C)

Notifies the client that a vanity/companion pet spell (`Spell4.tbl`) has been unlocked, printing system chat string `0xb78d0` and firing Apollo event `VanityPetUnlocked(spell4_id)`.

**Where in the flow:** in world (Level 1+ Collectibles): sent after granting the vanity pet's ability-book entry ([0x01A0 AbilityBook](0x01A0-AbilityBook.md) / [0x0111](0x0111-ItemAdd.md) location `4`), mirroring [0x0129 MountUnlocked](0x0129-MountUnlocked.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_id` | `Spell4.tbl` row ID of the unlocked vanity pet (`+0x00`, resolved via `FUN_1407a0fd0(DAT_140c65b70, id)` and passed to `VanityPetUnlocked`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`18` bits via `FUN_140080d30`), `Spell4` lookup via `FUN_1407a0fd0`, system chat string `0xb78d0`, and `VanityPetUnlocked` emission in `FUN_1403a9510` are `[code]`-proven.
- Note: like [0x0129 MountUnlocked](0x0129-MountUnlocked.md), `FUN_1403a9510` does not mutate the ability book (`world + 0xaa8`) itself; `CollectiblesLib.GetVanityPetList` (`FUN_140767e50`) and `GameLib.SummonVanityPet` (`FUN_140705f90`) read `bIsKnown` from `world + 0xaa8`, so the server should update the ability book before sending `0x01AE` `[code]`.
