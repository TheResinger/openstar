---
opcode: 0x0105
name: GalacticArchiveSetViewed
direction: C2S
client_functions:
  write: FUN_14007a610
  size: FUN_14007a600
  sender: FUN_14066c1a0 (GalacticArchiveArticle:SetViewed)
status: derived
date: 2026-11-18
---

# 0x0105 GalacticArchiveSetViewed (C2S)

Notifies the server that the player has viewed an unlocked `ArchiveArticle` and its currently unlocked entries (`viewed_mask = (unlock_mask & 0x7fffffff) | 0x40000000`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+ Lore UI): sent when UI Lua calls `GalacticArchiveArticle:SetViewed()` (`FUN_14066c1a0`) on an article with unviewed content.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `article_id` | `ArchiveArticle.tbl` row ID (`+0x00`, `*(article + 0x08)`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits), `GalacticArchiveArticle:SetViewed` Lua binding (`140c5c000` -> `FUN_14066c1a0`), and local `viewed_mask` update (`| 0x40000000`) are `[code][lua]`-proven.
