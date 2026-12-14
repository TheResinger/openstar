---
opcode: 0x045E
name: QuestShareResponse
direction: C2S
client_functions:
  write: FUN_140084bb0
  size: FUN_140084ba0
  sender: FUN_1406683d0 (`Quest:AcceptShare`), FUN_140668420 (`Quest:RejectShare`)
status: verified
date: 2026-11-19
---

# 0x045E QuestShareResponse (C2S)

The player's answer to a quest share offer (S2C [0x0363 QuestShareOffer](0x0363-QuestShareOffer.md)). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world: accept or decline in the share prompt `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | always `0` on wire (`+0x00`): both `FUN_1406683d0` and `FUN_140668420` zero-initialize `+0x00` without copying `**(u32 **)(*quest + 8)`, so the server must track the pending share offer `[code]` |
| 1 | 1 | bool | `accept` | `1` = accept (`FUN_1406683d0`), `0` = decline (`FUN_140668420`) (`+0x04`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Both Lua methods validate a `"Game.Quest"` userdata argument before calling `FUN_1403f4900(..., 0x45E, ...)` (`0x100000000` for accept, `0` for reject) `[code]`.
- An accepted share is followed by S2C [0x035C QuestState](0x035C-QuestState.md) with state `1` (`Accepted`) `[inferred]`.

## Evidence

- Registry entry: opcode 1118 (`struct_size = 8`, `size = FUN_140084ba0` `16 bits`, `write = FUN_140084bb0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084ba0`, `FUN_140084bb0`, `FUN_1403f4900`, `FUN_1406683d0`, `FUN_140668420`) matched both wire fields (`15 + 1 = 16` bits), selector `3`, and the client's `quest_id == 0` quirk field-for-field. Promoted to `status: verified`.
