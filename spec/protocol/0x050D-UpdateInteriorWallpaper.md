---
opcode: 0x050D
name: UpdateInteriorWallpaper
direction: C2S
client_functions:
  size: FUN_14009ddb0
  write: FUN_14009ddd0
  element: FUN_14009d0a0
  sender: FUN_1404b79d0, FUN_1404b7bc0
  lua: FUN_1406aca10
status: derived
date: 2026-11-18
---

# 0x050D UpdateInteriorWallpaper (C2S)

Purchases or resets interior remodel options `1..6` (`Wallpaper`, `Floor`, `Ceiling`, `Trim`, `Lighting`, `Music`) via `Residence:PurchaseInteriorWallpaper` (`FUN_1406aca10 -> FUN_1404b79d0`) and `Residence:RemoveInteriorWallpaper` (`FUN_1404b7bc0`), sent on world selector `3` (`4392` bits fixed).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 x 32 | u32[6] | `replaces_existing` | Six `u32` flags (`+0x00..+0x17`, raw `FUN_1403360d0`), one per interior option `1..6`: `1` when replacing/removing an existing wallpaper decor instance, `0` otherwise |
| 1 | 6 x struct | HousingDecorEntry[6] | `entries` | Six 700-bit `HousingDecorEntry` records (`+0x18..+0x287`, `FUN_14009d0a0`), one per interior option `1..6` (all-zero for unchanged slots; see [HousingDecorEntry](_STRUCTS.md#housingdecorentry)) |

| `HousingDecorEntry` offset | Changed purchase slot (`FUN_1404b79d0`) | Remove slot (`FUN_1404b7bc0`) |
|---|---|---|
| `+0x00, +0x08` (`residence`) | Active residence identity | Active residence identity |
| `+0x10` (`decor_id`) | Existing wallpaper `decor_id` or `0` | Existing wallpaper `decor_id` |
| `+0x18` (`wire_decor_type`) | `3` (`Wallpaper`) | `3` (`Wallpaper`) |
| `+0x20` (`hook_sector`) | Local player's `world_zone_id` (`player + 0x17e8`) | Local player's `world_zone_id` (`player + 0x17e8`) |
| `+0x24` (`hook_index`) | 1-based interior option `1..6` | 1-based interior option `1..6` |
| `+0x4c` (`decor_info_id`) | Requested `HousingWallpaperInfo.tbl` ID (validated against option flag bits `1, 4, 8, 0x10, 0x20, 0x80`) | `5` (default reset row in `HousingWallpaperInfo.tbl`, `flags = 29`) |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400770a0`, `FUN_14009ddb0`, `FUN_14009ddd0`, `FUN_1404b79d0`, `FUN_1404b7bc0`) confirmed the fixed `4392`-bit layout (`6 * 32 + 6 * 700`) and resolved `player + 0x17e8` (`world_zone_id`), the `HousingWallpaperInfo.tbl` validation flags, and constant `5` (the reset `HousingWallpaperInfo` row) in place. Set `status: derived`.
