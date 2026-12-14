---
opcode: 0x037E
name: Emote
direction: C2S
client_functions:
  write: FUN_140087270
  size: FUN_140087260
  senders: FUN_1403a2550 (stand up before cast/action), FUN_140405e90 (chat slash emotes), FUN_1404db6d0 (sit/stand toggle), FUN_14047fc40 (turn-in-place emotes `366..370`)
status: derived
date: 2026-11-19
---

# 0x037E Emote (C2S)

Requests playing or clearing an `Emotes.tbl` emote or stand state on the controlled unit `[code][table]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — slash emotes, sit/stand keybind (`15` Stand / `16` Sit), turn-in-place (`366..370`), or automatic `emote_id = 0` stand-up before casting `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `emote_id` | `Emotes.tbl` row ID (`+0x00`; `0` = clear emote / stand up, `15`/`16` = Stand/Sit in `FUN_1404db6d0`, `366..370` = turn-in-place in `FUN_14047fc40`) `[code][table]` |
| 1 | 32 | u32 | `seed` | animation variant seed (`+0x04`, `FUN_1401ae6a0(0, 0xFFFF)` or clock value passed to local `FUN_1404739b0`; `0` when `emote_id == 0`) `[code]` |
| 2 | 32 | u32 | `target_unit_id` | target world unit ID, or `0` for none (`+0x08`) `[code]` |
| 3 | 1 | bool | `has_target` | `1` when aimed at a target unit (`+0x0C`) `[code]` |
| 4 | 1 | bool | `unknown_10` | always `0` in all four client senders (`+0x10`; by position matches `silent` / suppress-chat-text in S2C [0x037F UnitEmote](0x037F-UnitEmote.md) `[inferred]`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Plays the emote locally via `FUN_1404739b0`; other clients receive S2C [0x037F UnitEmote](0x037F-UnitEmote.md) (which calls the same `FUN_1404739b0`) `[code]`.
- Cast senders check `controlled_unit + 0x1CC`: when nonzero, the client sends `0x037E` with all zeros, waits for the stand-up timer (`FUN_1404720d0`), and then sends the cast `[code]`.

## Evidence

- Registry entry: opcode 894 (`struct_size = 20`, `size = FUN_140087260`, `write = FUN_140087270`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140087260`, `FUN_140087270`, `FUN_1403a2550`, `FUN_140405e90`, `FUN_1404db6d0`, `FUN_14047fc40`, `Emotes.tbl`) matched the 80-bit (`14 + 32 + 32 + 1 + 1`) layout field-for-field and linked `0x037F` / turn-in-place emotes `366..370`. Kept `status: derived` because `unknown_10` (`+0x10`) is always `0` in client senders, leaving server handling of `1` `[unproven]`.
