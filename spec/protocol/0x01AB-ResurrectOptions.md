---
opcode: 0x01AB
name: ResurrectOptions
direction: S2C
client_functions:
  read: FUN_14008dfd0
  dispatcher: 0x1403ee11c (inline)
  handler: FUN_140425910
  uses: FUN_14050e830 (`GameLib.GetPlayerDeathState`), FUN_140659070 (`GameLib.Resurrect`)
status: derived
date: 2026-11-19
---

# 0x01AB ResurrectOptions (S2C)

Updates the local player's available resurrection choices (`world + 0x1B6C`) and caster-resurrection flag (`world + 0x1B88`), firing `UpdateResurrectDialog(tDeathState)` when the player is dead `[code]`.

**Where in the flow:** in world, while the local player is dead — updates the available resurrection buttons (initial death state arrives via [0x01B3 PlayerControlState](0x01B3-PlayerControlState.md) `ShowResurrectDialog`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `option_flags` | resurrection choice bitmask stored at `world + 0x1B6C` (`+0x00`, `FUN_14006be30`), unpacked by `FUN_14050e830` into `tDeathState` booleans and matched by `GameLib.Resurrect(nRezChoice)` (`FUN_140659070`, C2S `0x015A`): `0x01` = `bWakeHere`, `0x02` = `bHolocrypt`, `0x04` = `bAcceptCasterRez`, `0x20` = `bExitInstance`, `0x40` = `bWakeHereServiceToken` (`0x08`, `0x10`, `0x80` unused by `FUN_14050e830`) `[code]` |
| 1 | 1 | bool | `unknown_4` | caster resurrection request pending flag stored at `world + 0x1B88` (`+0x04`), unpacked by `FUN_14050e830` as Lua `tDeathState.bHasCasterRezRequest` `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Stores `option_flags` at `world + 0x1B6C` and `unknown_4` at `world + 0x1B88`; if `player + 0x250 != 0` (dead), `FUN_140425910` builds `tDeathState` via `FUN_14050e830` and fires `UpdateResurrectDialog(tDeathState)` (`"T"`) `[code]`.

## Evidence

- Registry entry: opcode 427 (`struct_size = 8`, `read = FUN_14008dfd0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008dfd0`, `FUN_1403ec6a0` at `0x1403ee11c`, `FUN_140425910`, `FUN_14050e830`, `FUN_140659070`) matched the 9-bit (`8 + 1`) layout field-for-field and newly resolved all five `option_flags` bits (`0x01, 0x02, 0x04, 0x20, 0x40`) plus `unknown_4` (`bHasCasterRezRequest`). Kept `status: derived` per standing rule because both fields' meanings were newly resolved on this pass.
