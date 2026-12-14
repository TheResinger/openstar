---
opcode: 0x085D
name: TradeskillNotification085D
direction: S2C
client_functions:
  read: FUN_140099110
  dispatcher: 0x1403ef326
  uses: FUN_1405a3000
status: verified
date: 2026-11-18
---

# 0x085D TradeskillNotification085D (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `sigil_result` | `CraftingLib.CodeEnumTradeskillResult` `0..11` (`+0x00`) `[code][lua]` |

The reader tail-jumps to the unsigned bit reader at `0x140099127` `[code]`.
Dispatch at `0x1403ef326` passes the value to the Lua event
`TradeSkillSigilResult` as its sole integer argument `[code]`. ChatLog.lua
registers this event and maps `CraftingLib.CodeEnumTradeskillResult`
values to Engraving Station messages, including rune, slot, fee and
station errors `[lua]`. The handler does not update profession state; this
packet is not a profession-learning acknowledgment `[code]`.

The Lua enum is registered at `0x1405a35ab–0x1405a39de`. The
value stores contain doubles; the adjacent integer immediates passed to
the string helper are name lengths. `InsufficentFund` is spelled as in
the client.

| Value | `CraftingLib.CodeEnumTradeskillResult` |
|---|---|
| 0 | `Success` |
| 1 | `InsufficentFund` |
| 2 | `InvalidItem` |
| 3 | `InvalidSlot` |
| 4 | `MissingEngravingStation` |
| 5 | `Unlocked` |
| 6 | `UnknownError` |
| 7 | `RuneExists` |
| 8 | `MissingRune` |
| 9 | `DuplicateRune` |
| 10 | `AttemptFailed` |
| 11 | `RuneSlotLimit` |

The client does not register names for 12–15 `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400794a9`, `FUN_140099110`, `0x1403ef326`, `FUN_1405a3000`) matched the fixed 4-bit layout and `CodeEnumTradeskillResult` values field-for-field. Promoted `status` from `derived` to `verified`.
