---
opcode: 0x084E
name: PickTradeskillTalent
direction: C2S
client_functions:
  write: FUN_1400a5b50
  size: FUN_14007d0b0
  sender: FUN_14059a900
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x084E PickTradeskillTalent (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `tradeskill_id` | `Tradeskill.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `tier_index` | Zero-based talent tier index `0..9` (`+0x04`, Lua `level - 1`) `[code]` |
| 2 | 32 | u32 | `talent_id` | `TradeskillBonus.tbl` row ID (`+0x08`, matched against `TradeskillTalentTier.tradeSkillBonusId00..04`) `[code][table]` |

`CraftingLib.PickTradeskillTalent(tradeskill, level, talent)` (`FUN_14059a900`) subtracts
one from the Lua level at `0x14059a98e` `[code]`. It checks that the profession
is active, that the tier index is below ten and has no existing
selection, that the character has enough talent points for the tier,
and that the requested ID matches one of the tier's five options `[code][table]`.
It then writes the three fields at `0x14059aa64–0x14059aa6d` and
sends via world selector 3 (`FUN_1403f4900`) `[code]`. The selected IDs are loaded through
[0x0860](0x0860-TradeskillRecord.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079b81`, `FUN_1400a5b50`, `FUN_14007d0b0`, `FUN_14059a900`) matched the fixed 96-bit (`32 + 32 + 32`) layout and sender validation field-for-field. Promoted `status` from `partial` to `verified`.
