---
opcode: 0x04DE
name: HousingDecorRecords
direction: S2C
client_functions:
  read: FUN_14009e720
  entry: FUN_14009d350
  dispatcher: 0x1403efe0f
  handler: FUN_1404baad0
  uses: FUN_1405ab8c0, FUN_1405abbf0, FUN_1405abdc0, FUN_1405ae900, FUN_1405b19b0
status: derived
date: 2026-11-18
---

# 0x04DE HousingDecorRecords (S2C)

Delivers placed, crated, or deleted decor records for a loaded housing `Residence`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of `HousingDecorEntry` records (`+0x00`; **must be `>= 1`**, because `FUN_1404baad0` dereferences `entries[0]` before checking `count`) |
| 1 | 32 | u32 | `pending` | Integer more-chunks-pending flag/counter (`+0x04` -> `residence + 0x1f4`; world-load gate `FUN_1405b19b0` blocks loading screen completion until `0`) |
| 2 | count x struct | HousingDecorEntry[count] | `entries` | 700-bit decor records (`*(+0x08)`, `FUN_14009d350`; see [HousingDecorEntry](_STRUCTS.md#housingdecorentry)) |

## Batch and operation handling

`FUN_1404baad0` looks up a **single loaded residence** from `entries[0].residence` (`0x1404baae4–0x1404bab18`) and applies every record in the batch to that object, then stores `pending` (`+0x04`) at `residence + 0x1f4` and re-attaches plot decor (`FUN_1404c9930`). Never send `count = 0`: a residence with no decor needs no `0x04DE` (`residence + 0x1f4` starts at `0`).

The switch at `0x1404bac7c` maps `wire_decor_type` (`+0x18`) to `CodeEnumDecorHookType`:

| `wire_decor_type` (`+0x18`) | Local type (`CodeEnumDecorHookType`) |
|---|---|
| `0` | `8` (`Crate`) |
| `1`, `5`, `> 8` | Skipped |
| `2` | `7` (`DefaultHook`) |
| `3` | `4` (`Wallpaper`) |
| `4` | `5` (`FreePlace`) |
| `6` | `9` (`Landscape`) |
| `7` | `6` (`WarplotFreePlace`) |
| `8` | `10` (`Mannequin`) |

Per recognized record:
- **`decor_info_id == 0` (`+0x4c == 0`):** calls `FUN_1405abbf0` to **delete/remove** the decor from both the crate map (`residence + 0x1b8`) and the world, clear any bound unit, and fire `HousingMyResidenceDecorChanged`.
- **`wire_decor_type == 0` and `decor_info_id != 0`:** calls `FUN_1405abdc0` to remove any placed world instance and insert `{decor_id, decor_info_id, color_id}` (`+0x10`, `+0x4c`, `+0x60`) into the crate set, firing `HousingMyResidenceDecorChanged(0)`.
- **Other accepted types (`2, 3, 4, 6, 7, 8`) with `decor_info_id != 0`:** calls `FUN_1405ab8c0` to create or update the placed decor in the world (`scale` `+0x2c`, `pos` `+0x30..+0x38`, `rot` `+0x3c..+0x48`, `parent_decor_id` `+0x58`, `color_id` `+0x60`), and when `HousingDecorInfo.creature2IdActiveProp != 0` and `unit_id != 0` (`+0x50`), binds the decor to `unit_id` via `FUN_1405ae900` (same path as [0x053A](0x053A-BindHousingDecorUnit.md)).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077579`, `FUN_14009e720`, `FUN_14009d350`, `FUN_1404baad0`) confirmed the `32 + 32 + count * 700` bit layout and corrected three items in place:
1. **`pending` (`+0x04` -> `residence + 0x1f4`) is an integer pending-load flag, NOT a float:** the `movss` at `0x1406ae988` (`0x1406ae8c1`) reads `*(world + 0x71a8) + 0x1f4` (camera/viewport object), not `Residence + 0x1f4`.
2. **`decor_info_id == 0` (`+0x4c`) deletes the decor** (`FUN_1405abbf0`).
3. **Resolved tail fields:** `+0x58` is `parent_decor_id` (`u64`) and `+0x60` is `color_id` (14-bit `ColorShift` ID).
Set `status: derived` (non-wallpaper hooked subfields in `+0x1c..+0x24` remain partially open).
