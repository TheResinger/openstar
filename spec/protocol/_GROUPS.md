# Groups, ready check and loot rolls: client wire messages

Derived 2026-11-14 from WildStar64.exe (final build) through the read-only Ghidra
project, the client tables (GameFormula, TargetMarker) and the client UI Lua (GroupDisplay, GroupDisplayOptions, RaidFrameReady,
RaidFrameMasterLoot, NeedVsGreed, MasterLoot). Opcodes and directions come from the client's message registry, world
dispatcher and world senders ([_MACHINERY.md](_MACHINERY.md)). Names are ours.

Conventions: bits are LSB-first, no padding (`_MACHINERY.md`). `wstring` = the standard wide string (1 bit long flag, 7 or 15
bit length, UTF-16 units). C2S messages go out through `FUN_1403f4900` (0x038C selector 3) or `FUN_1403f4740` (selector 11);
the selector is given per message. `unknown_<hex>` = offset in the client's in-memory message struct.

Status words: **derived** = layout and use traced in the client; **candidate** = inferred, see the note.

---

## 0. Shared structures

### CharacterIdentity (`read FUN_1400852f0` / `write FUN_140085170`, 16 bytes)
The same 14 + 64 bit pair the spec already has as ItemCharacterIdentity / ChatCharacterIdentity. It is the **key of a group
member**: every member lookup is `FUN_14079ee60(group, &identity, &index)`, a binary search on (character_id, realm_id).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `realm_id` | compared with unit+0x1A0 of a player unit |
| 1 | 64 | u64 | `character_id` | compared with unit+0x1A8 |

### GroupMemberInfo (`read FUN_140082420`, in-memory 0xA8)
Carried by the invite (0x041F, array) and inside GroupMember. Lua names from `GroupLib.GetInvite()` (FUN_140606150), which
reads this struct directly.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | +0x00. Lua `strCharacterName`. The member record keeps at most 32 characters |
| 1 | 14 | bits | `faction_id` | +0x08. Lua `nFactionId` (GetInvite). Member+0x64. The client sets group flag 0x100 itself when members' values differ (FUN_14079ec20) |
| 2 | 14 | bits | `race_id` | +0x0C. Lua `eRaceId`. Member+0x68 |
| 3 | 14 | bits | `class_id` | +0x10. Lua `eClassId`. Member+0x6C |
| 4 | 2 | bits | `name_variant` | +0x14. `== 1` selects the alternate race/class name string in GetInvite (candidate: sex, 1 = female): `strClassName` is the text of `Class.tbl` `localizedTextIdNameFemale` (row +0x14) for 1, else `localizedTextId` (row +0x10), text 0x3cd01 without the row (FUN_140606150). Not copied into the member record by the add path |
| 5 | 7 | u8 | `level` | +0x18. Lua `nLevel`. Member+0x78 |
| 6 | 7 | u8 | `effective_level` | +0x19. Lua `nEffectiveLevel` (member+0x7C). **Not copied on add** (only 0x0466 sets it) |
| 7 | 3 | bits | `path` | +0x1C. Lua `ePathType`. Member+0x70 (constructor default 4) |
| 8 | 17 | bits | `matching_eligibility` | +0x20. Copied to member+0x98 (updated on self by [0x05B8](0x05B8-MatchingEligibilityUpdate.md) and on members by [0x0466](0x0466-GroupMemberStats.md)); checked against `MatchingMapPrerequisite.tbl` (`matchingEligibilityFlagEnum`, empty in Build 16042) by `FUN_1405c2fd0` (`DoesGroupMeetRequirements`, returning `Result = 45` `GroupMemberPrivilegeRestricted` on mismatch) |
| 9 | 16 | u16 | `unknown_24` | +0x24. Same slot as 0x0466 field 5 (a half float kept at member+0x9C). Not copied on add |
| 10 | 5 x (16 + 8) | struct[5] | `unknown_26` | +0x26, five {u16, u8} records (FUN_1400823c0). Same slot as 0x0466 field 6 (member+0x84). Not copied on add; meaning not traced |
| 11 | struct | CharacterIdentity | `mentor` | +0x40. Non-zero = this member is mentoring down to that member (member+0x110/+0x118; the join handler links the pair with FUN_140604c70, event `Group_MentorRelationship`) |
| 12 | 32 | u32 | `unknown_50` | +0x50. Not read by the add path; not traced |
| 13 | 12 x 16 | u16[12] | `stats` | +0x54..+0x6A. Same order as 0x0466 fields 7..18 (health .. healing absorb max, half floats). **Not applied on add**: FUN_140607120 does not read them |
| 14 | 14 | bits | `location.realm_id` | +0x78 (struct FUN_1400a8bf0 at +0x70, first field at +8). Member+0xD0. Candidate name (14 bits = realm width) |
| 15 | 15 | bits | `location.world_id` | +0x7C. Member+0xD4. The client looks a row up by it (FUN_14024acc0) in `CanGotoGroupInstance`; 15 bits = the world id width of 0x0469 |
| 16 | 32 | u32 | `location.unknown_80` | +0x80. Member+0xD8. Compared by `InInstanceWithMember`; not traced further |
| 17 | 32 | u32 | `location.unknown_88` | +0x88. Member+0xE0. Compared by `InInstanceWithMember`; candidate: instance id |
| 18 | 1 | bool | `in_group_instance` | +0x90. Member+0xE8. `GroupLib.IsMemberInGroupInstance(idx)`; `CanGotoGroupInstance` needs it 0 for the local player |
| 19 | 32 | u32 | `unknown_94` | +0x94. Same slot as 0x0466 `phases_i_see` (member+0xEC). Not copied on add |
| 20 | 32 | u32 | `unknown_98` | +0x98. Same slot as 0x0466 `phases_see_me` (member+0xF0). Not copied on add |
| 21 | 32 | u32 | `prime_count` | +0x9C |
| 22 | prime_count x (15 + 16) | struct[] | `prime_levels` | +0xA0. {15 bits world id, u16 level} (FUN_1400ad150). Member+0x100 list; `GroupLib.GetPrimeLevelAchieved(idWorld)` = min over members of each member's max level for that id (FUN_14079ef50) |

### GroupMember (`read FUN_1400828a0`, in-memory 0xC8)
One member as sent in the join (0x0427), add (0x0405) and join request (0x0424).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CharacterIdentity | `identity` | +0x00. Member+0x10/+0x18 |
| 1 | 32 | u32 | `flags` | +0x10. Member flags (enum below). Member+0x08 |
| 2 | struct | GroupMemberInfo | `info` | +0x18 |
| 3 | 32 | u32 | `order` | +0xC0. Member+0x0C. Lua `nOrder` |

### GroupInfo (`read FUN_140082950`)
The whole group; body of 0x0427 after the receiver's identity.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | group+0x48. **Every later group message is matched against this id** |
| 1 | 32 | u32 | `flags` | group+0x08. Group flags (enum below) |
| 2 | 32 | u32 | `member_count` | number of `members` |
| 3 | 32 | u32 | `max_size` | group+0x50 (`GroupLib.GetGroupMaxSize()`). The member array is allocated with this size (FUN_14079eb90); a member past it is dropped (FUN_14079ec20 returns an error) |
| 4 | 3 | bits | `loot_rule` | group+0x28. `GroupLib.LootRule`; Lua `eNormalRule` (below the threshold) |
| 5 | 3 | bits | `threshold_rule` | group+0x2C. `GroupLib.LootRule`; Lua `eThresholdRule` (at and above the threshold) |
| 6 | 4 | bits | `threshold_quality` | group+0x30. `GroupLib.LootThreshold`; Lua `eThresholdQuality` |
| 7 | 2 | bits | `harvest_rule` | group+0x34. `GroupLib.HarvestLootRule`; Lua `eHarvestRule` |
| 8 | member_count x struct | GroupMember[] | `members` | |
| 9 | struct | CharacterIdentity | `leader` | group+0x10/+0x18. `AmILeader` = own member's identity equals it; `bIsLeader` per member is set from it at add time |
| 10 | 14 | bits | `unknown_40` | group+0x20. Not traced (candidate: realm id) |
| 11 | 32 | u32 | `mark_count` | |
| 12 | mark_count x (32 + 32) | struct[] | `marks` | {u32 marker_id (`TargetMarker.tbl`, ids 1..8), u32 unit_id}. Applied by FUN_140607310 like 0x0431 |

Client defaults for a new group object (FUN_140602320): loot_rule 1, threshold_rule 2, threshold_quality 3, harvest 0, difficulty 0.

---

## 1. C2S group requests

### 0x0416 GroupInvite (C2S)
- write FUN_14007e4b0, selector 3. Senders: `GroupLib.Invite(strName[, strRealm])` FUN_140742950, `Unit:InviteToGroup()` FUN_140660130 (the unit's name, empty realm), slash command FUN_14063bbe0.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | character name; nothing is sent when empty |
| 1 | str | wstring | `realm` | second Lua argument, else an empty string (DAT_1409f3bb4) |

- There is no invite-by-identity message: inviting a unit sends its name.
- Status: derived. The same writer serves 0x0422.

### 0x041A GroupInviteResponse (C2S)
- write FUN_1400847b0, selector 3. Senders: `GroupLib.AcceptInvite([tRoles])` FUN_140742c60 -> FUN_1406019a0; `GroupLib.DeclineInvite()` FUN_140742df0 -> FUN_140601a50.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | the pending invite's group id (manager+0x00, from 0x041F). Nothing is sent when 0 |
| 1 | 1 | bool | `accept` | 1 accept, 0 decline |
| 2 | 32 | u32 | `role_mask` | Always present on the wire (writer at 0x140084912); the accept sender ORs `1 << role` for each number < 3 in the Lua table argument. The decline sender uses 0. See [_CONTENT-FINDER.md](_CONTENT-FINDER.md) for the role bits. |

- After sending the client fires `Group_AcceptInvite` (plus `HideInstanceGameModeDialog`) or `Group_DeclineInvite` and forgets the invite.
- Status: derived.

- **The stored invite** (manager+0x00..+0x18, FUN_140606d90 stores it, FUN_1406070a0 forgets it): +0x00 u64 group id (0 = no invite), +0x08 u32 leader row, +0x0C u32 inviter row, +0x10 count, +0x18 the GroupMemberInfo rows (0xA8 each). `GroupLib.GetInvite()` (0x140742770 -> FUN_140606150) returns nil for group id 0, else an array of one table per row in the member order rule with the leader row in place of the player's: position 0 is row +0x08, positions 1..n are the other rows in order (n <= leader: row n-1; else row n). `bIsLeader` = row == +0x08.
- `AcceptInvite` / `DeclineInvite` return nothing to Lua (the wrappers return 0); FUN_1406019a0 / FUN_140601a50 return false and send nothing when the stored group id is 0. `AcceptInvite`'s wrapper only builds a role mask when argument 1 is a table (type 5), iterating its values.
- `PrepareInfractionReportInvite()` (0x140744b40) pushes nil without an invite (manager+0x00 == 0); else it builds an infraction report object (0x68 bytes, vtable `PTR_FUN_140b74c90`, `FUN_14073e320`) holding a copy of the inviter row's name (row manager+0x0C, nothing when that index is past the count at manager+0x10), the invite's group id at +0x50, the kind 3 at +0x4C and the current FILETIME, and pushes it with `FUN_14073eb30`. Status: derived from the native; the report object's other fields are not traced.

### 0x0422 GroupJoinRequest (C2S)
- write FUN_14007e4b0, selector 3. Senders: `GroupLib.Join(strName[, strRealm])` FUN_1407427b0; slash command FUN_14063bdc0 (no argument = the current target if it is a player).
- Fields: `name` wstring, `realm` wstring (as 0x0416). Asks to join the group that character is in. Status: derived.

### 0x0453 GroupRequestResponse (C2S)
- write FUN_140084a10, selector 3. Senders: `GroupLib.AcceptRequest()` FUN_140742e10, `GroupLib.DenyRequest()` FUN_140742ea0. The message is the client's pending-request record (manager+0x20..+0x38, world+0x6c30..+0x6c48) sent as it is: the native writes `accept` (manager+0x28) as 1 / 0, sends when the record's group id is not 0, then zeroes the record, and returns (a boolean) whether it sent.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | from 0x0424 / 0x044F |
| 1 | 1 | bool | `accept` | |
| 2 | str | wstring | `name` | the requester (0x0424) or the referred player (0x044F) |
| 3 | 1 | bool | `is_join_request` | 1 when the record came from 0x0424, 0 from 0x044F |

- Status: derived.

### 0x042B GroupLeave (C2S)
- write FUN_140082c10, selector 11. Senders: `GroupLib.LeaveGroup()` FUN_140743070 (disband 0), `GroupLib.DisbandGroup()` FUN_140742af0 (disband 1), slash commands FUN_14063d250 / FUN_14063bb90.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | |
| 1 | 1 | bool | `disband` | 0 leave, 1 disband. The UI offers disband only to the leader of a non-instance group |

- Status: derived.

### 0x0428 GroupKick (C2S)
- write FUN_140083320, selector 11. Sender: `GroupLib.Kick(nMemberIdx)` FUN_140742b40 -> FUN_140601ad0 (never for the local player).
- Fields: `group_id` u64, `target` CharacterIdentity. Status: derived.

### 0x0446 GroupPromote (C2S)
- write FUN_140083320, selector 11. Sender: `GroupLib.Promote(nMemberIdx)` FUN_140742bd0 -> FUN_140601b80.
- Fields: `group_id` u64, `target` CharacterIdentity (the new leader). Status: derived.

### 0x042E GroupSetLootRules (C2S)
- write FUN_140083580, selector 11. Sender: `GroupLib.SetLootRules(eNormalRule, eThresholdRule, eThresholdQuality, eHarvestRule)` FUN_140743ff0.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | |
| 1 | 3 | bits | `loot_rule` | `GroupLib.LootRule` |
| 2 | 3 | bits | `threshold_rule` | `GroupLib.LootRule` |
| 3 | 4 | bits | `threshold_quality` | `GroupLib.LootThreshold` |
| 4 | 2 | bits | `harvest_rule` | `GroupLib.HarvestLootRule` |

- The UI always sends all four, changing one. Status: derived.

### 0x0406 GroupSetFlags (C2S)
- write FUN_140082d90, selector 11. Senders: `GroupLib.ConvertToRaid()` FUN_140743d70 (flags | 0x2), `SetJoinRequestMethod(e)` FUN_140601c10, `SetReferralMethod(e)` FUN_140601c90, slash FUN_14063ce40.
- Fields: `group_id` u64, `flags` u32 (the whole new group flag word). Method encoding in the enum section. Status: derived.

### 0x0408 GroupSetMemberFlags (C2S)
- write FUN_140082f10, selector 11. Senders: FUN_140601d20 (from `GroupLib` `SetKickPermission` FUN_1407430c0, `SetInvitePermission` FUN_1407431c0, `SetRoleDPS` FUN_140743420, `SetRoleHealer` FUN_140743520, `SetRoleTank` FUN_140743620, `SetRaidAssistant` FUN_140743720, `SetMainTank` FUN_140743820, `SetMainAssist` FUN_140743920, `SetRoleLocked` FUN_140743a20, `SetCanMark` FUN_140743b20: `(nMemberIdx, bSet)`; and `/pset*` slash commands `FUN_14063c060..FUN_14063cb20`, `LocalizedText` `0x31346`, `0x31347`, `0x560bb..0x560bd`, `0x560c0`, `0x560c2`, `0x560c5`, `0x560c6`, `0x561b9`), `GroupLib.SetReady(bReady)` FUN_1407432c0, `/psetready` FUN_14063c240 (`0x560b6`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | |
| 1 | struct | CharacterIdentity | `target` | the member whose flags change (self for SetReady) |
| 2 | 32 | u32 | `flags` | the member's whole new flag word |
| 3 | 32 | u32 | `changed` | `old ^ new` |

- **This is the ready-check answer**: SetReady sets or clears 0x800 (bReady) and always sets 0x4000 (bHasSetReady). `SetReady` (FUN_1407432c0) builds the message itself, not through FUN_140601d20: with a primary group with members it takes the player's own row (`group + 0x68`), `flags = (old | 0x800 or old & ~0x800) | 0x4000`, `changed = old ^ flags`, and sends even when nothing changes, returning true; false without a group.
- The other wrappers pass these masks to FUN_140601d20 (read from each wrapper): `SetKickPermission` 0x4, `SetInvitePermission` 0x2, `SetRaidAssistant` 0x400, `SetMainTank` 0x100, `SetMainAssist` 0x200, `SetRoleLocked` 0x1000, `SetCanMark` 0x2000; each returns FUN_140601d20's result as a boolean. Argument 2 counts as false only when nil or `false`.
- Status: derived.

### 0x044A GroupReadyCheckStart (C2S)
- write FUN_14007e540, selector 11. Sender: `GroupLib.ReadyCheck(strMessage)` FUN_140743c20 -> FUN_140602020.
- Fields: `group_id` u64, `message` wstring.
- Not sent when the text fails the client's text check (FUN_1403e1170 class 0xB) or while the client's ready-check timer runs (manager+0x70), or without a primary group. The text is argument 1 converted with `lua_tolstring` (FUN_140056bb0), "" when missing. `GroupLib.ReadyCheck` returns whether it sent. Status: derived.

### 0x0432 GroupSetTargetMarker (C2S)
- write FUN_14007ec70, selector 3. Senders: FUN_1406020b0 (`SetTargetMarker`, `ClearAllTargetMarkers`), `Unit:ClearTargetMarker()` FUN_140661770.
- Fields: `marker_id` u32 (TargetMarker.tbl), `unit_id` u32 (0 = clear that marker). Only sent when the local member has bCanMark (0x2000). Status: derived.

### Other C2S in the range (short)

| opcode | name | sel | fields | sender | status |
|---|---|---|---|---|---|
| 0x0412 | GroupSetInstanceDifficulty | 11 | u64 group_id, 2 bits difficulty (`GroupLib.Difficulty`) | `SetInstanceDifficulty` FUN_140743f30 (argument a number, or a string `FUN_14005ac80` converts, else 0; nothing without a primary) | derived |
| 0x0411 | GroupGotoInstance | 11 | u64 group_id | `GotoGroupInstance` FUN_140744610 (only when `CanGotoGroupInstance`, FUN_140601fb0: a primary group with members whose player's own row has `in_group_instance` 0 and a world id whose `World.tbl` row exists with `type` (+0x14) above 8 or not 2, 5, 7, 8: mask 0x1a4) | derived |
| [0x045C](0x045C-GroupSetMemberOrder.md) | GroupSetMemberOrder | 11 | u64 group_id, CharacterIdentity target, u32 order | `SetOrder(idx, n)` FUN_140744550 -> FUN_140601f00 (member by the member order rule; returns whether sent) | derived |
| [0x0463](0x0463-GroupSwapMemberOrder.md) | GroupSwapMemberOrder | 11 | u64 group_id, CharacterIdentity a, CharacterIdentity b | `SwapOrder(idx, idx)` FUN_1407444e0 -> FUN_140601df0 (both members found and distinct; returns whether sent) | derived |
| 0x043E | GroupMentorStart | 3 | u64 group_id, CharacterIdentity mentee | `AcceptMentoring(unit)` FUN_1406050e0 | derived |
| 0x043B | GroupMentorCancel | 3 | u64 group_id | `CancelMentoring()` FUN_140605210 | derived |
| [0x0439](0x0439-GroupMentorAreaDialogClosed.md) | GroupMentorAreaDialogClosed | 3 | u64 group_id, CharacterIdentity self (manager+0x50 / +0x58, the self identity of 0x0427) | `CloseMentoringAOIDialog()` FUN_1406052d0: a primary group with members and `world + 0x7258` absent or with `+0x14` 0 | derived |
| 0x0459 | ZoneMapPing | 3 | CharacterIdentity self, f32 x, f32 y, f32 z | zone map click FUN_1406bfa00 | derived |

---

## 2. S2C group messages

All handlers are methods of the group manager at world+0x6C10 (`manager`), reached from the world dispatcher. Unless noted a
message whose `group_id` matches neither the primary (manager+0x40) nor the secondary (manager+0x48) group is ignored.
Many messages carry a u32 right after `group_id` that **no handler reads** (`unknown_8`); not traced.

### 0x041F GroupInvited (S2C)
- read FUN_140084390 (nested FUN_140082b00, FUN_140082420); handler FUN_1406021e0 (case 0x1403f04f2); stores with FUN_140606d90.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | kept at manager+0x00; echoed in 0x041A |
| 1 | 32 | u32 | `leader_index` | index into `members`; that row gets Lua `bIsLeader` |
| 2 | 32 | u32 | `inviter_index` | index into `members`; that row's name is the event argument |
| 3 | 32 | u32 | `member_count` | |
| 4 | member_count x struct | GroupMemberInfo[] | `members` | the inviting group as shown in the dialog |

- Event `Group_Invited(strInviterName)` (format `S`). GroupDisplay prints the chat line, lists `GroupLib.GetInvite()` (`strCharacterName, nFactionId, eRaceId, eClassId, ePathType, nLevel, bIsLeader, strClassName`), fills up to 4 rows and starts a 30 s countdown that is display only.
- A new invite replaces the stored one. Status: derived.

### 0x041D GroupInviteResult (S2C)
- read FUN_1400845c0; handler FUN_140602180 (case 0x1403f04dc). No group id check.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | not read by the handler |
| 1 | str | wstring | `name` | the other character |
| 2 | 5 | bits | `result` | `GroupLib.Result` |

- Event `Group_Invite_Result(strName, eResult)` (`Si`). Result 10 (ExpiredInvitee) also clears the stored invite, and GroupDisplay closes the invite dialog on it. Goes to the inviter (Sent, Declined, ...) and to the invitee (expiry). Status: derived.

### 0x0424 GroupJoinRequested (S2C)
- read FUN_1400843f0 (FUN_1400828a0); handled inline in the dispatcher (case 0x1403f051e).
- Fields: `group_id` u64, `requester` GroupMember.
- Stores the pending request {group_id, name, is_join_request = 1} and fires `Group_JoinRequest(strName)` (`S`). GroupDisplay shows the accept / deny window; the answer is 0x0453. Status: derived.

### 0x044F GroupReferral (S2C)
- read FUN_140084450; handler FUN_1406022c0 (case 0x1403f0554).
- Fields: `group_id` u64, `referrer` CharacterIdentity, `name` wstring.
- Stores the pending request {group_id, name, is_join_request = 0}; event `Group_Referral(nMemberIndex, strTarget)` (`iS`), the index 0-based from `FUN_140605420` (-1 when the referrer is not in the primary group), with no group id check. Answered with 0x0453. Candidate reading from the event and string names: a member without invite rights suggested `name` to the leader. Status: derived.

### 0x0456 GroupRequestResult (S2C)
- read FUN_140084640; handler FUN_140602240 (case 0x1403f0508).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | not read |
| 1 | str | wstring | `name` | |
| 2 | 5 | bits | `result` | `GroupLib.Result` |
| 3 | 1 | bool | `is_join` | Lua `bIsJoin`: picks the join-request or the referral text table |

- Event `Group_Request_Result(strName, eResult, bIsJoin)` (`Sib`). Result 10 clears the pending request. Status: derived.

### 0x0427 GroupJoined (S2C)
- read FUN_1400844f0 (FUN_140082950, FUN_1400828a0, FUN_140082420, FUN_140080710); handler FUN_140602320 (case 0x1403f056a).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CharacterIdentity | `self` | the receiving character; kept at manager+0x50 and used to find the player's own member row |
| 1 | struct | GroupInfo | `group` | full state |

- Clears the stored invite, builds the group object, adds every member (FUN_140607120), links mentor pairs, applies `marks`, fires `Group_Join()` (no arguments).
- **Primary / secondary:** when `flags & 1` is clear, or the client has no group, the new group becomes the primary one and the old primary is kept as secondary. When `flags & 1` is set and a primary exists, the new group becomes the secondary one (a previous secondary is dropped). 0x042D for the primary promotes the secondary. So a group the client already has must not be sent again without 0x042D first.
- The add path keeps: identity, flags, order, name, faction, race, class, path, level, `unknown_20`, mentor, location, prime levels. **Health and the other stats are not taken from this message**; they come from the member's unit when it is in the client's world, else from 0x0466.
- Status: derived.

### 0x0405 GroupMemberAdded (S2C)
- read FUN_140083710; handler FUN_1406026e0 (case 0x1403f05c2).
- Fields: `group_id` u64, `unknown_8` u32, `member` GroupMember.
- Adds the member (ignored when the identity is already present or the group is at `max_size`), then `Group_Add(strName)` (`S`). Status: derived.

### 0x0450 GroupMemberRemoved (S2C)
- read FUN_140083790; handler FUN_1406027e0 (case 0x1403f0580).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | |
| 1 | 32 | u32 | `unknown_8` | not read |
| 2 | struct | CharacterIdentity | `member` | |
| 3 | 4 | bits | `reason` | `GroupLib.RemoveReason` |

- Removes the row and fires `Group_Remove(strName, eReason)` (`Si`). For someone else leaving; the leaver itself gets 0x042D. Status: derived.

### 0x042D GroupLeft (S2C)
- read FUN_140084570; handler FUN_140602ae0 (case 0x1403f05ac).
- Fields: `group_id` u64, `reason` 4 bits (`GroupLib.RemoveReason`).
- Destroys the group, promotes the secondary group, stops the ready-check timer, fires `Group_Left(eReason)` (`i`).
- GroupDisplay indexes a text table with the reason: only Kicked 1, Left 3, Disband 4, RemovedByServer 5, VoteKicked 6, RemovedByServerForPvPFlag 9 are present. **Reason 2 (Disconnected) raises a Lua error here.**
- Status: derived. This one message covers left, kicked and disbanded for the receiver.

### 0x0447 GroupLeaderChanged (S2C)
- read FUN_140083ac0; handler FUN_1406031d0 (case 0x1403f0630).
- Fields: `group_id` u64, `unknown_8` u32, `leader` CharacterIdentity.
- Sets the group's leader and the rows' leader marks; `Group_MemberPromoted(strName, bSelf)` (`Sb`). Status: derived.

### 0x042F GroupLootRulesChanged (S2C)
- read FUN_140083bb0; handler FUN_140603560 (case 0x1403f070d).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | |
| 1 | 32 | u32 | `unknown_8` | not read |
| 2 | 3 | bits | `loot_rule` | |
| 3 | 3 | bits | `threshold_rule` | |
| 4 | 4 | bits | `threshold_quality` | |
| 5 | 2 | bits | `harvest_rule` | |

- Sets group+0x28 / +0x2C / +0x30 / +0x34 on the primary or secondary group whose id matches; event `Group_LootRulesChanged()` for the primary only. GroupDisplay diffs `GroupLib.GetLootRules()` against its copy and prints the change. Status: derived.
- `GroupLib.GetLootRules()` (`0x140744210`) returns {eNormalRule, eThresholdRule, eThresholdQuality, eHarvestRule} from the primary's +0x28..+0x34; without a primary group it returns {1, 2, 3, 0}. Status: derived.

### 0x0410 GroupFlagsChanged (S2C)
- read FUN_140083850; handler FUN_140602ca0 (case 0x1403f05ee).
- Fields: `group_id` u64, `unknown_8` u32, `flags` u32. Event `Group_FlagsChanged()`. Status: derived.

### 0x0437 GroupMemberFlagsChanged (S2C)
- read FUN_1400838c0; handler FUN_140602d20 (case 0x1403f0604).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | |
| 1 | 32 | u32 | `unknown_8` | not read |
| 2 | struct | CharacterIdentity | `member` | |
| 3 | 32 | u32 | `flags` | the member's whole new flag word |
| 4 | 1 | bool | `from_promotion` | Lua `bIsFromPromotion`: GroupDisplay then skips the kick / invite permission lines |

- When the word changed: `Group_MemberFlagsChanged(nMemberIdx, bIsFromPromotion, tChangedFlags)` (`ibT`), `tChangedFlags` = one boolean per changed bit, named as in the member flag enum.
- **Carries online / offline (bDisconnected) and every ready-check answer (bReady, bHasSetReady).** Status: derived.

### 0x0466 GroupMemberStats (S2C)
- read FUN_140083d30; handler FUN_140603380 (case 0x1403f067b) -> FUN_140607490.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | |
| 1 | struct | CharacterIdentity | `member` | |
| 2 | 7 | u8 | `level` | Lua `nLevel` |
| 3 | 7 | u8 | `effective_level` | Lua `nEffectiveLevel` |
| 4 | 17 | bits | `unknown_1c` | member+0x98; not traced |
| 5 | 16 | half | `unknown_20` | member+0x9C as float; not traced |
| 6 | 5 x (16 + 8) | struct[5] | `unknown_22` | member+0x84, raw copy; not traced |
| 7 | 16 | half | `health` | `nHealth` |
| 8 | 16 | half | `health_max` | `nHealthMax` |
| 9 | 16 | half | `shield` | `nShield` |
| 10 | 16 | half | `shield_max` | `nShieldMax` |
| 11 | 16 | half | `interrupt_armor` | `nInterruptArmor` |
| 12 | 16 | half | `interrupt_armor_max` | `nInterruptArmorMax` |
| 13 | 16 | half | `absorption` | `nAbsorption` |
| 14 | 16 | half | `absorption_max` | `nAbsorptionMax` |
| 15 | 16 | half | `mana` | `nMana` |
| 16 | 16 | half | `mana_max` | `nManaMax` |
| 17 | 16 | half | `healing_absorb` | `nHealingAbsorb` |
| 18 | 16 | half | `healing_absorb_max` | `nHealingAbsorbMax` |
| 19 | 32 | u32 | `phases_i_see` | member's **occupied** phase mask (`member+0xEC`); `GetMemberVisibility(idx).bCanISee` = `(member_occupied & *(world+0x6750)) != 0` (see [0x0171](0x0171-PlayerPhaseMasks.md), [../rules/phasing.md](../rules/phasing.md) `§5`) |
| 20 | 32 | u32 | `phases_see_me` | member's **visible** phase mask (`member+0xF0`); `bCanSeeMe` = `(member_visible & *(world+0x674C)) != 0` |
| 21 | 3 | bits | `path` | `ePathType` |

- `half` = IEEE 754 binary16; the client widens it with FUN_1401c9770 and truncates to an integer (mana stays float).
- Fires the throttled `Group_Updated()` (timer object Apollo+0x11B8). `GroupLib.GetGroupMember(idx)` returns these values **only when the member's unit is not in the client's world**; a visible unit's own values win. The offline / dead look in GroupDisplay and RaidFrameBase comes from `bIsOnline`, `nHealth == 0`, `nHealthMax == 0`: there is no separate dead flag.
- Status: derived (fields 4..6 not traced).

### 0x0467 GroupMemberLocation (S2C)
- read FUN_1400841d0 (FUN_1400a8bf0); handler FUN_140603450 (case 0x1403f0691).
- Fields: `group_id` u64, `member` CharacterIdentity, then the location block of GroupMemberInfo fields 14..17 (14, 15, 32, 32 bits), `in_group_instance` 1 bit.
- Sets member+0xD0/+0xD4/+0xD8/+0xE0/+0xE8; throttled `Group_Updated()`. Used by `InInstanceWithMember`, `IsMemberInGroupInstance`, `CanGotoGroupInstance`. Status: derived (two u32 not named).
- `IsMemberInGroupInstance(idx)` (0x140744680): the member (by the member order rule) has +0xE8 != 0; false when not found. `InInstanceWithMember(a, b)` (0x140744720): with both members found, the **number** 1 when their +0xD0, +0xD4, +0xD8 and +0xE0 are all equal, else 0; the boolean false when either is missing.

### 0x0469 GroupMemberPositions (S2C)
- read FUN_140084030; handler FUN_140426bc0 (case 0x1403f0723). Primary group only.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | |
| 1 | 15 | bits | `world_id` | Lua `idWorld` for every row |
| 2 | 32 | u32 | `count` | |
| 3 | count x struct | CharacterIdentity[] | `members` | |
| 4 | count x 96 | f32[3][] | `positions` | Lua `tWorldLoc` |
| 5 | count x 32 | u32[] | `zone_ids` | raw bytes. Used for `tZoneMap` when the member's unit is not known locally (else unit+0x17E8) |
| 6 | count x 32 | u32[] | `flags` | raw bytes. bit 0 `bInCombatPvp`, bit 1 `bInCombatPve`; `bInCombat` = either |

- Event `Group_UpdatePosition(arMembers)` (`T`): rows {nIndex, idWorld, bInCombatPvp, bInCombatPve, bInCombat, tZoneMap, tWorldLoc}. MiniMap and ZoneMap draw the members. Status: derived.

### 0x044C GroupReadyCheckStarted (S2C)
- read FUN_140084450; handler FUN_140603970 (case 0x1403f0815). Primary group only.
- Fields: `group_id` u64, `initiator` CharacterIdentity, `message` wstring.
- Starts the client's ready-check timer (manager+0x60): `GameFormula` row 1128 `dataint0` = **15000 ms** (60000 when the row is missing). Fires `Group_ReadyCheck(nMemberIdx, strMessage)` (`iS`). When the timer ends: `Group_ReadyCheckCooldownExpired()`. While it runs `GroupLib.IsReadyCheckOnCooldown()` (`0x140743d30`: a primary group and manager+0x70 nonzero) is true and 0x044A is not sent. `nMemberIdx` is the initiator's index in the primary's member list plus one (`FUN_140605420`, -1 when absent, so 0).
- **There is no ready-check result message.** RaidFrameReady shows the popup for 14 s, polls `GetGroupMember(i).bHasSetReady / bReady` every second, and closes when all members have answered, on the cooldown event, or after 16 s, then prints the list of members not ready. The answers arrive as 0x0437.
- Status: derived. Who clears bReady / bHasSetReady before a new check: not in the client (candidate: the server, with 0x0437 per member).

### 0x0443 GroupActionResult (S2C)
- read FUN_1400850c0; dispatcher case 0x1403f0646 -> FUN_140604e20. Primary group only.
- Fields: `group_id` u64, `member` CharacterIdentity, `result` 6 bits (`GroupLib.ActionResult`).
- `Group_Operation_Result(strMemberName, eResult)` (`Si`). **Nothing fires unless `member` is a current member** (the name comes from the member row). Status: derived.
- The same FUN_140604e20 raises client-side results for the player (manager+0x50): 23 MentoringNotAllowed from `AcceptMentoring` / `CancelMentoring` (FUN_1406050e0 / FUN_140605210) when `world + 0x7258` is set with a non-zero `+0x14`, and 29 MentoringNoAction from `CloseMentoringDialog()` (0x140742fc0, with a primary group with members and that state absent or 0). `world + 0x7258` is the current world's `World.tbl` row (FUN_1403e70d0) and `+0x14` its `type`, so the refusal applies in any world whose type is not 0.

### Other S2C in the range (short)

| opcode | name | read / handler | fields | effect | status |
|---|---|---|---|---|---|
| 0x0438 | GroupMemberOrder | FUN_140083990 / FUN_140602ed0 | u64 group_id, u32 unknown_8, u32 count, CharacterIdentity[count], u32[count] order (raw) | member+0x0C; `Group_MemberOrderChanged(t)` | derived |
| 0x0462 | GroupMaxSizeChanged | FUN_140083850 / FUN_140602c30 | u64 group_id, u32 unknown_8, u32 max_size | reallocates the member array; `Group_Updated` | derived |
| 0x0414 | GroupInstanceDifficultyChanged | FUN_140083b40 / inline 0x1403f06a7 | u64 group_id, u32 unknown_8, 2 bits difficulty | group+0x24 (`GetInstanceDifficulty`); `Group_Updated` | derived |
| 0x0468 | GroupMemberPrimeLevels | FUN_140084280 / FUN_140604b70 | u64 group_id, CharacterIdentity member, u32 count, {15 bits world id, u16 level}[count] | replaces member+0x100 list; `Group_Updated`. `GroupLib.GetPrimeLevelAchieved(idWorld)` (0x140744d00): 0 without a primary, else FUN_14079ef50: per member the highest level its list has for the world, starting at 1; the lowest over the members. With no members (the minimum stays 0xffffffff) it falls back to the world's highest prime level (`DAT_140c7e6a4[veteranTierScalingType (row+0x50)] - primeLevelOffset (row+0x48)`, capped at `primeLevelMax` (row+0x4c)) and returns it when below 1, else 1 (reading not re-checked) | derived |
| 0x0431 | GroupTargetMarkerList | FUN_140084740 / FUN_140607310 | u64 group_id, u32 count, {u32 marker_id, u32 unit_id}[count] | `Group_SetMark(eMarker, unit)` each | derived |
| 0x045B | GroupTargetMarkerSet | FUN_1400846d0 / FUN_1406014b0 | u64 group_id, u32 marker_id, u32 unit_id | `Group_SetMark(eMarker, unit)` (`iU`) | derived |
| 0x0441 | GroupMentorChanged | FUN_140083c60 / FUN_140603a60 | u64 group_id, u32 unknown_8, CharacterIdentity member, CharacterIdentity mentee, 1 bit stop | links or unlinks the pair, system chat line, `Group_Mentor...` events | derived |
| 0x043A | GroupMentorLeftArea | FUN_14007c340 / FUN_1403cc420 | u32 time_ms, 1 bit flag | `Group_MentorLeftAOI(nSeconds, b)` (`ib`) | derived |
| 0x0436 | GroupMemberMatchPenalties | FUN_140099530 / FUN_1406029b0 | u64 group_id, u32 unknown_8, CharacterIdentity member, 64 raw bytes (16 x u32) | member+0x134..; `MatchingPenaltyUpdated` | derived |
| [0x042A](0x042A-GroupLeaderPhaseChanged.md) | GroupLeaderPhaseChanged | FUN_14007ea30 / inline 0x1403ef213 | u32 phase_a, u32 phase_b, 1 bit is_in_other_phase | event `GroupLeaderPhaseChanged(flag, a, b)` (`bii`); 0 stock UI listeners | derived |
| 0x045A | ZoneMapPing | FUN_140085060 / inline 0x1403f07a3 | CharacterIdentity who, f32 x, y, z | `ZoneMapPing(unitId, vec)`; dropped when the identity is not a known unit | derived |

---

## 4. Enums (values from the client's own Lua registration, FUN_140744d60)

**GroupLib.Result** (5 bits; 0x041D, 0x0456): 0 Sent, 1 Declined, 2 Accepted, 3 NoPermissions, 5 PlayerNotFound, 6 Grouped,
7 Pending, 8 ExpiredInviter, 9 IsInvited, 10 ExpiredInvitee, 11 InvitedYou, 12 RealmNotFound, 13 Full, 14 RoleFull,
15 NoInvitingSelf, 16 ServerControlled, 17 GroupNotFound, 18 NotAcceptingRequests, 19 Busy, 20 SentToLeader, 21 LeaderOffline,
22 WrongFaction, 23 PrivilegeRestricted, 24 PvPFlagRestriction. (4 has no name.)

**GroupLib.ActionResult** (6 bits; 0x0443): 1 LeaveSuccess, 2 LeaveFailed, 3 DisbandSuccess, 4 DisbandFailed, 5 KickSuccess,
6 KickFailed, 7 PromoteSuccess, 8 PromoteFailed, 9 FlagsSuccess, 10 FlagsFailed, 11 MemberFlagsSuccess, 12 MemberFlagsFailed,
13 NotInGroup, 14 ChangeSettingsSuccess, 15 ChangeSettingsFailed, 16 MentoringInvalidMentor, 17 MentoringInvalidMentee,
18 InvalidGroup, 19 MentoringSelf, 20 ReadyCheckFailed, 21 MarkingNotPermitted, 22 InvalidMarkIndex, 23 MentoringNotAllowed,
24 InvalidMarkTarget, 25 MentoringInCombat, 26 MentoringLowestLevel, 27 AlreadyInGroupInstance, 29 MentoringNoAction,
30 OrderInvalidMember, 31 OrderFailedLeader, 33 OrderFailedInUse. (The client itself raises 23 and 29 locally.)

**GroupLib.RemoveReason** (4 bits; 0x0450, 0x042D): 1 Kicked, 2 Disconnected, 3 Left, 4 Disband, 5 RemovedByServer, 6 VoteKicked,
9 RemovedByServerForPvPFlag.

**GroupLib.LootRule** (3 bits): 0 FreeForAll, 1 RoundRobin, 2 NeedBeforeGreed, 3 Master.
**GroupLib.LootThreshold** (4 bits): 1 Inferior, 2 Average, 3 Good, 4 Excellent, 5 Superb, 6 Legendary, 7 Artifact.
**GroupLib.HarvestLootRule** (2 bits): 0 RoundRobin, 1 FirstTagger.
**GroupLib.Difficulty** (2 bits): 0 Normal, 1 Veteran (2 Count).
**GroupLib.InvitationMethod**: 0 Open, 1 Neutral, 2 Closed (not on the wire as a number: see group flags).

**Roll choice** (0x015D 2 bits, 0x08A2 u32): 0 need, 1 greed, 2 pass (from the senders and the handler; no Lua enum).

**Member flags** (u32; names are the UTF-16 Lua keys of the 15-entry table at `0x140c39100`, unpacked by `FUN_1400fafe0`, index = bit; masks confirmed by the `GroupLib.Set*` wrappers and `/pset*` slash commands):

| bit | mask | Lua key | set by |
|---|---|---|---|
| 0 | 0x0001 | (empty name, `0x1409f3c54`) | not traced |
| 1 | 0x0002 | bCanInvite (`0x140b24a78`) | `SetInvitePermission` / `/psetinvite` (`0x31347`) |
| 2 | 0x0004 | bCanKick (`0x140b24a40`) | `SetKickPermission` / `/psetkick` (`0x31346`) |
| 3 | 0x0008 | bDisconnected (`0x140b24a58`) | server; Lua `bIsOnline` = not this bit |
| 4 | 0x0010 | bPending (`0x140b24a18`) | server |
| 5 | 0x0020 | bTank (`0x140b24a30`) | `SetRoleTank` / `/psetRoleTank` (`0x560bd`); server on `0x0427`/`0x0405`/`0x0437` (`(role_mask & 0x07) << 5`) |
| 6 | 0x0040 | bHealer (`0x140b249f8`) | `SetRoleHealer` / `/psetRoleHealer` (`0x560bc`); server on `0x0427`/`0x0405`/`0x0437` |
| 7 | 0x0080 | bDPS (`0x140b24a08`) | `SetRoleDPS` / `/psetRoleDps` (`0x560bb`); server on `0x0427`/`0x0405`/`0x0437` |
| 8 | 0x0100 | bMainTank (`0x140b249c8`) | `SetMainTank` / `/psetMainTank` (`0x560c2`) |
| 9 | 0x0200 | bMainAssist (`0x140b249e0`) | `SetMainAssist` / `/psetMainAssist` (`0x560c5`) |
| 10 | 0x0400 | bRaidAssistant (`0x140b24998`) | `SetRaidAssistant` / `/psetRaidAssistant` (`0x560c0`) |
| 11 | 0x0800 | bReady (`0x140b249b8`) | `SetReady(true)` / `/psetready` (`0x560b6`) |
| 12 | 0x1000 | bRoleLocked (`0x140b24858`) | `SetRoleLocked` / `/psetRoleLocked` (`0x560c6`); server sets alongside `0x0020`/`0x0040`/`0x0080` in Content Finder `0x0427`/`0x0405` |
| 13 | 0x2000 | bCanMark (`0x140b248f8`) | `SetCanMark` / `/psetCanMark` (`0x561b9`); needed to send 0x0432 |
| 14 | 0x4000 | bHasSetReady (`0x140b24978`) | any `SetReady` / `/psetready` |

Stock 5-player party UI (`GroupDisplay.lua` / `GroupDisplay.xml`, used for both open-world parties and Content Finder instance groups) renders `bTank` / `bHealer` / `bDPS` as localized name suffixes `"$1n (Tank)"`, `"$1n (Healer)"`, `"$1n (DPS)"` (`LocalizedText` `0x6e52e..0x6e530`, priority `bTank > bHealer > bDPS`), while `RaidFrameBase.lua` / `RaidFrameLeaderOptions.lua` render `sprRaid_Icon_RoleTank` / `Healer` / `DPS` sprites and hide self-role toggles when `bRoleLocked` (`0x1000`) is set (see [../rules/group-finder.md](../rules/group-finder.md) `§3.1`).

**Group flags** (u32; from the GroupLib and MatchingGameLib getters and setters):

| mask | meaning | evidence |
|---|---|---|
| 0x0001 | ordinary (open world) group. `GroupLib.InInstance()` = in a group and this bit clear; GroupDisplay then uses the Instance chat channel, does not send disband, and GroupDisplayOptions disables the loot options. Also decides primary / secondary in 0x0427 | FUN_1407424d0, FUN_140602320 |
| 0x0002 | raid (`InRaid`, `ConvertToRaid` sets it) | FUN_140742480, FUN_140743d70 |
| 0x0008 | **vote-kick enabled (`CanVoteKick`)**: required by `MatchingGameLib.CanVoteKick` and `MatchingGameLib.InitiateVoteToKick` (`(*(uint *)(primary_group + 8) >> 3 & 1) != 0`). Matchmade instance groups must send `flags = 0x0008` (bit `0x0001` clear, bit `0x0008` set) in `0x0427` | FUN_140769450, FUN_14076a6e0, FUN_1405c13d0 |
| 0x0010 / 0x0020 | join requests: 0x10 = Open (0), neither = Neutral (1), 0x20 = Closed (2). `SetJoinRequestMethod(e)` (FUN_140601c10): 0 -> `(f & ~0x20) \| 0x10`, 1 -> `f & ~0x30`, 2 -> `(f & ~0x10) \| 0x20`, other values nothing; 0x0406 only when the flags change. `GetJoinRequestMethod()` (0x140743df0): 3 without a primary group, else 0 with 0x10, 2 with 0x20, else 1 | FUN_140601c10, FUN_140743df0 |
| 0x0040 / 0x0080 | referrals: 0x40 = Open, neither = Neutral, 0x80 = Closed, set and read the same way with 0x40 / 0x80 | FUN_140601c90, FUN_140743e80 |
| 0x0100 | set and cleared by the client itself: members have different `faction_id`; checked by `DoesGroupMeetRequirements` (`Result = 50` `CannotQueueCrossFaction` unless `MatchingGameType.flags & 0x80` and `matchType != 2`) | FUN_14079ec20, FUN_1405c2fd0 |

Other bits: not traced. See standalone specs [0x0411](0x0411-GroupGotoInstance.md), [0x0414](0x0414-GroupInstanceDifficultyChanged.md), [0x0436](0x0436-GroupMemberMatchPenalties.md), and [0x0468](0x0468-GroupMemberPrimeLevels.md), plus [../rules/group-finder.md](../rules/group-finder.md).

---

## 5. Client behaviour useful to a server

1. **Order.** 0x0427 must come before anything else about a group: all other handlers compare `group_id` with the group objects it created and drop the message otherwise. 0x041F / 0x041D / 0x0456 / 0x0424 / 0x044F need no group.
2. **The group id is required and echoed** in every C2S request (taken from group+0x48, or from the stored invite / request). It must be non-zero for the invite (0x041A is not sent for id 0).
3. **Own row.** 0x0427 names the receiver (`self`); the client finds its own row by that identity. `members` must include the receiver. The client keeps the member array **sorted by (character_id, realm_id)** (binary search and sorted insert in FUN_14079ee60 / FUN_14079ec20), so wire order does not matter: Lua member index 1 is always the local player and the others follow in ascending identity order. The display order the server controls is `order` (Lua `nOrder`).
4. **Max members.** Not a client constant: `max_size` from 0x0427 (changed by 0x0462). Rows past it and duplicate identities are dropped. GroupDisplay's invite dialog assumes 5 (`knGroupMax`). Raid sizes: not traced (raids are later).
5. **Member state & mandatory initial `0x0466` for phases.** Health, shield, level and the rest are read from the member's unit when the client has it; 0x0466 is only what the client shows for members it cannot see, and it is the only way to set `nEffectiveLevel` and the stats for them (the join and add payloads' stat slots are not applied). **However, `GroupMember` construction (`FUN_14079e980`) and `0x0427`/`0x0405` (`FUN_140607120`) never initialize `member+0xEC` or `member+0xF0`, and `GroupLib.GetMemberVisibility(idx)` (`FUN_140744860`) always reads them even when the unit is visible locally** — so the server **must** send 0x0466 immediately after 0x0427 / 0x0405 (`{1, 1}` in base phase) and whenever a member's phase masks change (see [../rules/phasing.md](../rules/phasing.md) `§5.2`). Online / offline = member flag 0x8 through 0x0437. Dead = `nHealth == 0`.
6. **Invite timer.** The client keeps none. The dialog counts 30 s down for show; the server expires the invite and sends 0x041D with result 10 (ExpiredInvitee), which clears the stored invite and closes the dialog. A second 0x041F replaces the first.
7. **Ready check.** Client timer 15 s (GameFormula 1128); no result message; answers are member flags. See 0x044C.
8. **Leaving.** The leaver gets 0x042D, the others 0x0450. Do not send reason 2 in 0x042D (Lua error in GroupDisplay).
9. **Action results** (0x0443) need a current member's identity or nothing is shown; use the acting player's own.
10. **Rolls.** A roll exists only as a LootItem with `needs_roll` set, so the drop must first be sent in 0x07F2 to every roller (with `time_left_ms` = the window). The window closes for a player on 0x08A2 naming that player, on 0x08A3, or on 0x08A1. Need rolls are sent as roll + 100.
11. **Names in roll messages** come from the client's name cache (world+0x67E8); see the open question.
12. Group object layout (for reading further dumps): group +0x08 flags, +0x10 leader, +0x24 difficulty, +0x28..+0x34 loot rules, +0x38/+0x3C min / max member level, +0x48 id, +0x50 max size, +0x58 member array, +0x60 count, +0x68 own index (0x0427's handler `FUN_140602320` stores `FUN_14079ee60(group, self identity, group + 0x68)` and copies the self identity to `mgr + 0x50`; `GroupLib.GetGroupMember(1)` is this row), +0x70/+0x78 marks. Member +0x08 flags, +0x0C order, +0x10 identity, +0x20 name, +0x64 faction, +0x68 race, +0x6C class, +0x70 path, +0x78 level, +0x7C effective level, +0xA0..+0xC4 and +0xF4/+0xF8 stats, +0xD0..+0xE8 location, +0xEC/+0xF0 phases, +0x100 prime levels, +0x110 mentor, +0x130 is leader.

---

## 6. Not found / open questions

1. `unknown_8` (u32 after `group_id` in 0x0405, 0x0410, 0x0414, 0x042F, 0x0436, 0x0437, 0x0438, 0x0441, 0x0447, 0x0450, 0x0462): no handler reads it. What does the server put there?
2. *(Resolved for `matching_eligibility` +0x20 / member+0x98 — read by `FUN_1405c2fd0` `DoesGroupMeetRequirements` against `MatchingMapPrerequisite.tbl`.)* GroupMemberInfo `unknown_24` (u16) and `unknown_26` (5 x {u16, u8}), and the same two in 0x0466: stored at member+0x9C, +0x84; reader not traced in GroupLib or CMatchingManager.
3. GroupMemberInfo `unknown_50` (u32), and whether anything reads the stat slots of the join / add payload (FUN_140607120 does not).
4. `name_variant` (2 bits): only its use as a name selector in GetInvite is traced; the member record's own +0x74 (used the same way by GetGroupMember) is not written by the add path. What writes member+0x74?
5. GroupInfo `unknown_40` (14 bits, group+0x20): no reader traced.
6. Location block: the two u32 (member+0xD8, +0xE0) are only compared between members; their meaning (instance id, map id) is not traced.
7. Member flag bit 0 and group flag bits other than 0x1, 0x2, 0x8 (`CanVoteKick`), 0x10..0x80, 0x100.
8. 0x041A `role_mask`: numbers 0..2 are `MatchingGameLib.Roles` (`0 = Tank` bit `1`, `1 = Healer` bit `2`, `2 = DPS` bit `4`).
9. 0x08A2 / 0x08A3 18-bit field: not read by the handlers (width matches an item id; not confirmed).
10. *(Resolved — see [0x0598](0x0598-CharacterNameLookupRecord.md) and [../rules/group-finder.md](../rules/group-finder.md) `§3.2`.)* `FUN_1403f8590` (`world+0x67E8` insertion) is called **only** by `FUN_1403f3b50` ([0x0598](0x0598-CharacterNameLookupRecord.md) / [0x0599](0x0599-CharacterNameLookupResponse.md)) and `FUN_140456960` ([0x0262](0x0262-RegisterWorldUnit.md) `unit_kind == 20` `Player`); group messages never populate `world+0x67E8`, and `0x08A2`/`0x08A3` pass a NULL callback (`{0, 0}`) to `FUN_1403f82f0` so uncached names are skipped without sending `0x0597`.
11. Ready check: nothing in the client clears bReady / bHasSetReady between checks. Confirm with a capture that the server must send 0x0437 clearing them.
12. LootItem `unknown_18` as "receiver is master looter" (`bIsMaster`) is proven from `FUN_1406fed70` (`GetMasterLoot`).
13. 0x042A GroupLeaderPhaseChanged: layout only; no stock addon use traced.
14. *(Resolved — see [../rules/group-finder.md](../rules/group-finder.md) `§7.6`.)* Vote kick (`MatchingGameLib` `InitiateVoteToKick` / `CastVoteKick`, `FUN_14076a6e0` / `FUN_140769500`, opcodes `0x05D1` / `0x0614` / `0x0616` / `0x0617` / `0x061A` / `0x0612` / `0x060D`) requires `primary_group.flags & 0x0008 != 0`.
15. C2S 0x0460 (15, 3, 32, 32 bits; write FUN_140084d50) sits in the range with no sender found; it is next to the quest share messages and was not followed.
