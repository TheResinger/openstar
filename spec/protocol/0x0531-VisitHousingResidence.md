---
opcode: 0x0531
name: VisitHousingResidence
direction: C2S
client_functions:
  size: FUN_14009df40
  write: FUN_14009dfe0
  sub_write: FUN_140085170, FUN_140336040
  sender: FUN_14070f470, FUN_140736180, FUN_140736630, FUN_140736700, FUN_1407367d0, FUN_140736890, FUN_140736990
status: derived
date: 2026-11-18
---

# 0x0531 VisitHousingResidence (C2S)

Requests travel to another player's residence or a housing community. Sent through `FUN_1403f4900` (world `0x038C` selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `unknown_0` | Always `0` across all seven client senders (`+0x00`; server meaning unproven) |
| 1 | struct | ItemCharacterIdentity | `character` | Target homeowner `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_140085170`; `{0, 0}` when unused) |
| 2 | str | wstring | `character_name` | Target homeowner character name (`+0x18`, `FUN_140336040`; empty when unused) |
| 3 | struct | GuildIdentity | `community` | Target community `(realm_id, guild_id)` (`+0x20..+0x2f`, `FUN_140085170`; `{0, 0}` when unused) |
| 4 | str | wstring | `community_name` | Target community name (`+0x30`, `FUN_140336040`; empty when unused) |

`FUN_14009dfe0` always serializes all five fields in order; each of the seven Lua senders populates exactly one of fields `1..4` after zeroing the rest:

| Lua caller | Populated field |
|---|---|
| `FriendshipLib.VisitResidence` (`FUN_14070f470`) | `character` from local friend `+0xb8/+0xc0` |
| `HousingLib.VisitNeighborResidence` (`FUN_140736180`) | `character` from local neighbor `+0xb8/+0xc0` |
| `HousingLib.RequestRandomVisit` (`FUN_140736630`) | `character` from the selected [0x0527](0x0527-HousingResidenceSearchRecords.md) row |
| `HousingLib.RequestRandomCommunityVisit` (`FUN_140736700`) | `community` from the selected [0x0526](0x0526-HousingCommunitySearchRecords.md) row |
| `HousingLib.RequestVisitPlayer` (`FUN_1407367d0`) | `character_name` (`+0x18`; empty raises local `HousingResult` `3`) |
| `HousingLib.RequestVisitCommunityByName` (`FUN_140736890`) | `community_name` (`+0x30`; empty raises local `HousingResult` `62`) |
| `HousingLib.RequestCommunityVisit` (`FUN_140736990`) | `community` from local realm + type-`7` community guild ID |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140077145`, `FUN_14009df40`, `FUN_14009dfe0`, all seven senders) matched the existing specification field-for-field. Promoted `status` from `partial` to `derived`; `unknown_0` (`+0x00`, always `0` on the client) remains unproven.
