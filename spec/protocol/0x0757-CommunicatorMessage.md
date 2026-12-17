---
opcode: 0x0757
name: CommunicatorMessage
direction: S2C
client_functions:
  read: FUN_14007c0c0
  handler: FUN_14043b7b0 (world dispatcher case 0x1403ee6fa)
  uses: FUN_1401f4fa0 (`CommunicatorMessages.tbl` row), FUN_14043bd20 (delayed queue), FUN_14043bf30 (show), FUN_14043d3d0
status: verified
date: 2026-11-19
---

# 0x0757 CommunicatorMessage (S2C)

Plays one row of `CommunicatorMessages.tbl` on the player's communicator (Datachron): either a quest call (`Communicator_ShowQuestMsg`) or a one-way message (`Communicator_ShowSpamMsg`) `[code][table][lua]`.

**Where in the flow:** in world: server-triggered `CommunicatorMessages.tbl` call/spam row `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `communicator_message_id` | `CommunicatorMessages.tbl` row ID (`+0x00`, `FUN_1401f4fa0`; ignored unless `row->flags & 1` is set) `[code][table]` |
| 1 | 1 | bool | `skip_if_shown` | when `1` and `row->delay == 0` (`+0x08`), skips the message if `FUN_14043d3d0` returns non-zero: any of the row's conditions fails (world, zone, class, race, faction, reputation, level, quest states, prerequisite, an identical delayed row already waiting, or the delivery check; `quests.md` §8.2). A row with a `delay` is scheduled (`FUN_14043bd20`) without any check `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Rows with `delay != 0` enter `FUN_14043bd20`; immediate rows run `FUN_14043bf30` `[code]`.
- In world (`[0x140c7cd64] != 0`), a row whose delivered quest is already in the inactive tree (`Mentioned 5` included; `FUN_140552fd0`) is dropped silently at `0x14043bfd7`: send it while the quest is still `Unknown` (see [quests.md §8.3](../rules/quests.md)) `[code]`.
- Rows with `questIdDelivered != 0` (row `+0x54`, copied to the call record's `+0x30` by `FUN_14043cc10`) fire `Communicator_ShowQuestMsg(idMsg, idCreature, queSource, strText)` (and send C2S [0x0360 QuestMentioned](0x0360-QuestMentioned.md) if the quest was `Unknown`); rows without it fire `Communicator_ShowSpamMsg(idMsg, idCreature, strText, bPriority)` with `bPriority = 0` (`FUN_14043cc10` clears `+0x3c`) `[code][table]`.
- `idMsg` is not the row ID: `FUN_14043c1a0` numbers each shown call from its own counter (`++DAT_140c658e0` for spam, `++DAT_140c658e4` for quest calls). A non-repeatable row (`flags & 2 == 0`) already shown this session is dropped without an event; a repeatable one replaces its old entry `[code]`.

## Evidence

- Registry entry: opcode 1879 (`struct_size = 8`, `read = FUN_14007c0c0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c0c0`, `FUN_1403ec6a0` at `0x1403ee6fa`, `FUN_14043b7b0`, `FUN_14043bf30`, `FUN_14043d3d0`, `CommunicatorMessages.tbl`) matched `15 + 1 = 16` bits (`communicator_message_id`, `skip_if_shown`), `flags & 1` gating, and quest/spam dispatch field-for-field. Promoted to `status: verified`.
