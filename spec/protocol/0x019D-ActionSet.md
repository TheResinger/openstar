---
opcode: 0x019D
name: ActionSet
direction: S2C
client_functions:
  read: FUN_14008da70
  dispatcher: 0x1403ef01b
  handler: FUN_1403b97a0
  uses: FUN_1403c1bf0 (shortcut factory)
status: verified
date: 2026-11-19
---

# 0x019D ActionSet (S2C)

Populates slots of one of the four action sets (`world + 0xAC0`: `4` sets x `0x30` slots) and updates its unlock flags (`world + 0x1448`) `[code]`.

**Where in the flow:** world entry and after every action-set edit or spec change `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `action_set_index` | action set index `0..3` (`+0x00`; values `>= 4` fail with `0x80004005`) `[code]` |
| 1 | 2 | bits | `flags` | stored at `world + 0x1448[action_set_index]` (`+0x04`): bit `0` (`0x1`) = action set unlocked (`GetNumUnlockedSpecs`, `SetCurrentSpec`, `0x0174` guard); bit `1` unread `[code]` |
| 2 | 6 | bits | `result` | `1` = success; any other value also fires `ActionSetError(result)` after applying `entries` (`+0x08`) `[code]` |
| 3 | 6 | bits | `entry_count` | number of `ActionSetEntry` records (`+0x0C`) `[code]` |
| 4 | entry_count x struct | ActionSetEntry[entry_count] | `entries` | slot updates (`+0x10`, see [ActionSetEntry](_STRUCTS.md#actionsetentry)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Per listed entry only: slot `location.slot` (must be `< 0x30`; unlisted slots keep their existing shortcut) is released and replaced by `FUN_1403c1bf0(world, 9, shortcut_type, object_id, &location, 0)`: `0` clears the slot, `1` = `Item2.tbl` item ([0x0943](0x0943-ItemUseRequest.md)), `2` = macro, `3` = `GCBar` built-in `0..35`, `4` = LAS ability (`Spell4Base` in `world + 0xA90`, [0x04DB](0x04DB-AbilityButton.md) / [0x009A](0x009A-CastAbilitySlot.md)), `6`/`7`/`10` = indexed bar spells ([0x0096](0x0096-CastIndexedAction.md)), `11`/`12` = pet commands ([0x068A](0x068A-ActionBarUnitPetCommand.md) / [0x0073](0x0073-ActionBarPetCommand.md)), `13` = tier-1 `Spell4Base` ability (`5, 8, 9, 14, 15` return `NULL`) `[code][table]`.
- **The gadget:** a type 4 entry whose ability is in `world + 0xA90` and was added with reason `27` (`Gadget`; the entry's `+0x44`, read by its vtable `+0x70` at `0x14029f8a0`) gives the `GCBar` 0 built-in instead (`0x1403c1bf0` case 4). The client never puts it in the set by itself (only `0x019D` and the player's own changes, `FUN_1403c2020`, fill one): a server has to add the worn gadget's `Spell4Base` to the ability list with that reason and send slot 8 as type 4 with it. Slots `8..11` show a shortcut only with a spell that is no class ability (`FUN_1403c1ea0`), so the stock bar's slot 8 is empty while no gadget is worn. Without the entry the button stays empty and the gadget's key (input action 57, `FUN_1404da3e0`) works all the same `[code]`.
- Clears staged tier edits (`world + 0x1458`) and sets `world + 0x6DDC = -1` so spent ability points recompute on demand `[code]`.
- Does not fire `AbilityBookChange` itself ([0x00B2](0x00B2-ActionSetCacheClear.md) / [0x01A0](0x01A0-AbilityBook.md) do) `[code]`.

## Evidence

- Registry entry: opcode 413 (`struct_size = 24`, `read = FUN_14008da70`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008da70`, `FUN_1403ec6a0` at `0x1403ef01b`, `FUN_1403b97a0`, `FUN_1403c1bf0`) matched the `3 + 2 + 6 + 6 + entry_count * 77` layout and all `ActionSetEntry` / `ActionSetError` handling field-for-field. Promoted `status` from `derived` to `verified`.
