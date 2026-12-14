---
opcode: 0x0516
name: HousingNeighborEntryResult
direction: S2C
client_functions:
  read: FUN_14009edd0
  entry: FUN_14009cf10
  dispatcher: default_unhandled (0x1403f12d2)
status: derived
date: 2026-11-18
---

# 0x0516 HousingNeighborEntryResult (S2C)

Registered S2C housing neighbor message (`FUN_14006c290` at `0x1400777d1`, `245` bits fixed) with **no handler case** in the retail world dispatcher `FUN_1403ec6a0`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingNeighborRecord | `neighbor` | 238-bit neighbor record (`+0x00..+0x27`, `FUN_14009cf10`; see [HousingNeighborRecord](_STRUCTS.md#housingneighborrecord)) |
| 1 | 7 | bits | `code` | Unresolved 7-bit code (`+0x28`, `0x14009edf5–0x14009ee0b`) |

Unlike [0x0519](0x0519-HousingNeighborUpdate.md) (which appends a `3`-bit `op` and is handled by `FUN_1404bb790`), `0x0516` appends `7` bits and falls into the world jump table's unhandled default branch (`0x1403f12d2`). Do not send `0x0516` in place of `0x0519` or [0x0536](0x0536-HousingResult.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400777d1`, `FUN_14009edd0`, `FUN_14009cf10`, `FUN_1403ec6a0`) matched the `238 + 7` bit layout field-for-field. Set `status: derived` because the opcode is unhandled in the retail client and `code` remains unproven.
