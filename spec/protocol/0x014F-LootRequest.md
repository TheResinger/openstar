---
opcode: 0x014F
name: LootRequest
direction: C2S
client_functions:
  write: FUN_1400887e0
  size: FUN_140082c00
  senders: FUN_14039cff0, FUN_14039d0f0 (click on loot unit or lootable unit), FUN_140516ae0 (confirm button, Lua event LootItemRequested)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x014F LootRequest (C2S)

Requests looting a single world drop or all loot on a corpse/container unit `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — clicking a loot unit or lootable corpse/container, or confirming a bind-on-pickup prompt (`LootItemRequested`) after [0x011C LootBindCheck](0x011C-LootBindCheck.md) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `owner_unit_id` | drop owner unit ID (`+0x00`: for a loot unit of kind `18`, the owner from the loot manager; for any other unit click, that unit's own ID) `[code]` |
| 1 | 32 | u32 | `loot_unit_id` | clicked loot drop ID or corpse/container unit ID (`+0x04`) `[code]` |
| 2 | 1 | bool | `confirmed` | bind-on-pickup confirmation (`+0x08`: `1` only from `FUN_140516ae0` `LootConfirm` button after [0x011C](0x011C-LootBindCheck.md); `0` on normal click) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- World click (`FUN_14039d0f0`) sends `0x014F` only when the player can act (`FUN_1403ad600`) and the target passes `FUN_1403a6440` (within interact range and either a non-empty loot entry or a unit of kind `1` or `8`) `[code]`.
- `FUN_140459330` calls `FUN_14039cff0` for a drop the player walks over ([creature-presentation.md](../rules/creature-presentation.md) §5.3), every frame while it stands on it `[code]`.
- A unit with an active group loot roll fires `PendingLootInteract(unitId)` instead `[code]`.
- An activatable unit with an activation spell (`FUN_14046c580`) sends [0x0097 ActivateTarget](0x0097-ActivateTarget.md) instead `[code]`.

## Evidence

- Registry entry: opcode 335 (`struct_size = 12`, `size = FUN_140082c00`, `write = FUN_1400887e0`), from `FUN_14006c290` at `0x1400702f0` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400702f0`, `FUN_140082c00`, `FUN_1400887e0`, `FUN_14039cff0`, `FUN_14039d0f0`, `FUN_140516ae0`) matched the 65-bit (`32 + 32 + 1`) layout and loot interaction branches field-for-field. Promoted `status` from `derived` to `verified`.
