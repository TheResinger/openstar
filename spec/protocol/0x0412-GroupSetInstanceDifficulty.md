---
opcode: 0x0412
name: GroupSetInstanceDifficulty
direction: C2S
client_functions:
  size: FUN_1400833e0
  write: FUN_1400833f0
  sender: FUN_140743f30
status: verified
date: 2026-11-18
---

# 0x0412 GroupSetInstanceDifficulty (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | Active group ID (`+0x00`, `*(world + 0x6c50) + 0x48`) |
| 1 | 2 | bits | `difficulty` | `GroupLib.Difficulty` (`+0x08`): `0` `Normal`, `1` `Veteran` |

`GroupLib.SetInstanceDifficulty` (`FUN_140743f30`) reads the group's ID from `+0x48` and sends on selector 11 (`FUN_1403f4740`) at `0x140743fd5`. The enum is registered at `0x140746890–0x1407468b2`. This does not answer the portal dialog, which calls `GameLib.SetInstanceSettings` and uses [0x0163](0x0163-SelectInstanceSettings.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006ef97`, `FUN_1400833e0`, `FUN_1400833f0`, `FUN_140743f30`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
