---
opcode: 0x0103
name: GalacticArchiveUnlockRequest
direction: C2S
client_functions:
  write: FUN_14007a610
  size: FUN_14007a600
  sender: FUN_14049aa10 (called by FUN_14039d2c0 and FUN_140431a00)
status: derived
date: 2026-11-18
---

# 0x0103 GalacticArchiveUnlockRequest (C2S)

Requests unlocking a client-triggerable `ArchiveArticle.tbl` row (`(archiveArticleFlags & 1) == 0`). Answered by S2C [0x0104 GalacticArchiveArticleUpdate](0x0104-GalacticArchiveArticleUpdate.md). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world (Level 1+): sent by `FUN_14049aa10` when interacting with a lore world object (`FUN_14039d2c0`) or clicking an `"Archive:"` link (`FUN_140431a00`) for an article not yet unlocked.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `article_id` | `ArchiveArticle.tbl` row ID (`+0x00`, `maxid = 1264`; rejected locally if `archiveArticleFlags & 1` is set) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14` bits), `ArchiveArticle.archiveArticleFlags & 1` guard, and callers `FUN_14039d2c0` / `FUN_140431a00` -> `FUN_14049aa10` are `[code][table]`-proven.
