---
opcode: 0x009D
name: CastSpell
direction: C2S
client_functions:
  write: FUN_140093f80
  size: FUN_140093f70
  sender: FUN_14039b340 (action executor case 5; FUN_14039b930, FUN_1404d8db0, FUN_1405c97a0, FUN_140559920)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x009D CastSpell (C2S)

Context-shortcut spell cast request by 18-bit `Spell4.tbl` ID, with target unit and world position `[code][table]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`. `client_cast_id` is the client's per-cast counter (`DAT_140c1e71c`, incremented in `FUN_14053c500`, stored at `cast_object + 0x60`) `[code]`.

**Where in the flow:** in world — casting a server-granted context shortcut spell ([0x0176 ContextSpellShortcut](0x0176-ContextSpellShortcut.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast counter (`+0x00`) `[code]` |
| 1 | 18 | bits | `spell_id` | `Spell4.tbl` row ID passed to `FUN_14039b340` (`+0x04`) `[code][table]` |
| 2 | 32 | u32 | `target_unit_id` | target unit ID chosen by `FUN_14055bdc0` (`+0x08`, `0` for none) `[code]` |
| 3 | struct | Vector3 | `position` | target unit position (`unit + 0x11E0..`) when a target unit exists, else stored ground position (`world + 0x6D10..`, `+0x0C`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Context-shortcut membership gate (`FUN_14039b340`):** scans the red-black tree at `world + 0x1480` (populated by [0x0176 ContextSpellShortcut](0x0176-ContextSpellShortcut.md)) for an active node with `node->spell4_id == spell_id`; if none exists, fails locally with cast result `1` (`UnableToCreateSpell`) without sending `0x009D` `[code]`.
- **Callers:** tracker shortcut buttons `TSMBar`/`TSQBar`/`TSQOBar`/`TSPEOBar`/`TSCBar` (`FUN_1405c97a0`), `CastObjectiveAbility` (`0x30`, `FUN_14039b930(world, 0x1E)` for owner types `1..4`), and `PathAction` (`0x23`, `FUN_14056f9f0 -> FUN_14039b930(world, 0x01)` for owner type `0`). See [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#32-how-context-spell-shortcuts-are-cast-0x009d-castspell-codelua) `[code]`.
- **Debounce, ground reticle & deferral:** enforces the `200` ms per-`Spell4Base` debounce (`FUN_1403a1630`), standard cast validation (`FUN_1403988d0`), ground-reticle mode `5` (`world + 0x6CF4 = 5`, `world + 0x6CFC = spell_id`, confirmed on world click in `FUN_1404d8db0`), stand-up/dismount deferral (`world + 0x6648 = 5`, resumed in `FUN_14039eaf0`), and out-of-range auto-approach mode `7` (`FUN_140559920`) `[code]`.

## Evidence

- Registry entry: opcode 157 (`struct_size = 24`, `size = FUN_140093f70`, `write = FUN_140093f80`), from `FUN_14006c290` at `0x14007420f` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007420f`, `FUN_140093f70`, `FUN_140093f80`, `FUN_14039b340`, `FUN_1405c97a0`) matched the fixed 178-bit (`32 + 18 + 32 + 96`) layout and context-shortcut membership check field-for-field. Promoted `status` from `derived` to `verified`.
