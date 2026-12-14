---
opcode: 0x035B
name: QuestAccept
direction: C2S
client_functions:
  write: FUN_14008b200 (nested FUN_1400a8c80)
  size: FUN_14008b1f0
  senders: FUN_140556b20 (dialog `QuestAccept`), FUN_14039c8a0 (quest-starting item), FUN_1406a3760 (`Contract:Accept`)
status: verified
date: 2026-11-19
---

# 0x035B QuestAccept (C2S)

Requests accepting a non-botched quest from an NPC/communicator dialog, a quest-starting item, or a contract board `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — accepting a quest when `Quest:GetState()` (`FUN_1405fbc40`) is not `4` (`Botched`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemLocation | `giver_item` | `(location, slot)` of the quest-starting item (`+0x00`, `FUN_1400a8c80`), or `{location = 300, slot = 0xFFFFFFFF}` when accepted from an NPC, communicator call, or contract `[code]` |
| 1 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x08`, looked up via `FUN_1405a8a40`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only when `FUN_140552550(quest, 0xFFFFFFFF) == 0` (client prerequisite check); if `FUN_1405fbc40` returns `4` (`Botched`), all three senders emit [0x0365 QuestRetry](0x0365-QuestRetry.md) instead `[code]`.
- Expected server reply: [0x035C QuestState](0x035C-QuestState.md) (`state = 1` `Accepted`) `[code]`.

## Evidence

- Registry entry: opcode 859 (`struct_size = 12`, `size = FUN_14008b1f0`, `write = FUN_14008b200`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008b1f0`, `FUN_14008b200`, `FUN_1400a8c80`, `FUN_140556b20`, `FUN_14039c8a0`, `FUN_1406a3760`, `FUN_1403f4900`) matched the 56-bit (`(9 + 32) + 15`) layout and all three accept paths field-for-field. Promoted `status` from `derived` to `verified`.
