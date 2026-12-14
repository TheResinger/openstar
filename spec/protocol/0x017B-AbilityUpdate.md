---
opcode: 0x017B
name: AbilityUpdate
direction: S2C
client_functions:
  read: FUN_14008ee90
  dispatcher: 0x1403ef714
  handler: FUN_1403b9410
  uses: FUN_1403badb0, FUN_1403baea0, FUN_1403bb170, FUN_1403bb200
status: derived
date: 2026-11-19
---

# 0x017B AbilityUpdate (S2C)

Activates, updates tier, or deactivates a `Spell4Base.tbl` ability in one spec (`0..3`) or across all 4 specs (`4`) and fires `AbilityBookChange` `[code][table]`.

**Where in the flow:** in world — when an ability is learned, changes tier, or is deactivated in one or all action-set specs `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_base_id` | `Spell4Base.tbl` ability ID (`+0x00`) `[code][table]` |
| 1 | 4 | bits | `tier` | target tier (`+0x04`): `1..9` clamped to `min(tier, max_tiers)` by `FUN_1403bb200`; `0` leaves an active ability's tier unchanged `[code]` |
| 2 | 3 | bits | `spec_index` | target spec (`+0x08`): `0..3` = single spec, `4` = apply across all four specs `0..3` in `FUN_1403badb0` / `FUN_1403baea0` `[code]` |
| 3 | 1 | bool | `known` | `1` = activate / update tier (`FUN_1403badb0`, `FUN_1403bb200`), `0` = deactivate in `spec_index` (`FUN_1403baea0` sets `tier_byte = 0` without deleting the record from `world + 0xAA8`) (`+0x0C`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **All-specs sentinel (`spec_index == 4`):** both `FUN_1403badb0` (activate at tier 1) and `FUN_1403baea0` (deactivate `tier_byte = 0`) treat `spec_index == 4` as looping over all four specs `0..3` `[code]`.
- **Current-spec check quirk (`known == 1 && tier == 0`):** `FUN_1403b9410` checks `FUN_1403bb170` on the **current** spec (`world + 0x6DF4`) before calling `FUN_1403badb0(world, spell4_base_id, spec_index)`; if the ability is already active in the current spec, sending `{known = 1, tier = 0}` for a different `spec_index` is a no-op (send `tier >= 1` to activate/set tier in a non-current spec) `[code]`.
- **Deactivation (`known == 0`):** `FUN_1403baea0` clears the per-spec tier byte (`tier_byte = 0`) in `world + 0xAA8` rather than erasing the ability record `[code]`.
- **Cooldown preservation:** if a tier change replaces the resolved `Spell4.tbl` ID, active cooldown entries of types `1` and `2` on the old `Spell4` ID are re-keyed to the new `Spell4` ID `[code]`.
- Fires Apollo event `AbilityBookChange` `[code]`.

## Evidence

- Registry entry: opcode 379 (`struct_size = 12`, `read = FUN_14008ee90`), from `FUN_14006c290` at `0x140072427` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072427`, `FUN_14008ee90`, `FUN_1403ec6a0` at `0x1403ef714`, `FUN_1403b9410`, `FUN_1403badb0`, `FUN_1403baea0`, `FUN_1403bb170`, `FUN_1403bb200`) matched the 26-bit (`18 + 4 + 3 + 1`) layout field-for-field and corrected the handler rules (`spec_index == 4` all-specs sentinel, `known == 0` deactivating `tier_byte = 0` rather than removing from `world + 0xAA8`, `min(tier, max_tiers)` clamp, and `known == 1 && tier == 0` checking the current spec). Kept `status: derived` per standing rule because those rules were corrected in place.
