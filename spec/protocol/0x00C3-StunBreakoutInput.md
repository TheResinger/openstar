---
opcode: 0x00C3
name: StunBreakoutInput
direction: C2S
client_functions:
  size: FUN_140084ba0
  write: FUN_14008acd0
  sender: FUN_1403a84d0
status: verified
date: 2026-11-18
---

# 0x00C3 StunBreakoutInput (C2S)

During active stun breakout (`GameFormula` `1108`, 250 ms tick), the client reports changes to the held keys and releases accumulated since the previous update via world selector `3` (`FUN_1403f4900`). Both fields use the same directional flags.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `released_mask` | Directions released since the previous update (`+0x00`, `world + 0x63a4`); cleared by the sender after processing |
| 1 | 8 | u8 | `held_mask` | Directions currently held (`+0x01`, `world + 0x63a5`) |

| Mask | Direction | Named input action (ID) |
|---|---|---|
| 0x01 | Forward | StunBreakoutUp (0xC8) |
| 0x02 | Backward | StunBreakoutDown (0xC9) |
| 0x04 | Left | StunBreakoutLeft (0xCA) |
| 0x08 | Right | StunBreakoutRight (0xCB) |

Read from the code: the input name table (`0x140c32790`) and action jump tables (`0x1404d8914` / `0x1404d8768`) map the keys to callbacks (`FUN_1404d9ca0`..`FUN_1404d9e80`). These callbacks accumulate release bits at `world + 0x63A4` and track held state at `+0x75F4` through `+0x7600`. The sender builds the held mask at `+0x63A5`, compares it with the previous held mask at `+0x63A6`, copies `+0x63A4` into byte 0 (`0x1403a86b0`) and `+0x63A5` into byte 1, and sends at `0x1403a86c2`.

See [0x00C4](0x00C4-StunBreakoutDirection.md) for the server's requested direction, and [0x015C](0x015C-KnockdownBreak.md) for knockdown recovery input.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400711c3`, `FUN_140084ba0`, `FUN_14008acd0`, `FUN_1403a84d0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
