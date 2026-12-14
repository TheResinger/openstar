---
opcode: 0x01A2
name: CommitAmpSpec
direction: C2S
client_functions:
  size: FUN_140088270
  write: FUN_140088290
  sender: FUN_1403d19a0
  lua: FUN_1407492b0
status: verified
date: 2026-11-18
---

# 0x01A2 CommitAmpSpec (C2S)

Commits pending Eldan Augmentation (AMP) additions on the current spec (`AbilityBook.CommitEldanAugmentationSpec` `FUN_1407492b0` -> `FUN_1403d19a0`, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 7 | u8 | `count` | Total number of desired AMP IDs (`+0x00`) |
| 1 | 16 × count | u16[] | `amp_ids` | `EldanAugmentation.tbl` IDs (`*(+0x08)`, raw `FUN_1403360d0`: current spec's committed list followed by pending additions) |

`FUN_1407492b0` requires an active player unit out of combat with no LAS change in progress. `FUN_1403d19a0` sends `0x01A2` **only when pending additions exist** (`world + 0x6eb8 != 0`), serializes the entire desired list for the current spec (`world + 0x6dec`), and clears the pending list after sending. There is no spec index on the wire.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007024b`, `FUN_140088270`, `FUN_140088290`, `FUN_1403d19a0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `partial` to `verified`.
