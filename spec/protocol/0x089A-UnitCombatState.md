---
opcode: 0x089A
name: UnitCombatState
direction: S2C
client_functions:
  read: FUN_14007c340
  handler: world dispatcher case 0x1403ed716 (FUN_14045c500(unit, in_combat), then FUN_1403a2550(world) for controlled unit)
status: verified
date: 2026-11-19
---

# 0x089A UnitCombatState (S2C)

Sets a unit's in-combat state (`unit+0x2ac`, returned by `unit:IsInCombat()`), updates combat stance/sheathing animations, and fires `UnitEnteredCombat(unit, bInCombat)` (`FUN_14042e120`) `[code][lua]`.

**Where in the flow:** in world: a unit enters or leaves combat `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 1 | bool | `in_combat` | `1` = in combat, `0` = out of combat (`+0x04` -> `unit+0x2ac`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- No-op when `unit+0x2ac` already equals `in_combat` `[code]`.
- When the controlled unit (`world+0x6490`) enters combat while sitting/emoting (`controlled+0x1cc != 0`), `FUN_1403a2550` clears the state locally (`FUN_1404739b0`) and sends C2S [0x037E](0x037E-Emote.md) with emote `0` `[code]`.

## Evidence

- Registry entry: opcode 2202 (`struct_size = 8`, `read = FUN_14007c340`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c340`, world dispatcher case `0x1403ed716`, `FUN_14045c500`, `FUN_1403a2550`, `FUN_14042e120`) matched both fields (`unit_id`, `1b in_combat`), `UnitEnteredCombat`, and `0x037E` stand-up behaviour field-for-field. Promoted to `status: verified`.
