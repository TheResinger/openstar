---
opcode: 0x088C
name: UnitDeathState
direction: S2C
client_functions:
  read: FUN_140097a60
  handler: FUN_1403db870 (world dispatcher case 0x1403ed704)
  uses: FUN_14045e740, FUN_14045ec90
status: derived
date: 2026-11-19
---

# 0x088C UnitDeathState (S2C)

Updates a unit's dead flag (`unit+0x250`, read by `unit:IsDead()`) and optional revive health `[code][lua]`.

**Where in the flow:** in world: a unit dies (`dead == 1`) or revives (`dead == 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 1 | bool | `dead` | `1` = dead, `0` = alive (`+0x04`) `[code]` |
| 2 | 5 | bits | `unknown_8` | 5-bit value (`+0x08`, `FUN_14006c090(..., 5)`); unread by `FUN_1403db870` (`[inferred]` death reason) `[code][unproven]` |
| 3 | 32 | u32 | `unknown_c` | revive health override (`+0x0c`): when `dead == 0`, `unit+0xd50 != 0`, and `unknown_c != 0`, passed in `EDX` (`0x1403db8cc..0x1403db8e4`) to `controlled_unit` `vtable+0x50` (set health: `0x1404602e0`, CUnit vtable `0x140b67000`, writes `unit+0x40` unless `unit+0x28 & 0x100`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- `FUN_14045e740` -> `FUN_14045ec90(unit, dead)`: writes `unit+0x250` / `unit+0x254` (skipping non-mortal unit kinds in mask `0x1042ce5d12` at `0x14045ecaf` when setting dead), refreshes activation state, stops casts of a dying unit (`FUN_140540070`), and sends C2S [0x0801 CancelCast](0x0801-CancelCast.md) (`reason = 6`) if the controlled unit was casting at `unit` `[code]`.
- **The player's target dies:** it is let go, with 0x0185 (`FUN_14055afc0`, [key-bindings.md](../rules/key-bindings.md) §6.10.1) `[code]`.
- **Local player dies (`dead == 1`):** emits combat-log record `0x16`, plays UI sound `0x121`, and closes open interaction windows (`FUN_1403a71f0(world, 0, 0x65, 1)`); the resurrect dialog itself comes from [0x01B3](0x01B3-PlayerControlState.md) (`ShowResurrectDialog`) `[code]`.
- **Local player revives (`dead == 0`):** resets `world+0x1b80 = 0` and `(world+0x71a0)+0x54 = 0`, emits combat-log record `0x17`, restores `world+0x6490 = world+0x78`, and clears target `[code]`.
- **Other units (`dead == 0`):** notifies loot-highlight manager `world+0x6c50` (`FUN_1406015c0`) `[code]`.

## Evidence

- Registry entry: opcode 2188 (`struct_size = 16`, `read = FUN_140097a60`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140097a60`, `FUN_1403db870`, `FUN_14045e740`, `FUN_14045ec90`) matched all four fields (`unit_id`, `dead`, unread `5b unknown_8`, and `unknown_c` revive health setter `vtable+0x50`) field-for-field. Kept `status: derived` because `unknown_8` is unread by the client (`[unproven]`).
