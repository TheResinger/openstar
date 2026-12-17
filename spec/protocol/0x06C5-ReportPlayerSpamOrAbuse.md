---
opcode: 0x06C5
name: ReportPlayerSpamOrAbuse
direction: C2S
client_functions:
  write: FUN_14009fd30
  size: FUN_14009fce0
  sender: FUN_14073e640 (ActionConfirmButton FUN_14051c9d0)
  uses: FUN_140085170, FUN_1401e83a0
status: derived
date: 2026-11-18
---

# 0x06C5 ReportPlayerSpamOrAbuse (C2S)

Submits an in-game player incident report (chat spam, harassment, cheating, inappropriate name, etc.) against a target `ItemCharacterIdentity`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Social / Moderation): sent once per report object (`*(report + 0x10) == 0`) when clicking the Report Player `ActionConfirmButton` (`FUN_14051c9d0` -> `FUN_14073e640`), firing window event `ReportPlayerComplete`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `reported_player` | target `(14-bit realm_id, u64 character_id)` (`+0x00..+0x0f`, `78` bits via `FUN_140085170`, copied from `report + 0x38..+0x47`) |
| 1 | 3 | bits | `report_reason` | the report's reason, `IncidentReportLib.CodeEnumReportPlayerReason` (`+0x10`, `*(report + 0x48)`: the field `GetReason` `FUN_14073ed30` reads, nil above 3) |
| 2 | 4 | bits | `report_source` | where the report was made, `CodeEnumReportPlayerSource` 0..12 (`+0x14`, `*(report + 0x4c)`: the field `GetSource` `FUN_14073ecb0` reads, nil above 11) |
| 3 | str | wstring | `comment` | player-entered report comment or captured chat excerpt (`+0x18`, `FUN_140336040`, `*(report + 0x30)`) |
| 4 | 64 | u64 | `context_id` | 64-bit context/chat-line/mail identifier (`+0x20`, `FUN_1400a7160`, `*(report + 0x50)`) |
| 5 | 32 | f32 | `context_timestamp_or_value` | 32-bit float computed from `*(report + 0x58)` via `FUN_1401e83a0` (`+0x28`, written via `FUN_14006bd80`) |
| 6 | 1 | bool | `permanent_ignore` | also ignore the player (`+0x2c`, `*(report + 0x64) != 0`, set by `SetPermanentIgnore` `FUN_14073f1c0`; written via `FUN_1400a7250`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`78 + 3 + 4 + wstring + 64 + 32 + 1` = `182` fixed bits + `wstring` in `FUN_14009fce0` / `FUN_14009fd30`, note `0x55 + 0x61 = 0xb6 = 182` bits + `wstring`), one-shot guard in `FUN_14073e640`, and `ReportPlayerComplete` in `FUN_14051c9d0` are `[code]`-proven.
- Fields 1 and 2 were named the other way round before; `FUN_14073e640` copies `report + 0x48` (reason) into `+0x10` and `report + 0x4c` (source) into `+0x14`, and the source enum's 13 values need the 4 bits. The enum labels are `IncidentReportLib`'s (`CodeEnumReportPlayerReason`, `CodeEnumReportPlayerSource`). `permanent_ignore` is from the report's `SetPermanentIgnore` / `GetPermanentIgnore` (`FUN_14073f1c0` / `FUN_14073f150`).
- Unproven: the exact meaning of `context_timestamp_or_value`.
