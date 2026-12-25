---
opcode: 0x0788
name: RenameCommunity
direction: C2S
client_functions:
  write: FUN_1400868d0
  sub_write: FUN_140085170
  size: FUN_140086880
  sender: FUN_1404b87b0
  uses: FUN_140524710, FUN_140524340
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x0788 RenameCommunity (C2S)

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `community` | Community `(realm_id, guild_id)` (`+0x00..+0x0F`, `FUN_140085170`: 14-bit `realm_id` from `DAT_140c635f0+0x1680` + 64-bit `guild_id` from the loaded type-7 record; see [GuildIdentity](_STRUCTS.md#guildidentity)) `[code]` |
| 1 | str | wstring | `name` | Proposed community name (`+0x10`, `FUN_140336040`) `[code]` |
| 2 | 1 | bool | `use_alternate_cost` | Nonzero when paying the Service Token cost (`GameFormula.tbl` row `1159` / `0x487` in `FUN_140524340`) instead of Credits (`+0x18`) `[code][lua][table]` |

## Behaviour

The writer calls `0x140085170` for the identity at `0x1400868e0`,
then `0x140336040` for the string at `0x1400868f4` `[code]`. It emits
the flag predicate at `0x140086901–0x140086909` `[code]`. The sender
finds the loaded type-7 community record at
`0x1404b87d0–0x1404b87ec`, rejects missing community (`0x38`) or active rename cooldown (`community+0x304 != 0` -> `0x0e`), copies its ID at `0x1404b882e`, sends `0x0788` with `0x038C` selector `3` (`FUN_1403f4900` at `0x1404b885b`), and returns `0x40` (pending) `[code]`.
The confirmation callback at `0x140524710` passes the proposed
name and alternate-cost flag, then dispatches
`CommunityRenameResult` (literal at `0x140b11e58`) locally (`0x38`, `0x0e`, or `0x40`) `[code]`. The stock
`HousingRemodel:OnCommunityRenameConfirm` supplies
`{RenameCommunity, strProposed, bUseAlternateCost}` and sets
the flag when the Service Token button is clicked `[lua]`. After `0x0788` is sent on the wire (`0x40`), the server delivers the authoritative result via S2C [0x024D CommunityRenameResult](0x024D-CommunityRenameResult.md) (`FUN_1404bbfc0`) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400737e8`, `FUN_1400868d0`, `FUN_140085170`, `FUN_140086880`, `FUN_1404b87b0`, `FUN_140524710`, `FUN_140524340`, `HousingRemodel.lua`) matched the `14 + 64 + wstring + 1` bit layout field-for-field, normalized `{realm_id, guild_id}` to `GuildIdentity`, and added the S2C [0x024D](0x024D-CommunityRenameResult.md) wire reply reference. Promoted `status` from `derived` to `verified`.
