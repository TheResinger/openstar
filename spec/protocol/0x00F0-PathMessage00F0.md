---
opcode: 0x00F0
name: PathMessage00F0
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  sender: FUN_1405712a0
status: verified
date: 2026-11-18
---

# 0x00F0 PathMessage00F0 (C2S)

Dismisses the Scientist's deployed ScanBot (`ScientistToggleScanBot` `FUN_1405712a0`, `ScanBotDismiss`). Sent via world selector `3` (`FUN_1403f4900`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | No payload bits (`FUN_140001ba0`) |

The explicit ScanBot toggle sends this dismissal request if the active path is Scientist (`2`) and path manager `+0xC0` contains a nonzero deployed ScanBot state (`0x1405712b0–0x140571339`, set by [0x0669](0x0669-PathMessage0669.md)). Without an active bot the toggle requests deployment via [0x0180](0x0180-PathMessage0180.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c98f`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_1405712a0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
