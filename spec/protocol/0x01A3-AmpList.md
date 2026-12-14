---
opcode: 0x01A3
name: AmpList
direction: S2C
client_functions:
  read: FUN_14008e290
  dispatcher: 0x1403f0f70
  handler: FUN_1403d1c60
status: verified
date: 2026-11-18
---

# 0x01A3 AmpList (S2C)

Replaces the committed Eldan Augmentation (AMP) list for `spec_index` (`world + 0x6e70 + spec_index * 0x10`), clears pending AMP additions (`world + 0x6eb8 = 0`), and fires Apollo `CharacterEldanAugmentationsUpdated`. `FUN_1403d1c60` rejects `spec_index >= 4`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | u8 | `spec_index` | Zero-based action-set spec index (`+0x00`, `0..3`) |
| 1 | 7 | u8 | `count` | Number of active AMP IDs (`+0x01`) |
| 2 | 16 × count | u16[] | `amp_ids` | `EldanAugmentation.tbl` IDs (`*(+0x08)`, raw `FUN_140337160`) |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072408`, `FUN_14008e290`, `FUN_1403d1c60`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `partial` to `verified`.
