---
opcode: 0x04B1
name: GuildOperation
direction: C2S
client_functions:
  size: FUN_1400915a0
  write: FUN_1400915f0
  sub_write: FUN_140085170, FUN_140090b40, FUN_140336040
  sender: FUN_14057e730, FUN_14057e7b0, FUN_14057e830, FUN_14057e8d0, FUN_14057e950, FUN_14057e9d0, FUN_14057ea50, FUN_14057ead0, FUN_14057eb50, FUN_14057ebd0, FUN_14057ec50, FUN_14057ecd0, FUN_14057ed50, FUN_14057edd0, FUN_14057efa0, FUN_14057f020, FUN_14057f8a0, FUN_14057f9a0, FUN_14057fa20, FUN_14057faa0, FUN_14057fb80, FUN_14057fc80, FUN_14057fd00, FUN_14057fd80, FUN_14057fe00, FUN_14057fe90, FUN_14057ff10, FUN_140588950, FUN_14058b030, FUN_14058ec50, FUN_14069b740, FUN_14069c7a0, FUN_14069c8a0, FUN_14069cf90, FUN_14069d0f0, FUN_14069d250
status: derived
date: 2026-11-18
---

# 0x04B1 GuildOperation (C2S)

Multiplexed guild, circle, warparty, arena-team, and housing-community management command sent via world `0x038C` selector `11` (`FUN_1403f4740`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | Target `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_140085170`; `realm_id` loaded from `DAT_140c635f0 + 0x1680`) |
| 1 | 32 | u32 | `arg_u32` | 32-bit operation argument (`+0x10`, `FUN_140090b40`: 0-based `rank_index`, recruitment demand word, or `0`) |
| 2 | 64 | u64 | `arg_u64` | 64-bit operation argument (`+0x18`, `FUN_140090b40`: permission mask, bank limit, perk ID, log filter, flags, plot index, or `0`) |
| 3 | str | wstring | `arg_str` | UTF-16 string argument (`+0x20`, `FUN_140336040`: member name, rank name, MOTD, note, info, rename, or empty) |
| 4 | 6 | bits | `op` | 6-bit operation selector (`+0x28`, `FUN_140090b40`) |

## Exhaustive client selector inventory (`Game.Guild` `FUN_140695c20`, slash commands, and `HousingLib`)

| `op` | Method / command | `arg_u32` (`+0x10`) | `arg_u64` (`+0x18`) | `arg_str` (`+0x20`) | Builder / sender |
|---|---|---|---|---|---|
| `0x01` | `Guild:Disband` | `0` | `0` | `""` | `FUN_140697390` -> `FUN_14057e730` |
| `0x02` | `Guild:AddRank` | `rank_index` (`0..9`) | `0` | `rank_name` | `FUN_140696e80` -> `FUN_14057ea50` |
| `0x03` | `Guild:RemoveRank` | `rank_index` (`0..9`) | `0` | `""` | `FUN_140697200` -> `FUN_14057ead0` |
| `0x04` | `Guild:ModifyRank` | `rank_index` (`0..9`) | `permissions` (`GuildPermission` mask) | `""` | `FUN_140696f30` -> `FUN_14057eb50` |
| `0x05` | `Guild:Nominate` / `Guild:Vote` | `0` | `0` (`Nominate`) or `candidate` (`Vote`) | `member_name` (`Nominate`) or `""` (`Vote`) | `FUN_140697300` -> `FUN_14057ecd0`; `FUN_140697270` -> `FUN_14057ed50` |
| `0x06` | `Guild:Promote` | `0` | `0` | `member_name` | `FUN_140696cd0` -> `FUN_14057e950` |
| `0x07` | `Guild:Demote` | `0` | `0` | `member_name` | `FUN_140696df0` -> `FUN_14057e9d0` |
| `0x08` | `Guild:Invite` | `0` | `0` | `player_name` | `FUN_140696c00` -> `FUN_14057e7b0` |
| `0x09` | `Guild:Kick` | `0` | `0` | `member_name` | `FUN_140696b70` -> `FUN_14057ec50` |
| `0x0A` | `Guild:Leave` | `0` | `0` | `""` | `FUN_140696c90` -> `FUN_14057e8d0` |
| `0x0B` | `Guild:RequestMembers` | `0` | `0` | `""` | `FUN_140698610` -> `FUN_14057e830` (sent when `guild + 0x2fc == 0`) |
| `0x0F` | `Guild:RenameRank` | `rank_index` (`0..9`) | `0` | `rank_name` | `FUN_140697150` -> `FUN_14057ebd0` |
| `0x10` | `Guild:SetAsNameplate` | `0` | `0` | `""` | `FUN_140698550` -> `FUN_14057edd0` |
| `0x15` | `Guild:PromoteMaster` | `0` | `1` | `member_name` | `FUN_140696d60` -> `FUN_14057f8a0` |
| `0x17` | `Guild:SetBankTabPermissions` | `rank_index` (`0..9`) | `bank_tab_permissions` (`u64`) | `""` | `FUN_140699e60` -> `FUN_14057f9a0` |
| `0x18` | `Guild:SetRankBankMoneyLimit` (`ToAll`) | `rank_index` (`0..9`, or `0xFFFFFFFF` all) | `money_limit` (`u64` Credits) | `""` | `FUN_14069a780` / `FUN_14069a810` -> `FUN_14057fa20` |
| `0x19` | `Guild:PurchasePerk` | `0` | `perk_id` (`GuildPerk.tbl` ID) | `""` | `FUN_14069b520` -> `FUN_14057fb80` |
| `0x1B` | `Guild:SetMessageOfTheDay` | `0` | `0` | `message_of_the_day` | `FUN_14069b600` -> `FUN_14057fc80` (also `/gmotd` `FUN_140588950`, `FUN_14058b030`, `FUN_14058ec50`) |
| `0x1C` | `Guild:SetMemberNoteSelf` | `0` | `0` | `note` | `FUN_14069b8f0` -> `FUN_14057fd00` |
| `0x1D` | `Guild:SetFlags` (`/gtax`) | `0` | `flags` (`u32` mask) | `""` | `FUN_14069c540` / `FUN_140588cc0` -> `FUN_14057fd80` |
| `0x1E` | `Guild:SetRankBankRepairLimit` (`ToAll`) | `rank_index` (`0..9`, or `0xFFFFFFFF` all) | `repair_limit` (`u64` Credits) | `""` | `FUN_14069a880` / `FUN_14069a910` -> `FUN_14057faa0` |
| `0x1F` | `Guild:RequestBankLogs` / `MoneyLogs` / `RepairLogs` | `0` | `param_3 * 1000 + param_2` (`1000` money, `2000` repair, `100000 + tab * 1000` item logs) | `""` | `FUN_14069c420` / `FUN_14069c4a0` / `FUN_14069c4f0` -> `FUN_14057f020` |
| `0x20` | `Guild:RequestEventLogList` | `0` | `0` | `""` | `FUN_14069ba10` -> `FUN_14057efa0` |
| `0x21` | `Guild:SetInfoMessage` | `0` | `0` | `info_message` | `FUN_14069b740` |
| `0x22` | `Guild:Rename` | `0` | `0` | `new_name` | `FUN_14069c7a0` (distinct from [0x0788](0x0788-RenameCommunity.md)) |
| `0x23` | `Guild:SetRecruitmentDescription` | `0` | `0` | `description` | `FUN_14069c8a0` |
| `0x24` | `Guild:SetRecruitmentDemand` | `demand_arg_4` | `(arg_3 << 32) \| arg_2` | `""` | `FUN_14069ca50` -> `FUN_14057fe00` |
| `0x25` | `Guild:SetGuildClassification` | `0` | `classification` | `""` | `FUN_14069cf90` |
| `0x26` | `Guild:SetRecruitmentMinLevel` | `0` | `min_level` | `""` | `FUN_14069d0f0` |
| `0x27` | `Guild:SetMyRecruitmentAvailability` | `0` | `available` (`0` or `1`) | `""` | `FUN_14069d250` |
| `0x29` | `HousingLib.ReserveCommunityPlot` | `0` | `plot_index` | `""` | `FUN_140737350` -> `FUN_14057fe90` (`guild_type == 7` only) |
| `0x2A` | `HousingLib.RemoveCommunityPlotReservation` | `0` | `0` | `member_name` | `FUN_140737400` -> `FUN_14057ff10` (`guild_type == 7` only) |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400734e6`, `FUN_1400915a0`, `FUN_1400915f0`, `FUN_14057e730..FUN_14057ff10`, `FUN_140695c20`, `FUN_140737350`, `FUN_140737400`) confirmed the wire layout (`14, 64, 32, 64, wstring, 6`) and corrected the selector table in place:
1. Fixed four scrambled rank/demote selector rows: `0x02` is `AddRank` (not `ModifyRank`), `0x04` is `ModifyRank` (not `RenameRank`), `0x07` is `Demote` (not `AddRank`), and `0x0F` is `RenameRank` (not `Demote`).
2. Noted `arg_u64 = 1` on `0x15` (`PromoteMaster`) and added 12 missing selector values (`0x17`, `0x18`, `0x19`, `0x1B`, `0x1C`, `0x1D`, `0x1E`, `0x1F`, `0x20`, `0x24`, `0x29`, `0x2A`).
Left `status: derived` because unused 6-bit selector slots (`0x00`, `0x0C..0x0E`, `0x11..0x14`, `0x16`, `0x1A`, `0x28`, `0x2B..0x3F`) are never sent by the client.
