---
opcode: 0x022A
name: CinematicText
direction: S2C
client_functions:
  read: FUN_140081d80
  dispatcher: 0x1403eec43
  handler: FUN_1405ce0e0
  uses: FUN_1405ccf20, FUN_140211280, FUN_140211340, FUN_1405cf8e0, FUN_1405cd200, FUN_1405cecb0, FUN_1404db7e0, FUN_14053b6f0, FUN_140712a40, FUN_1403ea100
status: rig-verified
date: 2026-11-18
---

# 0x022A CinematicText (S2C)

Preloads any voice-over audio associated with a `LocalizedText.tbl` line (`1000` ms ahead of schedule) and queues cinematic timeline command kind `0x1e` to display (or clear, when `localized_text_id == 0`) the cinematic subtitle overlay (`L"Subtitle"`) and play its voice-over sound event.

**Where in the flow:** in world during cinematic setup or active playback; note that `FUN_1403ea100` only draws `world + 0x7488` subtitles while cinematic letterbox framing (`world + 0x7450 != 0`, enabled by [0x022E](0x022E-CinematicMessage022E.md) or `GameLib.UIStartCinematics`) is active. Strictly **S2C** (`FUN_14006c290` at `0x14006ea67..0x14006ea93` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140081d80`; world S2C jump-table slot `0x1403f1a68` dispatches to `0x1403eec43..0x1403eec54` -> `FUN_1405ce0e0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 21 | u32 | `localized_text_id` | `LocalizedText.tbl` row ID (`+0x04`, `FUN_14006c090(..., 0x15)`), or `0` to clear the current subtitle |
| 2 | 1 | u32 | `force_subtitle_draw` | Stored at `world + 0x7498` (`+0x08`): when `1`, `FUN_1403ea100` draws the subtitle even if the user's subtitle cvar (`&DAT_140c45f10`) is disabled |

Types: `u32` = N-bit unsigned integer (`FUN_14006c090`). Total payload size is **54 bits** (6 bytes + 6 bits).

## Behaviour

### 1. Timeline Queueing & Voice-Over Preload (`FUN_1405ce0e0`)

`FUN_1405ce0e0(D, msg)` performs two actions on arrival (high confidence):
1. **Queues command kind `0x1e` (`30`):** Packs `cmd.kind = 0x1e`, `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = localized_text_id`, `cmd.byte_0c = (force_subtitle_draw == 1)`, and calls `FUN_1405ccf20(D, &cmd)`.
2. **Resolves `LocalizedText.tbl` VO and preloads 1000 ms early:** Calls `row = FUN_140211280(localized_text_id)` (`LocalizedText.tbl`, record size `0x1c`: `ID` `+0x00`, `soundEventId` `+0x04`, `soundEventIdFemale` `+0x08`, `soundAvailabilityFlagFemale` `+0x18`):
   - Selects `soundEventIdFemale` (`row + 0x08`) when `(row->soundAvailabilityFlagFemale & (1 << (*(uint32_t *)(DAT_140c635c8 + 0xdc) & 0x1f))) != 0`, `FUN_1400b7680(&DAT_140c45dd0) == 1` (female VO preference), and `row->soundEventIdFemale != 0`; otherwise selects `soundEventId` (`row + 0x04`).
   - If the selected sound event ID is non-zero, schedules `FUN_1405cf8e0(D, sound_id)` at `max((int)timeline_offset_ms - 1000, 0)` (immediate when `0`, else internal command kind `0x22`).

### 2. Subtitle Display & VO Playback (`FUN_1405cecb0`, `FUN_1403ea100`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd6ba..0x1405cd6c8`) calls `FUN_1405cecb0(D, &cmd)` (high confidence):
- **Clear (`localized_text_id == 0`):** If `*(world + 0x7488) != NULL`, releases it (`vtable[0x08]`), clears `*(world + 0x7488) = NULL`, and zeroes `*(uint32_t *)(world + 0x7498) = 0` (leaving any currently playing VO on `D + 0x70` untouched).
- **Show (`localized_text_id != 0`):**
  1. Fetches the localized text string (`FUN_140211340(localized_text_id)`), expands player name/gender/race tokens (`FUN_1404db7e0(*(world + 0x78), ...)`), creates `L"Subtitle"` (`FUN_14053b6f0`) at `world + 0x7488` on first use, updates its text (`vtable[0x30]`), and writes `*(uint32_t *)(world + 0x7498) = cmd.byte_0c` (`force_subtitle_draw`).
  2. Re-evaluates the `LocalizedText.tbl` male/female `soundEventId` and, if non-zero, plays it via `FUN_140712a40` into `D + 0x70` (releasing any prior `D + 0x70` VO handle first; `FUN_1405ce500` also stops `D + 0x70` and clears `world + 0x7488` on cinematic end).
- **Render gate (`FUN_1403ea100`):** Subtitles at `world + 0x7488` are drawn each frame iff `*(int *)(world + 0x7450) != 0` (letterbox mode active, e.g. via [0x022E](0x022E-CinematicMessage022E.md)) **and** `(FUN_1400b7680(&DAT_140c45f10) != 0 || *(int *)(world + 0x7498) != 0)`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 54-bit `{32, 21, 1}` wire layout (`FUN_140081d80`); `LocalizedText.tbl` lookup (`FUN_140211280`), male/female VO selection, and 1000 ms preload via kind `0x22`; `localized_text_id == 0` subtitle clear, `L"Subtitle"` formatting (`FUN_1404db7e0`), `D + 0x70` VO playback, and `force_subtitle_draw` cvar override in `FUN_1403ea100`.
- **Corrected / completed:**
  1. Verified exact `LocalizedText.tbl` column names and offsets (`soundEventId` `+0x04`, `soundEventIdFemale` `+0x08`, `soundAvailabilityFlagFemale` `+0x18`) from `LocalizedText.tbl`.
  2. Highlighted the `*(int *)(world + 0x7450) != 0` precondition in `FUN_1403ea100`: `0x022A` subtitles will not render on screen unless [0x022E](0x022E-CinematicMessage022E.md) (`enable = 1`) has activated cinematic letterbox framing.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `LocalizedText.tbl`):** 54-bit wire layout, `LocalizedText.tbl` string/VO resolution, 1000 ms sound preload, `localized_text_id == 0` clear, and `force_subtitle_draw` + letterbox rendering rules.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 554 (`0x022a`, `0x14006ea67..0x14006ea93`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
