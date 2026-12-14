---
opcode: 0x095A
name: WhoResponse
direction: S2C
client_functions:
  read: FUN_14007f660
  handler: FUN_14042e720 (world dispatcher case 0x1403eee3e)
status: derived
date: 2026-11-18
---

# 0x095A WhoResponse (S2C)

Returns matching character summaries (`WhoResponseEntry[]`) and a 2-bit status code for a `/who` query, firing `WhoResponse`.

**Where in the flow:** in world (Level 1+): server response to [0x0959 WhoRequest](0x0959-WhoRequest.md); fires Lua event `WhoResponse(arResults, eWhoResult, strSearch)`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `WhoResponseEntry` records (`+0x00`) |
| 1 | count x struct | WhoResponseEntry[count] | `results` | matching player entries (`*(+0x08)`, `FUN_14007f410`) |
| 2 | 2 | bits | `result` | `GameLib.CodeEnumWhoResult` (`+0x10`: `0` = `OK`, `1` = `Partial`, `2` = `UnderCooldown` `[inferred]` enum mapping; passed as `eWhoResult`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count`, `WhoResponseEntry[count]`, `2`-bit `result` via `FUN_14007f660`) and handler `FUN_14042e720` (`WhoResponse` Lua event) are `[code][lua][table]`-proven.
- `WhoResponseEntry.guild_or_unused_08` is read on the wire by `FUN_14007f410` but skipped when `FUN_14042e720` builds each Lua table (`[code]`-proven).
