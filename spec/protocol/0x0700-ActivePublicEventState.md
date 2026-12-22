---
opcode: 0x0700
name: ActivePublicEventState
direction: S2C
client_functions:
  read: FUN_14007c340
  handler: FUN_140496b10 (world dispatcher case 0x1403ec8db)
status: derived
date: 2026-11-18
---

# 0x0700 ActivePublicEventState (S2C)

Marks a `PublicEvent.tbl` row as active (`active == 1`) or cleared (`active == 0`) in the zone-wide active public-event list (`DAT_140c65988 + 0xd0`, returned by `PublicEventsLib.GetActivePublicEventList`), firing `PublicEventStart` or `PublicEventCleared`.

**Where in the flow:** world entry and in world (Level 1+): tracks active world/zone Public Events even when the player has not yet entered their local join radius (`0x0112`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `public_event_id` | `PublicEvent.tbl` row ID (`+0x00`, resolved via `FUN_140498a40`) |
| 1 | 1 | bool | `active` | `1` = insert into `DAT_140c65988 + 0xd0` and fire `PublicEventStart(pe)`; `0` = remove and fire `PublicEventCleared(pe)` (`+0x04`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Live events

`PublicEvent.tbl` `liveEventIdLifetime` ties a public event to the live event it runs for. At world entry the test server
sends this message for event `671`, whose live event is `14` "Protostar Winterfest", and the unmodified client's Welcome
window lists that event then. **PROVISIONAL**: that this message is what starts the live event (the map at
`DAT_140c65988 + 0xd8` that `LiveEventsLib.GetBonusLiveEventList`, `FUN_1406f37f0`, reads) and fires
`BonusEventsChanged`; the insert into that map is not located.

## Confidence and open questions

- Wire layout (`32 + 1 = 33` bits), `DAT_140c65988 + 0xd0` (`PublicEventsLib.GetActivePublicEventList` `FUN_140762360`), and `PublicEventStart` / `PublicEventCleared` emissions in `FUN_140496b10` are `[code][lua]`-proven.
