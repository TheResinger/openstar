---
opcode: 0x06E7
name: PTRCharacterCopy
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_140022270 (`CharacterScreenLib.InitiatePTRCharacterCopy`), inside 0x0244
status: verified
date: 2026-11-19
---

# 0x06E7 PTRCharacterCopy (C2S)

Requests a PTR character copy for `character_id` `[code]`.

**Where in the flow:** `character_select` — sent inside `0x0244` by `CharacterScreenLib.InitiatePTRCharacterCopy(nIndex)` (`FUN_140022270`), rate-limited client-side to once per `3000` ms; acknowledged by [0x06EA PTRCharacterCopyQueued](0x06EA-PTRCharacterCopyQueued.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | 64-bit `character_id` (`+0x00`, read from `entry + 0x00` for 1-based character-list `nIndex`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 1767 (`struct_size = 8`, `size = FUN_14007d830`, `write = FUN_14007d840`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d830`, `FUN_14007d840`, `FUN_140022270`) matched the 64-bit `character_id` and `InitiatePTRCharacterCopy` sender field-for-field. Promoted to `status: verified`.
