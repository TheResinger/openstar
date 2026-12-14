---
opcode: 0x0538
name: SetCommunityPrivacy
direction: C2S
client_functions:
  size: FUN_14007e6c0
  write: FUN_140099030
  sub_write: FUN_140085170
  sender: FUN_1407376f0
status: verified
date: 2026-11-18
---

# 0x0538 SetCommunityPrivacy (C2S)

Sets the privacy level of the player's housing community (`HousingLib.SetCommunityPrivacyLevel`). Sent through `FUN_1403f4740` (world `0x038C` selector `11`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `community` | Community `(realm_id, guild_id)` from `DAT_140c635f0+0x1680` and the loaded type-`7` guild record (`+0x00..+0x0f`, `FUN_140085170`) |
| 1 | 1 | bool | `is_private` | `1` = `Private` (Lua `3`), `0` = `Public` (Lua `0`) (`+0x10`) |

`FUN_1407376f0` locates the player's loaded type-`7` community guild record, accepts only Lua `ResidencePrivacyLevel` values `Public` (`0`) and `Private` (`3`), sets `is_private = (level == 3)` (`0x14073778c–0x1407377c1`), and sends `0x0538`. `HousingLib.GetCommunityPrivacyLevel()` (`FUN_140737680`) reads bit `0x10` of `guild+0x14` and returns `Private` (`3`) or `Public` (`0`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400774b5`, `FUN_14007e6c0`, `FUN_140099030`, `FUN_1407376f0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
