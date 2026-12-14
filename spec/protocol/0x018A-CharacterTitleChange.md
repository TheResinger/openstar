---
opcode: 0x018A
name: CharacterTitleChange
direction: S2C
client_functions:
  read: FUN_14008e900
  handler: FUN_1403ca390 (world dispatcher case 0x1403edf3f)
status: derived
date: 2026-11-18
---

# 0x018A CharacterTitleChange (S2C)

Grants a new `CharacterTitle.tbl` row into `world + 0x6308` (`revoked == 0`) or marks an existing title revoked (`revoked == 1`, `tree_node + 0x3c = 1`), then fires `PlayerTitleUpdate` and `AlertTitle`.

**Where in the flow:** in world (Level 1+): live title earn or expiration/revocation.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `title_id` | `CharacterTitle.tbl` row ID (`+0x00`, `maxid = 1236`) |
| 1 | 1 | bool | `alt_alert_text` | when `revoked == 0`, selects `LocalizedText` `0x175a9` (`1`) vs `0x175a8` (`0`) for `AlertTitle` (`+0x04`) |
| 2 | 1 | bool | `revoked` | `0` = add/grant title (`CharacterTitle.lifetimeSeconds * 1000` stored at `entry + 0x10`); `1` = mark `tree_node + 0x3c = 1` and format `AlertTitle` with `0x17bc3` (`+0x08`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 1 + 1 = 16` bits), `world + 0x6308` grant/revoke branches, and `PlayerTitleUpdate` + `AlertTitle` emissions in `FUN_1403ca390` are `[code][table]`-proven.
