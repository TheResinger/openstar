---
opcode: 0x0674
name: PathMessage0674
direction: S2C
client_functions:
  read: FUN_14007aae0
  dispatcher: 0x1403ed09d
  uses: FUN_1403d2d60, FUN_1406f02a0
status: verified
date: 2026-11-18
---

# 0x0674 PathMessage0674 (S2C)

Updates the state and percentage progress of a Settler infrastructure project (`SettlerInfrastructureUpdated`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `infrastructure_id` | `PathSettlerInfrastructure.tbl` row ID (`+0x00`) |
| 1 | 2 | bits | `state` | `SettlerInfrastructureState`: `0` `Inactive`, `1` `Building`, `2` `Built` (`+0x04`) |
| 2 | 32 | f32 | `percent` | Progress percentage `0.0..100.0` stored at `infra+0x14` (`+0x08`) |

Inline dispatch branch `0x1403ed09d` resolves `infrastructure_id` through `FUN_1403d2d60`, updates `infra+0x10` when `state` changes, writes `percent` to `infra+0x14` (`0x1403ed0dd`), and fires `SettlerInfrastructureUpdated`. `PlayerPathLib.GetInfrastructureStatusForMission` (`FUN_1406f02a0`) exports `infra+0x10` as `eState` (`0x1406f17e9–0x1406f189f`) and scales total count (`state == 1`) or duration (`state == 2`) by `percent * 0.01f` (`0x140b79d3c` at `0x1406f0376–0x1406f0403`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c725`, `FUN_14007aae0`, `0x1403ed09d`, `FUN_1403d2d60`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `partial` to `verified`.
