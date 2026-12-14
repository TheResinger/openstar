---
opcode: 0x016D
name: BindPointSet
direction: S2C
client_functions:
  read: FUN_14008ed80
  dispatcher: 0x1403ef396
  handler: FUN_1403cbb10
  uses: FUN_1406fbe80 (Lua GameLib.HasBindPoint), FUN_1406fbcf0 (Lua GameLib.GetBindPoint), FUN_140654200 (Lua Unit.IsCurrentBindPoint)
status: verified
date: 2026-11-19
---

# 0x016D BindPointSet (S2C)

Updates the local player's active `BindPoint.tbl` ID (`world + 0x1694`) — the Transmat Terminal destination used by Bind Point Recall `[code][table]`.

**Where in the flow:** in world — server reply after binding at a Transmat Terminal ([0x0098 ActivateUnit](0x0098-ActivateUnit.md)); initial world-entry state comes from `0x025E` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `bind_point_id` | `BindPoint.tbl` row ID (`+0x00`, stored at `world + 0x1694`; `0` or an unknown ID makes `GameLib.HasBindPoint()` false) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sets `world + 0x1694` and refresh flag `world + 0x6F98 = 1`, and raises tutorial trigger `0x4A` (`FUN_140437a10`). No Apollo event is fired `[code]`:
  - `RecallFrame` polls `GameLib.HasBindPoint()` (`FUN_1406fbe80`) / `GameLib.GetBindPoint()` (`FUN_1406fbcf0`), and `GCBar` `18` (`CodeEnumRecallCommand.BindPoint`, `DAT_140c89d80[18]`, `FUN_14077f830`) checks `BindPoint.tbl[world + 0x1694] != NULL` before enabling `Spell4` `8568` (`Spell4Base` `7575`, `GameFormula[777]`; see [_TAXI.md](_TAXI.md#7-recall-to-bind--teleport-effect-65)) `[code][table]`.
  - Nearby Transmat Terminals re-evaluate activation and overhead markers on `world + 0x6F98`: `FUN_14045b830` makes a terminal activatable (`0x04 BindPoint`) only when `*(int *)(world + 0x1694) != bindPointId` and `BindPoint.bindPointFactionEnum` matches the player's effective faction (`0` any, `1` Exile `0xA7`, `2` Dominion `0xA6`, read from `player + 0x118`), while `FUN_14046c700` switches the terminal's marker state from `0x45E` (unbound) to `0x460` (current bind point, `Unit:IsCurrentBindPoint` `FUN_140654200 == true`) `[code][table]`.
- **World-entry initialization:** `FUN_1403b5f80` (`0x025E`) writes `world + 0x1694 = param_2[0x35]` (`+0xD4`) directly at world entry `[code]`.
- **How the player binds:** activating a Transmat Terminal (`Creature2.bindPointId` `+0x178` / cache `+0x6C`, `0x04` `BindPoint`) runs `FUN_14039d840 -> FUN_14039c1e0`, sending [0x0098 ActivateUnit](0x0098-ActivateUnit.md) (`GameFormula[472].dataint0 = 8566` `Bind to Transmatter Terminal`); the server completes the cast and sends `0x016D` `[code][table]`.

## Evidence

- Registry entry: opcode 365 (`struct_size = 4`, `read = FUN_14008ed80`), from `FUN_14006c290` at `0x14007226f` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007226f`, `FUN_14008ed80`, `FUN_1403ec6a0` at `0x1403ef396`, `FUN_1403cbb10`, `FUN_1406fbe80`, `FUN_1406fbcf0`, `BindPoint.tbl`) matched the 16-bit `u16` layout and `world + 0x1694` / `world + 0x6F98` refresh flow field-for-field. Promoted `status` from `derived` to `verified`.
