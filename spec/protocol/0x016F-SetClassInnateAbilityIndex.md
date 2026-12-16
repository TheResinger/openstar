---
opcode: 0x016F
name: SetClassInnateAbilityIndex
direction: C2S
client_functions:
  write: FUN_140088120
  size: FUN_140088110
  sender: FUN_1405e7490 (GameLib.SetCurrentClassInnateAbilityIndex, FUN_1406f7080; ActionBarButton FUN_14063e440; SetStance1..3 keybinds FUN_1404d7a10)
  uses: FUN_1405e73e0, FUN_1405c7960
status: derived
date: 2026-11-20
---

# 0x016F SetClassInnateAbilityIndex (C2S)

Selects the active class innate ability stance/index (0-based `u8`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world (Level 6+ on Warrior/Engineer/Stalker, where a 2nd/3rd stance unlocks via `Prerequisite 39778` L6 / `39779` L10): sent when the player switches class innate stances via the `ActionBarInnate` stance popup (`FUN_14063e440`), `GameLib.SetCurrentClassInnateAbilityIndex` (`FUN_1406f7080` — note Lua takes a 1-based index and subtracts `1`), or `SetStance1..3` keybinds (`FUN_1404d7a10` cases `0x67..0x69`) `[code][table][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `innate_index` | 0-based class innate index (`+0x00`, validated `< FUN_1405e73e0(mgr)` and `!= *(mgr + 0x30)` before storing at `mgr + 0x30`, updating `DAT_140c89d90` via `FUN_1405c7960`, and sending `0x016F`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

With the send flag set (every caller above), `FUN_1405e7490` also refuses the switch (returns `0x80004005`, nothing sent) when there is no player (`world + 0x78`), or when the new tier's passive (`mgr + 0x14 + index * 4`, resolved with `FUN_1403acd90`) has `Spell4.globalCooldownEnum` (descriptor `+0x24`, `FUN_140568540` from Spell4 slot `0x57`) of 0 or 2 (`& 0xfffffffd == 0`) while the player's cooldown list (`unit + 0x1608`) holds a kind-0 (global cooldown) entry whose timer runs (`FUN_140195f70`) `[code][table]`.

## Server handling contract

- Validate `innate_index` against the player's `Class.tbl` row (`0..1` on Warrior `1` / Engineer `2` with `innate_index == 1` gated on Level $\ge 6$ `Prereq 39778`; `0..2` on Stalker `5` with `1` gated on Level $\ge 6` and `2` on Level $\ge 10` `Prereq 39779`; `0` only on ESPer `3`, Medic `4`, Spellslinger `7`), swap the passive stance aura (`Class.spell4IdInnateAbilityPassive00..02`: Warrior `44926`/`44932`, Engineer `45000`/`41504`, Stalker `45057`/`45058`/`46059`), and persist `innate_index` on the character so [0x019F StanceChanged](0x019F-StanceChanged.md) restores it after [0x00AD](0x00AD-WorldEntryPrepare.md) or relog; see [ui-lifecycle.md](../rules/ui-lifecycle.md#52-complete-classtbl-active--passive-innate-spell4tbl--spell4basetbl-table-table) `[code][table]`.
- Note that the newly selected stance's active `Spell4Base.tbl` ID **must** already exist in `world + 0xA90` (`location == 4` in [0x025E](0x025E-CharacterInitialize.md) / [0x0111](0x0111-ItemAdd.md)) so `GCBar 2` (`DAT_140c89d90`) retains its icon (`FUN_1405c8ec0`) `[code][table]`.

## Confidence and open questions

- Wire layout (`8`-bit `u8`), `FUN_1405e7490` local `DAT_140c89d90` update, and `Class.tbl` / `Prerequisite.tbl` gates are `[code][table][lua]`-proven. Whether retail echoed `0x019F` back to the sender on a valid `0x016F` switch is `[unproven]` (`FUN_1403b9530` handles an echo idempotently).
