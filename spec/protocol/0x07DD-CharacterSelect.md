---
opcode: 0x07DD
name: CharacterSelect
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_140023400 (from `CharacterScreenLib.SelectCharacter` FUN_140024d60), inside 0x0244
status: verified
date: 2026-11-19
---

# 0x07DD CharacterSelect (C2S)

Requests world entry with `character_id`; `FUN_140023400` moves the character-screen handler to state `4` awaiting [0x00AD WorldEntryPrepare](0x00AD-WorldEntryPrepare.md) or [0x0162](0x0162-CharacterSelectFail.md) `[code]`.

**Where in the flow:** `character_select` — sent inside `0x0244` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | selected 64-bit `character_id` (`+0x00`, read from `entry + 0x00` and stored at `DAT_140c635f0 + 0x16a0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 2013 (`struct_size = 8`, `size = FUN_14007d830`, `write = FUN_14007d840`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d830`, `FUN_14007d840`, `FUN_140024d60`, `FUN_140023400`) matched the 64-bit `character_id` and state `4` transition field-for-field. Promoted to `status: verified`.
