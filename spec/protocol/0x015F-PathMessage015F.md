---
opcode: 0x015F
name: PathMessage015F
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_140571200
status: verified
date: 2026-11-18
---

# 0x015F PathMessage015F (C2S)

Commands the Scientist's currently deployed ScanBot to scan (`ScanBotAction`). Sent via world selector `3` (`FUN_1403f4900`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

The Scientist primary path action (`FUN_140571200`) sends this scan request when path manager `+0xC0` contains a nonzero deployed ScanBot state (`0x140571204–0x140571224`). It carries neither bot ID nor target ID; without a deployed bot this action sends [0x0180](0x0180-PathMessage0180.md) instead.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c921`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_140571200`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
