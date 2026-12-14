---
opcode: 0x00C9
name: SetResidencePrivacy
direction: C2S
client_functions:
  size: FUN_14007d000
  write: FUN_14007d010
  sender: FUN_1406ad0b0, FUN_1404ba1a0, FUN_1404ba1d0
status: verified
date: 2026-11-18
---

# 0x00C9 SetResidencePrivacy (C2S)

Sets the privacy level of the player's personal residence (`Residence:SetResidencePrivacyLevel` `FUN_1406ad0b0`, `FUN_1404ba1a0`, `FUN_1404ba1d0`), sent via world selector `3` (`FUN_1403f4900`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `privacy_level` | `HousingLib.ResidencePrivacyLevel`: `0` `Public`, `1` `NeighborsOnly`, `2` `RoommatesOnly`, `3` `Private` |

No residence ID is carried on the wire; the client waits for S2C [0x010E](0x010E-HousingIdentifiers.md) to update `world + 0x7518`. Community privacy uses [0x0538](0x0538-SetCommunityPrivacy.md).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140070999`, `FUN_14007d000`, `FUN_14007d010`, `FUN_1406ad0b0`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
