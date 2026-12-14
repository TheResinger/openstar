---
opcode: 0x050B
name: UpdateHousingDecor
direction: C2S
client_functions:
  size: FUN_14009d720
  write: FUN_14009d760
  element: FUN_14009d0a0
  sender: FUN_1404b8110, FUN_1404b8280, FUN_1404b84d0, FUN_1404b8b40, FUN_1404b8f30, FUN_1404b92a0, FUN_1404b95d0, FUN_1404b9660, FUN_1404b97b0
status: complete
date: 2026-11-20
---

# 0x050B UpdateHousingDecor (C2S)

Places, purchases, moves, dyes, crates, links, unlinks, poses, or destroys housing decor (`FUN_14009d760`, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `mode` | Decor batch operation (`+0x00`): `0` new placement or vendor purchase into crate, `1` modify/move/dye/crate/link/unlink/pose existing or crated decor, `2` destroy placed or crated decor |
| 1 | 32 | u32 | `count` | Number of `HousingDecorEntry` records and trailing 1-bit flags (`+0x04`) |
| 2 | count x struct | HousingDecorEntry[count] | `entries` | 700-bit decor records (`*(+0x08)`, `FUN_14009d0a0`, stride `0x68`; see [HousingDecorEntry](_STRUCTS.md#housingdecorentry) and [0x04DE](0x04DE-HousingDecorRecords.md)) |
| 3 | 1 × count | u1[] | `use_service_tokens` | `count` trailing 1-bit flags after all records (`*(+0x10)`, `0x14009d900–0x14009d90c`): `1` (`bUseToken == true`) pays Decor Color Shift dye cost in Service Tokens (`GameFormula` `2369` `dataint01 = 1`, account currency `9`) instead of Credits (`dataint0 = 100,000` = `10g`); `0` otherwise (`FUN_140522520`, `FUN_140522a40`, `FUN_1404b8680`) |

## Mode summary

- **Mode `0`:**
  - `Decor:Place()` / `PurchaseDecorColorShift` on an unplaced preview (`FUN_1404b8b40`, `FUN_140522c10`): `decor_id = 0`, `wire_decor_type` mapped from preview type (`5->4`, `6->7`, `9->6`, `10->8`, else `2`), `decor_info_id`, transform, `plot_index`, `color_id` (Mannequin packs `slot | 0x10000` at `+0x1c`); `use_service_tokens[0] = bUseToken`.
  - `HousingLib.PurchaseDecorIntoCrate(info, color)` / `PurchaseDecorColorShift` (`FUN_1404b8f30`, `FUN_140522c10`): `wire_decor_type = 0`, `decor_info_id = info`, `color_id = color` (`+0x60`), other fields `0`.
- **Mode `1` (sent directly by `FUN_1404b8110`/`FUN_1404b8280`/`FUN_1404b84d0` or queued via `FUN_1404b92a0` and flushed by `FUN_1404b95d0`):**
  - `Decor:Place()` on an existing placed or crate decor (move/reposition/place-from-crate): `decor_id`, `decor_info_id`, transform, `wire_decor_type` from `HousingDecorInfo.hookTypeId` (`12->4`, `22->6`, `53->7`, `54->8`, else `2`), `use_service_tokens[i] = bUseToken`.
  - `DecorColorShift` (`ActionConfirmButton` type `0x26`, `FUN_140522520` -> `FUN_140522600` -> `FUN_1404b8110`): updates `color_id` (`+0x60`) on a placed or crated decor with `use_service_tokens[0] = bUseToken`.
  - `Decor:Crate()`: same record with `wire_decor_type = 0` (also queues an Unlink entry for each linked child via `FUN_1404b8440`).
  - `Link` (`FUN_1404b84d0`) / `Unlink` (`FUN_1404b8280`) / `UnlinkAllChildren` (`FUN_1404b8440`) / `SetMannequinPose`: sets or clears `parent_decor_id` (`+0x58`), or updates Mannequin pose in `+0x1c` bits `16+`.
- **Mode `2`:**
  - `Decor:DestroyDecor()` (`FUN_1404b9660`) and `Residence:DestroyDecorFromCrate()` (`FUN_1404b97b0`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140076f56`, `FUN_14009d720`, `FUN_14009d760`, `FUN_14009d0a0`) matched the `3 + 32 + count * 700 + count * 1` bit layout field-for-field, and `ActionConfirmButton` handlers `FUN_140522520`/`FUN_140522600` (`DecorColorShift`) and `FUN_140522a40`/`FUN_140522c10` (`PurchaseDecorColorShift`) together with `FUN_1404b8680` (`GameFormula` `2369`) proved the trailing 1-bit `use_service_tokens` array.
