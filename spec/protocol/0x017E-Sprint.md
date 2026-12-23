---
opcode: 0x017E
name: Sprint
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_1403980a0 (sprint starts), FUN_1403981c0 (sprint stops)
status: derived
date: 2026-12-22
---

# 0x017E Sprint (C2S)

Tells the server the player started (`1`) or stopped (`0`) sprinting. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world, from the per-frame sprint check `FUN_140398360` ([`key-bindings.md`](../rules/key-bindings.md) §6.7): `FUN_1403980a0` sends `1` once the sprint spell passed its cast check, `FUN_1403981c0` sends `0` when the sprint ends and the player's unit holds no cast of the sprint spell to cancel `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `sprinting` | `1` when the sprint starts, `0` when it stops (`+0x00`, written as `value != 0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Behaviour

- Start (`FUN_1403980a0`, world `+0x6820` clear): in combat (unit `+0x2ac`), or in state 3 or 8 of `world + 0x7258`, the spell is `GameFormula` 415's; out of combat it is `GameFormula` 1227's and only when `player.moveSpeed` is 1, else nothing is sent. The row's `dataint0..3` are picked by `FUN_1403982a0`. The spell is looked up for the player (`FUN_1403acd90`) and checked (`FUN_1403986f0`): on result 0 the client starts it locally (`FUN_14046afc0`), on `0x13d` it does not, on any other result nothing is sent. Then `0x017E{1}` and `+0x6820 = 1` `[code]`.
- Stop (`FUN_1403981c0`): if the player's unit has a cast (`FUN_140561c30` of unit `+0x1600`, or the vehicle's) whose spell is either sprint spell, that cast is cancelled (`FUN_14039cce0(world, cast, 6)`); otherwise `0x017E{0}` and `+0x6820 = 0` `[code]`.
- `SprintStateUpdated` follows the casts of these spells, not this message
  ([`key-bindings.md`](../rules/key-bindings.md) §6.7).
- What the server does with it is server-side `[unproven]`.

## Evidence

- Registry entry: opcode 382 (`struct_size = 4`, `size = FUN_14007e600`, `write = FUN_14007e610`), the 1-bit writer [0x0173 TogglePvpFlags](0x0173-TogglePvpFlags.md) shares `[code]`.
