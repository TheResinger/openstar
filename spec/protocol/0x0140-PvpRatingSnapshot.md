---
opcode: 0x0140
name: PvpRatingSnapshot
direction: S2C
client_functions:
  read: FUN_14008fbd0
  handler: FUN_1405c0420 (world dispatcher case 0x1403edf89)
  uses: FUN_14008fb20 (PvpRatingEntry), FUN_14076b1c0 (MatchMakingLib.GetPvpRatingByType)
status: derived
date: 2026-11-18
---

# 0x0140 PvpRatingSnapshot (S2C)

Populates or updates the local player's multi-season personal PvP ratings (`PvpRatingEntry[]` in `DAT_140c65b98 + 0x20`), firing `PvpRatingUpdated(rating_type)` when the cache is already initialized.

**Where in the flow:** in world (Level 50 Rated Arena / Battleground / Warplot, `MatchMaker.lua`): sent silently on world login when `DAT_140c65b98 + 0x30 == 0` (`MatchMakingLib.GetPvpRatingByType`), while single-bracket post-match deltas also arrive via [0x05ED PvpRatingUpdate](0x05ED-PvpRatingUpdate.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `PvpRatingEntry` records (`+0x00`) |
| 1 | count x struct | PvpRatingEntry[count] | `entries` | personal PvP season rating records (`*(+0x08)`, inserted into `DAT_140c65b98 + 0x20`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `count x PvpRatingEntry` via `FUN_14008fbd0` / `FUN_14008fb20`), silent initial snapshot (`*(mgr + 0x30) == 0`) vs `PvpRatingUpdated` (`"i"`) in `FUN_1405c0420`, and exact field mapping (`nRating`, `nWins`, `nLosses`, `nDraws` + `PvPRatingFloor.tbl` floor derivation) in `FUN_14076b1c0` (`0x14076b33c..0x14076b55f`) are `[code][table][lua]`-proven.
