---
opcode: 0x06E8
name: InitiatePTRCharacterCopyInWorld
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_140707d80 (GameLib.InitiatePTRCharacterCopy), FUN_14063f540 (/ptrcopy)
status: derived
date: 2026-11-18
---

# 0x06E8 InitiatePTRCharacterCopyInWorld (C2S)

Requests copying the currently logged-in live character to the Public Test Realm (in-world counterpart to pregame [0x06E7 PTRCharacterCopy](0x06E7-PTRCharacterCopy.md)). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (PTR-only character copy service): sent either by `GameLib.InitiatePTRCharacterCopy()` (`FUN_140707d80`, throttled to once per `3000` ms via `DAT_140c69310`) or by slash command `/ptrcopy` (`LocalizedText` `0xa71d0` -> `FUN_14063f540`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | - | - | (empty) | 0-bit payload (`FUN_140001b70` / `FUN_140001ba0`, `struct_size = 1`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Empty 0-bit layout (`FUN_140001b70` / `FUN_140001ba0`), both world send sites (`GameLib.InitiatePTRCharacterCopy` `FUN_140707d80` with `3000` ms cooldown and `/ptrcopy` `LocalizedText` `0xa71d0` -> `FUN_14063f540` at `0x14063b734`), and selector `3` (`FUN_1403f4900`) are `[code][table][lua]`-proven.
- Unproven from client binary alone: whether the server replies in world via chat/mail or [0x06EA PTRCharacterCopyQueued](0x06EA-PTRCharacterCopyQueued.md) (`0x06EA` is only dispatched on `character_select` `FUN_140020ea0`, not `FUN_1403ec6a0`).
