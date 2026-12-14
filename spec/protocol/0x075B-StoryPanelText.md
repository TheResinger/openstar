---
opcode: 0x075B
name: StoryPanelText
direction: S2C
client_functions:
  read: FUN_140081250 (nested FUN_140080f80)
  handler: FUN_140642240 (world dispatcher case 0x1403ee71b)
  uses: FUN_1406416d0, FUN_14042a360, FUN_140003890
status: verified
date: 2026-11-21
---

# 0x075B StoryPanelText (S2C)

Shows an inline story panel or centre-screen boss alert banner (plus a `[Datachron]` chat-log line) whose `LocalizedMessage`, `sound_event_id`, `window_type`, `duration_ms`, and `style` all come directly from the message (`StoryPanel.tbl` counterpart is [0x075A](0x075A-StoryPanelById.md); encounter usage and Stormtalon's Lair catalog in [../rules/encounter-alerts.md](../rules/encounter-alerts.md)) `[code][table][lua]`.

**Where in the flow:** in world: scripted narration, **red-triangle boss mechanic alerts (`window_type = 6`)**, or `[Datachron]`-only Weasel-formatted notices (`window_type = 0`) `[code][table][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | LocalizedMessage | `message` | text (`text_id` is a `LocalizedText.tbl` row ID; `text_line_id` is unread) and Weasel arguments (`+0x00..+0x17`, `FUN_140080f80`; see [LocalizedMessage](_STRUCTS.md#localizedmessage)) `[code][table]` |
| 1 | 32 | u32 | `sound_event_id` | `SoundEvent.tbl` ID played with the panel (e.g. `60383` `Play_UI_StoryPanel_Urgent`), or `0` for silent (`+0x18`; VO on `LocalizedText.tbl` is **not** played — `FUN_140211280` at `0x140642351` discards its return value) `[code][table]` |
| 2 | 32 | u32 | `window_type` | `GameLib.CodeEnumStoryPanel` (`@0x140c33e70`, `+0x1C`): `1`=`Default`, `2`=`Low`, `3`=`Center`, `4`=`FullScreen`, `5`=`Whiteout`, **`6`=`Urgent` (`StoryPanelUrgent` red-triangle centre-screen alert)**, `7`=`FullScreenBlackNoFlash`, `8`=`Informational`; **`0`** suppresses the banner (`tVariants[0] == nil` in `StoryPanel.lua`) while still posting to `[Datachron]` chat when `duration_ms > 0` `[code][table][lua]` |
| 3 | 32 | u32 | `duration_ms` | display duration in milliseconds (`+0x20`; `0` suppresses **both** `StoryPanelDialog_Show` and `[Datachron]` chat; modal `StoryPanel.tbl` `Urgent` value is `5000`) `[code][table]` |
| 4 | 32 | u32 | `style` | `GameLib.CodeEnumStoryPanelStyle` (`@0x140c317d0`, `+0x24`): `0`=`Default`, `1`=`Paper`, `2`=`Electronic`, `3`=`Eldan`, `4`=`Arcane`, `5`=`Natural`, `6`=`Exile`, `7`=`Dominion` (passed as 4th event arg, ignored by stock `StoryPanel.lua`) `[code][table][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Formats `message` via `FUN_1406416d0` -> `FUN_1400b7660`. When non-empty and `duration_ms != 0`:
  1. `FUN_14042a360` splits the string on `\r\n`/`\r`/`\n` into 1-indexed Lua table `tLines` and fires `StoryPanelDialog_Show(window_type, tLines, duration_ms * 0.001f, style)` (`"iTfi"`); each `window_type` (`1..8`) has a single shared window/timer in `StoryPanel.lua`, so back-to-back alerts of the same `window_type` overwrite the banner text and reset its timer (dismissed early by [0x0759 StoryPanelDialogHide](0x0759-StoryPanelDialogHide.md)) `[code][lua]`.
  2. `FUN_140003890` posts the formatted string to chat channel `23` (`0x17 = ChatSystemLib.ChatChannel_Datachron`) with `unit_id = 0` and empty sender `""` (`[HH:MM] [Datachron] : <text>`) `[code][lua]`.
- Plays `sound_event_id` via `SoundEvent.tbl` when non-zero (even when `duration_ms == 0`) `[code][table]`.

## Evidence

- Registry entry: opcode 1883 (`struct_size = 40`, `read = FUN_140081250`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140081250`, `FUN_140080f80`, `FUN_1403ec6a0` at `0x1403ee71b`, `FUN_140642240`, `FUN_14042a360`, `FUN_1400b69f0`, `FUN_1400bd6c0`, `StoryPanel.tbl`, `StoryPanel.lua`) matched all 5 wire fields (including `LocalizedArg.count`), `CodeEnumStoryPanel` / `CodeEnumStoryPanelStyle`, and `StoryPanelDialog_Show` + channel `23` posting field-for-field. Promoted to `status: verified`.
