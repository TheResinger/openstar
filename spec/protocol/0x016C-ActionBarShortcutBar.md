---
opcode: 0x016C
name: ActionBarShortcutBar
direction: S2C
client_functions:
  read: FUN_14008dbc0
  handler: FUN_1403b9920 (world dispatcher case 0x1403ef02d)
status: verified
date: 2026-11-25
---

# 0x016C ActionBarShortcutBar (S2C)

Populates, replaces, or clears one of the nine 12-slot temporary/auxiliary shortcut bars (`world + 0x10e8[bar_index][0..11]`) from a static `ActionBarShortcutSet.tbl` row, updates bar visibility (`world + 0x10c0[bar_index]`), and fires the Apollo event `ShowActionBarShortcut(bar_index, is_visible, non_empty_count)`.

**Where in the flow:** in world: the server grants or clears a quest/encounter floating action bar (`bar_index = 7` `FloatingSpellBar` or `8` `FloatingDynamicSpellBar`), a vehicle bar (`0` `VehicleBar`), or a pet mini-bar (`1..6`), including whenever a buff with `SpellEffectType == 23` (`ActionBarSet`) starts or ends. See [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#4-floating--temporary-action-bars-0x016c--0x016b).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `bar_index` | `ActionSetLib.CodeEnumShortcutSet` index **`0..8`** (`0` `VehicleBar`, `1` `PrimaryPetBar`, `2..6` `PetMiniBar0..4`, `7` `FloatingSpellBar`, `8` `FloatingDynamicSpellBar`; **values `>= 9` are out-of-bounds** in `FUN_1403b9920`) |
| 1 | 14 | bits | `shortcut_set_id` | `ActionBarShortcutSet.tbl` row ID (`1..16383`), or **`0`** to clear and hide the bar |
| 2 | 32 | u32 | `unit_id` | unit associated with the bar (`0` for player floating bars; vehicle or pet unit ID for unit-scoped shortcuts) |

Total payload: 50 bits (7 bytes padded).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Held-ability flush (`FUN_1403bda00`, [code]):** if `bar_index` is `0`, `7`, or `8`, calls `FUN_1403bda00(world)` first, sending [0x04DB AbilityButton](0x04DB-AbilityButton.md) release (`pressed = false`) for any held LAS abilities in `world + 0x6368`.
- **Clear path (`shortcut_set_id == 0`, [code]):**
  - Sets `world + 0x10c0[bar_index] = 0`.
  - Iterates slots `0..11` of `world + 0x10e8[bar_index]`: if an armed ground-reticle decal (`world + 0x6ce8`, `FUN_1403a1600`) belongs to that slot's spell (`slot + 0x114`), cancels the reticle (`FUN_1403a1510`), then releases and zeroes the slot pointer.
- **Populate path (`shortcut_set_id != 0`, [code]+[table]):**
  - Looks up `row = ActionBarShortcutSet[shortcut_set_id]` via `FUN_1401eae20(msg[1])` (`0x1403b994d MOV ECX, [RDI+0x4]` stays live across `JNZ 0x1403b9a24` into `CALL 0x1401eae20`, which queries `ActionBarShortcutSet.tbl` — `541` rows, IDs `1..1666`). If missing, sets `world + 0x10c0[bar_index] = 0`, logs an error passing `msg[1]`, and returns `0x80004005` without firing `ShowActionBarShortcut`.
  - Sets `world + 0x10c0[bar_index] = 1` and iterates `slot = 0..11`:
    - `row.shortcutType[slot] == 0`: releases any prior shortcut in `world + 0x10e8[bar_index][slot]` and stores `NULL`.
    - `row.shortcutType[slot] != 0`: builds `FUN_1403c1bf0(world, bar_index, row.shortcutType[slot], row.objectId[slot], &ItemLocation(4, slot), unit_id)`, stores it in `world + 0x10e8[bar_index][slot]`, and increments `non_empty_count`. (Most `ActionBarShortcutSet.tbl` rows use `shortcutType == 6` player floating-bar spell -> [0x0096 CastIndexedAction](0x0096-CastIndexedAction.md), `7` vehicle-bar spell -> `0x0096`, `12` pet command -> [0x0073 ActionBarPetCommand](0x0073-ActionBarPetCommand.md), or `3` with `objectId = 8` `Disembark` -> [0x01AF VehicleDisembarkRequest](0x01AF-VehicleDisembarkRequest.md).)
- **Keybind routing state ([code]):**
  - If `bar_index == 0`: sets `world + 0x1498 = is_visible ? 0 : 9` (when `0`, `LimitedActionSet1..8` keys `0x31..0x38` route to `VehicleBar` in `FUN_1404da740`).
  - If `bar_index` is `7` or `8`: sets `world + 0x149c = is_visible ? bar_index : 9` (`FloatingActionBar_Slot1..7` keys `0x86..0x8b, 0xda` route to `world + 0x10e8[*(world + 0x149c)][0..6]` in `FUN_1404da4e0`).
- **UI event (`[code]`+`[lua]`):** fires `ShowActionBarShortcut(bar_index, is_visible, non_empty_count)`:
  - `bar_index == 0` (`VehicleBar`): stock `ActionBarFrame.lua` (`ShowVehicleBar`, lines 569–588) swaps the main action bar to `VehicleBarMain` (`ContentType="RMSBar"`, `ContentId="0..5"`, read identically to `"SBar"` in `FUN_1406c5440`). **Server constraints (`[lua]`+`[code]`):** `ActionBarFrame.xml` only defines `ActionBarShortcutContainer1..6` (`non_empty_count > 6` throws a Lua nil-index error at `ActionBarFrame.lua:576`), and `ActionBarShortcut.Dismount` has `Visible="0"` in XML and is never shown by Lua — include `shortcutType = 3, objectId = 8` (`GCBar 8 Disembark`) or a dismount spell inside the `<= 6` slots whenever a clickable Exit button is needed, and pass `unit_id = vehicle_unit_id` (see [_VEHICLES.md](_VEHICLES.md#6-the-vehicles-action-bar)).
  - `bar_index` `4..8`: stock `ActionBarShortcut.lua` shows up to 8 buttons (`0..7`, `ContentType="SBar"`, `ContentId = bar_index * 12 + slot`).
- **Bounds warning ([code]):** `FUN_1403b9920` does **not** range-check `bar_index`; sending `bar_index > 8` corrupts memory past `world + 0x10c0` and `world + 0x10e8`.

## Evidence

- Registry entry: opcode 364 (`0x016C`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` row 364: `struct_size = 12`, `read = FUN_14008dbc0`, world dispatcher case `0x1403ef02d`, `FUN_1403b9920`) matched the 50-bit (`4 + 14 + 32`) wire layout, `ActionBarShortcutSet.tbl` slot population (`FUN_1401eae20` -> `FUN_1403c1bf0`), `world + 0x1498` / `world + 0x149c` keybind routing, and `ShowActionBarShortcut` event arguments field-for-field. Promoted `status` from `derived` to `verified`.
