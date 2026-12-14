---
opcode: 0x0694
name: PlayedTimeResponse
direction: S2C
client_functions:
  read: FUN_14008bf00
  handler: FUN_140409ff0 (world dispatcher case 0x1403eee5b)
  uses: FUN_1400ea3e0
status: derived
date: 2026-11-18
---

# 0x0694 PlayedTimeResponse (S2C)

Delivers the character's creation timestamp and session/total/current-level played durations in seconds in reply to [0x0693 PlayedTimeRequest](0x0693-PlayedTimeRequest.md), formatting localized lines and firing Apollo event `PlayedTime` (`"SSSSSiii"`).

**Where in the flow:** in world (Level 1+): server response to `/played`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `creation_filetime` | UTC Windows `FILETIME` (100-ns ticks since `1601-01-01T00:00:00Z`) when the character was created (`+0x00`; converted via `FileTimeToLocalFileTime` -> `FileTimeToSystemTime` for `0x6aa15` `"$1n was created on $2n."`) |
| 1 | 32 | u32 | `session_seconds` | seconds played in the current session (`+0x08`, formatted as hours/minutes/seconds in `0x6acbd` `"Time played this session: ..."`) |
| 2 | 32 | u32 | `total_seconds` | total seconds played on this character (`+0x0c`, formatted as days/hours/minutes/seconds in `0x6a9ef` `"Total time played: ..."`) |
| 3 | 32 | u32 | `level_seconds` | seconds played at the current character level (`+0x10`, formatted as days/hours/minutes/seconds in `0x6aa12` `"Time played this level: ..."`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Every field's width, unit, and exact meaning (`creation_filetime`, `session_seconds`, `total_seconds`, `level_seconds`) are `[code][table]`-proven from `FUN_14008bf00`, `FUN_140409ff0` divisions (`86400`, `3600`, `60`), and `en-US.bin` strings `0x6aa15`, `0x6acbd`, `0x6a9ef`, `0x6aa12`.
