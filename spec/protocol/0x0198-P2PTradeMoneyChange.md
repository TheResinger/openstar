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

Updates the offered copper/credit amount of the trade's initiator or target in an active player-to-player trade (`*(world + 0x6718)`) and resets both sides' trade-commit flags, but only while the trade has been accepted (`trade + 0x10`) and the two sides are not both committed (`trade + 0x04` and `+0x0c`). Whenever a trade exists, it then fires `P2PTradeChange`, applied or not.

**Where in the flow:** in world (Level 2+ P2P trading): sent by the server when either party changes offered trade cash; exposed to Lua via `P2PTrading.GetMyTradeMoney` (`FUN_14074b9c0`) and `P2PTrading.GetPartnerTradeMoney` (`FUN_14074ba90`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID whose offered trade cash changed (`+0x00`; compared against the trade's initiator `trade + 0x00` and target `trade + 0x08`) |
| 1 | 64 | u64 | `amount` | offered cash amount in copper/credits (`+0x08`, stored at `trade + 0x28` for the initiator or `trade + 0x30` for the target) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Handler (inline at `0x1403ecad4`, read by hand from the bytes): `if trade: { if trade.accepted && !(both committed) { clear both flags; if unit_id == trade[+0x00]: trade[+0x28] = amount elif unit_id == trade[+0x08]: trade[+0x30] = amount } fire P2PTradeChange() }`. The flags are cleared even when `unit_id` names neither side. This corrects the earlier reading, which compared `unit_id` with `*(world + 0x7058)` (`[code]`, 2026-12-16).
- Wire layout (`32`-bit `unit_id` + `64`-bit `amount` = `96` bits `0x60` via `FUN_140098280`) and inline world handler `0x1403ecad4..0x1403ecb14 -> 0x1403ecaa3` are `[code][lua]`-proven.
- Although `FUN_1400a8190` also populates `size = FUN_14007d0b0` and `write = FUN_1400aa3e0` in the shared message registry, `WildStar64.exe` has zero C2S send sites for `0x0198` (`[code]`-proven).
