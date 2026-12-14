---
opcode: 0x0357
name: DialogStart
direction: S2C
client_functions:
  read: FUN_14007c340
  dispatcher: 0x1403eecc3
  handler: FUN_140554510
  uses: FUN_140554470, FUN_1405546b0, FUN_140555040, FUN_140555350
status: derived
date: 2026-11-19
---

# 0x0357 DialogStart (S2C)

Opens the NPC quest/service dialog with `unit_id`; available quest offers, turn-ins, and service topics are computed locally from `Creature2.tbl`, the quest log, and the unit's service flags `[code][table]`.

**Where in the flow:** in world — server reply to C2S [0x07EA](0x07EA-SetInteraction.md) `{unit_id, 0x25 TalkTo}` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | NPC unit ID (`+0x00`, passed in `EDX` from `0x1403eecc3` to `FUN_140554510` -> `DAT_140c7dc64`) `[code]` |
| 1 | 1 | bool | `unknown_4` | 1-bit flag (`+0x04`), read by shared codec `FUN_14007c340` but unread by `0x1403eecc3` / `FUN_140554510` `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Validates `FUN_140554470` (unit exists, alive, activatable, in range, player alive), builds quest/service responses (`FUN_1405546b0`), sends [0x0356 DialogOpened](0x0356-DialogOpened.md) and fires `Dialog_ShowState(1 TopicChoice, queCurrent)` when more than `Goodbye` is available, or closes immediately (`Dialog_Close`) otherwise `[code]`.
- Subsequent topic navigation stays client-local until the player commits ([0x035B QuestAccept](0x035B-QuestAccept.md), [0x035D QuestComplete](0x035D-QuestComplete.md), [0x0365 QuestRetry](0x0365-QuestRetry.md), or [0x07EA](0x07EA-SetInteraction.md) for a service / close) `[code]`.

## Evidence

- Registry entry: opcode 855 (`struct_size = 8`, `read = FUN_14007c340`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c340`, `FUN_1403ec6a0` at `0x1403eecc3`, `FUN_140554510`, `FUN_1405546b0`) matched the 33-bit (`32 + 1`) layout and dialog state machine field-for-field. Kept `status: derived` because `unknown_4` (`+0x04`) is unread by the client `[unproven]`.
