---
opcode: 0x03EE
name: GetRealmTransferDestinationsRequest
direction: C2S
client_functions:
  write: FUN_14007e610
  size: FUN_14007e600
  sender: FUN_140027c60 (CharacterScreenLib.GetRealmTransferDestinations, inside 0x0244 via FUN_140332580)
status: derived
date: 2026-11-18
---

# 0x03EE GetRealmTransferDestinationsRequest (C2S)

Requests the list of eligible realm-transfer destination realms from the character-select screen. Answered by S2C [0x0862 RealmTransferDestinations](0x0862-RealmTransferDestinations.md). Sent in `0x0244` via `FUN_140332580`.

**Where in the flow:** pregame `character_select`: sent when UI Lua calls `CharacterScreenLib.GetRealmTransferDestinations(bPaidOrFilter)` (`FUN_140027c60`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `paid_transfer_flag` | boolean extracted from Lua argument 1 (`FUN_140027c60` -> `FUN_14007e610`); candidate `bIsPaid` vs free realm-transfer filter |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (1-bit `bool`), Lua binding `CharacterScreenLib.GetRealmTransferDestinations` (`140c56490` -> `FUN_140027c60`), and `0x0244` send (`FUN_140332580`) are `[code][lua]`-proven.
- Unproven: exact polarity (`1` = paid vs `1` = free) on retail servers; marked `[inferred]`.
