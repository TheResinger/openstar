---
opcode: 0x093C
name: UnitPostureStateUpdate
direction: S2C
client_functions:
  read: FUN_140097540
  handler: FUN_14045bf30 (world dispatcher case 0x1403edaf8)
  uses: FUN_14046cdc0, FUN_14046e720, FUN_14037a1d0, FUN_1403deec0
status: derived
date: 2026-11-22
---

# 0x093C UnitPostureStateUpdate (S2C)

Transitions a unit's presentation/posture state (`state_enum` `0..13` at `unit + 0x1b8`, e.g. sit/sleep/kneel/submerged/takeoff/landing) with an optional 14-bit animation/visual ID (`unit + 0x1cc`).

**Where in the flow:** in world (Level 1+): unit posture, chair/state emote, or vehicle takeoff/landing state changes.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`) `[code]` |
| 1 | 4 | bits | `state_enum` | posture/presentation state `0..13` (`+0x04`, stored at `unit + 0x1b8`, previous at `unit + 0x1bc`): `0` Stand (`150` / `5642` Stealth / `151` Ready), `1` Sit (`1467`), `2` Sleep (`625`), `3` `AP_State0` (`1118`; also taxi landing and Door/DestructibleDoor collision toggle on kinds `4`/`30`), `4` `AP_State1` (`1120`; also taxi takeoff and corpse pinata posture), `5` `AP_State2` (`1122`), `6` Loot/Kneel (`471`/`472`), `7` Emote stand-state (`Emotes.modelSequenceIdStandState`), `8` Posed (`1664`), `9` Dead (`1213`), `10` Burrow (`819`/`822`), `11` `AP_State3` (`6670`), `12` Chair/Sit variant, `13` Taxi flight (`FUN_14045bf30`, `FUN_14046e720`) `[code][table]` |
| 2 | 14 | bits | `visual_or_emote_id` | 14-bit `Emotes.tbl` row ID when `state_enum == 7` (resolved via `FUN_1403deec0` `EmoteSequenceTransition`), or auxiliary state parameter (`+0x08`, stored at `unit + 0x1cc`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Door & Boss Barrier Behaviour (`unit_kind = 4` `Door` / `30` `DestructibleDoor`) `[code][table]`

- When a `Door` (`4`) or `DestructibleDoor` (`30`) unit is bound to a static `.area` or `.dgn` `CWorldProp` (`unit + 0x16f8`) via [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) `variant_f0` tag `1`, per-frame update `FUN_14046cdc0` calls `CWorldProp::vt[+0x128](prop, *(u32 *)(unit + 0x1b8) == 3)` (`FUN_14037a1d0` `SetCollisionEnabled`):
  - **`state_enum = 3` (`AP_State0` = Closed / Locked)**: immediately enables `CWorldProp` physics collision; if transitioning `4 -> 3`, plays one-shot closing sequence `0x458` (`1112`, `2.0 s` on `PRP_Walls_Generic_BossIndicator_Hexagon_001.m3`) followed by looping `0x45e` (`1118`, visible barrier) `[code][table]`.
  - **`state_enum = 4` (`AP_State1` = Open)**: immediately disables `CWorldProp` physics collision; if transitioning `3 -> 4`, plays one-shot opening/dissolve sequence `0x455` (`1109`, `3.333 s` dissolve) followed by looping `0x460` (`1120`, single empty invisible frame) `[code][table]`.
- Keep the `Door` `CUnit` registered **instance-wide** after sending `state_enum = 4` in dungeons/raids/instances (and out to `>= 700–1024 m`, beyond `CScene`'s `640.0 m` prop view distance, in open world) — sending [0x0355 UnitDestroy](0x0355-UnitDestroy.md) on `176 m` AOI exit unbinds the `CWorldProp` (`FUN_1404550d0` -> `FUN_140369aa0`) and immediately reverts it to `0x45e` Closed with collision enabled; see [doors-and-barriers.md](../rules/doors-and-barriers.md) `[code][table]`.

## Confidence and open questions

- Wire layout (`32, 4, 14` bits), `FUN_14045bf30` state machine (`0..13`), and `FUN_14046cdc0` -> `FUN_14037a1d0` `CWorldProp` door collision toggle are `[code]`-proven.
