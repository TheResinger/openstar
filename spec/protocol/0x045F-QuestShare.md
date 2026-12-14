---
opcode: 0x045F
name: QuestShare
direction: C2S
client_functions:
  write: FUN_14007eea0
  size: FUN_14007c610
  sender: FUN_140668520 (`Quest:Share`)
status: verified
date: 2026-11-19
---

# 0x045F QuestShare (C2S)

The player shares a quest with their group. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world: Share in the quest log (`Quest:Share()`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x00`, read from `**(u32 **)(*quest + 8)`, quest lookup `FUN_1405a8a40`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `Quest:CanShare()` (`FUN_140668470`) checks for an active group (`world + 0x6c50`), a non-zero `questShareEnum` in the `Quest2.tbl` row, and quest state Accepted (`1`), Achieved (`2`), or Completed (`3`); `Quest:Share()` (`FUN_140668520`) sends `0x045F` unconditionally once invoked `[code][table]`.
- Eligible group members receive S2C [0x0363 QuestShareOffer](0x0363-QuestShareOffer.md); status feedback arrives via S2C [0x0461 QuestShareResult](0x0461-QuestShareResult.md) `[code]`.

## Evidence

- Registry entry: opcode 1119 (`struct_size = 4`, `size = FUN_14007c610` `15 bits`, `write = FUN_14007eea0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c610`, `FUN_14007eea0`, `FUN_1403f4900`, `FUN_140668520`, `FUN_140668470`) matched the 15-bit `quest_id`, selector `3`, and `Quest:Share` / `Quest:CanShare` behaviour field-for-field. Promoted to `status: verified`.
