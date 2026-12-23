---
opcode: 0x00DE
name: Dash
direction: C2S
client_functions:
  write: FUN_14007edf0
  size: FUN_14007ede0
  sender: FUN_14039eff0 (input actions FUN_1404d7a10 cases 0xa2..0xa5 & 0xbd, double-tap FUN_1404d97a0..FUN_1404d9bc0)
  uses: FUN_14039ef50, FUN_1403a25c0, FUN_14045e630, FUN_14046afc0
  send: FUN_1403f4900
status: derived
date: 2026-11-21
---

# 0x00DE Dash (C2S)

Directional dodge-roll / dash request `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — the player triggers a directional dash (`DashForward`, `DashBackward`, `DashLeft`, `DashRight`, directional dash key, or movement double-tap) while not knocked down `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `direction` | dash direction (`+0x00`): `1` = Forward (`DashForward`, `GameFormula[421]` -> `Spell4` `25295` / spaceship `45650`), `2` = Backward (`DashBackward`, `GameFormula[422]` -> `Spell4` `25296` / `45651`), `3` = Left (`DashLeft`, `GameFormula[419]` -> `Spell4` `25293` / `45648`), `4` = Right (`DashRight`, `GameFormula[420]` -> `Spell4` `25294` / `45649`); `0` sends nothing `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **3D world-space direction convention (`FUN_1401b3170`, `FUN_1403a25c0`):** in WildStar's right-handed $+Y$-up world frame, yaw $\psi = \operatorname{atan2}(-f_x, -f_z)$ has $\psi = 0$ facing $-Z$ `(0, 0, -1)`. Given unit horizontal forward facing $\mathbf{f} = (f_x, 0, f_z) = (-\sin\psi,\, 0,\, -\cos\psi)$ (`unit + 0x1140`):
  - `1` (**Forward**): $(f_x,\, 0,\, f_z) = (-\sin\psi,\, 0,\, -\cos\psi)$ (unit-local `(0, 0, -1)`)
  - `2` (**Backward**): $(-f_x,\, 0,\, -f_z) = (+\sin\psi,\, 0,\, +\cos\psi)$ (unit-local `(0, 0, +1)`)
  - `3` (**Left**): $(+f_z,\, 0,\, -f_x) = (-\cos\psi,\, 0,\, +\sin\psi) = \mathbf{Up} \times \mathbf{f}$ (`+90°` CCW around $+Y$ viewed from above; unit-local `(-1, 0, 0)`)
  - `4` (**Right**): $(-f_z,\, 0,\, +f_x) = (+\cos\psi,\, 0,\, -\sin\psi) = \mathbf{f} \times \mathbf{Up}$ (`-90°` CW around $+Y$ viewed from above; unit-local `(+1, 0, 0)`) `[code]`.
- Requires local control of the unit (`unit + 0xD50 != 0`) `[code]`.
- **Omnidirectional & diagonal dash (`FUN_1404d7a10` case `0xbd` -> `FUN_14039eff0(world, 1 or 2, 1)`):** when `param_3 == 1`, `FUN_14039eff0` resolves held movement keys into separate longitudinal (`world + 0x78e8`: `1` Forward / `2` Backward) and lateral (`world + 0x78e4`: `3` Left / `4` Right) slots. If no movement key is held, it defaults to `1` (Forward), or `2` (Backward) when the *Directional Dash Backward* option (`DAT_140c49f10`) is enabled `[code][table]`. When both a longitudinal and lateral key are held (e.g. `W+A`), `0x00DE` sends the longitudinal selector (`1` or `2`), while `FUN_1403a25c0` combines both axes into a normalized $45^\circ$ diagonal dash vector streamed via [0x0637 ClientUnitCommands](0x0637-ClientUnitCommands.md) `[code]`.
- **Knockdown fork (`FUN_14045e630`):** when a crowd control state stops the controlled unit moving (`FUN_14045e630`), nothing is sent unless it is knocked down (`unit + 0x358 != 0`) and the wait before the break is over (`unit + 0x4C8 == 0`, no timer running at `+0x4b8`); then `FUN_14039eff0` calls `FUN_14039f600` to send [0x015C KnockdownBreak](0x015C-KnockdownBreak.md) with the same 3-bit `direction` (`1..4`) instead of `0x00DE` `[code]`.
- Otherwise `FUN_14039eff0` starts the `500 ms` (`GameFormula[268].dataint01`), `18.0 m/s` (`GameFormula[267].datafloat01`), $1 - u^4$ tapered dash (`7.20 m` in combat; `8.064 m` out of combat with `1.12x` Sprint active; `0 ms` post-dash lockout from `GameFormula[283].dataint01 = 0`), fires `DashCastSuccess`, consumes `100` dash stamina (`Spell4.innateCost0`), sends `0x00DE`, and flushes [0x0637 ClientUnitCommands](0x0637-ClientUnitCommands.md) (`SetState` `0x1102` for `1/3/4` or `0x2102` for `2` on ground) every frame `[code][table]`. See [forced-movement.md](../rules/forced-movement.md#34-directional-evade-dash-0x00de--knockdown-breakout-roll-0x015c-codetable) for full kinematics and the S2C [0x0638 UnitCommands](0x0638-UnitCommands.md) observer contract.

## Evidence

- Registry entry: opcode 222 (`struct_size = 4`, `size = FUN_14007ede0`, `write = FUN_14007edf0`), from `FUN_14006c290` at `0x14006c7a4` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c7a4`, `FUN_14007ede0`, `FUN_14007edf0`, `FUN_14039eff0`, `FUN_14045e630`, `FUN_14039f600`, `FUN_1404d97a0..FUN_1404d9bc0`) matched the 3-bit `direction` layout field-for-field and resolved both the `1..4` direction mapping (`Forward` / `Backward` / `Left` / `Right`, `GameFormula[419..422]`) and the `FUN_14045e630` knockdown-break fork (`0x015C`). Kept `status: derived` per standing rule because those unresolved semantics were filled in place.
