---
opcode: 0x0672
name: PathMessage0672
direction: S2C
client_functions:
  read: FUN_14007a6c0
  sub_read: FUN_1400a7110
  dispatcher: 0x1403ecee1
  handler: FUN_14042dcb0
  uses: FUN_140432a10, FUN_14034bdd0
status: derived
date: 2026-11-18
---

# 0x0672 PathMessage0672 (S2C)

Notifies a Settler that another player used one of their built Settler improvements (`SettlerNotifyUse`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `group_id` | `PathSettlerImprovementGroup.tbl` row ID (`+0x00`) |
| 1 | str | wstring | `player_name` | Name of the player who used the improvement (`+0x08`, `FUN_1400a7110`) |

`FUN_14042dcb0` (`0x1403ecee1`) resolves `group_id` via `FUN_140432a10` (`PathSettlerImprovementGroup.tbl`), localizes the improvement group's name (`row+0x08`), formats LocalizedText `0x4d443` substituting `$person` = `player_name` and `$improvement` = improvement name, posts the formatted combat/system message, and fires `SettlerNotifyUse(player_name, improvement_name)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c5ff`, `FUN_14007a6c0`, `0x1403ecee1`, `FUN_14042dcb0`) confirmed the `14 + wstring` wire layout and resolved both previously unnamed fields (`group_id` in `PathSettlerImprovementGroup.tbl` and `player_name` passed to `SettlerNotifyUse`). Promoted `status` from `partial` to `derived`.
