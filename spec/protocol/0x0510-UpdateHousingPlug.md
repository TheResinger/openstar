---
opcode: 0x0510
name: UpdateHousingPlug
direction: C2S
client_functions:
  size: FUN_14009d520
  write: FUN_14009d560
  sub_write: FUN_140085170, FUN_1403360d0
  sender: FUN_1404b73e0, FUN_1404b7540, FUN_1404b7620
  uses: FUN_1404bc060, FUN_1404b72b0
status: derived
date: 2026-11-18
---

# 0x0510 UpdateHousingPlug (C2S)

Places, rotates, removes, or repairs a housing plot plug (`FUN_14009d560`, `1169` bits fixed, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Active `(realm_id, residence_id)` (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 32 | u32 | `plot_info_id` | `HousingPlotInfo.tbl` row ID resolved by `FUN_1404bc060` (`+0x10`) |
| 2 | 32 | u32 | `plug_item_id` | `HousingPlugItem.tbl` ID (`+0x14`; `0` for `RemovePlug` and `RepairPlug`) |
| 3 | 32 | u32 | `facing` | Plug facing selector (`+0x18`; default `4` on `PlacePlug` and on warplots, `0` on `RemovePlug`/`RepairPlug`) |
| 4 | 32 | u32 | `unknown_1c` | Always `0` across all client senders (`+0x1c`) |
| 5 | 3 | bits | `op` | `1` `PlacePlug` / `SetPlugRotation`, `2` `RemovePlug`, `4` `RepairPlug` (`+0x20`) |
| 6 | 20 bytes | u8[20] | `contribution_block_0` | Contribution slot 0 (`+0x24..+0x37`, `FUN_1403360d0`: first `u32` = `HousingContributionInfo.contributionPointRequirement` on `op` `1`/`4`, trailing 16 bytes `0`) |
| 7 | 20 bytes | u8[20] | `contribution_block_1` | Contribution slot 1 (`+0x38..+0x4b`) |
| 8 | 20 bytes | u8[20] | `contribution_block_2` | Contribution slot 2 (`+0x4c..+0x5f`) |
| 9 | 20 bytes | u8[20] | `contribution_block_3` | Contribution slot 3 (`+0x60..+0x73`) |
| 10 | 20 bytes | u8[20] | `contribution_block_4` | Contribution slot 4 (`+0x74..+0x87`) |

For `PlacePlug`/`SetPlugRotation` (`op = 1`) and `RepairPlug` (`op = 4`), the first `u32` of each 20-byte block is populated from `+0x08` (`contributionPointRequirement`) of the `HousingContributionInfo` row referenced at `HousingPlugItem + 0x48 + 4 * i`, with the trailing 16 bytes zeroed (`all zero` for `RemovePlug`, `op = 2`). `RepairPlug` (`FUN_1404b7620`) looks up the currently installed `plug_item_id` from the cached [0x04E1](0x04E1-HousingPlotRecords.md) plot record to fill the contribution blocks, while sending `0` in `plug_item_id` and `facing`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140076f1f`, `FUN_14009d520`, `FUN_14009d560`, `FUN_1404b73e0`, `FUN_1404b7540`, `FUN_1404b7620`) matched the `1169`-bit layout field-for-field. Set `status: derived` because `unknown_1c` (`0`) and the trailing 16 zero bytes of each 20-byte contribution block remain unproven on the server.
