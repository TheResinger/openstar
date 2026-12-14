---
opcode: 0x0365
name: QuestRetry
direction: C2S
client_functions:
  write: FUN_14007eea0
  size: FUN_14007c610
  senders: FUN_140556b20, FUN_14039c8a0, FUN_1406a3760
  uses: FUN_1405fbc40 (`Quest:GetState`)
status: verified
date: 2026-11-19
---

# 0x0365 QuestRetry (C2S)

Requests restarting / re-accepting a quest whose current state is `QuestState_Botched` (`4`) `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — sent instead of [0x035B QuestAccept](0x035B-QuestAccept.md) by all three quest-accept paths when `FUN_1405fbc40` returns `4` (`Botched`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x00`, looked up via `FUN_1405a8a40`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Expected server reply: [0x035C QuestState](0x035C-QuestState.md) (`state = 1` `Accepted`) `[code]`.

## Evidence

- Registry entry: opcode 869 (`struct_size = 4`, `size = FUN_14007c610`, `write = FUN_14007eea0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c610`, `FUN_14007eea0`, `FUN_140556b20`, `FUN_14039c8a0`, `FUN_1406a3760`, `FUN_1405fbc40`, `FUN_1403f4900`) matched the 15-bit `quest_id` layout and `state == 4` fork field-for-field. Promoted `status` from `derived` to `verified`.
