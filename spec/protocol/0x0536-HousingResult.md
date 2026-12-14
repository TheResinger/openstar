---
opcode: 0x0536
name: HousingResult
direction: S2C
client_functions:
  read: FUN_14009efa0
  sub_read: FUN_1400852f0, FUN_1400a7110
  dispatcher: 0x1403eff7b
  handler: FUN_1404bb380
  uses: FUN_1405b1510, FUN_1405aaeb0
status: derived
date: 2026-11-18
---

# 0x0536 HousingResult (S2C)

Delivers housing operation, neighbor-invite, visit, decor, and plug result notifications.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | Leading `(realm_id, residence_id)` pair (`+0x00..+0x0f`, `FUN_1400852f0`; unread by `FUN_1404bb380`) |
| 1 | str | wstring | `name` | Associated player or entity name passed to Lua result events (`+0x10`, `FUN_1400a7110`) |
| 2 | 7 | bits | `result` | `HousingLib.HousingResult_*` code (`+0x18`, `0..65`) |

## Client presentation (`FUN_1404bb380`)

`FUN_1404bb380` switches on `result - 12 <= 0x31` via tables at `0x1404bb754` and `0x1404bb71c`:

| `result` | Client action |
|---|---|
| `12`, `13`, `44` | Fires `HousingNeighborInviteDeclined(name)` |
| `16` | Fires `HousingNeighborInviteAccepted(name)`; when `name` is empty, clears cached pending invite identity/name at `mgr+0x158..+0x168` (`0x1404bb423–0x1404bb493`) |
| `20` | Displays LocalizedText `103`, runs pending decor cleanup on the current residence (`FUN_1405b1510` -> `FUN_1405aaeb0`), then fires `HousingResult(name, result)` |
| `21, 22, 24, 25, 28, 29, 30, 31, 42, 54` | Runs `FUN_1405aaeb0` local decor preview cleanup on the current residence, then fires `HousingResult(name, result)` |
| `50` | Displays LocalizedText `0xa9e8e` (`695950`) |
| `53` | Displays LocalizedText `0xbbf67` (`769895`) |
| `55..60` | Displays LocalizedText `0xbc175`, `0xbc174`, `0xbc17a`, `0xbc17b`, `0xbc17c`, `0xbc194` |
| `61` | Displays LocalizedText `174` |
| Other codes | Fires `HousingResult(name, result)` (`0x1404bb6fe`) |

## Lua `HousingLib.HousingResult_*` constants (`0x140739374–0x140739f80`)

| Value | Lua suffix | Value | Lua suffix |
|---|---|---|---|
| `0` | `Success` | `26` | `Visit_Private` |
| `1` | `Failed` | `27` | `Visit_Ignored` |
| `2` | `Neighbor_Success` | `28` | `Decor_CannotCreateDecor` |
| `3` | `Neighbor_PlayerNotFound` | `29` | `Decor_CannotModifyDecor` |
| `4` | `Neighbor_PlayerNotOnline` | `30` | `Decor_CannotDeleteDecor` |
| `5` | `Neighbor_PlayerNotAHomeowner` | `31` | `Decor_InvalidDecor` |
| `6` | `Neighbor_PlayerDoesntExist` | `32` | `Plug_PrereqNotMet` |
| `7` | `Neighbor_InvalidNeighbor` | `33` | `Plug_InvalidPlug` |
| `8` | `Neighbor_AlreadyNeighbors` | `34` | `Plug_CannotAfford` |
| `9` | `Neighbor_NoPendingInvite` | `35` | `Plug_ModifyFailed` |
| `10` | `Neighbor_PlayerWrongFaction` | `36` | `Plug_MustBeUnique` |
| `11` | `Neighbor_Full` | `37` | `Plug_NotActive` |
| `12` | `Neighbor_RequestTimedOut` | `38` | `InvalidResidence` |
| `13` | `Neighbor_RequestDeclined` | `39` | `InvalidNeighborhood` |
| `14` | `InvalidPermissions` | `41` | `Plug_CannotRotate` |
| `15` | `Visit_InvalidWorld` | `42` | `Decor_MustBeUnique` |
| `16` | `Neighbor_RequestAccepted` | `43` | `Neighbor_PlayerIsIgnored` |
| `17` | `Guild_TransactionFailed` | `44` | `Neighbor_IgnoredByPlayer` |
| `18` | `Guild_NotMember` | `45` | `Decor_CannotOwnMore` |
| `19` | `Neighbor_InvitePending` | `46` | `Neighbor_MissingEntitlement` |
| `20` | `Decor_InvalidPosition` | `47` | `InvalidResidenceName` |
| `21` | `Decor_CannotAfford` | `48` | `MustHaveResidenceName` |
| `22` | `Decor_ExceedsDecorLimit` | `49` | `Neighbor_PrivilegeRestricted` |
| `23` | `Visit_Failed` | `54` | `Decor_CannotDonate` |
| `24` | `Decor_CouldNotValidate` | `61` | `Decor_ExceedsCommunityDecorLimit` |
| `25` | `Decor_PrereqNotMet` | `62` | `CommunityNotFound` |
| | | `65` | `InsufficientFunds` |

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400778c6`, `FUN_14009efa0`, `FUN_1404bb380`) matched the existing specification field-for-field. Promoted `status` from `partial` to `derived`; the leading `(realm_id, residence_id)` pair (`+0x00..+0x0f`) is unread by `FUN_1404bb380`.
