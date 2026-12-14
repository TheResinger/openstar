---
opcode: 0x0151
name: RespecAmps
direction: C2S
client_functions:
  size: FUN_140088370
  write: FUN_140088380
  sender: FUN_1403d1610
  lua: FUN_140749330
  uses: FUN_1403d16c0
status: derived
date: 2026-11-18
---

# 0x0151 RespecAmps (C2S)

Requests a paid Eldan Augmentation (AMP) reset on the current spec (`AbilityBook.RespecEldanAugmentations(eType, nId)` `FUN_140749330` -> `FUN_1403d1610`, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | u8 | `spec_index` | Zero-based current spec index (`+0x00`, `world + 0x6dec`, `0..3`) |
| 1 | 3 | u8 | `respec_type` | `AbilityBook.CodeEnumAMPRespecType` (`+0x01`): `0` `Full`, `1` `Section`, `2` `Single` (`> 2` refused locally) |
| 2 | 32 | u32 | `target_id` | `0` for `Full` (`0`), AMP category ID (`FUN_1401fd360`) for `Section` (`1`), or `EldanAugmentation.tbl` ID (`FUN_1401fd7a0`) for `Single` (`2`) (`+0x04`) |

`FUN_140749330` requires an active player unit out of combat. `FUN_1403d1610` computes the reset cost via `FUN_1403d16c0` (`GameFormula` `1118` and `1190`) and **sends `0x0151` only when the cost is non-zero**; a zero-cost reset (only uncommitted pending AMPs in scope) mutates `world + 0x6eb0` locally and never sends `0x0151`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140070282`, `FUN_140088370`, `FUN_140088380`, `FUN_1403d1610`, `FUN_140749330`) confirmed the `3 + 3 + 32` bit layout and resolved the previously unproven `reset_selector` (`CodeEnumAMPRespecType` `0..2`), `option_value` (`target_id`), and paid-only send guard in place. Set `status: derived`.
