---
opcode: 0x0364
name: QuestTrack
direction: C2S
client_functions:
  write: FUN_140084bb0
  size: FUN_140084ba0
  sender: FUN_1405fcb80 (`Quest:SetTracked`, `Quest:ToggleTracked`)
status: verified
date: 2026-11-19
---

# 0x0364 QuestTrack (C2S)

Persists whether an active quest is tracked in the objective tracker (`QuestInitActive.flags` bit `1`) `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — `Quest:SetTracked` or `Quest:ToggleTracked` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | active `Quest2.tbl` row ID (`+0x00`, looked up via `FUN_1405a8a40`) `[code][table]` |
| 1 | 1 | bool | `tracked` | `1` = tracked, `0` = untracked (`+0x04`, mirrors bit `1` (`0x2`) of `entry + 0x44`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1405fcb80` updates bit `1` of `entry + 0x44` locally, sends `0x0364`, and fires `QuestTrackedChanged(que, bTracked, bFromUser)`; no server reply is required `[code]`.

## Evidence

- Registry entry: opcode 868 (`struct_size = 8`, `size = FUN_140084ba0`, `write = FUN_140084bb0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084ba0`, `FUN_140084bb0`, `FUN_1405fcb80`, `FUN_1403f4900`) matched the 16-bit (`15 + 1`) layout and `QuestTrackedChanged` behaviour field-for-field. Promoted `status` from `derived` to `verified`.
