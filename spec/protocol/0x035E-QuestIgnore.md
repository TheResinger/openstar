---
opcode: 0x035E
name: QuestIgnore
direction: C2S
client_functions:
  write: FUN_140084bb0
  size: FUN_140084ba0
  sender: FUN_1405fcad0 (`Quest:ToggleIgnored`)
status: verified
date: 2026-11-19
---

# 0x035E QuestIgnore (C2S)

Toggles whether an inactive quest offer is ignored (`QuestState_Ignored = 7`) `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — `Quest:ToggleIgnored()` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x00`, looked up via `FUN_1405a8a40`) `[code][table]` |
| 1 | 1 | bool | `ignore` | `1` = ignore, `0` = un-ignore (`+0x04`; sent only when changing away from or into inactive state `7`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Expected server reply: [0x035C QuestState](0x035C-QuestState.md) (`state = 7` `Ignored` or restored state) `[code]`.

## Evidence

- Registry entry: opcode 862 (`struct_size = 8`, `size = FUN_140084ba0`, `write = FUN_140084bb0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084ba0`, `FUN_140084bb0`, `FUN_1405fcad0`, `FUN_1403f4900`) matched the 16-bit (`15 + 1`) layout and `ToggleIgnored` sender logic field-for-field. Promoted `status` from `derived` to `verified`.
