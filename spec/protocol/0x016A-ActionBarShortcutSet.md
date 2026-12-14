---
opcode: 0x016A
name: ActionBarShortcutSet
direction: C2S
client_functions:
  write: FUN_140087ee0
  size: FUN_140087ed0
  sender: FUN_1403c2020
  callers: FUN_1406c9280, FUN_1406c83a0, FUN_1406c8fb0 (action bar drag and drop)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x016A ActionBarShortcutSet (C2S)

Places or clears a shortcut (item, macro, `GCBar` command, or `Spell4Base` ability) on a bar slot of an action set `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — dragging an ability, bag item, macro, or built-in shortcut onto an action bar slot `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `slot` | action bar slot `0..47` (`+0x00`) `[code]` |
| 1 | 4 | bits | `shortcut_type` | shortcut class for `FUN_1403c1bf0` (`+0x04`): `0` clear, `1` `Item2.tbl` item (`12..47` -> [0x0943](0x0943-ItemUseRequest.md)), `2` macro (`12..47`), `3` `GCBar` built-in (`12..47`), `4` LAS `Spell4Base` ability (`0..11`, or `12..47` when list entry kind is `4`), `13` tier-1 `Spell4Base` ability `[code][table]` |
| 2 | 32 | u32 | `object_id` | target ID (`+0x08`: `Item2.tbl` ID for type `1`, macro ID for `2`, `GCBar` `0..35` for `3`, `Spell4Base.tbl` ID for `4`/`13`, `0` when clearing) `[code][table]` |
| 3 | 3 | bits | `action_set_index` | action set index (`+0x0C`, `world + 0x6DEC`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Slot & type guards (`FUN_1403c2020` / `FUN_1406c9280`):** `slot <= 47`; nothing is sent when the slot already holds `(shortcut_type, object_id)`. Type `0` (clear) is allowed on `0..47`. Types `4` and `13` require the ability in `world + 0xA90`, active in the current spec (`FUN_1403bb170`), and `(spell + 0x108 & 0x40000000) == 0`; they are allowed on LAS slots `0..11`, and on `12..47` only when the list entry's kind (`vfunc + 0x70`) is `4`. Non-ability types (`1` item, `2` macro, `3` `GCBar`, etc.) are only allowed on auxiliary bar slots `12..47` (dragging onto `0..11` refuses locally and fires `ActionBarNonSpellShortcutAddFailed`). See [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#25-dragging-items-to-action-bars-gadget-slot--potion-shortcut-codelua) `[code]`.
- Replaces the local slot object immediately via `FUN_1403c1bf0(world, 9, shortcut_type, object_id, &ItemLocation(4, slot), 0)` without waiting for a server reply; [0x019D ActionSet](0x019D-ActionSet.md) is the server's authoritative snapshot `[code]`.

## Evidence

- Registry entry: opcode 362 (`struct_size = 16`, `size = FUN_140087ed0`, `write = FUN_140087ee0`), from `FUN_14006c290` at `0x14006fd8c` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006fd8c`, `FUN_140087ed0`, `FUN_140087ee0`, `FUN_1403c2020`, `FUN_1406c9280`) matched the 45-bit (`6 + 4 + 32 + 3`) layout and slot/type validation rules field-for-field. Promoted `status` from `derived` to `verified`.
