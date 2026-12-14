---
opcode: 0x00C4
name: StunBreakoutDirection
direction: S2C
client_functions:
  read: FUN_14007b1d0
  dispatcher: 0x1403f0fbf
  uses: FUN_1403a81e0
status: verified
date: 2026-11-18
---

# 0x00C4 StunBreakoutDirection (S2C)

Resets `world + 0x6388..0x63ab` and stores the required stun-breakout direction mask at `world + 0x6388`. The stun controller compares this mask against [0x00C3](0x00C3-StunBreakoutInput.md)'s input masks and passes it unchanged to the Lua stun prompt (`ActivateCCStateStun`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `direction_mask` | Required breakout direction bitmask: `1` Forward, `2` Backward, `4` Left, `8` Right (`0` disables the sender) |

Read from the code: the dispatcher resets and stores the mask at `0x1403f0fbf–0x1403f0fe8`. The controller at `0x1403a8329` passes it through as the Lua event argument. `Unit.CodeEnumCCStateStunVictimGameplay` is registered at `0x1406485f0–0x140648710`; `CrowdControlGameplay.lua` checks for equality with one direction and dismisses its prompt for an unrecognized value. A zero mask leaves the sender inactive.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007246a`, `FUN_14007b1d0`, `0x1403f0fbf`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
