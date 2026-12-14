---
opcode: 0x035D
name: QuestComplete
direction: C2S
client_functions:
  write: FUN_14008b2f0
  size: FUN_14008b2e0
  senders: FUN_140557000 (dialog `QuestComplete`), FUN_1406a3ba0 (`Contract:Complete`)
status: verified
date: 2026-11-19
---

# 0x035D QuestComplete (C2S)

Turns in an achieved quest along with any chosen `Quest2Reward.tbl` choice reward `[code][table]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — selecting a reward / Complete button in the `QuestComplete` dialog or calling `Contract:Complete` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x00`, looked up via `FUN_1405a8a40`) `[code][table]` |
| 1 | 15 | bits | `reward_id` | chosen `Quest2Reward.tbl` row ID (`+0x04`, `response + 0x40` / `DialogResponse:GetRewardId()`, or `0` when no choice reward applies) `[code][table]` |
| 2 | 1 | bool | `by_communicator` | `1` when turned in via a communicator call (`DAT_140c7dc68 != 0`), `0` at an NPC or via `Contract:Complete` (`+0x08`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Choice rewards are `Quest2Reward.tbl` rows with `flags & 1`; fixed rewards (`(flags & 1) == 0`) are granted automatically `[code][table]`.
- Expected server reply: [0x035C QuestState](0x035C-QuestState.md) (`state = 3` `Completed`) plus XP/item/currency/reputation grant messages `[code]`.

## Evidence

- Registry entry: opcode 861 (`struct_size = 12`, `size = FUN_14008b2e0`, `write = FUN_14008b2f0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008b2e0`, `FUN_14008b2f0`, `FUN_140557000`, `FUN_1406a3ba0`, `Quest2Reward.tbl`, `FUN_1403f4900`) matched the 31-bit (`15 + 15 + 1`) layout and dialog / contract turn-in behaviour field-for-field. Promoted `status` from `derived` to `verified`.
