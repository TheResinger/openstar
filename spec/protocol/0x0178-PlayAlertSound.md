---
opcode: 0x0178
name: PlayAlertSound
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_1403c9b30 (world dispatcher case 0x1403ed299)
status: derived
date: 2026-11-18
---

# 0x0178 PlayAlertSound (S2C)

Empty S2C trigger that plays the global UI/alert sound configured at `config[0x4ef]` (`FUN_140200220(0x4ef)`).

**Where in the flow:** in world: server audio cue trigger.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0` only checks `param_3 != 0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and sound playback `FUN_140200220(0x4ef)` in `FUN_1403c9b30` are `[code]`-proven. In Build 16042 `GameFormula.tbl` row `1263` (`0x4ef`) has `dataint0 = 0`, making `0x0178` a silent no-op (use `sound_event_id` on [0x075B StoryPanelText](0x075B-StoryPanelText.md) for audible encounter alerts) `[table]`.
