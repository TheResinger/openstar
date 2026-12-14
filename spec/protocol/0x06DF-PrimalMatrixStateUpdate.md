---
opcode: 0x06DF
name: PrimalMatrixStateUpdate
direction: S2C
client_functions:
  read: FUN_140090090
  handler: FUN_1404d6af0 (world dispatcher case 0x1403f0fb0)
  uses: FUN_1403cdbf0 (AMP power recompute & CharacterEldanAugmentationsUpdated)
status: derived
date: 2026-11-18
---

# 0x06DF PrimalMatrixStateUpdate (S2C)

Synchronizes the local Level 50 player's allocated `PrimalMatrixNode.tbl` point counts (`node + 0x40`) and Primal Matrix bonus AMP power (`world + 0x6e68`), recomputing total AMP power (`world + 0x6e60`) and firing `PrimalMatrixUpdated()`.

**Where in the flow:** in world (Level 50 Primal Matrix, `PrimalMatrix.lua`): sent on login and after Primal Matrix node allocation changes; also resolves the `world + 0x6e68` bonus AMP power source noted (alongside [0x01A1 AmpPowerUpdate](0x01A1-AmpPowerUpdate.md) at `world + 0x6e64`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of allocated Primal Matrix node entries (`+0x00`) |
| 1 | count x 32 | u32[count] | `node_ids` | raw `count * 4` byte array (`*(+0x08)`, `FUN_140337160`) of `PrimalMatrixNode.tbl` row IDs (`max = 136`, looked up in `DAT_140c65a50`) |
| 2 | count bytes | u8[count] | `allocations` | raw `count`-byte array (`*(+0x10)`, `FUN_140337160`) of allocated point counts stored at `node + 0x40` corresponding 1-to-1 with `node_ids` |
| 3 | 32 | u32 | `bonus_amp_power` | Primal Matrix unlocked AMP power bonus (`+0x18`, stored at `world + 0x6e68` and summed into `world + 0x6e60` by `FUN_1403cdbf0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count`, `count * 4` raw bytes `node_ids`, `count` raw bytes `allocations`, `u32 bonus_amp_power` via `FUN_140090090` — naturally byte-aligned at every boundary), `PrimalMatrixNode.tbl` tree lookup in `DAT_140c65a50`, `world + 0x6e68` AMP power update via `FUN_1403cdbf0`, and `PrimalMatrixUpdated` (`""`, `PrimalMatrix.lua:704`) are `[code][table][lua]`-proven.
- **Handler abort hazard**: `FUN_1404d6af0` returns early (skipping remaining nodes, `world + 0x6e68`, and `PrimalMatrixUpdated`) if any `node_ids[i]` is missing from `DAT_140c65a50` (`PrimalMatrixNode.tbl` IDs `1..136`) `[code]`.
