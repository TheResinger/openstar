---
opcode: 0x015C
name: KnockdownBreak
direction: C2S
client_functions:
  size: FUN_14007ede0
  write: FUN_14007edf0
  sender: FUN_14039f600
  uses: FUN_14039eff0, FUN_14039f590
status: verified
date: 2026-11-18
---

# 0x015C KnockdownBreak (C2S)

Requests the directional dash used to recover from knockdown (`FUN_14039f600` at `0x14039f8dd`, world selector `3`). Stun breakout uses [0x00C3](0x00C3-StunBreakoutInput.md) instead.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `break_selector` | Knockdown dash direction: `1` Forward, `2` Backward, `3` Left, `4` Right |

Read from the code: the input table names action IDs `0xA2–0xA5` `DashForward`, `DashBackward`, `DashLeft`, `DashRight`. The action jump tables (`0x1404d8914` / `0x1404d8768`) pass selectors `1..4` to `FUN_14039eff0`. When the controlled unit is knocked down (`unit + 0x358 != 0`, CC state `8` `Knockdown`), `FUN_14039eff0` delegates to `FUN_14039f600`, which maps selectors `1..4` via `FUN_14039f590` to `GameFormula` `479`, `480`, `477`, `478` (`Spell4` `28772`, `28773`, `28770`, `28771`). Selector `0` sends nothing. World-space direction vectors match [0x00DE Dash](0x00DE-Dash.md) (`1` Forward `f`, `2` Backward `-f`, `3` Left `Up x f = (+f_z, 0, -f_x)`, `4` Right `f x Up = (-f_z, 0, +f_x)`), running at `11.6 m/s` (`GF 481`) for `600 ms` (`GF 482`) with `1 - u^4` taper (`5.568 m`) and a `500 ms` (`GF 483`) post-roll `0x20000` lockout (`SetState` `0x8102` for `1/3/4` or `0x10102` for `2` on ground, without bit `0x2` and without moving while Knockdown is still on the unit; see [forced-movement.md](../rules/forced-movement.md#34-directional-evade-dash-0x00de--knockdown-breakout-roll-0x015c-codetable)) `[code][table]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078d63`, `FUN_14007ede0`, `FUN_14007edf0`, `FUN_14039f600`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
