---
opcode: 0x0102
name: GalacticArchiveReset
direction: S2C
client_functions:
  read: FUN_14007d8e0
  handler: FUN_14049a790 (world dispatcher case 0x1403ef631)
status: derived
date: 2026-11-18
---

# 0x0102 GalacticArchiveReset (S2C)

Empty S2C reset message that destroys all unlocked `ArchiveArticle` entries in `DAT_140c65990` and fires Apollo event `GalacticArchiveRefresh`.

**Where in the flow:** world entry / lore reset: clears client Galactic Archive state before or during resync.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`read FUN_14007d8e0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and tree clear + `GalacticArchiveRefresh` in `FUN_14049a790` are `[code]`-proven.
