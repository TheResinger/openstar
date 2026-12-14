---
opcode: 0x016B
name: ActionBarShortcutDynamic
direction: S2C
client_functions:
  read: FUN_14008dc30
  handler: FUN_1403b9c60 (world dispatcher case 0x1403ef03f)
status: verified
date: 2026-11-25
---

# 0x016B ActionBarShortcutDynamic (S2C)

Populates, replaces, or clears one of the nine 12-slot temporary/auxiliary shortcut bars (`world + 0x10e8[bar_index][0..11]`) from a server-supplied array of `(object_id, shortcut_type)` pairs instead of a static `ActionBarShortcutSet.tbl` row, updates `world + 0x10c0[bar_index]`, and fires `ShowActionBarShortcut(bar_index, is_visible, count)`.

**Where in the flow:** in world: dynamic pet bars (`bar_index = 1` `PrimaryPetBar`, e.g. Engineer bots combining `shortcut_type = 10` unit spells and `11` unit pet commands) or ad-hoc encounter floating bars (`bar_index = 8` `FloatingDynamicSpellBar` or `7` `FloatingSpellBar`). See [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#4-floating--temporary-action-bars-0x016c--0x016b).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `bar_index` | `ActionSetLib.CodeEnumShortcutSet` index **`0..8`** (`0` `VehicleBar`, `1` `PrimaryPetBar`, `2..6` `PetMiniBar0..4`, `7` `FloatingSpellBar`, `8` `FloatingDynamicSpellBar`; **values `>= 9` are out-of-bounds**) |
| 1 | 32 | u32 | `unit_id` | unit associated with the bar (`0` for player floating bars; pet or vehicle unit ID for `shortcut_type` `10` / `11`) |
| 2 | 4 | bits | `count` | number of populated leading slots (`0..12`; **`0`** clears and hides the bar) |
| 3 | count x 32 | u32[count] | `object_ids` | raw `u32` array (`FUN_140337160`, `count * 4` bytes): per-slot object ID passed to `FUN_1403c1bf0` (**every element must be nonzero** when `count > 0`) |
| 4 | count x 32 | u32[count] | `shortcut_types` | raw `u32` array (`FUN_140337160`, `count * 4` bytes): per-slot shortcut class (`1..13`, see [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#45-complete-shortcut-class-table-fun_1403c1bf0--fun_1405c9b90-codetable)) |

Total payload: `40 + 64 * count` bits. Note that `FUN_140337160` reads unaligned raw byte blocks directly from the bitstream after the 40-bit header.

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Held-ability flush (`FUN_1403bda00`, [code]):** if `bar_index` is `0`, `7`, or `8`, releases any held `0x04DB` LAS abilities in `world + 0x6368`.
- **Clear path (`count == 0`, [code]):** sets `world + 0x10c0[bar_index] = 0`, cancels any ground-reticle decal matching a cleared slot's spell (`FUN_1403a1510`), frees all 12 slots in `world + 0x10e8[bar_index]`, updates `world + 0x1498` / `world + 0x149c` to `9` if `bar_index` was `0` / `7..8`, and fires `ShowActionBarShortcut(bar_index, false, 0)`.
- **Nonzero `object_ids[i]` check ([code]):** when `count > 0`, `FUN_1403b9c60` (`0x1403b9d68..0x1403b9d7b`) verifies `object_ids[i] != 0` for every `0 <= i < count`. If **any** `object_ids[i] == 0`, it sets `world + 0x10c0[bar_index] = 0`, logs an error, and returns `0x80004005` without populating slots or firing `ShowActionBarShortcut`. Consequently, `0x016B` cannot represent interior empty gaps or `object_id == 0` entries (such as Pet Attack `shortcut_type = 11/12, object_id = 0`, which must use `0x016C` or a dedicated UI button).
- **Populate path (`count > 0`, all `object_ids[i] != 0`, [code]):**
  - Sets `world + 0x10c0[bar_index] = 1`.
  - For `slot = 0 .. min(count, 12) - 1`: builds `FUN_1403c1bf0(world, bar_index, shortcut_types[slot], object_ids[slot], &ItemLocation(4, slot), unit_id)` into `world + 0x10e8[bar_index][slot]`.
  - For `slot = count .. 11`: releases and clears any previous slot object.
  - Updates `world + 0x1498` (`0` if `bar_index == 0`) or `world + 0x149c` (`bar_index` if `bar_index` is `7` or `8`) and fires `ShowActionBarShortcut(bar_index, true, min(count, 12))`.
- **Bounds warning ([code]):** `bar_index` must be `0..8` (`>= 9` writes out-of-bounds), and `count` should be `0..12` (`<= 8` for bars rendered by `ActionBarShortcut.lua`).

## Evidence

- Registry entry: opcode 363 (`0x016B`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` row 363: `struct_size = 32`, `read = FUN_14008dc30`, world dispatcher case `0x1403ef03f`, `FUN_1403b9c60`) matched the `40 + 64 * count`-bit (`4 + 32 + 4 + u32[count] + u32[count]`) wire layout, nonzero `object_ids[i]` validation, `FUN_1403c1bf0` slot construction, and `ShowActionBarShortcut` event arguments field-for-field. Promoted `status` from `derived` to `verified`.
