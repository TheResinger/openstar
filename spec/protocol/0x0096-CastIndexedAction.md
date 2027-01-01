---
opcode: 0x0096
name: CastIndexedAction
direction: C2S
client_functions:
  write: FUN_140093d30
  size: FUN_140093d20
  sender: FUN_14039ac90 (action executor case 3; FUN_1404d8db0, FUN_1405c9b90, FUN_140559920)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x0096 CastIndexedAction (C2S)

Spell cast request identified by two 4-bit action-bar indices (`slot_index`, `bar_group`), with target unit and world position `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`. `client_cast_id` is the client's per-cast counter (`DAT_140c1e71c`, incremented in `FUN_14053c500`, stored at `cast_object + 0x60`) `[code]`.

**Where in the flow:** in world — temporary, floating, vehicle, or pet spell-bar cast identified by `(bar_group, slot_index)` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast counter (`+0x00`) `[code]` |
| 1 | 4 | bits | `slot_index` | 0-based slot within the bar (`0..11`, computed mod `12` in `FUN_1405c9b90`; `+0x04`, cached at `world + 0x66A0`) `[code]` |
| 2 | 4 | bits | `bar_group` | `ActionSetLib.CodeEnumShortcutSet` bar selector (`+0x08`, cached at `world + 0x66B8`): shortcut kind `6` / `10` passes `shortcut[0x3F]`, and shortcut kind `7` (vehicle/taxi bar, `vehicle->kind` in `{3, 9}`) passes `raw_slot / 12` `[code]` |
| 3 | 32 | u32 | `target_unit_id` | target unit ID chosen by `FUN_14055bdc0` (`+0x0C`, `0` for none) `[code]` |
| 4 | struct | Vector3 | `position` | target unit position (`unit + 0x11E0..`) or ground-reticle position (`world + 0x6D10..`, `+0x10`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- The spell itself is not on the wire (validated locally from `shortcut + 0x114` in `FUN_14039ac90`): the server resolves it from `(bar_group, slot_index)`, where `bar_group` is `ActionSetLib.CodeEnumShortcutSet` (`0` `VehicleBar`, `1` `PrimaryPetBar`, `2..6` `PetMiniBar0..4`, `7` `FloatingSpellBar`, `8` `FloatingDynamicSpellBar`) populated by [0x016C ActionBarShortcutBar](0x016C-ActionBarShortcutBar.md) or [0x016B ActionBarShortcutDynamic](0x016B-ActionBarShortcutDynamic.md). See [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#4-floating--temporary-action-bars-0x016c--0x016b) `[code]`.
- **Callers in `FUN_1405c9b90` (always on click or key-up `param_2 == 0`):** shortcut kinds `6` (floating / temporary spell bar on the local player, syncing `player + 0x108` target from `controlled_unit + 0x108`), `7` (vehicle action bar on `FUN_14039dfb0()`, using the attached kind-3 vehicle or kind-9 taxi as caster when present), and `10` (pet / auxiliary unit bar on `shortcut[0x40]`) `[code]`.
- **Ground-reticle spells (`Spell4TargetMechanics.targetType == 4`, e.g. `Spell4TargetMechanics 10`, `*(int *)(*(lVar5 + 0x70) + 0x7c) == 4`):** `FUN_14039ac90` arms ground-reticle mode `2` (`local_player` caster), `3` (active pet unit caster in `world + 0x6FA8` checked by `FUN_1403c0960`, storing `caster_id` at `world + 0x6CF0`), or `4` (`kind == 3` vehicle caster matched by `FUN_14039df50`) in `world + 0x6CF4` (defaulting to `6` when none match, e.g. if `shortcutType == 7` is used on a `kind == 9` taxi not in `world + 0x6FA8`); world left-click (`FUN_1404d8db0`) re-calls `FUN_14039ac90` to send `0x0096` at the place `FUN_14053a210` keeps in `world + 0x6D10` for modes `2`, `3`, and `4` (canceling on mode `6`, whereas pressing the bar hotkey a second time hits `FUN_14039ac90` directly and still sends `0x0096`). See [../rules/vehicles.md](../rules/vehicles.md) `[code][table]`.
- **Contrast with other bar shortcut kinds:** pet commands on the same bar use [0x068A](0x068A-ActionBarUnitPetCommand.md) (kind `11`) or [0x0073](0x0073-ActionBarPetCommand.md) (kind `12`), where `bar_index` precedes `slot_index` (`{u32 bar_index, u32 slot_index}`); `GCBar` `8` (`Disembark`, kind `3`) sends [0x01AF](0x01AF-VehicleDisembarkRequest.md); `GCBar` Recall shortcuts (`18, 19, 21, 28, 29`, kind `3`) dispatch through `FUN_1405c9900` to [0x04DB AbilityButton](0x04DB-AbilityButton.md) / [0x009A CastAbilitySlot](0x009A-CastAbilitySlot.md) `[code]`.

- **Openstar:** `Units::cast_bar_spell` (`crates/lua/src/action_bar.rs`); [ground-reticle.md](../rules/ground-reticle.md) §2.1 has the checks. The walk into range (`0x69`) is in [interaction.md](../rules/interaction.md) §3.4.

## Evidence

- Registry entry: opcode 150 (`struct_size = 28`, `size = FUN_140093d20`, `write = FUN_140093d30`), from `FUN_14006c290` at `0x140074195` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140074195`, `FUN_140093d20`, `FUN_140093d30`, `FUN_14039ac90`, `FUN_1405c9b90`) matched the 168-bit (`32 + 4 + 4 + 32 + 96`) layout and all shortcut callers field-for-field. Promoted `status` from `derived` to `verified`.
