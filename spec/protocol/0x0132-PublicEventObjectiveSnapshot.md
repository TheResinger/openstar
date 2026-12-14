---
opcode: 0x0132
name: PublicEventObjectiveSnapshot
direction: S2C
client_functions:
  read: FUN_14007b490
  handler: FUN_1405f4fc0 (world dispatcher case 0x1403ef414) -> vtable+0xf0 (FUN_1405f3520)
status: derived
date: 2026-11-21
---

# 0x0132 PublicEventObjectiveSnapshot (S2C)

Delivers a complete `PublicEventObjectiveEntry` snapshot (state, timer, locations, and hex-group regions) for a single `PublicEventObjective.tbl` row, firing `PublicEventObjectiveUpdate` (unless suppressed by `LiveEvent.flags & 0x08` in `FUN_1405f7c80`) and sweeping world unit overhead/interact icons (`FUN_1405f5670`).

**Where in the flow:** in world (Level 1+ Public Events): sent when a new stage/objective activates or resets during an ongoing Public Event. Sending `N` `0x0132` packets after an empty [0x0112 PublicEventJoin](0x0112-PublicEventJoin.md) populates the same objective fields as packing `objectives[N]` into `0x0112`, except `0x0132` never fires `PublicEventObjectiveJoinedMessage`, runs after `PublicEventStart` has already fired (breaking addons like `Protogames.lua` that query `GetObjective` inside `OnPublicEventStart`), and executes `N` extra `PublicEventObjectiveUpdate` + `FUN_1405f5670` passes.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | PublicEventObjectiveEntry | `objective` | full objective state, timer, `WorldLocation2` IDs, and `PublicEventRegionPair` list (`+0x00..+0x57`, `FUN_14007b490`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`PublicEventObjectiveEntry` via `FUN_14007b490`) and `FUN_1405f4fc0` -> `FUN_1405f3520` (`PublicEventObjectiveUpdate`) are `[code][table]`-proven.
