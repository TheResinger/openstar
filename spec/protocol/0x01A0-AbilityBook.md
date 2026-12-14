---
opcode: 0x01A0
name: AbilityBook
direction: S2C
client_functions:
  read: FUN_14008eda0
  dispatcher: 0x1403ef702
  handler: FUN_1403b92a0
  uses: FUN_1403ba550, FUN_1407a1440
status: derived
date: 2026-11-19
---

# 0x01A0 AbilityBook (S2C)

Populates or updates the local player's Ability Book (`world + 0xAA8`), setting the per-spec tier for each `(spell4_base_id, spec_index)` pair and firing Apollo event `AbilityBookChange` `[code]`.

**Where in the flow:** world entry and whenever known abilities or per-spec LAS tiers are refreshed `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `entry_count` | number of `AbilityBookEntry` records (`+0x00`) `[code]` |
| 1 | entry_count x struct | AbilityBookEntry[entry_count] | `entries` | per-`(spell4_base_id, spec_index)` tier entries (`+0x08`, see [AbilityBookEntry](_STRUCTS.md#abilitybookentry)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Does not clear `world + 0xAA8` first:** `FUN_1403b92a0` finds or creates (`FUN_1403ba550`) each ability record in `world + 0xAA8` and updates `spec_index` (`0..3`) in place; send [0x00B2 ActionSetCacheClear](0x00B2-ActionSetCacheClear.md) first when resetting the full book `[code]`.
- **`tier == 0` vs `tier == 1..9`:** `tier` is stored directly in the per-spec tier byte (`nCurrentTier`). `tier == 0` means the ability is **unlocked in the Ability Book (`bIsActive = false`) and NOT active on the LAS** in `spec_index` (`FUN_1407a1440(spell4_base_id, 1)` resolves `Spell4Tier.tierIndex = 1` only so `AbilityBook.GetAbilitiesList` (`FUN_1405e9c90`) can populate tooltip/icon preview `tTiers[1].splObject`). `tier == 1..9` marks the ability **active** in `spec_index` (`bIsActive = true`), where `tier = 1` is base active tier (`0` tier points spent) and `tier = 2..9` spends `1..8` tier points `[code][table]`.
- Fires Apollo event `AbilityBookChange` (`""`) `[code]`.

## Evidence

- Registry entry: opcode 416 (`struct_size = 16`, `read = FUN_14008eda0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008eda0`, `FUN_1403ec6a0` at `0x1403ef702`, `FUN_1403b92a0`, `FUN_1407a1440`, `FUN_1405e9c90`) matched the `32 + entry_count * (18 + 4 + 3)` layout field-for-field and corrected the `tier == 0` semantics (`unlocked / inactive` rather than "not tiered") and non-clearing `world + 0xAA8` behaviour. Kept `status: derived` per standing rule because those semantics were corrected in place.
