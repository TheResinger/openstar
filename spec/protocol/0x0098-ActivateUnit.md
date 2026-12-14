---
opcode: 0x0098
name: ActivateUnit
direction: C2S
client_functions:
  write: FUN_14007ec70
  size: FUN_14007d830
  sender: FUN_14039c1e0 (action executor case 2; FUN_14039d840)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x0098 ActivateUnit (C2S)

Activation request for a Transmat Terminal unit using `GameFormula[472]` (`Spell4` `8566`) `[code][table]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`. `client_cast_id` is the client's per-cast counter (`DAT_140c1e71c`, incremented in `FUN_14053c500`, stored at `cast_object + 0x60`) `[code]`.

**Where in the flow:** in world — the player clicks an unbound Transmat Terminal (`ActivationType` `0x04` `BindPoint`) to bind their Recall location to it `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast counter (`+0x00`) `[code]` |
| 1 | 32 | u32 | `target_unit_id` | world unit ID of the Transmat Terminal passed to `FUN_14039c1e0` (`+0x04`, `cast_object + 0x158`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Unit kind:** Transmat Terminals (`55` rows in `Creature2.tbl` with nonzero `Creature2.bindPointId` at `+0x178`, cached at `unit->pCreature2 + 0x6C`, `CreationTypeEnum == 18`, `activationFlags == 0`) `[code][table]`.
- **Activation gate (`FUN_140479560` -> `FUN_14045b830`):** enables activation entry `0x04` (`BindPoint`, range `6.0` m, handler `FUN_14039d840`) only when `bindPointId != 0`, `*(int *)(world + 0x1694) != bindPointId` (not already bound here), `FUN_1401ed460(bindPointId)` finds a `BindPoint.tbl` row, and `bindPointFactionEnum` allows the player (`0` neutral, `1` Exile `0xA7`, `2` Dominion `0xA6`) `[code][table]`.
- **Cast & server response (`FUN_14039c1e0`):** casts `GameFormula[472]` (`0x1D8`) `.dataint0 = 8566` (`Bind to Transmatter Terminal`, `Spell4Base = 7573`, `targetMaxRange = 10.0` m, `castTime = 0`, `effectType = 7` on target + `effectType = 11` `2600` ms visual on caster) `[code][table]`. If `controlled_unit + 0x1CC != 0` (sitting/emote), stands up first and queues executor case `2` `[code]`. On valid cast, the server completes spell `8566`, persists the character's new `bind_point_id`, and replies with S2C [0x016D BindPointSet](0x016D-BindPointSet.md) `{u16 bind_point_id}`. See [_TAXI.md](_TAXI.md#6-transmat-terminals--bind-points-0x0098---0x016d) `[code]`.
- Ordinary NPC / prop interactions use [0x0097 ActivateTarget](0x0097-ActivateTarget.md) or [0x07EA SetInteraction](0x07EA-SetInteraction.md) instead `[code]`.

## Evidence

- Registry entry: opcode 152 (`struct_size = 8`, `size = FUN_14007d830`, `write = FUN_14007ec70`), from `FUN_14006c290` at `0x140073f8f` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140073f8f`, `FUN_14007d830`, `FUN_14007ec70`, `FUN_14039c1e0`, `FUN_14039d840`, `GameFormula.tbl` row `472`) matched the fixed 64-bit (`32 + 32`) layout and Transmat Terminal bind flow field-for-field. Promoted `status` from `derived` to `verified`.
