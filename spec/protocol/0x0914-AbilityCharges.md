---
opcode: 0x0914
name: AbilityCharges
direction: S2C
client_functions:
  read: FUN_140095ed0
  handler: FUN_1405a6c90 (world dispatcher case 0x1403ef339)
  uses: FUN_1403bad30, FUN_1405a76a0, Lua Spell:GetAbilityCharges FUN_1405edff0
status: verified
date: 2026-11-19
---

# 0x0914 AbilityCharges (S2C)

Sets the available charge count of one local-player ability in `world+0x6d98` and starts or stops its recharge timer `[code]`.

**Where in the flow:** in world: the available charges of a charge-based ability change `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_base_id` | `Spell4Base.tbl` row ID (`+0x00`, key of charge map `world+0x6d98`, resolved to current tier via `FUN_1403bad30`) `[code][table]` |
| 1 | 32 | u32 | `charges` | available charges (`+0x04`, clamped to `Spell4.abilityChargeCount` plus bonuses via `FUN_1405a76a0`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Starts a recharge timer (`Spell4.abilityRechargeTime` scaled by `player+0xa04`) when `charges` is below maximum and none is running; stops the timer when `charges` reaches maximum `[code][table]`.
- Read by `Spell:GetAbilityCharges` (`FUN_1405edff0`: charge count, `fRechargeTime`, `fRechargePercentRemaining`) `[code][lua]`.

## Evidence

- Registry entry: opcode 2324 (`struct_size = 8`, `read = FUN_140095ed0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140095ed0`, `FUN_1405a6c90`, `FUN_1403bad30`, `FUN_1405a76a0`, `FUN_1405edff0`) matched both fields (`18b spell4_base_id`, `u32 charges`) and recharge timer behaviour field-for-field. Promoted to `status: verified`.
