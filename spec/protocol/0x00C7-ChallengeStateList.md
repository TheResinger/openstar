---
opcode: 0x00C7
name: ChallengeStateList
direction: S2C
client_functions:
  read: FUN_1400aacb0
  write: FUN_1400aabc0 (uncalled)
  size: FUN_1400aab80
  handler: FUN_14048ded0 (world dispatcher case 0x1403ef24c)
  uses: FUN_1400aa930, FUN_14048d3d0, FUN_14048d5a0, FUN_14048dd20, FUN_14048f9f0
status: derived
date: 2026-11-19
---

# 0x00C7 ChallengeStateList (S2C)

Creates or updates one or more `ChallengeEntry` runtime state records in `DAT_140c65948 + 0x30`, firing `ChallengeTimeUpdated` for each entry and `ChallengeUpdated` for active challenges.

**Where in the flow:** world entry and in world (Level 1+): initial challenge state load and live counter/timer updates.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `ChallengeEntry` records (`+0x00`) |
| 1 | count x struct | ChallengeEntry[count] | `entries` | full challenge runtime records (`*(+0x08)`, `598` bits each via `FUN_1400aa930`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 count` + `ChallengeEntry[count]`, `598` bits per entry) and `FUN_14048ded0` + `Game.Challenges` / `ChallengesLib` readers (`target_or_item_id` in `FUN_14048d3d0`, `progress_or_checklist_bits` in `FUN_14048f9f0` / `FUN_14048d610`, `in_start_area` in `FUN_14048d5a0`, `left_area_remaining_ms` in `FUN_14048dd20`) are `[code][table][lua]`-proven; C2S writer `FUN_1400aabc0` has zero xrefs.
- Unproven: server-side meaning of the three client-unread words `reserved_0c`, `reserved_10`, and `reserved_50` in `ChallengeEntry`.
