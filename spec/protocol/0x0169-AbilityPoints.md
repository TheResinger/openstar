---
opcode: 0x0169
name: AbilityPoints
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403ef738
  handler: FUN_1403b95c0
  uses: FUN_1403bb340, FUN_140748390 (Lua AbilityBook.GetAvailablePoints)
status: derived
date: 2026-11-19
---

# 0x0169 AbilityPoints (S2C)

Updates the local player's available and total ability-tier points and fires `AbilityBookChange` `[code]`.

**Where in the flow:** world entry and whenever ability-tier points change `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `available_points` | unspent ability-tier points (`+0x00`, stored at `world + 0x6DD8`) `[code]` |
| 1 | 32 | u32 | `total_points` | total unlocked ability-tier points (`+0x04`, stored at `world + 0x6DE0`; staged available count `world + 0x6DDC` is clamped to `0 .. total_points`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b95c0` stores `available_points` at `world + 0x6DD8` and `total_points` at `world + 0x6DE0` `[code]`. When a staged LAS edit is in progress (`*(int *)(world + 0x6DDC) != -1`, initialized from `world + 0x6DD8` by `FUN_1403bb340` / `AbilityBook.GetAvailablePoints` `FUN_140748390`), `FUN_1403b95c0` adjusts the staged **available** point count `world + 0x6DDC` by `new_available - old_available` and clamps it to `0 .. total_points`, then fires Apollo event `AbilityBookChange` `[code]`.

## Evidence

- Registry entry: opcode 361 (`struct_size = 8`, `read = FUN_14007a040`), from `FUN_14006c290` at `0x14007234b` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007234b`, `FUN_14007a040`, `FUN_1403ec6a0` at `0x1403ef738`, `FUN_1403b95c0`, `FUN_1403bb340`, `FUN_140748390`) matched the 64-bit (`32 + 32`) layout field-for-field and corrected the description of `world + 0x6DDC` (it caches staged **available** points, not spent points). Kept `status: derived` per standing rule because that field-meaning inaccuracy was corrected in place.
