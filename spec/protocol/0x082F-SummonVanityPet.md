---
opcode: 0x082F
name: SummonVanityPet
direction: C2S
client_functions:
  write: FUN_140085420
  size: FUN_140085410
  sender: FUN_140705f90 (GameLib.SummonVanityPet)
  uses: FUN_1407a1440, FUN_1403bacc0, FUN_140767e50
status: derived
date: 2026-11-18
---

# 0x082F SummonVanityPet (C2S)

Requests summoning (or toggling) an unlocked vanity pet by its 18-bit `Spell4Base.tbl` ID (`nId` in `CollectiblesLib.GetVanityPetList`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Collectibles): sent when Lua calls `GameLib.SummonVanityPet(nPetId)` (`FUN_140705f90`, rate-limited to once per `3000` ms).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `pet_spell4_base_id` | 18-bit `Spell4Base.tbl` ID of the vanity pet (`+0x00`, Lua `nId`; tier-1 `Spell4` resolved via `FUN_1407a1440` and verified known in `world + 0xaa8` via `FUN_1403bacc0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`18` bits `0x12` via `FUN_140085410` / `FUN_140085420`), `Spell4Base` -> tier-1 `Spell4` resolution (`FUN_1407a1440`), spell property `10` check (`*(spell + 0x70) + 0x198`), ability-book known check (`FUN_1403bacc0`), and 3000 ms client throttle in `FUN_140705f90` are `[code][lua]`-proven.
- `FUN_140705f90` returns `true` only when it sends; it returns `false` without sending for an id with no tier-1 `Spell4`, a spell without tag `10` in `spell4TagId00..04`, a base not known (Ability Book record `+8` zero) or a call the limit drops. The limit (statics `DAT_140dc4c50` window start, `+4` count, `+8` reset span `3000`, `+0xc` most sends `1`, `+0x10` window `3000`) is set up on the first call that passes the checks, with the window starting `3000` ms before the client clock, so that call sends `[code]`.
- Unproven: whether sending the currently summoned `pet_spell4_base_id` a second time dismisses the vanity pet on retail servers `[inferred]`.
