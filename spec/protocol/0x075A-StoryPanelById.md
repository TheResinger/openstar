---
opcode: 0x075A
name: StoryPanelById
direction: S2C
client_functions:
  read: FUN_140081080 (a jump into FUN_140080f80)
  handler: FUN_140642060 (world dispatcher case 0x1403ee70c)
  uses: FUN_1402402c0 (`StoryPanel.tbl` row), FUN_1406416d0, FUN_14042a360 (fires `StoryPanelDialog_Show`), FUN_140003890
status: verified
date: 2026-11-21
---

# 0x075A StoryPanelById (S2C)

Shows a story panel or centre-screen encounter alert defined in `StoryPanel.tbl`: `message.text_id` selects the `StoryPanel.tbl` row (`localizedTextIdBody`, `soundEventId`, `windowTypeId`, `durationMS`, `storyPanelStyleEnum`), formatted with `message.args` (inline counterpart is [0x075B StoryPanelText](0x075B-StoryPanelText.md); see [../rules/encounter-alerts.md](../rules/encounter-alerts.md)) `[code][table]`.

**Where in the flow:** in world: table-driven scripted narration or `Urgent` (`windowTypeId = 6`) encounter alert `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | LocalizedMessage | `message` | `message.text_id` (`+0x00`) is the **`StoryPanel.tbl` row ID** (`FUN_1402402c0`), whose `localizedTextIdBody` (`+0x04`) is formatted with `message.args` (`text_line_id` unused; see [LocalizedMessage](_STRUCTS.md#localizedmessage)) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- When `row->durationMS != 0` (`+0x10`) and the formatted text is non-empty, `FUN_14042a360` splits the text on `\r\n`/`\r`/`\n` into `tLines` and fires `StoryPanelDialog_Show(row->windowTypeId, tLines, row->durationMS * 0.001f, row->storyPanelStyleEnum)` (`"iTfi"`, where `windowTypeId = 6` `Urgent` shows the red-triangle `StoryPanelUrgent` alert banner and `windowTypeId = 0` suppresses the banner while keeping the chat line), and `FUN_140003890` posts the text to chat channel `23` (`ChatChannel_Datachron`) with empty sender `""` `[code][table][lua]`.
- `row->soundEventId` (`+0x08`) plays via `SoundEvent.tbl` when non-zero (even if `durationMS == 0`); `row->prerequisiteId` (`+0x14`) is never read by the client (`FUN_140642060`) and `storyPanelStyleEnum` (`+0x18`) is ignored by stock `StoryPanel.lua` `[code][table][lua]`.

## Evidence

- Registry entry: opcode 1882 (`struct_size = 24`, `read = FUN_140081080`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140081080`, `FUN_140080f80`, `FUN_1403ec6a0` at `0x1403ee70c`, `FUN_140642060`, `FUN_14042a360`, `FUN_1400b69f0`, `FUN_1400bd6c0`, `StoryPanel.tbl`) matched `LocalizedMessage` (`text_id` as `StoryPanel.tbl` row ID, including `LocalizedArg.count`), `StoryPanelDialog_Show`, client-unread `prerequisiteId`, and channel `23` posting field-for-field. Promoted to `status: verified`.
