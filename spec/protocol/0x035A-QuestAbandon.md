---
opcode: 0x035A
name: QuestAbandon
direction: C2S
client_functions:
  write: FUN_14007eea0
  size: FUN_14007c610
  senders: FUN_140665210 (`Quest:Abandon`), FUN_1405fd320 (`QuestLib.AbandonAllPvPQuests`)
status: verified
date: 2026-11-19
---

# 0x035A QuestAbandon (C2S)

Requests abandoning an active or botched quest `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — `Quest:Abandon()` or `QuestLib.AbandonAllPvPQuests()` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x00`, looked up via `FUN_1405a8a40`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only when `Quest:CanAbandon()` (`FUN_140552930`) holds (state `1` Accepted, `2` Achieved, or `4` Botched; lacks `0x4000`, and if Achieved lacks `0x8000`) `[code]`.
- Expected server reply: [0x035C QuestState](0x035C-QuestState.md) with state `6` (`Abandoned`) or `0` (`Unknown`) `[code]`.

## Evidence

- Registry entry: opcode 858 (`struct_size = 4`, `size = FUN_14007c610`, `write = FUN_14007eea0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c610`, `FUN_14007eea0`, `FUN_140665210`, `FUN_1405fd320`, `FUN_140552930`, `FUN_1403f4900`) matched the 15-bit `quest_id` layout and `CanAbandon` sender guards field-for-field. Promoted `status` from `derived` to `verified`.
