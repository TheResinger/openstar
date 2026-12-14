---
opcode: 0x0198
name: P2PTradeMoneyChange
direction: S2C
client_functions:
  read: FUN_140098280
  write: FUN_1400aa3e0
  size: FUN_14007d0b0
  handler: inline in world dispatcher FUN_1403ec6a0 (case 0x1403ecad4 -> 0x1403ecaa3)
status: derived
date: 2026-11-18
---

# 0x0198 P2PTradeMoneyChange (S2C)

Updates the offered copper/credit amount for either the local player or the trade partner in an active player-to-player trade (`*(world + 0x6718)`), resets both sides' trade-commit flags, and fires `P2PTradeChange`.

**Where in the flow:** in world (Level 2+ P2P trading): sent by the server when either party changes offered trade cash; exposed to Lua via `P2PTrading.GetMyTradeMoney` (`FUN_14074b9c0`) and `P2PTrading.GetPartnerTradeMoney` (`FUN_14074ba90`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID whose offered trade cash changed (`+0x00`; compared against local player `*(world + 0x7058)` and partner `*trade`) |
| 1 | 64 | u64 | `amount` | offered cash amount in copper/credits (`+0x08`, stored at `trade + 0x28` for local player or `trade + 0x30` for partner) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `unit_id` + `64`-bit `amount` = `96` bits `0x60` via `FUN_140098280`) and inline world handler `0x1403ecad4..0x1403ecb14 -> 0x1403ecaa3` are `[code][lua]`-proven.
- Although `FUN_1400a8190` also populates `size = FUN_14007d0b0` and `write = FUN_1400aa3e0` in the shared message registry, `WildStar64.exe` has zero C2S send sites for `0x0198` (`[code]`-proven).
