---
opcode: 0x009A
name: CastAbilitySlot
direction: C2S
client_functions:
  write: FUN_140093360
  size: FUN_140093350
  sender: FUN_14039a040 (action executor FUN_14039eaf0 case 4; FUN_140559920, FUN_1405c8ec0, FUN_1405c9900, FUN_1403bd6d0, FUN_1403bdb90, FUN_1403be120, FUN_1404d8db0, Lua ExplorerApplyRelicSpell)
  send: FUN_1403f4900
status: derived
date: 2026-11-19
---

# 0x009A CastAbilitySlot (C2S)

Non-button-state spell cast request by `world + 0xA90` ability-list index `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`. `client_cast_id` is the client's per-cast counter (`DAT_140c1e71c`, incremented in `FUN_14053c500`, stored at `cast_object + 0x60`) `[code]`.

**Where in the flow:** in world — fallback / non-hold cast of an ability in the client's active ability list (`world + 0xA90`), NOT the default `LASBar` action-bar path `[code]`. Under default client options, `LASBar` (`FUN_1405c8ec0`) sends [0x04DB AbilityButton](0x04DB-AbilityButton.md) press/release instead `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast counter (`+0x00`; echoed by [0x080F](0x080F-SpellTargetDurationReset.md) / cast-start S2C messages) `[code]` |
| 1 | 16 | u16 | `slot` | 0-based index into the active ability-slot array `world + 0xA90` (count at `world + 0xA98`, `+0x04`), looked up from `Spell4Base` ID via `FUN_1403bb050` — NOT the `0..7` action-bar button index `[code]` |
| 2 | 32 | u32 | `target_unit_id` | target unit ID (`+0x08`, `cast_object + 0x158` = `cast_params + 0x24`), chosen by `FUN_14055bdc0` (`0` for none) `[code]` |
| 3 | 1 | bool | `unknown_c` | `1` when `spell.useButtonDownForAbilities == 0` (`DAT_140c45e90` off) or `world + 0x6364 != 0`, else `0` (`+0x0C`) `[code]`; exact server-side effect `[unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **When `0x009A` is sent instead of `0x04DB` (`FUN_1405c8ec0`):** `LASBar` routes to `FUN_14039a040` only when the spell uses ground-reticle targeting (`targetType == 4`, which then sends [0x009B CastAbilitySlotAtPosition](0x009B-CastAbilitySlotAtPosition.md)), has `Spell4Base` property `+0x198` in `{3, 4, 5, 10}`, or `spell.holdToContinueCasting == 0` (`DAT_140c45f30 == 0`) `[code]`. Non-`LASBar` callers (`GCBar` Recall `FUN_1405c9900`, `ExplorerApplyRelicSpell`, stand-up queue `FUN_14039eaf0` case `4`, out-of-range auto-approach `FUN_140559920`) also call `FUN_14039a040` directly `[code]`.
- Client-side checks run first (`FUN_1403988d0` and `FUN_1403ae8c0`: range, facing, resources, cooldown); only results `0` or `0x13D` send the message, anything else fires `SpellCastFailed` locally `[code]`.
- When the spell's `Spell4TargetMechanics.targetType` is 4 (`spell + 0x70 -> +0x7C == 4`) and its reticle is armed ([ground-reticle.md](../rules/ground-reticle.md)), `FUN_14039a040` sends [0x009B CastAbilitySlotAtPosition](0x009B-CastAbilitySlotAtPosition.md) instead `[code]`.
- If the controlled unit has an active emote / sit state (`controlled_unit + 0x1CC != 0`), the client first sends `0x037E` with emote `0`, waits for stand-up, then runs queued executor case `4` `[code]`.
- Movement is flushed before sending (`FUN_1403988d0` calls `FUN_14057a2c0`) `[code]`.
- **The spell the slot runs:** `FUN_14039a040` takes the entry at `world + 0xA90[slot]` and resolves it with `FUN_1405a4b80(entry, 1)` -> `FUN_1403bad30(world, entry + 0x40, world + 0x6DEC)`: the entry's `Spell4Base` id is looked up in the Ability Book tree `world + 0xAA8`, whose record holds one entry per spec; the current spec `world + 0x6DEC` (clamped to the entry count - 1) picks one, and its `+4` is the `Spell4` id `[code]`. In table terms, the `Spell4.tbl` row whose `spell4BaseIdBaseSpell` is the ability and whose `tierIndex` is its tier in the current spec (tier 0 resolves as tier 1, as `FUN_1407a1440(base, 1)` does for the book's preview) `[table]`. The message itself does not carry the `Spell4` id: the client keeps it on the cast object it binds to the server's [0x07FD SpellStartOwn](0x07FD-SpellStartOwn.md) by `client_cast_id`.

## Evidence

- Registry entry: opcode 154 (`struct_size = 16`, `size = FUN_140093350`, `write = FUN_140093360`), from `FUN_14006c290` at `0x140073ea5` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140073ea5`, `FUN_140093350`, `FUN_140093360`, `FUN_14039a040`, `FUN_1405c8ec0`, `FUN_1403bb050`) matched the 81-bit (`32 + 16 + 32 + 1`) layout field-for-field, and corrected the flow description: default `LASBar` ability casts use [0x04DB AbilityButton](0x04DB-AbilityButton.md), whereas `0x009A` is only used on non-hold / special-property / non-`LASBar` paths, and `slot` indexes `world + 0xA90` rather than the action bar. Kept `status: derived` because the flow rule was corrected in place and the server-side effect of `unknown_c` remains `[unproven]`.
