---
opcode: 0x0360
name: QuestMentioned
direction: C2S
client_functions:
  write: FUN_140084bb0
  size: FUN_140084ba0
  sender: FUN_1405fca00 (called from `FUN_14043c1a0` and `FUN_1405fccb0`)
  uses: FUN_1405fbdc0
status: verified
date: 2026-11-19
---

# 0x0360 QuestMentioned (C2S)

Reports that the client transitioned a newly discovered quest to `QuestState_Mentioned` (`5`) locally `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world and while loading (once the client controls its unit) — when a communicator call rings for an `Unknown` quest (`FUN_14043c1a0`, `mentioned = 1`), or when the callback check `FUN_1405fccb0` finds a remembered call it does not offer now (`mentioned = 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x00`, looked up via `FUN_1405a8a40`) `[code][table]` |
| 1 | 1 | bool | `mentioned` | caller flag (`+0x04`): `1` from a call that rang (`FUN_14043c1a0`, only when the quest was `Unknown`), `0` from the callback check `FUN_1405fccb0` `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1405fca00(mgr, quest, mentioned)` compares `mentioned` with `current = (quest in the inactive tree CQuestManager + 0x28 and its state != 7 Ignored)`; when they differ it sets the quest to state `5` (`Mentioned`) locally via `FUN_1405fbdc0` (`LEA R8D,[R9 + 0x5]` at `0x1405fca83`: `5` for either flag) and sends `0x0360 {quest, mentioned}`. Nothing is sent when they match `[code]`.
- `mentioned = 0` therefore only comes for a quest already remembered (`Mentioned`): `FUN_1405fccb0` walks the callback tree (`CQuestManager + 0x48`, inactive quests with `Quest2.flags & 0x04`) and reports each whose `Quest2.flags & 0x04` is clear or whose `FUN_140552550(quest, 0xfffffdff)` (the accept checks: level, faction, class, prerequisites, ...; any failure without a local player unit) fails. It runs at the end of every `0x035F` (`FUN_1405fb350`), `0x035C` and `0x0361` handler and on every zone and level change. The quest stays `Mentioned` on the client, so a server keeps it too (rig 2026-12-07, stock client, Northern Wilds: `0x0360 {5312, 0}` after each `0x035F`) `[code]`.

## Evidence

- Registry entry: opcode 864 (`struct_size = 8`, `size = FUN_140084ba0`, `write = FUN_140084bb0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084ba0`, `FUN_140084bb0`, `FUN_1405fca00`, `FUN_14043c1a0`, `FUN_1405fccb0`, `FUN_1405fbdc0`) matched the 16-bit (`15 + 1`) layout and both call sites field-for-field. Promoted `status` from `derived` to `verified`.
