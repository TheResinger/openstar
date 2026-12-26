---
opcode: 0x00D5
name: ClientOptionFlags
direction: C2S
client_functions:
  write: FUN_14008a450
  size: FUN_14008a440
  sender: FUN_1403b67e0 (0x00F1 handler)
  uses: FUN_1403c2c10, FUN_1403c2ca0, FUN_1403c2ee0, FUN_14055bdc0
  send: FUN_1403f4900
status: derived
date: 2026-11-19
---

# 0x00D5 ClientOptionFlags (C2S)

Initial snapshot of three client-option bitmasks (`world + 0x7BA0..+0x7BA8`) sent when the client receives [0x00F1 WorldSettings](0x00F1-WorldSettings.md) `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** world entry — sent once in reply to every [0x00F1 WorldSettings](0x00F1-WorldSettings.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `unknown_0` | spell/targeting option bitmask (`+0x00`, `world + 0x7BA0`, built by `FUN_1403c2c10`): `0x1` always set (tested in `FUN_14055bdc0` target-of-target assist), `0x2` `spell.useButtonDownForAbilities` (`DAT_140c45e90`), `0x4` `spell.disableAutoTargeting` (`DAT_140c45ed0`), `0x8` `spell.holdToContinueCasting` (`DAT_140c45f30`) `[code]` |
| 1 | 1 | bool | `unknown_4` | `cmbtlog.disableOtherPlayers` (`+0x04`, `world + 0x7BA4`, loaded by `FUN_1403c2ca0`); when `1`, client combat-log gate `FUN_1403c2ee0` drops [0x0247 CombatLog](0x0247-CombatLog.md) entries for other players `[code]` |
| 2 | 14 | bits | `unknown_8` | 14-bit `cmbtlog.disable*` category mask (`+0x08`, `world + 0x7BA8`, tested per entry kind by `FUN_1403c2ee0`): `0x1` Absorption, `0x2` CCState, `0x4` Damage, `0x8` Deflect, `0x10` DelayDeath, `0x20` Dispel, `0x40` FallingDamage, `0x80` Heal, `0x100` Immunity, `0x200` Interrupted, `0x400` ModifyInterruptArmor, `0x800` Transference, `0x1000` VitalModifier, `0x2000` Death `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent unconditionally from `world + 0x7BA0..+0x7BA8` inside `FUN_1403b67e0` (`0x00F1` handler) immediately before [0x063B ClientOptionValue](0x063B-ClientOptionValue.md) `[code]`.
- Live in-world edits to the `unknown_0` bits (`0x2`, `0x4`, `0x8`) send incremental `0x012B` updates (`FUN_1403f7480`, `FUN_1403f7500`, `FUN_1403f7580`), and live edits to the 14 `unknown_8` combat-log category bits send `0x0249` updates (`FUN_1403f76b0..FUN_1403f7cc0`) `[code]`.
- Field names `unknown_0`, `unknown_4`, and `unknown_8` are kept as they are: the generated code in `crates/wire` uses them.

## Evidence

- Real-client capture of 2026-12-25: `0x0b, 0, 0` after each `0x00F1`, the console variables' values there.

- Registry entry: opcode 213 (`struct_size = 12`, `size = FUN_14008a440`, `write = FUN_14008a450`), from `FUN_14006c290` at `0x140075639` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140075639`, `FUN_14008a440`, `FUN_14008a450`, `FUN_1403b67e0`, `FUN_1403c2c10`, `FUN_1403c2ca0`, `FUN_1403c2ee0`, `FUN_14055bdc0`, `FUN_1403f7480..FUN_1403f7cc0`) matched the 19-bit (`4 + 1 + 14`) layout field-for-field and resolved all four bits of `unknown_0` (`world + 0x7BA0`). Kept `status: derived` per standing rule because `unknown_0` was newly resolved in place.
