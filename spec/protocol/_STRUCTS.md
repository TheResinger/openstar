# Nested structures shared by the pilot messages

Derived 2026-11-13, pilot derivation. Each table is the ordered list of primitive calls in the named client function; see `_MACHINERY.md` section 2 for the primitives.

## Guid16

`read FUN_1400a8900 / write FUN_1400a8780`, in-memory size 16.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `data1` | GUID Data1 (the client builds these with UuidFromStringA in FUN_14003a620, so the layout is Data1/Data2/Data3/Data4) |
| 1 | 16 | u16 | `data2` | GUID Data2 |
| 2 | 16 | u16 | `data3` | GUID Data3 |
| 3 | 8 bytes | u8[8] | `data4` | GUID Data4, raw bytes (FUN_140337160, unaligned) |

## HostPort

`read FUN_1400a8980`, in-memory size 8.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `ip` | IPv4 address; passed with the port to FUN_140334bb0 to build the connect address (FUN_1400461e0) |
| 1 | 16 | u16 | `port` | TCP port |

## RealmEntry

`read FUN_1400ac130 / write FUN_1400abd30 (0x58-byte struct)`, in-memory size 0x58. Copied into the `0x68`-byte client realm entry by `FUN_1400a7cf0` and unpacked into Lua tables by `PreGameLib.GetRealmList` (`FUN_140046790`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `realm_id` | realm ID (`+0x00`, copied to `entry+0x00`; `FUN_140045b70` compares against `DAT_140c635f0+0x1680` and sends it in [0x07DF](0x07DF-SelectRealm.md); Lua key `nRealmId`) `[code]` |
| 1 | str | wstring | `name` | realm name (`+0x08`, copied to `entry+0x08`, Lua key `strName`) `[code]` |
| 2 | 32 | u32 | `unknown_10` | `LocalizedText.tbl` row ID (`+0x10`, copied to `entry+0x10`; resolved via `FUN_14034bdd0` in `FUN_140046790` as Lua key `strNote`) `[code][table]` |
| 3 | 32 | u32 | `unknown_14` | realm flags (`+0x14`, copied to `entry+0x14`; bit `4` `0x10` is exposed as Lua `bFactionRestricted` in `FUN_140046790`, other bits unread) `[code][unproven]` |
| 4 | 2 | bits | `unknown_18` | 2-bit realm PvP type (`+0x18`, copied to `entry+0x18`, Lua `nRealmPVPType` in `FUN_140046790`) `[code]` |
| 5 | 3 | bits | `unknown_1c` | 3-bit realm status (`+0x1C`, copied to `entry+0x1C`, Lua `nRealmStatus` in `FUN_140046790`) `[code]` |
| 6 | 3 | bits | `unknown_20` | 3-bit realm population level (`+0x20`, copied to `entry+0x20`, Lua `nPopulation` in `FUN_140046790`) `[code]` |
| 7 | 32 | u32 | `unknown_24` | 32-bit word (`+0x24`, copied to `entry+0x24` in `FUN_1400a7cf0`, unread by `FUN_140046790`) `[code][unproven]` |
| 8 | 16 bytes | u8[16] | `unknown_28` | raw 16 bytes (`+0x28..+0x37`, `FUN_140337160`, copied to `entry+0x28..+0x37` in `FUN_1400a7cf0`, unread by `FUN_140046790`) `[code][unproven]` |
| 9 | struct | RealmNote | `note` | nested character-summary sub-record (`+0x38..+0x4F`, `FUN_1400abc00`, see `RealmNote`) `[code]` |
| 10 | 16 | u16 | `unknown_50` | 16-bit word (`+0x50`, unread by `FUN_1400a7cf0`) `[code][unproven]` |
| 11 | 16 | u16 | `unknown_52` | 16-bit word (`+0x52`, unread by `FUN_1400a7cf0`) `[code][unproven]` |
| 12 | 16 | u16 | `unknown_54` | 16-bit word (`+0x54`, unread by `FUN_1400a7cf0`) `[code][unproven]` |
| 13 | 16 | u16 | `unknown_56` | 16-bit word (`+0x56`, unread by `FUN_1400a7cf0`) `[code][unproven]` |

## RealmNote

`read FUN_1400abc00 / write FUN_1400aba70`, in-memory size 0x18 (also registered as standalone message `0x003D`). Carries the account's character count and last-played character summary on the realm (`+0x38..+0x4F` of `RealmEntry`, unpacked by `FUN_1400a7cf0` and `FUN_140046790`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `unknown_0` | 14-bit value (`+0x00`, unread by `FUN_1400a7cf0`; `[inferred]` realm ID width) `[code][unproven]` |
| 1 | 32 | u32 | `unknown_4` | character count on this realm (`+0x04`, copied to `entry+0x3C`, exposed as Lua `nCount` in `FUN_140046790`) `[code]` |
| 2 | str | wstring | `text` | last-played character name on this realm (`+0x08`, copied to `entry+0x40`; when non-null, exposed as Lua `strLastPlayed` in `FUN_140046790` — `strNote` comes from `RealmEntry.unknown_10` instead) `[code]` |
| 3 | 64 | u64 | `unknown_10` | 64-bit value (`+0x10`, copied to `entry+0x48` in `FUN_1400a7cf0`, unread by `FUN_140046790`; `[inferred]` last-played `character_id`) `[code][unproven]` |

## RealmMessageGroup

`read FUN_1400ac590 (16-byte struct)`, in-memory size 16.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` |  |
| 1 | 8 | u8 | `count` | number of strings |
| 2 | count x str | wstring[count] | `messages` | one text per language, the client's first language being 1. In `0x0761`, `FUN_140045e30` copies the groups to `realm_select + 0xD8`, which `RealmSelectScreenLib.GetRealmMessages` (`FUN_140047480`) reads; in `0x0763`, `FUN_140014f10` copies them to the list `PreGameLib.GetLastRealmMessages` (`FUN_140041290`) returns `[code]` |

## CharacterEntry

`read FUN_14007f720 (0xA0-byte struct)`, in-memory size 0xA0.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | character ID (`+0x00`, copied to `entry+0x00`; sent by `FUN_140024d60` `SelectCharacter` in [0x07DD](0x07DD-CharacterSelect.md) and matched by `FUN_140022190` on rename) `[code]` |
| 1 | str | wstring | `name` | character name (`+0x08`, copied up to 32 wide chars to `entry+0x08`, Lua `tChar.strName` in `FUN_1400235d0`) `[code]` |
| 2 | 2 | bits | `unknown_10` | gender ID (`+0x10`, copied to `entry+0x4C`, Lua `tChar.idGender` in `FUN_1400235d0`) `[code]` |
| 3 | 5 | bits | `unknown_14` | race ID (`+0x14`, copied to `entry+0x54`, Lua `tChar.idRace` in `FUN_1400235d0`) `[code]` |
| 4 | 5 | bits | `unknown_18` | class ID (`+0x18`, copied to `entry+0x58`, Lua `tChar.idClass` in `FUN_1400235d0`) `[code]` |
| 5 | 32 | u32 | `unknown_1c` | faction ID (`+0x1C`, copied to `entry+0x5C`, Lua `tChar.idFaction` in `FUN_1400235d0`) `[code]` |
| 6 | 32 | u32 | `unknown_20` | character level (`+0x20`, copied to `entry+0x60`, Lua `tChar.nLevel` in `FUN_1400235d0`) `[code]` |
| 7 | 32 | u32 | `count_a` | number of `Visual16` base visual entries (`+0x24`) `[code]` |
| 8 | count_a x struct | Visual16[count_a] | `visuals_a` | base `Visual16` entries (`+0x28`; `FUN_1400201f0` copies `unknown_4` display ID into `entry + slot*4 + 0x64` for `slot < 0x48` and ignores dye fields) `[code]` |
| 9 | 32 | u32 | `count_b` | number of `Visual16` equipment/dyed visual entries (`+0x30`) `[code]` |
| 10 | count_b x struct | Visual16[count_b] | `visuals_b` | equipment `Visual16` entries (`+0x38`; `FUN_1400201f0` copies `unknown_4` display ID into `entry + slot*4 + 0x64` and resolves `entry + slot*4 + 0x184` dye RGB from `unknown_c` or `ItemColorSet.tbl` -> `DyeColorRamp.tbl`) `[code][table]` |
| 11 | 15 | bits | `unknown_40` | world ID (`+0x40`, copied to `entry+0x2A8`, Lua `tChar.idWorld` in `FUN_1400235d0`) `[code]` |
| 12 | 15 | bits | `unknown_44` | `WorldZone.tbl` zone ID (`+0x44`, copied to `entry+0x2AC`; passed with `idWorld` and `(x, y, z)` to `FUN_140448be0` to resolve Lua `tChar.strZone`) `[code]` |
| 13 | 14 | bits | `unknown_48` | 14-bit location/map sub-ID (`+0x48`, copied to `entry+0x2A4` in `FUN_1400201f0`; not pushed to `tChar`) `[code][unproven]` |
| 14 | 5 x 32 | f32[5] | `unknown_4c` | five `f32` values read via `FUN_1400ab810` (`+0x4C..+0x5C`, copied to `entry+0x2B0..+0x2C0`); `[0..2]` are `(x, y, z)` world coordinates passed to `FUN_140448be0` for `strZone` lookup, `[3..4]` are orientation floats (`yaw`, `pitch` `[inferred]`) `[code]` |
| 15 | 3 | bits | `unknown_60` | player path ID (`+0x60`, copied to `entry+0x50`, Lua `tChar.idPath` in `FUN_1400235d0`) `[code]` |
| 16 | 1 | bool | `unknown_64` | character disabled flag (`+0x64`, copied to `entry+0x2C4`, Lua `tChar.bDisabled` in `FUN_1400235d0`) `[code]` |
| 17 | 1 | bool | `unknown_68` | character rename required flag (`+0x68`, copied to `entry+0x2C8`, Lua `tChar.bRequiresRename` in `FUN_1400235d0`; cleared on [0x014B](0x014B-CharacterRenameResult.md) result `0x12`) `[code]` |
| 18 | 32 | u32 | `unknown_6c` | which gear shows (`+0x6C`, copied to `entry+0x2CC` in `FUN_1400201f0`): a bit per slot, and `FUN_140027380` leaves out slots 1 to 6 and 20 whose bit is clear `[code]`. The test server sends 0xffffffff `[capture]` |
| 19 | 4 | bits | `custom_count` | number of pairs (`+0x70`, max 15). The character list reads the first 7 (`entry+0x2D0` / `entry+0x2EC`, `FUN_1400201f0`) as the worn costume's `Item2` ids and dyes, put on over slots 1 to 6 and 20 (`FUN_140027380`, `FUN_1400275b0`) `[code]`; the test server sends the customization's labels and values there instead `[capture]` |
| 20 | custom_count x 32 | u32[custom_count] | `custom_labels` | raw `u32` ids, see `custom_count` (`+0x78`, `FUN_140337160`, `custom_count * 4` bytes) `[code]` |
| 21 | custom_count x 32 | u32[custom_count] | `custom_values` | raw `u32` values, see `custom_count` (`+0x80`, `FUN_140337160`, `custom_count * 4` bytes) `[code]` |
| 22 | 32 | u32 | `bone_count` | bone customization count (`+0x88`) `[code]` |
| 23 | bone_count x 32 | u32[bone_count] | `bones` | raw 32-bit bone array (`+0x90`, copied to `entry+0x308` via `FUN_140020590`): `f32` changes to the face's bones, applied by costume `+0x138` in `FUN_140027380` ([character-customization.md](../rules/character-customization.md) §4.4) `[code]` |
| 24 | 32 | f32 | `unknown_98` | last-logged-out elapsed days (`+0x98`, `*(float *)(param_2 + 0x98)` passed to `FUN_1401e82f0` -> `entry+0x328`, read via `FUN_1401e83a0` as Lua `tChar.fLastLoggedOutDays`) `[code]` |

## Visual16

`read FUN_1400ab890 (16-byte struct)`, in-memory size 16.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 7 | bits | `unknown_0` | visual slot index (`+0x00`, `< 0x48` = `0..71` in `FUN_1400201f0`, indexing `entry+0x64` display array and `entry+0x184` dye array) `[code]` |
| 1 | 15 | bits | `unknown_4` | `ItemDisplay.tbl` / model display ID (`+0x04`, stored at `entry + slot*4 + 0x64`) `[code]` |
| 2 | 14 | bits | `unknown_8` | `ItemColorSet.tbl` row ID (`+0x08`; in `visuals_b`, when `unknown_c == 0` and `unknown_8 != 0`, `FUN_1400201f0` resolves its 3 dye channels through `DyeColorRamp.tbl` into packed 3x10-bit RGB at `entry + slot*4 + 0x184`) `[code][table]` |
| 3 | 32 | u32 | `unknown_c` | packed dye override (`+0x0C`; in `visuals_b`, stored directly at `entry + slot*4 + 0x184` when nonzero, `0` = derive from `unknown_8`) `[code]` |

## CreateOption64

`read FUN_14007f510 (0x40-byte struct)`, in-memory size 0x40. A deleted character that can still be restored:
`CharacterScreenLib.GetDeletedCharacterInfo` (`FUN_140028020`) lists the array kept at `character_select + 0x118` as
Lua tables with the keys below `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `unknown_0` | not pushed to Lua; the deleted character's id is likely `[unproven]` |
| 1 | 32 | u32 | `unknown_8` | not pushed to Lua `[unproven]` |
| 2 | str | wstring | `name` | character name (`+0x10`), Lua `name` `[code]` |
| 3 | 32 | u32 | `level` | character level (`+0x18`), Lua `level` `[code]` |
| 4 | 14 | bits | `class_id` | class (`+0x1C`), Lua `classId` `[code]` |
| 5 | 14 | bits | `race_id` | race (`+0x20`), Lua `raceId` `[code]` |
| 6 | 2 | bits | `gender` | gender (`+0x24`), Lua `genderId` `[code]` |
| 7 | 14 | bits | `faction_id` | faction (`+0x28`), Lua `factionId` `[code]` |
| 8 | 3 | bits | `path` | player path (`+0x2C`), Lua `path` `[code]` |
| 9 | 15 | bits | `world_id` | world (`+0x30`), Lua `worldId` `[code]` |
| 10 | 15 | bits | `world_zone_id` | zone (`+0x34`), Lua `worldZoneId` `[code]` |
| 11 | 32 | f32 | `purge_date` | Lua `purgeDate` (`+0x38`, `FUN_1400f07b0`), read with `FUN_14006c1c0` `[code]`; its unit is not known, no stock addon reads it `[unproven]` |

## HardwareA

`write FUN_14007d9c0 (0x30-byte struct)`, in-memory size 0x30.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `text_0` |  |
| 1 | str | wstring | `text_8` |  |
| 2 | str | wstring | `text_10` |  |
| 3 | 32 | u32 | `unknown_18` |  |
| 4 | 32 | u32 | `unknown_1c` |  |
| 5 | 32 | u32 | `unknown_20` |  |
| 6 | 32 | u32 | `unknown_24` |  |
| 7 | 32 | u32 | `unknown_28` |  |

## HardwareB

`write FUN_14007da70 (0x20-byte struct)`, in-memory size 0x20.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `text_0` |  |
| 1 | 32 | u32 | `unknown_8` |  |
| 2 | 32 | u32 | `unknown_c` |  |
| 3 | 32 | u32 | `unknown_10` |  |
| 4 | 32 | u32 | `unknown_14` |  |
| 5 | 32 | u32 | `unknown_18` |  |

## HardwareC

`write FUN_14007d4a0 (0x10-byte struct)`, in-memory size 0x10.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` |  |
| 1 | 32 | u32 | `unknown_4` |  |
| 2 | 32 | u32 | `unknown_8` |  |
| 3 | 32 | u32 | `unknown_c` |  |

## Vector3

`read FUN_1400a8a30 / write FUN_1400a89e0`, in-memory size 12. Added 2026-11-13; used by the cast and movement messages.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `x` |  |
| 1 | 32 | f32 | `y` | height: the client's fall and floor checks compare this component (unit+0x11e4) |
| 2 | 32 | f32 | `z` |  |

## Quaternion

`read FUN_14008f650`, fixed 128 bits (`0x80`), in-memory size 16. Four IEEE-754 `f32` components read via `FUN_14006c1c0` (and written inline via four `FUN_14006bd80` calls in `FUN_1400af9b0`). Used as `facing` in `SplineNodeInfo` ([0x081A SplineCreate](0x081A-SplineCreate.md)), matching `Spline2Node.tbl` `facing0..facing3` (`+0x18..+0x27`) `[code][table]`. Added 2026-11-20.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `x` | quaternion X (`+0x00`) `[code]` |
| 1 | 32 | f32 | `y` | quaternion Y (`+0x04`) `[code]` |
| 2 | 32 | f32 | `z` | quaternion Z (`+0x08`) `[code]` |
| 3 | 32 | f32 | `w` | quaternion W (`+0x0c`) `[code]` |

## HalfVector3

`read FUN_1400a8b70`, in-memory size 6. Three IEEE 754 half-precision floats (binary16), each written with the 16-bit writer FUN_1400a8a90. The client packs them with FUN_1401c9800 (float32 x 4 -> half, SSE) and unpacks with FUN_1401c9770 (`sign = h & 0x8000`, exponent `h & 0x7c00`, mantissa `h & 0x3ff`; exponent 0 with mantissa != 0 is normalised as a subnormal): the standard half format.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `x` | half float |
| 1 | 16 | u16 | `y` | half float |
| 2 | 16 | u16 | `z` | half float |

## Half

One half-precision float, as an array element (the scale key list reads `count` of them one by one with the 16-bit reader FUN_14006bf60). In-memory size 2.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `value` | half float |

## LogoutInfo

`read FUN_1400ad1b0`, in-memory size 0x118. Carried by 0x0092; the exit manager keeps a copy at +0x20 and `GameLib.GetGameExitInfo` (FUN_140701bd0) builds its Lua table from it.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | `tSignatureBonuses.nXp` in GetGameExitInfo (FUN_140701bd0; key `L"nXp"` at 0x140b41be8) `[code]` |
| 1 | 32 | u32 | `unknown_4` | candidate `tSignatureBonuses.nElderPoints`: the call storing that key lost its arguments in the decompilation `[unproven]` |
| 2 | 120 bytes | u8[120] | `unknown_8` | 15 little-endian u64 amounts, entry `i` the bonus in currency type `i`; GetGameExitInfo gives each non-zero one as `tSignatureBonuses.tCurrencies[i]` (a `Game.Money` of type `i`) `[code]` |
| 3 | 152 bytes | u8[152] | `unknown_80` | 19 little-endian u64 amounts, entry `i` the bonus in account currency `i`; each non-zero one becomes `tSignatureBonuses.tAccountCurrencies[i]` (a `Game.Money` of type 15 with account currency `i`) `[code]` |

## DestroyEventInfo

`read FUN_1400a4920`, in-memory size 0x48. Carried by [0x08A5](0x08A5-UnitDestroyedByEvent.md); identical wire codec to [LootItem](#lootitem) (0x08A5 removes a loot drop / pinata unit when looted). Offsets are relative to this struct (message offset = `+0x08`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `removed_unit_id` | `loot_id` / pinata unit ID removed by `FUN_1403db050` (`+0x00`, message `+0x08`) `[code]` |
| 1 | 32 | u32 | `cause_type` | `Item.CodeEnumLootItemType` (`+0x04`, message `+0x0c`; `FUN_1403da850` / `FUN_1403dab40`; `7` resolves `cause_id` in `LootSpell.tbl` via `FUN_140211b00`) `[code][table]` |
| 2 | 32 | u32 | `cause_id` | static ID within `cause_type` (`Item2.tbl`, `CurrencyType.tbl`, `VirtualItem.tbl`, `LootSpell.tbl`, `AccountItem.tbl`; `+0x08`, message `+0x10`) `[code][table]` |
| 3 | 32 | u32 | `unknown_c` | stack count / currency amount passed as third argument of `FUN_1403da850` (`+0x0c`, message `+0x14`) `[code]` |
| 4 | 1 | bool | `unknown_10` | `can_loot` in `LootItem` (`+0x10`, unread by `FUN_1403db050`) `[code][unproven]` |
| 5 | 1 | bool | `unknown_14` | `needs_roll` in `LootItem` (`+0x14`, unread by `FUN_1403db050`) `[code][unproven]` |
| 6 | 1 | bool | `unknown_18` | master-looter flag candidate in `LootItem` (`+0x18`, unread by `FUN_1403db050`) `[code][unproven]` |
| 7 | 1 | bool | `unknown_1c` | `explicit_only` in `LootItem` (`+0x1c`, unread by `FUN_1403db050`) `[code][unproven]` |
| 8 | 32 | u32 | `unknown_20` | `time_left_ms` in `LootItem` (`+0x20`, unread by `FUN_1403db050`) `[code][unproven]` |
| 9 | 64 | u64 | `unknown_28` | packed item instance data (`+0x28`, unread by `FUN_1403db050`) `[code][unproven]` |
| 10 | 32 | u32 | `unknown_30` | packed item socket layout (`+0x30`, unread by `FUN_1403db050`) `[code][unproven]` |
| 11 | 32 | u32 | `unknown_34` | packed item data (`+0x34`, message `+0x3c`); last argument of `FUN_1403dab40`, where `(unknown_34 >> 16) & 0xff` overrides the pickup fly-to-looter quality color when `unknown_34 != 0` `[code]` |
| 12 | 32 | u32 | `entry_count` | number of `DestroyEventEntry` (`ItemCharacterIdentity`) records (`+0x38`) `[code]` |
| 13 | entry_count x struct | DestroyEventEntry[entry_count] | `entries` | eligible characters (`+0x40`, unread by `FUN_1403db050`; see `DestroyEventEntry`) `[code][unproven]` |

## DestroyEventEntry

`read FUN_1400852f0`, in-memory size 16. Identical `14 + 64`-bit character identity codec to `ItemCharacterIdentity`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `unknown_0` | character `realm_id` (`+0x00`) `[code]` |
| 1 | 64 | u64 | `unknown_8` | `character_id` (`+0x08`) `[code]` |

## EntityCommand

`read FUN_1400af930 / write FUN_1400af840`, in-memory size 0x48 (type at +0, body at +8). One movement command. Carried by 0x0637 (C2S), 0x0638 (S2C) and the 5-bit-counted list `entries_98` of 0x0262.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `type` | command type 0..29; the codec rejects 30 and 31 (returns 0x80004005) |
| 1 | union | EntityCommandBody[type] | `body` | the body struct selected by `type` in the table below: the codec calls `table[type]` (readers at 0x140c1f070, writers at 0x140c1ef80, size functions at 0x140c1ee90; 30 entries each) |

**New row type for the converter:** `union | <Name>[<tag field>]` = a tagged union whose variant is chosen by an earlier field of the same struct; the variants are the rows of the table that follows, one struct per tag value.

Body per type. `channel` is the per-unit track the command writes to (table DAT_140b50f70: type -> channel index; each channel is an object inside the unit with its own keyframe list). The names of types 0, 1, 2, 8, 11 and 14 come from the commands the client itself builds (FUN_14057a190, FUN_14057a450, FUN_1405b3fc0); the other names say only which channel the handler in FUN_1405b4ab0 feeds and the shape of the body.

| type | body struct | name | channel (unit offset) | read / write | client handler |
|---|---|---|---|---|---|
| 0 | CommandU32 | `SetTime` | none (8) | FUN_14007ab50 / FUN_14007d010 | sets the time the following commands apply at (FUN_1405b4ab0 case 0) |
| 1 | CommandU32 | `SetPlatform` | 0 platform (+0xf40) | FUN_14007ab50 / FUN_14007d010 | FUN_1407135f0; value = platform unit id, 0 = none |
| 2 | CommandVector | `SetPosition` | 1 position (+0xf60) | FUN_1400ad350 / FUN_1400ad240 | FUN_1407138f0 |
| 3 | CommandVectorKeys | `SetPositionKeys` | 1 position | FUN_1400ad750 / FUN_1400ad400 | FUN_140713ab0 |
| 4 | CommandPositionPath | `SetPositionPath` | 1 position | FUN_1400adc00 / FUN_1400ad8a0 | FUN_140713c00 |
| 5 | CommandPosition5 | `SetPositionSpline` | 1 position | FUN_1400adec0 / FUN_1400add60 | FUN_140713cf0 -> FUN_140781780 |
| 6 | CommandPosition6 | `SetPositionSplineChain` | 1 position | FUN_1400ae180 / FUN_1400adfd0 | FUN_140713e80 -> FUN_1407819a0 |
| 7 | CommandPosition7 | `SetPositionBallistic` | 1 position | FUN_1400ae470 / FUN_1400ae300 | FUN_140714010 -> FUN_1407820a0 |
| 8 | CommandHalfVector | `SetVelocity` | 2 velocity (+0xff0) | FUN_1400ae640 / FUN_1400ae530 | FUN_140714a90 |
| 9 | CommandHalfVectorKeys | `SetVelocityKeys` | 2 velocity | FUN_1400ae800 / FUN_1400ae6d0 | FUN_140714be0 |
| 10 | CommandFlag | `SetVelocityDefaults` | 2 velocity | FUN_1400807f0 / FUN_14007e610 | FUN_140714ce0 -> FUN_140782420 (copies smoothed position-track velocity `unit+0xf90` to `unit+0xff0`) |
| 11 | CommandHalfVector | `SetMove` | 3 move (+0x1030) | FUN_1400ae640 / FUN_1400ae530 | FUN_140715020 |
| 12 | CommandHalfVectorKeys | `SetMoveKeys` | 3 move | FUN_1400ae800 / FUN_1400ae6d0 | FUN_140715170 |
| 13 | CommandFlag | `SetMoveDefaults` | 3 move | FUN_1400807f0 / FUN_14007e610 | FUN_140715270 -> FUN_140782450 (copies instantaneous position-track velocity `unit+0xfa0` to `unit+0x1030`) |
| 14 | CommandVector | `SetRotation` | 4 rotation (+0x10a0) | FUN_1400ad350 / FUN_1400ad240 | FUN_140715350 |
| 15 | CommandVectorKeys | `SetRotationKeys` | 4 rotation | FUN_1400ad750 / FUN_1400ad400 | FUN_140715470 |
| 16 | CommandRotation16 | `SetRotationSpline` | 4 rotation | FUN_1400aea40 / FUN_1400ae910 | FUN_140715570 -> FUN_1407825e0 |
| 17 | CommandRotation17 | `SetRotationSplineChain` | 4 rotation | FUN_1400aecb0 / FUN_1400aeb30 | FUN_140715650 -> FUN_140782830 |
| 18 | CommandRotationUnit | `SetRotationUnit` | 4 rotation | FUN_14007c340 / FUN_14007aea0 | FUN_140715730 |
| 19 | CommandVector | `SetRotationTargetPos` | 4 rotation | FUN_1400ad350 / FUN_1400ad240 | FUN_1407157f0 |
| 20 | CommandRotation20 | `SetRotationTimed` | 4 rotation | FUN_1400aef30 / FUN_1400aee00 | FUN_1407158d0 -> FUN_140782ea0 |
| 21 | CommandFlag | `SetRotationDefaults` | 4 rotation | FUN_1400807f0 / FUN_14007e610 | FUN_1407159b0 -> FUN_140783030 (copies position-track tangent Euler angles `unit+0xfc0` to `unit+0x10a0`) |
| 22 | CommandHalf | `SetScale` | 5 scale (+0x10e0) | FUN_1400af0e0 / FUN_1400af000 | FUN_140715f60 |
| 23 | CommandHalfKeys | `SetScaleKeys` | 5 scale | FUN_1400af480 / FUN_1400af180 | FUN_140716080 |
| 24 | CommandU32 | `SetState` | 6 state (+0x1070) | FUN_14007ab50 / FUN_14007d010 | FUN_1407163d0 -> FUN_140780fb0 |
| 25 | CommandU32Keys | `SetStateKeys` | 6 state | FUN_1400af6c0 / FUN_1400af5d0 | FUN_1407164d0 -> FUN_140783170 |
| 26 | CommandFlag | `SetStateDefault` | 6 state | FUN_1400807f0 / FUN_14007e610 | FUN_140716610 -> FUN_1407831b0 (synthesizes `unit+0x1070` from `velocity`, `move`, `mode`, ballistic jump & `flag`) |
| 27 | CommandU32 | `SetMode` | 7 mode (+0x1088) | FUN_14007ab50 / FUN_14007d010 | FUN_1407166b0 -> FUN_140780fb0 |
| 28 | CommandU32Keys | `SetModeKeys` | 7 mode | FUN_1400af6c0 / FUN_1400af5d0 | FUN_1407167b0 -> FUN_140783170 |
| 29 | CommandFlag | `SetModeDefault` | 7 mode | FUN_1400807f0 / FUN_1400af790 | FUN_1407168f0 -> FUN_1407832f0 (resets `unit+0x1088 = 0` `Land`) |

Channel names: `platform`, `position`, `rotation`, `move` and `velocity` are what the client's own commands carry (a platform unit id; the unit position unit+0x11e0..; a rotation vector made from its facing by FUN_1401b3170; the half-vector at unit+0x1030; the half-vector at unit+0xff0, platform-relative when a platform is set). `state` is a u32 of flag bits (the cast code tests bits 0x100 and 0x200 of unit+0x1070). `scale` (`unit+0x10e0`, evaluated by `FUN_1407162f0` and multiplied into the world transform scale `FUN_14047a940(unit) * entityCommandScale * spellScale` in `FUN_1405b5070`) and `mode` (`unit+0x1088`, locomotion mode `0` Land, `1` Swim `+1.0m`, `2` Hover `+Creature2DisplayInfo.groundOffsetHover`, `3` Fly `+groundOffsetFly` in `FUN_1405b5070`, indexing `ModelSequenceByMode.tbl` in `FUN_1401db470`) are confirmed `[code]`. Handlers for types 3..7, 15..20, and 22..29 were derived from `FUN_140713ab0..FUN_1407168f0` and `FUN_140781140..FUN_140782ea0`.

Field types in the body tables: `f32` marks a field the codec reads with the 32-bit primitive FUN_14006c1c0 (writes with FUN_14006bd80) where the same codec reads its integer fields with FUN_14006c090(.., 0x20). That they are floats is confirmed only where the client fills them itself (types 2 and 14: position and rotation floats); for the layout-only types it is an inference from the primitive.

`blend` (the trailing 1-bit field of most bodies): when 0 the command starts a new track on its channel at the current command time; when 1 and the channel's newest track is of the same kind, the value is appended to that track (FUN_1407138f0 and siblings), and the handler reports the unit as changed to its caller.

## CommandU32

`read FUN_14007ab50 / write FUN_14007d010`, in-memory size 4. Body of command types 0, 1, 24, 27.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `value` | type 0: time in ms (sender's clock: client clock in 0x0637, server clock in 0x0638); type 1: platform unit id (`0` = none); type 24 (`SetState`, `unit+0x1070`): movement state bitmask (`0x00001` Stationary, `0x00002` Moving [enables `unit+0x1320` gear search], `0x00004` Sliding, `0x00008` Falling, `0x00010`/`0x00020` ForcedSlide, `0x00040` Jumping, `0x00080` Pitch3DMode, `0x00100` Grounded, `0x00200` InWater, `0x00400` Hovering, `0x00800` DoubleJumping, `0x01000`/`0x02000`/`0x04000` EvadeDash, `0x08000`/`0x10000`/`0x20000` KnockdownRoll, `0x40000` SuppressTurnLean); type 27 (`SetMode`, `unit+0x1088`): `0` Land, `1` Swim, `2` Hover, `3` Fly — see [locomotion.md](../rules/locomotion.md) `[code][table]` |

## CommandFlag

`read FUN_1400807f0 / write FUN_14007e610` (`FUN_1400af790` for type 29), in-memory size 4. Body of command types 10, 13, 21, 26, 29.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `flag` | types 10 (`SetVelocityDefaults`), 13 (`SetMoveDefaults`), and 21 (`SetRotationDefaults`): passed to `FUN_1405b4ab0`'s `changed` out-parameter (`param_5`) and not stored on the track (`FUN_140714ce0`, `FUN_140715270`, `FUN_1407159b0`); type 26 (`SetStateDefault`): stored at `track + 0x38` (`FUN_140716610`) — when `0`, `FUN_1407831b0` sets bit `0x40000` (`SuppressTurnLean`) on `unit + 0x1070`, and when `1`, leaves `0x40000` clear; type 29 (`SetModeDefault`): unread by `FUN_1405b4ab0` (`FUN_1407168f0` takes only `(channel, time)`) `[code]` |

## CommandVector

`read FUN_1400ad350 / write FUN_1400ad240`, in-memory size 16. Body of command types 2, 14, 19 (`FUN_1407157f0` stores `{x, y, z}` at `track + 0x40` to face a fixed world position).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `x` | type 2: position x; **type 14 (`SetRotation`): `yaw` in radians (`atan2f(-fx, -fz)` in `FUN_1401b3170`, `0` faces `-Z`; read at `0x1405b5c53` & `0x1405b5d12`)**; type 19: target world x `[code]` |
| 1 | 32 | f32 | `y` | type 2: position y (height); **type 14 (`SetRotation`): `pitch` in radians (`asinf(fy)` in `FUN_1401b3170`; ignored when `unit+0x133c == 1`, applied as X-axis pitch at `0x1405b5d08` when `unit+0x133c == 0` — e.g. `Simple 10`, `Door 4`, `Platform 11`, `Swim`/`Fly`)**; type 19: target world y `[code]` |
| 2 | 32 | f32 | `z` | type 2: position z; **type 14 (`SetRotation`): `roll` in radians (`0.0f` in `FUN_1401b3170`; ignored when `unit+0x133c == 1`, applied as Z-axis roll at `0x1405b5d0d` when `unit+0x133c == 0`)**; type 19: target world z `[code]` |
| 3 | 1 | bool | `blend` | see EntityCommand |

## CommandVectorKeys

`read FUN_1400ad750 / write FUN_1400ad400`, in-memory size 0x24. Body of command types 3 (`FUN_140713ab0 -> FUN_140781140`), 15 (`FUN_140715470 -> FUN_1407824a0 -> FUN_1407855d0`): a timed keyframe list (`FUN_140783910` / `FUN_1407855d0`). Emitted locally as `SetPositionKeys` (`type 3`, paired with `SetStateKeys` `type 25`) by `FUN_14039fff0 -> FUN_1407bbf40 -> FUN_14079a660` for `ForcedMove` modes `3..6, 9..10` (`interp_mode = 0`, `elapsed_offset_ms = 0`, `blend = 0`) `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 10 | bits | `count` | number of keys |
| 1 | count x 32 | u32[count] | `times` | key times in ms; read as one raw block of count x 4 bytes |
| 2 | count x struct | Vector3[count] | `values` | key values |
| 3 | 2 | bits | `interp_mode` | curve interpolation mode (`+0x18`, passed to `FUN_140783910` / `FUN_1407855d0`) |
| 4 | 32 | u32 | `elapsed_offset_ms` | initial elapsed time offset in ms (`+0x1c`, passed to `FUN_140783910` for type 3; unread by type 15) |
| 5 | 1 | bool | `blend` | copied to `track + 0x0c` |

## CommandPositionPath

`read FUN_1400adc00 / write FUN_1400ad8a0`, in-memory size 0x24. Body of command type 4 (`SetPositionPath`, handler `FUN_140713c00 -> FUN_140781300 -> FUN_140783910`; tick evaluator `FUN_1407813d0`). Constant-speed waypoint path (`times[i]` derived at first tick from cumulative Euclidean segment distances divided by `speed_half`); used by S2C NPC pathing and linear charges/pulls/knockbacks `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 10 | bits | `count` | number of waypoints |
| 1 | count x struct | Vector3[count] | `points` | waypoints read point by point |
| 2 | 16 | u16 | `speed_half` | IEEE-754 binary16 speed in world units/s unpacked via `FUN_1401c9770` into `track + 0x70` (`< 1e-5f` rejected by `FUN_140781300`) |
| 3 | 2 | bits | `interp_mode` | path interpolation mode (`+0x14`, passed to `FUN_140783910`) |
| 4 | 4 | bits | `path_mode` | path playback/loop mode (`+0x18`, passed to `FUN_140783910`) |
| 5 | 32 | u32 | `elapsed_offset_ms` | initial elapsed time offset in ms (`+0x1c`, passed to `FUN_140783910`) |
| 6 | 1 | bool | `blend` | copied to `track + 0x0c` |

## CommandPosition5

`read FUN_1400adec0 / write FUN_1400add60`, in-memory size 0x28. Body of command type 5 (`SetPositionSpline`, handler `FUN_140713cf0 -> FUN_140781780 -> FUN_140781860`; tick evaluator `FUN_1407814e0`). Drives a unit along a single static (`Spline2.tbl`, `< *(u32 *)(world + 0x7ab0)`) or dynamic ([0x081A](0x081A-SplineCreate.md) / [0x081B](0x081B-SplineCloneOffset.md), `>= *(u32 *)(world + 0x7ab0)`) world spline resolved via `FUN_140633cb0` (`>= 2` nodes) `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `spline2_id` | static `Spline2.tbl` or dynamic `0x081A`/`0x081B` spline ID (`track + 0x40`, resolved via `FUN_140633cb0`) `[code]` |
| 1 | 32 | f32 | `speed` | `-1.0f` uses authored `Spline2Node.frameTime` timing; `> 0.0f` overrides with constant world-units/second speed (`track + 0x44`) `[code]` |
| 2 | 32 | f32 | `start_progress` | initial normalized progress `0.0..1.0` (`track + 0x48`) `[code]` |
| 3 | struct | HalfVector3 | `offset` | world/spline offset unpacked via `FUN_1401adb90` / `FUN_1401c9770` (`track + 0x50..+0x5c`) `[code]` |
| 4 | 4 | bits | `spline_mode` | playback mode (`track + 0x60`): `0, 3, 9, 10` finish/detach at `u >= 1.0`; other values loop or ping-pong (`FUN_1407814e0`) `[code]` |
| 5 | 32 | u32 | `elapsed_offset_ms` | initial elapsed time offset in ms (`track + 0x64`) `[code]` |
| 6 | 1 | bool | `unknown_1c` | copied to `track + 0x0c` (`blend` flag in `FUN_140781780`) `[code]` |
| 7 | 1 | bool | `blend` | `+0x20` bool (unread by `FUN_140781780`) `[code][unproven]` |
| 8 | 1 | bool | `unknown_24` | `+0x24` bool (unread by `FUN_140781780`) `[code][unproven]` |

## CommandPosition6

`read FUN_1400ae180 / write FUN_1400adfd0`, in-memory size 0x3c. Body of command type 6 (`SetPositionSplineChain`, handler `FUN_140713e80 -> FUN_1407819a0 -> FUN_140781d90`). Concatenates `count` static (`Spline2.tbl`) or dynamic ([0x081A](0x081A-SplineCreate.md) / [0x081B](0x081B-SplineCloneOffset.md)) spline segments (`FUN_140633cb0`) into a single composite spline (`FUN_1407a5ba0`) and, when the unit is a `UnitVehicle` with `vehicleTypeEnum == 5` (Taxi), triggers takeoff/landing presentation states (`FUN_14045bf30(unit, 4)` / `FUN_14045bf30(unit, 3)`) at endpoint markers inserted by `FUN_1407a6e40`. See [_TAXI.md](_TAXI.md#42-spline-movement-commands-entitycommand-56--1617-codetable).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 10 | bits | `count` | number of spline segments |
| 1 | count x 32 | u32[count] | `spline2_ids` | raw block of `count x 4` bytes: ordered static `Spline2.tbl` or dynamic `0x081A`/`0x081B` spline IDs (`each >= 2` nodes) `[code]` |
| 2 | 16 | u16 | `speed_half` | IEEE-754 binary16 speed unpacked via `FUN_1401c9770` (`0xBC00` = `-1.0` authored `frameTime`; `> 0` = units/sec) |
| 3 | 32 | f32 | `start_progress` | initial normalized progress `0.0..1.0` (`track + 0x44`) |
| 4 | 32 | f32 | `start_param` | composite start parameter (`0.0f`; `track + 0x48`) |
| 5 | 32 | f32 | `end_param` | composite end parameter (`-1.0f` selects full composite length `spline + 0x48`; `track + 0x4c`) |
| 6 | struct | HalfVector3 | `offset` | world/spline offset unpacked via `FUN_1401adb90` / `FUN_1401c9770` (`track + 0x50..+0x5c`) |
| 7 | 4 | bits | `spline_mode` | playback mode (`0` = one-shot forward; `track + 0x60`) |
| 8 | 32 | u32 | `elapsed_offset_ms` | initial elapsed time offset in ms (`track + 0x68`) |
| 9 | 32 | u32 | `endpoint_flags` | low 4 bits select start/end markers `0x65`/`0x66` in `FUN_1407a6e40` (bits `0..1` takeoff, bit `2` landing; `0` = none) |
| 10 | 1 | bool | `blend` | copied to `track + 0x0c` (`FUN_1407819a0`) `[code]` |
| 11 | 1 | bool | `unknown_38` | `+0x38` bool (unread by `FUN_1407819a0`) `[code][unproven]` |

## CommandPosition7

`read FUN_1400ae470 / write FUN_1400ae300`, in-memory size 0x28. Body of command type 7 (`SetPositionBallistic`, handler `FUN_140714010 -> FUN_1407820a0`). Parabolic ballistic jump/leap/knockback arc from `start_pos` to `{end_x, end_y, end_z}` over `duration_ms` with vertical acceleration `gravity`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `end_x` | landing/destination position X (`+0x00` -> `track + 0x50`) |
| 1 | 32 | f32 | `end_y` | landing/destination position Y (`+0x04` -> `track + 0x54`) |
| 2 | 32 | f32 | `end_z` | landing/destination position Z (`+0x08` -> `track + 0x58`) |
| 3 | struct | Vector3 | `start_pos` | launch position (`+0x0c` -> `track + 0x40`) |
| 4 | 32 | u32 | `duration_ms` | total ballistic flight time in ms (`+0x18`; `track + 0x64 = cmd_time`, `track + 0x68 = cmd_time + duration_ms - elapsed_ms`) |
| 5 | 32 | f32 | `gravity` | vertical gravity scalar (`+0x1c` -> `track + 0x60`) |
| 6 | 32 | u32 | `elapsed_ms` | already-elapsed arc time in ms (`+0x20`, subtracted from `duration_ms`) |
| 7 | 1 | bool | `blend` | copied to `track + 0x0c` (see EntityCommand) |

## CommandHalfVector

`read FUN_1400ae640 / write FUN_1400ae530`, in-memory size 12. Body of command types 8, 11.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HalfVector3 | `value` | type 8: velocity; type 11: move direction. The handlers unpack each half with FUN_1401c9770 |
| 1 | 1 | bool | `blend` |  |

## CommandHalfVectorKeys

`read FUN_1400ae800 / write FUN_1400ae6d0`, in-memory size 0x24. Body of command types 9 (`FUN_140714be0 -> FUN_140782360`), 12 (`FUN_140715170 -> FUN_140782360`) `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 10 | bits | `count` | number of keys |
| 1 | count x 32 | u32[count] | `times` | raw block of count x 4 bytes |
| 2 | count x struct | HalfVector3[count] | `values` | raw block of count x 6 bytes |
| 3 | 2 | bits | `unknown_18` | curve interpolation mode (`+0x18`, passed to `FUN_140784660`) `[code]` |
| 4 | 32 | u32 | `unknown_1c` | `+0x1c` word (unread by `FUN_140782360`) `[code][unproven]` |
| 5 | 1 | bool | `blend` | copied to `track + 0x0c` (`FUN_140782360`) `[code]` |

## CommandRotation16

`read FUN_1400aea40 / write FUN_1400ae910`, in-memory size 0x1c. Body of command type 16 (`SetRotationSpline`, handler `FUN_140715570 -> FUN_1407825e0 -> FUN_1407826c0`; tick evaluator `FUN_1407822e0`). Evaluates spline tangent/facing orientation along a single static (`Spline2.tbl`) or dynamic ([0x081A](0x081A-SplineCreate.md) / [0x081B](0x081B-SplineCloneOffset.md)) spline (`FUN_140633cb0`); paired with `CommandPosition5` `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `spline2_id` | static `Spline2.tbl` or dynamic `0x081A`/`0x081B` spline ID (`track + 0x40`, resolved via `FUN_140633cb0`) `[code]` |
| 1 | 16 | u16 | `speed_half` | IEEE-754 binary16 speed unpacked via `FUN_1401c9770` (`0xBC00` = `-1.0` authored `frameTime`; `> 0` = units/sec; `track + 0x44`) `[code]` |
| 2 | 32 | f32 | `start_progress` | initial normalized progress `0.0..1.0` (`track + 0x48`) `[code]` |
| 3 | 4 | bits | `spline_mode` | playback mode (`0` = one-shot forward; `track + 0x4c`) `[code]` |
| 4 | 32 | u32 | `elapsed_offset_ms` | initial elapsed time offset in ms (`track + 0x50`) `[code]` |
| 5 | 1 | bool | `blend` | copied to `track + 0x0c` (`FUN_1407825e0`) `[code]` |
| 6 | 1 | bool | `unknown_18` | `+0x18` bool (unread by `FUN_1407825e0`) `[code][unproven]` |

## CommandRotation17

`read FUN_1400aecb0 / write FUN_1400aeb30`, in-memory size 0x30. Body of command type 17 (`SetRotationSplineChain`, handler `FUN_140715650 -> FUN_140782830 -> FUN_140782b80`). Multi-segment spline rotation counterpart to `CommandPosition6` (accepts static `Spline2.tbl` and dynamic `0x081A`/`0x081B` spline IDs via `FUN_140633cb0`) `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 10 | bits | `count` | number of spline segments |
| 1 | count x 32 | u32[count] | `spline2_ids` | raw block of `count x 4` bytes: ordered static `Spline2.tbl` or dynamic `0x081A`/`0x081B` spline IDs `[code]` |
| 2 | 16 | u16 | `speed_half` | IEEE-754 binary16 speed unpacked via `FUN_1401c9770` (`0xBC00` = `-1.0` authored `frameTime`; `> 0` = units/sec) |
| 3 | 32 | f32 | `start_progress` | initial normalized progress `0.0..1.0` (`track + 0x44`) |
| 4 | 32 | f32 | `start_param` | composite start parameter (`0.0f`; `track + 0x48`) |
| 5 | 32 | f32 | `end_param` | composite end parameter (`-1.0f` = full length; `track + 0x4c`) |
| 6 | 4 | bits | `spline_mode` | playback mode (`0` = one-shot forward; `track + 0x50`) |
| 7 | 32 | u32 | `elapsed_offset_ms` | initial elapsed time offset in ms (`track + 0x58`) |
| 8 | 32 | u32 | `endpoint_flags` | low 4 bits passed to `FUN_1407a6e40` matching `CommandPosition6` (`track + 0x54`) |
| 9 | 1 | bool | `blend` | copied to `track + 0x0c` (`FUN_140782830`) `[code]` |

## CommandRotationUnit

`read FUN_14007c340 / write FUN_14007aea0`, in-memory size 8. Body of command type 18 (`SetRotationUnit`, handler `FUN_140715730`). Dynamically faces a target unit (`track + 0x38`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `target_unit_id` | world `unit_id` to face (`+0x00` -> `track + 0x38`; `0` = none) |
| 1 | 1 | bool | `blend` | copied to `track + 0x0c` |

## CommandRotation20

`read FUN_1400aef30 / write FUN_1400aee00`, in-memory size 0x1c. Body of command type 20 (`SetRotationTimed`, handler `FUN_1407158d0 -> FUN_140782ea0`). Timed/interpolated yaw/rotation turn; emitted locally by `FUN_14039fff0` during `ForcedMove` ground slides with a non-zero yaw offset.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `x` | target rotation vector X (`+0x00` -> `track + 0x38`, built via `FUN_1401b3170`) |
| 1 | 32 | f32 | `y` | target rotation vector Y (`+0x04` -> `track + 0x3c`) |
| 2 | 32 | f32 | `z` | target rotation vector Z (`+0x08` -> `track + 0x40`) |
| 3 | 32 | u32 | `duration_ms` | rotation duration in ms (`+0x0c`; `track + 0x4c = start_time + duration_ms`) |
| 4 | 16 | u16 | `speed_half` | IEEE-754 binary16 angular speed unpacked via `FUN_1401c9770` into `track + 0x44` (`+0x10`) |
| 5 | 32 | u32 | `elapsed_ms` | initial elapsed offset in ms (`+0x14`; `track + 0x48 = cmd_time - elapsed_ms`) |
| 6 | 1 | bool | `blend` | copied to `track + 0x0c` (`+0x18`) |

## CommandHalf

`read FUN_1400af0e0 / write FUN_1400af000`, in-memory size 8. Body of command type 22.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `value` | half float (unpacked with FUN_1401c9770 by FUN_140715f60) |
| 1 | 1 | bool | `blend` |  |

## CommandHalfKeys

`read FUN_1400af480 / write FUN_1400af180`, in-memory size 0x24. Body of command type 23 (`FUN_140716080 -> FUN_140783090 -> FUN_140786120`) `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | bits | `count` | number of keys |
| 1 | count x 32 | u32[count] | `times` | raw block of count x 4 bytes |
| 2 | count x struct | Half[count] | `values` | read one 16-bit value at a time |
| 3 | 2 | bits | `unknown_18` | curve interpolation mode (`+0x18`, passed to `FUN_140786120`) `[code]` |
| 4 | 32 | u32 | `unknown_1c` | `+0x1c` word (unread by `FUN_140783090`) `[code][unproven]` |
| 5 | 1 | bool | `blend` | copied to `track + 0x0c` (`FUN_140783090`) `[code]` |

## CommandU32Keys

`read FUN_1400af6c0 / write FUN_1400af5d0`, in-memory size 0x1c. Body of command types 25 (`SetStateKeys`, `FUN_1407164d0 -> FUN_140786b60`; emitted alongside `SetPositionKeys` by `FUN_1407bbf40 -> FUN_14079a880`), 28 (`SetModeKeys`, `FUN_1407167b0 -> FUN_140786b60`) `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | bits | `count` | number of keys |
| 1 | count x 32 | u32[count] | `times` | raw block of count x 4 bytes (clock-mapped in `FUN_140786b60` when an estimator is provided) `[code]` |
| 2 | count x 32 | u32[count] | `values` | raw block of count x 4 bytes |
| 3 | 32 | u32 | `unknown_18` | initial elapsed time offset in ms (`+0x18`, stored at `curve + 0x30` in `FUN_140786b60`; `0` when emitted by `FUN_14079a880`) `[code]` |

## SpellTargetInfo

`read FUN_140094aa0`, in-memory size 0x18. One unit a spell affects. Carried by 0x07F4 (`targets`) and 0x0818. The client turns it into a target node of the cast (`FUN_14053d680` -> `FUN_140717990`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | the unit (`+0x00` -> `node+0x40`); an unknown ID skips the entry `[code]` |
| 1 | 8 | u8 | `unknown_4` | stored at `node+0x44` (`+0x04`); no client reader found `[code][unproven]` |
| 2 | 8 | u8 | `flags` | stored at `node+0x54` (`+0x05`); bit `2` (`0x04`) gates **secondary-target (`Spell4Visual.targetTypeFlags & 0x04`, `target_bucket = 2`)** impact/aura visuals on this unit in both [0x07F4](0x07F4-SpellGo.md) (`FUN_140541130`) and [0x0818](0x0818-SpellTargetAdded.md) (`FUN_14053f710` -> `FUN_140543630`), and `FUN_1405d77a0` passes `node+0x54` to model attachment lookup `vtable+0x1b0` (primary-target `targetTypeFlags & 0x02` visuals in `0x07F4` instead match `unit_id == cast->target_unit_id` without checking `0x04`; see [spell-visuals-and-beams.md](../rules/spell-visuals-and-beams.md)); other bits `[unproven]` `[code][table]` |
| 3 | 16 | u16 | `stack_count` | `node+0x50` (`+0x06`): stack count of the buff entry this target gets (`nCount` of `unit:GetBuffs()`) `[code][lua]` |
| 4 | 4 | bits | `hit_kind` | `node+0x58` (`+0x08`, `Spell4HitResults.tbl` ID). `1` marks a normal/primary hit (selects `stage_key = 4` primary-hit visuals in `FUN_140541130` / `FUN_14053f710`, and records combat events `6` / `2` via `FUN_14039c720`); other values `[unproven]` `[code][table]` |
| 5 | 8 | u8 | `effect_count` | number of `SpellEffectInfo` records (`+0x0c`) `[code]` |
| 6 | effect_count x struct | SpellEffectInfo[effect_count] | `effects` | effects applied to this unit (`+0x10`) `[code]` |

Buff entry: after the effects are applied the node creates the unit's buff entry (0x60 bytes, list unit+0x15f0) unless the spell hides it: spell info +0x10C bit 0 = never, bit 1 = not on the caster, bit 2 = not on the primary target, bit 3 = only on caster and primary target; and unless the spell has no duration (no effect duration and no `Spell4.spellDuration` object). The entry holds the spell id (+0x50), target (+0x54), caster (+0x58), count (+0x1c), start and duration (+0x20 / +0x24), the icon name (+0x38, from the spell's visual row), and class flags (+0x14: 1 = beneficial when spell info +0x10C has bit 0x4000000, else 2 = harmful). `unit:GetBuffs()` (FUN_1406538a0) returns `arBeneficial` and `arHarmful` built from these entries (`idBuff`, `splEffect`, `fTimeRemaining`, `nCount`). An existing entry for the same spell and caster is reused and its count increased.

## SpellEffectInfo

`read FUN_140094890`, in-memory size 0x50 (body at +0x18). One effect of a spell on one unit. The client creates an effect object for it (`FUN_140718120`: class chosen by the `Spell4Effects` effect type; common init `FUN_1405d6880`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 19 | bits | `spell4_effect_id` | `Spell4Effects.tbl` row (`+0x00`, `FUN_1404e1c50`); an unknown ID fails the entry `[code][table]` |
| 1 | 32 | u32 | `effect_instance_id` | server's ID for this effect instance (`+0x04` -> `effect+0x64`); referenced by `0x07F5`, `0x07F7`, `0x0812`, `0x087F`, and `0x0880` `[code]` |
| 2 | 32 | u32 | `delay_ms` | time before the effect applies (`+0x08` -> `effect+0x68` / `effect+0xb8`); `0` = apply immediately (`effect` `vtable+0x10` runs inside `FUN_1405d6880`) `[code]` |
| 3 | 32 | u32 | `duration_ms` | time until the effect ends from now (`+0x0c` -> `effect+0x6c`); `0` = use table duration (`vtable+0x48`) plus `delay_ms`; longest effect duration becomes the buff entry's duration `[code]` |
| 4 | 2 | bits | `body_type` | `0` or `1` (`+0x10`); `FUN_140094890` rejects `2` and `3` `[code]` |
| 5 | union | SpellEffectBody[body_type] | `body` | chosen by `body_type` (`+0x18`, reader table `0x140c1eb88`) `[code]` |

| type | body struct | name | read |
|---|---|---|---|
| 0 | SpellEffectFlag | `None` | FUN_1400853f0 |
| 1 | DamageDescription | `Damage` | FUN_1400946c0 |

## SpellEffectFlag

`read FUN_1400853f0`, in-memory size 1. Body of a `SpellEffectInfo` that carries no damage/heal numbers.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `unknown_0` | 1-bit dummy read into a `u8` (`FUN_14006be30(..., 1)`); unread by client `[code][unproven]` |

## UnitActiveSpell

`read FUN_140094bf0`, in-memory size 0x40. Entry of [0x0262](0x0262-RegisterWorldUnit.md) `entries_c8` (`count_c0` = 9-bit count at `pkt+0xc0`). Carries already-active auras, buffs, persistent proxy spells, and in-progress casts on a newly registered unit for initial and late AOI viewers. Applied in `FUN_140456960` (`0x140457b39`) -> `FUN_140458fe0(unit, entries_c8, count_c0)` -> `FUN_140561780` + `FUN_14053da80`, and queued into `unit+0x16d8` (`FUN_140480ed0`) so `CUnit::Update` (`FUN_140459330`) replays stage-`2` `SpellGo` visuals (`FUN_140541130(cast, 2, ...)`) on the first frame after `unit+0x16e8` (`IModel*`) finishes loading (see [spell-visuals-and-beams.md](../rules/spell-visuals-and-beams.md)) `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `caster_unit_id` | casting unit ID (`+0x00` -> `cast+0x154`) `[code]` |
| 1 | 32 | u32 | `target_unit_id` | primary target unit ID (`+0x04` -> `cast+0x158`); **must** equal the unit's own `unit_id` (not `0`) for single-target self-auras with `Spell4Visual.targetTypeFlags & 0x02` (such as *Static Barrier* `26613`), matching `targets[i].unit_id` `[code][table]` |
| 2 | 32 | u32 | `casting_id` | non-zero server cast ID (`+0x08` -> `cast+0x5c`, inserted into `DAT_140c65b70+0x7a0`); referenced later by [0x0811](0x0811-SpellTargetsRemoved.md) / [0x07FE](0x07FE-SpellFinish.md) on aura removal (do **not** re-send [0x07FF](0x07FF-SpellStart.md) / [0x07F4](0x07F4-SpellGo.md) for this `casting_id`) `[code]` |
| 3 | 18 | bits | `spell4_id` | `Spell4.tbl` row ID (`+0x0c` -> `cast+0x130`, resolving `spell4VisualGroupId` into `cast+0x348`) `[code][table]` |
| 4 | 1 | bool | `is_casting` | cast phase (`+0x10`): `0` = already executing / active aura (`cast+0x150 = 3`), `1` = cast in progress (`cast+0x150 = 2`; pair with `0x0262.active_casting_id = casting_id` at `pkt+0xd0` to show the cast bar via `FUN_1404697a0` -> `unit+0x1600`). Note: `FUN_140458fe0` never runs `FUN_140540c10` (`stageType == 1` / `castStage == 1` beams), and queues `FUN_140541130` (`stageType == 2`) whenever `cast+0x348 != 0` `[code]` |
| 5 | 32 | u32 | `target_count` | number of `SpellTargetInfo` records (`+0x14`; truncated to `u8` when cloned into the `unit+0x16d8` visual replay entry, so keep `<= 255`) `[code]` |
| 6 | target_count x struct | SpellTargetInfo[target_count] | `targets` | affected units, stack counts, and `SpellEffectInfo` entries (`+0x18`, read by `FUN_140094aa0`; `FUN_14053da80` attaches `CBuff`/`CSpellEffect` nodes only for `targets[i].unit_id` already registered in `world`, which includes the `0x0262` unit itself) `[code]` |
| 7 | 8 | u8 | `position_a_count` | number of `SpellPositionA` records (`+0x20`) `[code]` |
| 8 | position_a_count x struct | SpellPositionA[position_a_count] | `positions_a` | unit/world placement records (`+0x28` -> `cast+0x350` and cloned into `unit+0x16d8`, read by `FUN_140094970`) `[code]` |
| 9 | 8 | u8 | `position_b_count` | number of `SpellPositionB` records (`+0x30`) `[code]` |
| 10 | position_b_count x struct | SpellPositionB[position_b_count] | `positions_b` | `(telegraph_damage_id, unit_id)` placement records (`+0x38` -> `cast+0x370`, read by `FUN_140094a00`) `[code]` |

## DamageDescription

`read FUN_1400946c0`, in-memory size 0x38. The numbers of one damage or heal result. Carried by `SpellEffectInfo` (body type `1`), `0x07F6`, and `0x07F8`. Names match the Lua keys derived by `DamageOrHealingDone` (`FUN_140429630`), `CombatLogDamage` (`FUN_14060bd50`), `CombatLogHeal` (`FUN_14060dd20`), and `CombatLogReflect` (`FUN_14060c810`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `raw_damage` | Lua `nRawDamage`: pre-mitigation amount, and numerator of the display scale (`+0x00`) `[code][lua]` |
| 1 | 32 | u32 | `raw_scaled_damage` | when non-zero, target has flag `0x08` at `unit+0x24`, and `DAT_140c4e050` is off, displayed amounts are scaled by `raw_damage / raw_scaled_damage` (`+0x04`, `FUN_140563ad0`, `FUN_140563dc0`) `[code][inferred]` |
| 2 | 32 | u32 | `absorbed_amount` | Lua `nAbsorptionAmount` / `nAbsorption` (`+0x08`) `[code][lua]` |
| 3 | 32 | u32 | `shield_absorbed_amount` | Lua `nShieldDamaged` / `nShield` (`+0x0c`) `[code][lua]` |
| 4 | 32 | u32 | `adjusted_damage` | Lua `nDamage`: floater health/heal amount (`+0x10`; `CombatLogDamage.nDamageAmount` is `adjusted_damage - overkill_amount`; gib test compares against max health) `[code][lua]` |
| 5 | 32 | u32 | `overkill_amount` | Lua `nOverKill` / `nOverheal` (`+0x14`) `[code][lua]` |
| 6 | 32 | u32 | `glance_amount` | Lua `nGlanceAmount` (`+0x18`) `[code][lua]` |
| 7 | 1 | bool | `killed_target` | Lua `bTargetKilled` (`+0x1c`); triggers kill VO and, on critical kills above threshold, `UnitGibbed` (`FUN_1405d79f0`) `[code][lua]` |
| 8 | 4 | bits | `combat_result` | `GameLib.CodeEnumCombatResult` (`+0x20`): `0` Avoid (suppresses floater), `1` Critical (`bCritical = true`), `2` Hit, `3` NeedsTelegraphEvaluation, `4` OutsideTelegraph, `5` OutsideTelegraphInvalid, `6` InsideTelegraph, `7` NeedsHitResultCalc `[code][lua]` |
| 9 | 3 | bits | `damage_type` | `GameLib.CodeEnumDamageType` (`+0x24`): `1` Physical, `2` Tech, `3` Magic, `4` Heal, `5` HealShields, `6` Fall, `7` Suffocate (heal effects `10` and `0x76` pass `4` and `5` directly) `[code][lua]` |
| 10 | 8 | u8 | `component_count` | number of `DamageComponent` multi-hit records (`+0x28`) `[code]` |
| 11 | component_count x struct | DamageComponent[component_count] | `components` | multi-hit / multi-heal sub-results (`+0x30`; `FUN_140567380` clones `components[0]` when `component_count != 0`, and `FUN_140563dc0` emits `CombatLogMultiHit` / `CombatLogMultiHeal` / `CombatLogDeflect` + multi-hit floater) `[code][lua]` |

A deflect, as the UI sees it, is not a `combat_result` value: the combat log has its own entry kind for it (0x0247 kind 17, `CombatLogDeflect`) and the miss floater comes from 0x07FB.

## DamageComponent

`read FUN_1400945e0`, fixed 227 bits (`0xe3`), in-memory size 0x20. Multi-hit / multi-heal entry of `DamageDescription.components`, cloned by `FUN_140567380` (note: client only clones `components[0]` when `component_count != 0`) and dispatched by `FUN_140563dc0` into `CombatLogMultiHit` (`FUN_14060cbd0`), `CombatLogMultiHeal` (`FUN_14060df10`), `CombatLogDeflect` (`bMultiHit = 1`), and multi-hit floaters. Resolved 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `raw_damage` | Lua `nRawDamage` in `CombatLogMultiHit` (`+0x00`, `FUN_14060cbd0`) `[code][lua]` |
| 1 | 32 | u32 | `adjusted_amount` | Lua `nDamageAmount` in `CombatLogMultiHit` and `nHealAmount` in `CombatLogMultiHeal` (`+0x04`, `FUN_14060df10`); clamped to missing shield in `FUN_1405d8350` for `Spell4Effects` type `0x76` `[code][lua]` |
| 2 | 32 | u32 | `overheal_amount` | Lua `nOverheal` in `CombatLogMultiHeal` (`+0x08`, `FUN_140563dc0` -> `FUN_14060df10`); copied by `FUN_140567380`, unused on damage multi-hits `[code][lua]` |
| 3 | 32 | u32 | `absorbed_amount` | Lua `nAbsorption` in `CombatLogMultiHit` and `CombatLogMultiHeal` (`+0x0c`) `[code][lua]` |
| 4 | 32 | u32 | `shield_absorbed_amount` | Lua `nShield` in `CombatLogMultiHit` (`+0x10`) `[code][lua]` |
| 5 | 32 | u32 | `glance_amount` | Lua `nGlanceAmount` in `CombatLogMultiHit` (`+0x14`) `[code][lua]` |
| 6 | 32 | u32 | `overkill_amount` | Lua `nOverKill` slot in `CombatLogMultiHit` (`+0x18`; client quirk: `FUN_140567380` omits copying `src+0x18`, leaving the cloned word `0`) `[code][lua]` |
| 7 | 3 | bits | `multi_hit_result` | 3-bit multi-hit outcome (`+0x1c`, NOT `damage_type`; `eDamageType` comes from parent `DamageDescription.damage_type`): in `FUN_140563dc0`, `2` -> `Hit` (`eCombatResult = 2`), `3` -> `Critical` (`eCombatResult = 1`), any other value -> `CombatLogDeflect` (`bMultiHit = 1`) on damage or `Avoid` (`0`) on heal `[code][lua]` |

## SpellPositionA

`read FUN_140094970`, in-memory size 0x1c. Placement record in `0x07FF`, `0x07FD`, and `0x07F4`; stored in the cast's RB-tree at `cast+0x350` (`FUN_14054dd00`, keyed by `unit_id`). Consumed by `FUN_140546e60` (`0x1405479f0..0x140547bf5`) to anchor `TelegraphDamage` rows with `(telegraphDamageFlags & 0x1000) != 0` (and as unit filter for `& 0x4000`), by `FUN_140543630` / `FUN_140545d40` for visual placement, and by the `0x0818` handler (`FUN_14053f710`). See [telegraphs.md](../rules/telegraphs.md#3-the-four-client-telegraph-anchoring-modes-codetable).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | unit ID keying the entry in `cast+0x350` (`+0x00`) `[code]` |
| 1 | 8 | u8 | `flags` | unit role mask (`+0x04`): bits `0..2` match `TelegraphDamage.targetTypeFlags` (`0x01` = caster, `0x02` = primary target [also matched when `targetTypeFlags == 0`], `0x04` = secondary hit target, `FUN_140546e60`); bit `2` (`0x04`) also plays impact visuals on `unit_id` when a target is added in `0x0818` (`FUN_14053f710`); bits `3..7` `[unproven]` `[code][table]` |
| 2 | struct | Vector3 | `position` | world placement position (`+0x08..+0x13` -> `tel+0x60` in `FUN_140549e10`, and fallback origin in `FUN_140545d40` when `unit_id` is absent) `[code]` |
| 3 | 32 | f32 | `yaw` | world placement yaw in radians (`+0x14` -> `tel+0x70` in `FUN_140549e10` when `telegraphDamageFlags & 0x1000`) `[code]` |
| 4 | 32 | u32 | `unknown_18` | the unit `position` is relative to, `0` for the world (`+0x18`): a world model placed at the entry has it as its anchor, whose matrix carries the position each frame (`FUN_140543630` case 6, `FUN_14071e3f0`; [spell-animation.md](../rules/spell-animation.md) §6). Also stored at `tel+0x7c` (`FUN_140549e10`) and passed as final argument of `FUN_140543630` -> `FUN_140545d40` -> `FUN_1406008c0` when `unit_id` is not in the world `[code]` |

## SpellPositionB

`read FUN_140094a00`, in-memory size 0x20. Per-telegraph placement record keyed by `(telegraph_damage_id, unit_id)`; stored in the cast's RB-tree at `cast+0x370` (`FUN_14054ddc0`). Consumed by `FUN_140546e60` (`0x140547280..0x140547815`) to anchor `TelegraphDamage` rows with `(telegraphDamageFlags & 0x4000) != 0` (see [telegraphs.md](../rules/telegraphs.md#3-the-four-client-telegraph-anchoring-modes-codetable)).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | bits | `telegraph_damage_id` | `TelegraphDamage.tbl` row ID (`+0x00`, first half of `cast+0x370` RB-tree key, matched against `*puVar24` in `FUN_140546e60`) `[code][table]` |
| 1 | 32 | u32 | `unit_id` | second half of `cast+0x370` RB-tree key (`+0x04`): `0` when `TelegraphDamage.targetTypeFlags & 0x08` (`0x1405472a7`), or the matching `SpellPositionA.unit_id` (`0x140547665`) `[code][table]` |
| 2 | 8 | u8 | `flags` | placement flags (`+0x08`, unread by `FUN_140546e60`) `[code][unproven]` |
| 3 | struct | Vector3 | `position` | world placement position (`+0x0c..+0x17` -> `tel+0x60` in `FUN_140549e10` when `telegraphDamageFlags & 0x4000`) `[code]` |
| 4 | 32 | f32 | `yaw` | world placement yaw in radians (`+0x18` -> `tel+0x70` in `FUN_140549e10` when `telegraphDamageFlags & 0x4000`) `[code]` |
| 5 | 32 | u32 | `unknown_1c` | stored at `tel+0x7c` (`FUN_140549e10` on `targetTypeFlags & 0x08`; `+0x1c`) `[code][unproven]` |

## SpellMissileInfo

`read FUN_140095340`, fixed 257 bits (`0x101`), in-memory size 0x24. Entry of `0x07F4` `missiles`; consumed by `FUN_1405450f0` to spawn `Spell4ClientMissile.tbl` missiles of type 0 via `FUN_1406008c0` (no `castStage` test; corrected 2026-12-21, see [spell-visuals-and-beams.md §6.2.1](../rules/spell-visuals-and-beams.md)). Resolved 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `source_x` | missile origin world X (`+0x00`, `FUN_14006c1c0`; swapped with `target_position` when `Spell4ClientMissile.originUnitEnum != 0`) `[code][table]` |
| 1 | 32 | f32 | `source_y` | missile origin world Y (`+0x04`, `FUN_14006c1c0`) `[code][table]` |
| 2 | 32 | f32 | `source_z` | missile origin world Z (`+0x08`, `FUN_14006c1c0`) `[code][table]` |
| 3 | 32 | u32 | `delay_offset_ms` | with `Spell4ClientMissile.clientDelay` (`row+0x48`) added, how long the missile takes from its start to its target, ms (`+0x0c`); it starts after `clientDelay` alone (corrected 2026-12-23, [spell-visuals-and-beams.md §6.2.1](../rules/spell-visuals-and-beams.md)) `[code][table]` |
| 4 | 32 | u32 | `target_unit_id` | missile target unit ID (`+0x10`; swapped with `cast->caster_unit_id` when `originUnitEnum != 0`) `[code][table]` |
| 5 | struct | Vector3 | `target_position` | missile destination world position (`+0x14..+0x1f`, `FUN_1400a8a30`) `[code][table]` |
| 6 | 1 | bool | `force_spawn` | when non-zero, spawns the row whatever its `targetFlags` (`+0x20`; corrected 2026-12-21) `[code]` |

## SpellTargetResult

`read inline in FUN_1400956e0`, in-memory size 12. Entry of `0x07FB` (`FUN_14053f090`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`) `[code]` |
| 1 | 4 | bits | `result` | `0` shows the miss floater (`0x3030`) via `FUN_140542a30` and records combat events `1` / `4` via `FUN_14039c720`; non-zero values format `0x302F` (`+0x04`, non-zero enum values `[unproven]`) `[code]` |
| 2 | 32 | u32 | `unknown_8` | unread by `FUN_14053f090` (`+0x08`) `[code][unproven]` |

## SpellTargetValue

`read FUN_140080bf0`, in-memory size 12 (three 32-bit reads). Entry of `0x0810` (`FUN_1405a5980`) and `0x080F` (`FUN_1405a5a10`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active cast ID (`+0x00`) `[code]` |
| 1 | 32 | u32 | `target_unit_id` | target node unit ID (`+0x04` -> `node+0x40`) `[code]` |
| 2 | 32 | u32 | `value` | in `0x0810`: new stack count (`(u16)value` passed to `FUN_1407188d0`) `[code]`; in `0x080F`: unread by `FUN_1405a5a10` / `FUN_140718980` (`+0x08`) `[code][unproven]` |

## AbilityBookEntry

`read inline in FUN_14008eda0`, in-memory size 8. Entry of 0x01A0.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_base_id` | the ability (`Spell4Base.tbl` row; key of the ability map at `world+0xaa8`) `[code][table]` |
| 1 | 4 | bits | `tier` | tier of the ability in `spec_index`: `0` = unlocked in the Ability Book (`bIsActive = false`) and **not** active on the LAS (`FUN_1407a1440` resolves `Spell4Tier.tierIndex = 1` only for preview/tooltip `splObject`); `1..9` = active in `spec_index` at tier `1..9` (`1` = base active tier spending `0` points, `2..9` = spends `1..8` tier points) `[code][table]` |
| 2 | 3 | bits | `spec_index` | which spec (`0..3`) the tier belongs to `[code]` |

## ActionSetEntry

`read inline in FUN_14008da70`, in-memory size 16. Entry of 0x019D.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `shortcut_type` | shortcut class passed to `FUN_1403c1bf0`: `0` empty, `1` `Item2.tbl` item, `2` macro, `3` `GCBar` (`0..35`), `4` LAS `Spell4Base` ability, `6` player bar `Spell4`, `7` vehicle bar `Spell4`, `10` unit/pet bar `Spell4`, `11` unit pet command (`0..2`), `12` pet command (`0..2`), `13` tier-1 `Spell4Base` ability (`5, 8, 9, 14, 15` -> `NULL`) |
| 1 | struct | ItemLocation | `location` | where the slot is; `location.slot` is the slot index 0..0x2F |
| 2 | 32 | u32 | `object_id` | what is in the slot (`Item2.tbl` ID for `1`, macro ID for `2`, `GCBar` index for `3`, `Spell4Base.tbl` ID for `4`/`13`, `Spell4.tbl` ID for `6`/`7`/`10`, command `0..2` for `11`/`12`) |

## ItemLocation

`read FUN_14008da10 / write FUN_1400a8c80`, in-memory size 8. A (container, index) pair. Container enum as initialized at `world+0xA0` (`FUN_1403faa60`), looked up by `FUN_1403ac780`, and resized by `FUN_1403d2e10` / `FUN_1400062c0` (see [_BANK.md](_BANK.md)).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 9 | bits | `location` | container. **0 = equipped** (derived: `PlayerEquippedItemChanged` fires only for it, 31 slots), **1 = inventory** (derived: base 16, max 96, active = `16 + sum(slot 17..20 bagSlots)`; `GameLib.SwapBagItems` / `GetBagItem`), **2 = character bank** (derived: base 32, max 232, active = `32 + sum(slot 21..30 bagSlots)`; `Unit:GetBankItems` `FUN_14065d040`, `BagWindow` `IsBank="1"` `FUN_1406d5a40`), **4 = ability list** (derived: 0x0111 with it adds an ability and fires `AbilityBookChange`), 5 = candidate tradeskill bag (`world+0x130`, 96 slots; the bag window treats 5 as 1), **8 = housing mannequin** (derived: 85 = `5 * 17` slots, `FUN_1406dd860`), **9 = costumes** (derived: 204 = `12 * 17` slots, `FUN_1403b11b0`), **10 = shared realm bank** (derived: base 20, max 250, active = `count(Entitlement 74) > 0 ? 20 + 10 * count(Entitlement 75) : 0`; `BagWindow` `IsSharedRealmBank="1"` `FUN_1406d5a40`), **300 = none** (with slot 0xFFFFFFFF). The client refuses to send anything at or above 300 as a source |
| 1 | 32 | u32 | `slot` | 0-based index inside the container (must fit in `0..255` for containers carried in 16-bit `inventory_id` messages 0x0568 / 0x0569). For location 0 the equipment slot (`GameLib.CodeEnumEquippedItems`, table 0x140c36d50): 0 Chest, 1 Legs, 2 Head, 3 Shoulder, 4 Feet, 5 Hands, 6 WeaponTool, 7 WeaponAttachment, 8 System, 9 Augment, 10 Implant, 11 Gadget, 15 Shields, 16 WeaponPrimary, 17..20 Bag0..Bag3, 21..30 BankBag0..BankBag9 (the client rejects slot 31 and up). For locations 1, 2, 10 the 0-based position in the combined container space |

Action-set entries (0x019D) use the same pair for a bar slot.

## UnitPropertyValue

`read FUN_1400961d0`, fixed 72 bits (`0x48`), in-memory size 12. Entry of `0x093A`; applied by `FUN_140466a90` and exposed by `Unit:GetUnitProperty` (`FUN_140651400`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | bits | `property` | `UnitProperty2.tbl` row ID (`+0x00`, `< 0xC5` = `0..196` accepted by `FUN_140466a90`; Lua `idProperty`) `[code][table][lua]` |
| 1 | 32 | f32 | `base_value` | base value before modifiers (`+0x04` -> `unit + 0x5c0 + property * 8`; Lua `fBase` in `FUN_140651400`) `[code][lua]` |
| 2 | 32 | f32 | `value` | effective value (`+0x08` -> `unit + 0x5c4 + property * 8`; Lua `fValue` in `FUN_140651400`) `[code][lua]` |

## CombatLogSpellHeader

`read FUN_14009f0a0`, in-memory size 0x10. The caster / target / spell / result block that ends most 0x0247 bodies (it is read **last**, after the body's own fields); alone it is the whole body of kinds 10, 18 and 21 (`read FUN_14009f4f0`, a tail call). `FUN_14060b380` turns it into the Lua keys named below.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `caster_unit_id` | Lua `unitCaster`; the client adds `unitCasterOwner` itself when that unit has an owner |
| 1 | 32 | u32 | `target_unit_id` | Lua `unitTarget` (and `unitTargetOwner`) |
| 2 | 18 | bits | `spell_id` | Lua `splCallingSpell`: the spell object for this id (FUN_1403d3470); 18 bits is the width of the spell row ids in the cast messages |
| 3 | 4 | bits | `combat_result` | Lua `eCombatResult` = `GameLib.CodeEnumCombatResult`: 0 Avoid, 1 Critical, 2 Hit, 3 NeedsTelegraphEvaluation, 4 OutsideTelegraph, 5 OutsideTelegraphInvalid, 6 InsideTelegraph, 7 NeedsHitResultCalc (client default when not set: 8) |

## CombatLogAmount

`read FUN_14009f120`, in-memory size 0x14. Body of 0x0247 kinds 0 (`CombatLogAbsorption`), 14 (`CombatLogModifyInterruptArmor`) and 35 (`CombatLogHealingAbsorption`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `amount` | Lua `nAmount`: kind 0 the absorb amount granted, kind 14 the interrupt armor change, kind 35 the healing absorption |
| 1 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogCCState

`read FUN_14009f170`, in-memory size 0x24. Body of 0x0247 kind 1 (`CombatLogCCState`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `cc_state` | Lua `eState` (`Unit.CodeEnumCCState`): crowd-control state id; must be below 28 with a row in the client's state table, whose name becomes `strState` |
| 1 | 1 | bool | `removed` | Lua `bRemoved`: 1 = the state ended, 0 = it was applied |
| 2 | 32 | u32 | `interrupt_armor_hit` | Lua `nInterruptArmorHit`: interrupt armor the spell removed |
| 3 | 4 | bits | `cc_result` | Lua `eResult` (`CombatFloater.CodeEnumCCStateApplyRulesResult`, registered at `0x140753940`): `0` Ok, `1` InvalidCCState, `2` NoTargetSpecified, `3` Target_Immune, `4` Target_InfiniteInterruptArmor, `5` Target_InterruptArmorReduced, `6` Target_InterruptArmorBlocked, `7` Stacking_DoesNotStack, `8` Stacking_ShorterDuration, `9` DiminishingReturns_TriggerCap `[code]` |
| 4 | 14 | bits | `diminishing_returns_id` | row of the client table `CCStateDiminishingReturns` (FUN_1401eede0); its text becomes Lua `strTriggerCapCategory` |
| 5 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogCCStateBreak

`read FUN_14009f220`, in-memory size 8. Body of 0x0247 kind 2 (`CombatLogCCStateBreak`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster`: the unit that broke out |
| 1 | 5 | bits | `cc_state` | Lua `eState`; `strState` is that state's name (client default when not set: 0x1C) |

## CombatLogDamage

`read FUN_14009f280`, in-memory size 0x3C. Body of 0x0247 kinds 3 (`CombatLogDamage`), 4 (`CombatLogDamageShields`), 6 (`CombatLogMultiHit`) and 7 (`CombatLogMultiHitShields`). Kinds 6 and 7 use the Lua spellings `nOverKill` and `btargetVulnerable` and do not pass `effect_type` on.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `damage` | Lua `nDamageAmount`: damage done to health |
| 1 | 32 | u32 | `raw_damage` | Lua `nRawDamage`; no UI Lua reads it, so its exact meaning is not shown by the client (by name: the amount before mitigation) |
| 2 | 32 | u32 | `shield` | Lua `nShield`: part taken by the shield |
| 3 | 32 | u32 | `absorption` | Lua `nAbsorption`: part taken by an absorb effect |
| 4 | 32 | u32 | `overkill` | Lua `nOverkill`: damage beyond the target's remaining health |
| 5 | 32 | u32 | `glance` | Lua `nGlanceAmount`: amount lost to a glancing blow (the log adds a "glancing" clause when above 0) |
| 6 | 1 | bool | `target_vulnerable` | Lua `bTargetVulnerable` |
| 7 | 1 | bool | `target_killed` | Lua `bTargetKilled`: the log prints an extra "killed" line |
| 8 | 1 | bool | `periodic` | Lua `bPeriodic`: damage-over-time tick |
| 9 | 3 | bits | `damage_type` | Lua `eDamageType` = `GameLib.CodeEnumDamageType`: 1 Physical, 2 Tech, 3 Magic, 4 Heal, 5 HealShields, 6 Fall, 7 Suffocate |
| 10 | 8 | bits | `effect_type` | Lua `eEffectType` (`Spell.CodeEnumSpellEffectType`), kinds 3 and 4 only |
| 11 | struct | CombatLogSpellHeader | `header` | kind 3 has a header quirk, see 0x0247 |

## CombatLogReflect

`read FUN_14009f3c0`, in-memory size 0x38. Body of 0x0247 kind 5 (`CombatLogReflect`): the damage body without `target_vulnerable`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `damage` | Lua `nDamageAmount` |
| 1 | 32 | u32 | `raw_damage` | Lua `nRawDamage` |
| 2 | 32 | u32 | `shield` | Lua `nShield` |
| 3 | 32 | u32 | `absorption` | Lua `nAbsorption` |
| 4 | 32 | u32 | `overkill` | Lua `nOverKill` |
| 5 | 32 | u32 | `glance` | Lua `nGlanceAmount` |
| 6 | 1 | bool | `target_killed` | Lua `bTargetKilled` |
| 7 | 1 | bool | `unknown_1c` | never read by the handler; by position the `periodic` flag |
| 8 | 3 | bits | `damage_type` | Lua `eDamageType` |
| 9 | 8 | bits | `effect_type` | Lua `eEffectType` |
| 10 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogFallingDamage

`read FUN_14007a040`, in-memory size 8. Body of 0x0247 kind 8 (`CombatLogFallingDamage`). The emitter adds `bTargetKilled` from the unit's own state.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster`: the unit that fell |
| 1 | 32 | u32 | `damage` | Lua `nDamageAmount` |

## CombatLogLifeSteal

`read FUN_140080bf0`, in-memory size 12. Body of 0x0247 kind 9 (`CombatLogLifeSteal`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster`: the unit that gained the health |
| 1 | 32 | u32 | `health_stolen` | Lua `nHealthStolen` |
| 2 | 32 | u32 | `absorption` | Lua `nAbsorption` |

## CombatLogDispel

`read FUN_14009f500`, in-memory size 0x1C, emitter `FUN_14060db10`. Body of 0x0247 kind 11 (`CombatLogDispel`; see [dispels.md](../rules/dispels.md)). `FloatText.lua` does not listen to `CombatLogDispel`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `removes_single_instance` | Lua `bRemovesSingleInstance` (`0x140b269f0`; `LuaDocData/data.xml` has a typo `bRemoveSingleInstance`): when `1`, `CombatLog.lua` uses `CombatLog_DispelMultiple` (`$+(5)` pluralized with `nInstancesRemoved`); when `0`, uses `CombatLog_DispelSingle` (`$5n` spell name only) |
| 1 | 32 | u32 | `instances_removed` | Lua `nInstancesRemoved`: stack/instance count removed |
| 2 | 18 | bits | `removed_spell_id` | Lua `splRemovedSpell`: `Spell4.tbl` ID of the buff/debuff that was dispelled (`header.spell_id` is the cleanse/purge `splCallingSpell`) |
| 3 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogHeal

`read FUN_14009f580`, in-memory size 0x20. Body of 0x0247 kinds 12 (`CombatLogHeal`) and 13 (`CombatLogMultiHeal`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `heal` | Lua `nHealAmount`: health restored, without overheal |
| 1 | 32 | u32 | `overheal` | Lua `nOverheal` |
| 2 | 32 | u32 | `absorption` | Lua `nAbsorption` for kind 13. The kind 12 handler does not copy it, so `CombatLogHeal` always reports 0 |
| 3 | 8 | bits | `effect_type` | Lua `eEffectType` |
| 4 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogTransference

`read FUN_14009f6b0`, in-memory size 0x38. Body of 0x0247 kind 15 (`CombatLogTransference`, `FloaterTransference`): damage to the target plus a list of what it gave to whom.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `damage` | Lua `nDamageAmount` |
| 1 | 3 | bits | `damage_type` | Lua `eDamageType` |
| 2 | 32 | u32 | `shield` | Lua `nShield` |
| 3 | 32 | u32 | `absorption` | Lua `nAbsorption` |
| 4 | 32 | u32 | `overkill` | Lua `nOverkill` |
| 5 | 32 | u32 | `glance` | Lua `nGlanceAmount` |
| 6 | 1 | bool | `target_vulnerable` | Lua `bTargetVulnerable` |
| 7 | 32 | u32 | `heal_count` | number of entries |
| 8 | heal_count x struct | CombatLogTransferenceHeal[heal_count] | `heals` | Lua `tHealData`, one row each |
| 9 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogTransferenceHeal

`read FUN_14009f610`, in-memory size 0x14. One row of CombatLogTransference.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitHealed` |
| 1 | 32 | u32 | `heal` | Lua `nHealAmount` |
| 2 | 5 | bits | `vital` | Lua `eVitalType` = `GameLib.CodeEnumVital` (1 Health, 3 ShieldCapacity, ...; list under 0x0247) |
| 3 | 32 | u32 | `overheal` | Lua `nOverheal` |
| 4 | 32 | u32 | `absorption` | Lua `nAbsorption` |

## CombatLogVitalModifier

`read FUN_14009f820`, in-memory size 0x1C. Body of 0x0247 kind 16 (`CombatLogVitalModifier`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `amount` | Lua `nAmount` after truncation to an integer (CVTTSS2SI in FUN_14060f170) |
| 1 | 5 | bits | `vital` | Lua `eVitalType` = `GameLib.CodeEnumVital` (client default when not set: 0x1F) |
| 2 | 1 | bool | `show_combat_log` | Lua `bShowCombatLog`: CombatLog.lua prints the line only when set |
| 3 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogFlag

`read FUN_14009f8a0`, in-memory size 0x14. Body of 0x0247 kinds 17 (`CombatLogDeflect`) and 25 (`CombatLogMount`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `flag` | kind 17: Lua `bMultiHit` (CombatLog.lua picks its multi-hit deflect wording); kind 25: Lua `bDismounted` (1 = dismounted, 0 = mounted) |
| 1 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogInterrupted

`read FUN_14009f8f0`, in-memory size 0x18. Body of 0x0247 kind 19 (`CombatLogInterrupted`). The header's `spell_id` is the spell that was interrupted.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `interrupting_spell_id` | Lua `splInterruptingSpell` |
| 1 | 9 | bits | `cast_result` | Lua `eCastResult`: a `Spell4CastResult` row id (client default when not set: 0x14C); `strCastResult` is built from it by FUN_1405648a0 |
| 2 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogKillStreak

`read FUN_140097620`, in-memory size 12. Body of 0x0247 kind 20 (`CombatLogKillStreak`). The same reader serves 0x087F and 0x0938.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster` |
| 1 | 5 | bits | `stat_type` | Lua `eStatType` (`CombatFloater.CodeEnumCombatMomentum`, registered at `0x1407536b6`): `23` Impulse, `24` KillingPerformance, `25` KillChain, `26` Evade, `27` Interrupt, `28` CCBreak (client default when not set: 0x1F) `[code]` |
| 2 | 32 | u32 | `streak` | Lua `nStreakAmount` |

## CombatLogUnit

`read FUN_14007ab50`, in-memory size 4. Body of 0x0247 kinds 22 (`CombatLogDeath`), 23 (`CombatLogResurrect`), 31 (`CombatLogLAS`) and 34 (ignored by the client).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster`: the unit that died / was resurrected / changed its action set |

## CombatLogStealth

`read FUN_14007c340`, in-memory size 8. Body of 0x0247 kind 24 (`CombatLogStealth`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster` |
| 1 | 1 | bool | `exiting` | Lua `bExiting`: 1 = left stealth, 0 = entered |

## CombatLogPet

`read FUN_14009f960`, in-memory size 0x18. Body of 0x0247 kind 26 (`CombatLogPet`): header target = the pet.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `dismissed` | Lua `bDismissed` |
| 1 | 1 | bool | `killed` | Lua `bKilled`; CombatLog.lua prints its "summoned" line when both are 0 |
| 2 | struct | CombatLogSpellHeader | `header` |  |

## CombatLogExperience

`read FUN_1400819b0`, in-memory size 0x14. Body of 0x0247 kind 27 (`CombatLogExperience`). The same reader serves 0x01AC.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster` |
| 1 | 32 | u32 | `xp` | Lua `nXP` |
| 2 | 32 | u32 | `rest_xp` | Lua `nRestXP`: the part from rested bonus |
| 3 | 32 | u32 | `elder_points` | Lua `nElderPoints` |
| 4 | 32 | u32 | `rest_elder_points` | Lua `nRestEP` |

## CombatLogModifying

`read FUN_14009f9d0`, in-memory size 0x10. Body of 0x0247 kind 28 (`CombatLogModifying`). The three ids are looked up in the client's item table object (DAT_140c658f0, FUN_1400b5df0) and pushed as items.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster` |
| 1 | 18 | bits | `host_item_id` | Lua `itemHost` |
| 2 | 32 | u32 | `added_item_id` | Lua `itemAdded` |
| 3 | 32 | u32 | `removed_item_id` | Lua `itemRemoved` |

## CombatLogDurabilityLoss

`read FUN_14009c990`, in-memory size 8. Body of 0x0247 kind 29 (`CombatLogDurabilityLoss`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster` |
| 1 | 32 | f32 | `amount` | Lua `nAmount` (pushed as a float) |

## CombatLogItem

`read FUN_140080e80`, in-memory size 8. Body of 0x0247 kind 30: the emitter builds a one-item loot record and fires `ChannelUpdate_Loot` with type 3 (`itemDestroyed`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | must be the local player; not passed to Lua |
| 1 | 18 | bits | `item_id` | item table id (FUN_1400b5df0); Lua `itemDestroyed`, count 1 |

## CombatLogBuildSwitch

`read FUN_140098160`, in-memory size 8. Body of 0x0247 kind 32 (`CombatLogBuildSwitch`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster` |
| 1 | 3 | bits | `spec_index` | Lua `nNewSpecIndex`: the action set switched to |

## CombatLogDatacube

`read FUN_14009fa50`, in-memory size 12. Body of 0x0247 kind 33 (`CombatLogDatacube`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Lua `unitCaster` |
| 1 | 3 | bits | `datacube_type` | Lua `eDatacubeType` (the `DatacubeLib.DatacubeType_*` values; not read) |
| 2 | 1 | bool | `has_pieces` | Lua `bHasPieces` |

## QuestInitCompleted

Inline in `read FUN_14008f2d0`, in-memory size 8. One completed quest in 0x035F.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row id (quest lookup FUN_1405a8a40) |
| 1 | 1 | bool | `counts_for_period` | only matters for repeatable quests (`questRepeatPeriodEnum` != 0): 1 runs the full state setter, which also books the completion in the periodic tracker (FUN_14048a1f0); 0 only records that the quest has been completed before. Candidate meaning: completed in the current daily / weekly period |

## QuestInitInactive

Inline in `read FUN_14008f2d0`, in-memory size 8. One quest that is not in the log but has a remembered state in 0x035F.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row id (quest lookup FUN_1405a8a40) |
| 1 | 4 | bits | `state` | `Quest.QuestState_*`; meant for 4 Botched, 5 Mentioned, 6 Abandoned, 7 Ignored (the setter is called with no objective id) |

## QuestInitActive

`read FUN_14008f170`, in-memory size 0x30. One quest of the log in 0x035F.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row id (quest lookup FUN_1405a8a40) |
| 1 | 4 | bits | `state` | `Quest.QuestState_*`: 1 Accepted or 2 Achieved |
| 2 | 32 | u32 | `dynamic_objective_id` | as in 0x035C: 0, or the `QuestObjective.tbl` row for the quest's variable objective slot |
| 3 | 32 | u32 | `flags` | the entry's flag word (entry+0x44): bit 1 (value 2) = tracked (`Quest:IsTracked`); bits 2..7 = objective 0..5 complete (the client recomputes these from the counters when a 0x0361 arrives, but not here: send them); bit 0 unknown |
| 4 | 32 | u32 | `objective_count` | number of entries in both arrays (at most 6) |
| 5 | objective_count x 32 | u32[objective_count] | `objective_counts` | current counter of each objective, by objective index |
| 6 | 32 | u32 | `time_remaining_ms` | for a timed quest (`Quest2.maxTimeAllowedMS` != 0): milliseconds left; 0 = no timer state |
| 7 | objective_count x 32 | u32[objective_count] | `objective_time_remaining_ms` | per objective with `QuestObjective.maxTimeAllowedMS`: milliseconds left; 0 = none |

Timers: FUN_1406118a0 stores `now - maxTimeAllowedMS + remaining` as the start time (entry+0x4c for the quest, entry+0x50 + 4*i per objective), so `Quest:GetQuestTimeRemaining()` continues from the server's value.

## LuaEventParam

Inline in `read FUN_14008f530`, in-memory size 16 (type at +0, value at +8). One argument of 0x0359.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `type` | 0..5; also the format letter the handler checks against `LuaEvent.parameters` |
| 1 | union | LuaEventValue[type] | `value` | chosen by `type` (reader table 0x140c1eb98) |

| type | body struct | name | read |
|---|---|---|---|
| 0 | LuaEventInt | `Int` | FUN_14007ab50, letter i |
| 1 | LuaEventString | `String` | FUN_14008f520, letter s |
| 2 | LuaEventUnit | `Unit` | FUN_14007ab50, letter U |
| 3 | LuaEventBool | `Bool` | FUN_1400807f0, letter b |
| 4 | LuaEventObject | `Object` | FUN_140080d30, letter o |
| 5 | LuaEventQuest | `Quest` | FUN_14007c3a0, letter Q |

## LuaEventInt

`read FUN_14007ab50`. A number argument.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `value` | passed as an integer |

## LuaEventString

`read FUN_14008f520` (jumps to FUN_140336980). A narrow string argument.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | AsciiString | `value` | narrow 8-bit string read by `FUN_140336980`, pushed to Lua under `LuaEvent.parameters` format letter `s` `[code]` |

## LuaEventUnit

`read FUN_14007ab50`. A unit argument.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | passed as a Unit object |

## LuaEventBool

`read FUN_1400807f0`. A boolean argument.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `value` | passed as a boolean |

## LuaEventObject

`read FUN_140080d30`. An item-table object argument.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `object_id` | `Item2.tbl` row ID resolved through `FUN_1400b5df0(DAT_140c658f0, id, 0)` into an `Item` preview object (`LuaEvent.parameters` format letter `o`) `[code][table]` |

## LuaEventQuest

`read FUN_14007c3a0`. A quest argument.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | passed as a Quest object |

## VendorCategory

Read inline by `FUN_140097ca0` (0x090B), in-memory size 8. One heading of a vendor's stock list. Names from the Lua table `Unit:GetVendorGroups` builds (FUN_14065a310).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `group_id` | Lua `idGroup`; items refer to it with their own `group_id` |
| 1 | 32 | u32 | `name_text_id` | localized text id; Lua `strName` is its text (FUN_14034bdd0) |

## VendorItem

`read FUN_140097ae0`, in-memory size 0x50. One stock entry of 0x090B. Names from the Lua table `Unit:GetVendorItems` builds (FUN_14065a560) out of the client entry FUN_14047aba0 fills.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `index` | Lua `idUnique`: the entry's id within this vendor. C2S 0x00BE sends it back; a single-item update matches on it |
| 1 | 4 | bits | `item_type` | Lua `eType` (`Item.CodeEnumLootItemType`). The client handles three values: 0 = an item (`item_id` is an `Item2` id; Lua `itemData`), 4 = a spell (`Spell4` id; Lua `splData`), 5 = a currency (`CurrencyType.tbl` id). Any other value drops the entry |
| 2 | 32 | u32 | `item_id` | Lua `idItem`; meaning by `item_type` |
| 3 | 32 | u32 | `currency_price_type` | `item_type` 5 only: the currency type of the price. Not read for the other types |
| 4 | 32 | u32 | `stock_count` | Lua `nStockCount`: 0 = unlimited; otherwise the addon shows the count and caps the amount spinner. In a single-item update, 0 on an `item_type` 0 entry removes it |
| 5 | 17 | bits | `prerequisite_id` | Lua `idPrereq` (`Prerequisite.tbl`); the client evaluates it itself for `bMeetsPreq` and disables Buy when it fails |
| 6 | 32 | u32 | `currency_price_amount` | `item_type` 5 only: the price amount. Not read for the other types |
| 7 | 32 | u32 | `group_id` | Lua `idGroup`: the VendorCategory this entry is listed under |
| 8 | 32 | u32 | `flags` | bit `0` = hide when prerequisite is unmet; bit `1` = Lua `bIsSpecial`; bit `2` = Lua `bFutureStock` (shown, not buyable); bits `3..31` `[unproven]` `[code][lua]` |
| 9 | 64 | u64 | `unknown_28` | packed item instance data (`+0x28` -> `entry+0x30`): unpacked by `FUN_14056a430` into 7 bytes plus top byte at `item+0x58` (`0` = plain item) `[code][unproven]` |
| 10 | 32 | u32 | `unknown_30` | packed rune socket layout (`+0x30` -> `entry+0x38`): unpacked by `FUN_14056a430` as `3b, 3b, 1b, 8 x 3b` at `item+0x60` (`0` = plain item) `[code][unproven]` |
| 11 | 2 x struct | VendorItemCost[2] | `costs` | price overrides 1 and 2 (`+0x34..+0x4b`, Lua `tPriceInfo` suffixes `1` and `2`) `[code][lua]` |

With both costs of kind 0 an item's price is the one in its own `Item2` data (item object +0x30 .. +0x58: two buy prices, and the two sell prices at +0x60 .. +0x88), times the vendor's multiplier for prices in currency type 1. The purchase unit (Lua `nStackSize`) is the item's own (item object +0x1AC), not a message field.

## VendorItemCost

Read inline by `FUN_140097ae0`, in-memory size 12. One of the two prices of a VendorItem. FUN_14047aba0 turns it into the client's price record {amount, currency type, exchange item, account currency}, which FUN_140659eb0 shows as Lua `nAmount`, `eCurrencyType` / `eAltType` / `monPrice`, `itemExchange`, `eAccountCurrencyType`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `kind` | 0 = no override: use the item's own price; 1 = paid with items (`id` is the `Item2` id, Lua `itemExchange`); 2 = paid in a currency (`id` is the currency type, Lua `eCurrencyType`); 3 = paid in an account currency (`id`, Lua `eAccountCurrencyType`) |
| 1 | 32 | u32 | `amount` | Lua `nAmount` |
| 2 | 32 | u32 | `id` | meaning by `kind`. For kinds 1 and 3 the client sets the currency type field to 0xF |

## VendorBuybackItem

`read FUN_14008e3e0`, in-memory size 0x88. One buyback entry (0x00BA, 0x00BC). FUN_1403b8a60 copies it into the same 0x100-byte client entry a vendor item uses; names from the Lua table `Unit:GetBuybackItems` builds (FUN_14065b2b0). The item-instance fields (rows 3 to 9) are passed to the item constructor for the tooltip item (`itemData`); their meanings belong with the inventory item record, whose reader has the same run of fields.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `buyback_id` | Lua `idUnique`; C2S 0x00BB and S2C 0x00BD name it |
| 1 | 18 | bits | `item_id` | `Item2` id (Lua `idItem`); an unknown id fails the entry |
| 2 | 32 | u32 | `quantity` | Lua `nStackSize`: how many were sold |
| 3 | 64 | u64 | `unknown_10` | item instance data (client entry +0x30): unpacked as 7 bytes plus a top byte; 0 = none |
| 4 | 32 | u32 | `unknown_18` | item instance data (client entry +0x38): unpacked as 3 bits, 3 bits, 1 bit, then eight 3-bit values (candidate: rune slot layout) |
| 5 | 64 | u64 | `unknown_20` | item instance data (client entry +0x40): unpacked as 4 bits and three 10-bit values |
| 6 | 64 | u64 | `unknown_28` | client entry +0x28; passed to the character-name cache FUN_1403f82f0 (which asks the server with C2S 0x0597 for unknown ids): candidate crafter character id |
| 7 | 18 | bits | `unknown_30` | item instance data (client entry +0x48) |
| 8 | 5 x 32 | u32[5] | `unknown_34` | item instance data (client entry +0x4C); read as 20 raw bytes |
| 9 | 8 x 32 | u32[8] | `unknown_48` | item instance data (client entry +0x64); read as 32 raw bytes. The client counts the leading used entries: 1 + index of the last non-zero (candidate: rune per slot) |
| 10 | 64 | u64 | `price1_amount` | buyback price 1 (Lua `tPriceInfo.nAmount1`) |
| 11 | 64 | u64 | `price2_amount` | buyback price 2 (Lua `tPriceInfo.nAmount2`) |
| 12 | 4 | bits | `price1_currency_type` | currency type of price 1 (Lua `eCurrencyType1`); 1 is the type the vendor multiplier applies to, i.e. the ordinary money |
| 13 | 4 | bits | `price2_currency_type` | currency type of price 2 |
| 14 | 32 | u32 | `unknown_80` | client entry +0xF8; passed to FUN_140445320 while building the tooltip item |

## ItemRecord

`read FUN_14008c0d0`, in-memory size 0xA8. One item instance. Carried by 0x0111 and, as the first array of 0x025E (`item_count` / `items` in that spec: each element is this record followed by the same 6-bit reason as 0x0111), the item list at world entry. The item object is built by FUN_140569d30 (item+0x18 guid, +0x20 location, +0x40 Item2 row); names come from the `Item` Lua getters that read the fields.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | the instance id (item+0x18). Every other item message names the item by it (lookup FUN_1403acbb0) |
| 1 | 64 | u64 | `unknown_8` | item+0x70; also rewritten by 0x056C. Not traced to a getter |
| 2 | 18 | bits | `item_id` | `Item2.tbl` row (FUN_1400b5df0); an unknown id drops the record. For location 4 it is the ability's id instead (FUN_1403ba550) |
| 3 | struct | ItemLocation | `location` | where the item is. The reader rejects location 300 and above, slot 0xFFFFFFFF, and location 0 with slot above 30 |
| 4 | 32 | u32 | `stack_count` | item+0x78, `Item:GetStackCount()`; 0 is shown as 1 |
| 5 | 32 | u32 | `charges` | item+0x7C, `Item:GetCharges()` |
| 6 | 64 | u64 | `unknown_28` | item+0xB0; also set by 0x056B and 0x056C. Non-zero makes the client build per-instance item data (FUN_14056a430) |
| 7 | 32 | u32 | `rune_layout` | item+0xDC, the packed rune layout; also set by 0x056B and 0x056D. `FUN_14056a430` unpacks it into the instance's 16-byte block at `+0x60`: bits 0-2 the bonus slots (byte 9), bits 3-5 the added slots (byte 8), bit 6 a flag (`+0x0c`), bits 7-30 the eight slots' 3-bit socket types (bytes 0-7; `FUN_14040f2b0` maps type 1..7 to element bit 1..0x40, 7 being any element). The slot count is the base plus byte 8 (at most the maximum) plus byte 9 (at most the second maximum) (`FUN_14040cf90`, `FUN_14040efb0`). Read by `CraftingLib.GetValidRuneItems` / `InstallRuneIntoSlot` / `GetEngravingInfo` (`FUN_14059ccb0`, `FUN_14059d250`, `FUN_14059d130`) |
| 8 | 64 | u64 | `unknown_38` | item+0xE0; also set by 0x056B |
| 9 | 32 | f32 | `durability` | item+0x84, a fraction of the maximum: the object's default is 1.0 and `Item:GetDurability()` multiplies it with the item's maximum (FUN_1403b5360). 0x01A7 updates it |
| 10 | 32 | u32 | `unknown_44` | item+0x88: the packed dye word. With bit 31 set, bits 0-9, 10-19 and 20-29 are the three channels' `DyeColorRamp.rampIndex` (`FUN_14073f5c0` reads the equipped items' word into `Game.Costume`'s dyes) |
| 11 | 8 | u8 | `flags` | item+0x80. Bit 0 = soulbound (`Item:IsSoulbound()` for bind-on-equip items); bit 3 = no return window (`GetReturnTimeRemaining` gives 0). 0x0567 rewrites the byte |
| 12 | 32 | u32 | `return_time_ms` | when non-zero: the two `return_costs` apply and item+0xEC = now + this (`Item:GetReturnTimeRemaining()`, the vendor refund window) |
| 13 | 32 | u32 | `duration_ms` | when non-zero: item+0x120 = now + this (`Item:GetDurationRemaining()`, items that expire) |
| 14 | 32 | u32 | `trade_window_ms` | item+0x138 = now + this, the time left for `traders` (only used when that list is not empty) |
| 15 | 2 x struct | ItemCost[2] | `return_costs` | exactly two records: what the item cost, as two Money values at item+0xF0 and item+0x108 |
| 16 | 18 | bits | `unknown_70` | item+0x90; with `multipliers` it is passed to FUN_14056aa20 (per-instance stat data). Also sent by 0x056C. Candidate: the schematic a crafted item was made from |
| 17 | 3 | bits | `multiplier_count` | 0..5 |
| 18 | multiplier_count x 32 | f32[multiplier_count] | `multipliers` | item+0x98..: up to five floats; missing ones default to 1.0. Meaning candidate: crafted stat multipliers |
| 19 | 4 | bits | `rune_count` | 0..8 (item+0xB8) |
| 20 | rune_count x 32 | u32[rune_count] | `runes` | item+0xBC..: the socketed runes' `Item2.tbl` ids in slot order, 0 for an empty slot. Also sent by 0x056D. The levels block counts the first `min(rune_count, slot count)` (`FUN_14040cba0`); `Game.ItemData` copies all eight (`+0x478`), which `CraftingLib.GetEngravingInfo`, `GetValidRuneItems` and `InstallRuneIntoSlot` read, and `FUN_1403af9e0` counts a rune id over the equipped items' slots |
| 21 | 6 | bits | `trader_count` | number of `traders` |
| 22 | trader_count x struct | ItemCharacterIdentity[trader_count] | `traders` | item+0x128: the characters the bound item may still be traded to (`Item:IsTradeableTo(unit)` compares the unit's identity pair). Also sent by 0x007E |
| 23 | 32 | u32 | `unknown_a0` | item+0xE8; non-zero makes the client build per-instance item data |

## ItemCost

Inline in FUN_14008c0d0 (loop of two at record+0x58), in-memory size 12. One price as FUN_140569d30 turns it into a Money value (amount, currency type, exchange item, account currency).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `kind` | 0 = none; 1: `id` goes to the Money's exchange-item field; 2: `id` is the currency type (`Money.CodeEnumCurrencyType`, 1 = Credits); 3: `id` goes to the Money's account-currency field |
| 1 | 32 | u32 | `amount` | the Money amount |
| 2 | 32 | u32 | `id` | see `kind` |

## ItemCharacterIdentity

`read FUN_1400852f0`, in-memory size 16. A character named by realm and id; the same reader is DestroyEventEntry and the pair in 0x0117. The client compares it with unit+0x1A0 / unit+0x1A8 of a player unit (the 0x08A2 handler and `Item:IsTradeableTo`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `realm_id` | the character's realm (unit+0x1A0) |
| 1 | 64 | u64 | `character_id` | the character id (unit+0x1A8) |

## ItemPlacement

Inline in FUN_1400a4840 (0x0568, loop of two), in-memory size 16.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | the item |
| 1 | 64 | u64 | `inventory_id` | a location packed as the Lua 'inventory id': (location << 8) + slot, each 8 bits (FUN_14041a1d0 `GetInventoryId` builds the same number); the handler splits it with >> 8 and & 0xFF |

## LootItem

`read FUN_1400a4920`, in-memory size 0x48. One drop. Carried by 0x07F2 (the list) and 0x08A5 (the one taken); the same bytes as DestroyEventInfo, here with the names the loot manager (world+0x7D90, entry builder FUN_1405fe2f0) and `Unit:GetLoot()` (FUN_140659190) give them.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `loot_id` | the drop's id. **It is also the unit id of the loot unit the client creates for it** (unit type 18, FUN_14047f770), so it must come from the server's unit id space. 0 = ignored |
| 1 | 32 | u32 | `type` | `Item.CodeEnumLootItemType`: 0 StaticItem, 1 AltTable, 2 Cash, 4 Spell, 5 CurrencyExchange, 6 VirtualItem, 7 AdventureSpell, 8 AccountItem, 9 AccountCurrency. Lua `eLootItemType` |
| 2 | 32 | u32 | `static_id` | by `type`: 0 `Item2` row; 2 the currency type (`Money.CodeEnumCurrencyType`, 1 = Credits); 6 `VirtualItem` row; 7 `LootSpell` row; 8 `AccountItem` row. Picks the drop's model too (FUN_1403da850; default creature 0x4468) |
| 3 | 32 | u32 | `count` | stack size, or the money amount for Cash. Lua `nCount` / the `monCurrency` amount. 0 makes the drop not clickable |
| 4 | 1 | bool | `can_loot` | Lua `bCanLoot` (`+0x10`); required by the vacuum-loot prompt `[code][lua]` |
| 5 | 1 | bool | `unknown_14` | `needs_roll` (`+0x14`): `1` inserts the drop into the roll map (`lootMgr+0x40`) and fires `LootRollUpdate()` (`FUN_1405fe2f0`) `[code][lua]` |
| 6 | 1 | bool | `unknown_18` | `entry+0x50` (`+0x18`, read before `bIsMaster` in `GameLib.GetMasterLoot` `FUN_1406ff970`; `[inferred]` receiver is master looter) `[code][unproven]` |
| 7 | 1 | bool | `explicit_only` | `entry+0x48` (`+0x1c`): suppresses the vacuum prompt (`FUN_1403a64f0`) `[code][inferred]` |
| 8 | 32 | u32 | `time_left_ms` | `entry+0x54 = now + this` (`+0x20`, Lua `nTimeLeft`) `[code][lua]` |
| 9 | 64 | u64 | `unknown_28` | packed item instance data (`+0x28` -> `entry+0x18`) `[code][unproven]` |
| 10 | 32 | u32 | `unknown_30` | packed item socket layout (`+0x30` -> `entry+0x20`) `[code][unproven]` |
| 11 | 32 | u32 | `unknown_34` | `entry+0x24` (`+0x34`); in `0x08A5` passed to `FUN_1403dab40`, where `(unknown_34 >> 16) & 0xff` selects the pickup quality color when non-zero `[code]` |
| 12 | 32 | u32 | `eligible_count` | number of `eligible` characters (`+0x38`) `[code]` |
| 13 | eligible_count x struct | ItemCharacterIdentity[eligible_count] | `eligible` | master-loot looter candidates (`+0x40`; non-empty inserts the drop into `lootMgr+0x60` and fires `MasterLootUpdate()`, exposed as `tLooters` / `tLootersOutOfRange` by `GameLib.GetMasterLoot`) `[code][lua]` |

## ChatChannelId

`read FUN_1400852f0` (also read inline by most chat messages) / `write FUN_140085170`, in-memory size 0x10. The same codec is registered
as message id 0x01B6, which is never sent alone. Names one chat channel.

`type` is a `ChatChannel.tbl` id; the Lua constants `ChatSystemLib.ChatChannel_<enumName>` are these ids: 1 Command, 2 System, 3 Debug, 4 Say, 5 Yell, 6 Whisper, 7 Party, 8 Emote, 9 Zone, 10 ZonePvP, 11 Trade, 12 LFG, 13 Class, 14 GuildRecruit, 15 Guild, 16 GuildOfficer, 17 Society, 18 Custom, 19 Support, 20 NPCSay, 21 NPCYell, 22 NPCWhisper, 23 Datachron, 24 Combat, 25 Realm, 26 Loot, 27 AnimatedEmote, 28 ActionEmote, 29 WarParty, 30 WarPartyOfficer, 31 PlayerPath, 32 Instance, 33 Nexus, 34 AccountWhisper, 43 ZoneGerman, 44 ZoneFrench, 45 NexusGerman, 46 NexusFrench, 47 Community.

`ChatChannel.flags` bits the client code tests: 0x08 = the channel object (type, id 0) is created at client start (FUN_140404ee0), unless
0x80 is also set; 0x80 = joined and left through 0x01BC / 0x01BF; 0x10 = lines show a chat bubble; 0x100 = no Lua events; 0x400 = named
after the current zone (0x01DA). Guild, GuildOfficer, Society, WarParty, WarPartyOfficer and Community objects are created by the guild
code (FUN_140403e90). A message for a (type, id) with no object is ignored.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `type` | `ChatChannel.tbl` id: 2 System, 4 Say, 5 Yell, 6 Whisper, 7 Party, 8 Emote, 9 Zone, 15 Guild, 18 Custom, 34 AccountWhisper, ... |
| 1 | 64 | u64 | `id` | instance of the channel: 0 for the static channels; the server's id for joined channels (zone, custom) and for guild-type channels |

## ChatCharacterIdentity

`read FUN_1400852f0`, in-memory size 0x10 (the same 14 + 64 bit codec as ChatChannelId). The sender of a chat line: the key of
the client's social-list entries (hash map at world+0x68e0) and of the report-player ring. The split into realm and character is a
candidate from the widths (14 bits is the realm id width elsewhere in the protocol); the client only compares the pair.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `realm_id` | candidate: realm id of the character |
| 1 | 64 | u64 | `character_id` | candidate: character id |

## ChatText

`read FUN_140086410` / `write FUN_1400861b0`, in-memory size 0x20; registered as message id 0x01C1, never sent alone. The text of a
received chat line with its format records.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `text` | the line |
| 1 | 5 | bits | `format_count` | number of format records (0 to 31) |
| 2 | format_count x struct | ChatFormat[format_count] | `formats` | links and style ranges over the text |
| 3 | 1 | bool | `cross_faction` | Lua `bCrossFaction`: ChatLog marks the line as coming from the other faction |
| 4 | 16 | u16 | `message_id` | not read by the 0x01C8 handler (the field the sender's ChatTextOut carries) |

## ChatTextOut

`write FUN_140085e30` / `read FUN_140085fe0`, in-memory size 0x20; registered as message id 0x01C4, never sent alone. The text of a
chat line the client sends.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `text` | the line |
| 1 | 5 | bits | `format_count` | number of format records |
| 2 | format_count x struct | ChatFormat[format_count] | `formats` | links and style ranges over the text |
| 3 | 16 | u16 | `message_id` | the client's handle for this outgoing line: its slot in the pending table (mgr+0xf8), 1 or higher. 0x01C2, 0x01D3 and 0x01D9 name it; the slot is reused after the reply or after 30 s |

## ChatFormat

`read FUN_140085ca0` (body reader table 0x140c1ec90) / `write FUN_140085af0` (table 0x140c1ec30), in-memory size 0x68 (body at +8);
registered as message id 0x01B8, never sent alone. One link or style range over the characters `start` .. `end` of a chat text.
The client splits the text at the range borders into `arMessageSegments`; a link record whose range is one whole segment gives that
segment its `uItem` / `uQuest` / `uArchiveArticle` / `tNavPoint` (FUN_140409330).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `type` | 0 to 11; the reader rejects 12 and above |
| 1 | 16 | u16 | `start` | index of the first character |
| 2 | 16 | u16 | `end` | index after the last character (the profanity pass writes start + length) |
| 3 | union | ChatFormatBody[type] | `body` | chosen by `type` |

| type | body struct | name | read |
|---|---|---|---|
| 0 | ChatFormatFlag | `Unknown0` | FUN_1400853f0 |
| 1 | ChatFormatU32 | `Alien` | FUN_14007ab50 |
| 2 | ChatFormatFlag | `RolePlay` | FUN_1400853f0 |
| 3 | ChatFormatFlag | `Unknown3` | FUN_1400853f0 |
| 4 | ChatFormatItemId | `ItemId` | FUN_140080d30 |
| 5 | ChatFormatQuestId | `QuestId` | FUN_14007c3a0 |
| 6 | ChatFormatArticleId | `ArchiveArticle` | FUN_14007a530 |
| 7 | ChatFormatU32 | `Profanity` | FUN_14007ab50 |
| 8 | ChatFormatItem | `ItemFull` | FUN_140085790 |
| 9 | ChatFormatItemGuid | `ItemGuid` | FUN_1400806f0 |
| 10 | ChatFormatNavPoint | `NavPoint` | FUN_140085a60 |
| 11 | ChatFormatU32 | `Unknown11` | FUN_14007ab50 |

Type meanings: 1 = segments inside the range have Lua `bAlien` (derived: the segment builder's counter for type 1); 2 = `bRolePlay`
(derived the same way); 7 = added by the client's own profanity filter, the characters are replaced by `#` (`bProfanity` is a candidate
for this type); 4 = item by `Item2` id; 5 = quest; 6 = galactic archive article; 8 = an item with its full instance record; 9 = an item
of the sender's own inventory by guid (C2S; the server answers with the record in 0x01C2); 10 = navigation point; 11 = a 32-bit key
into a client-side item store at world+0x7d90 (shown as `uItem`; what fills the store was not traced). Types 0 and 3 carry one bit;
their meaning was not found.

## ChatFormatFlag

`read FUN_1400853f0` / `write FUN_140085340`. Body of ChatFormat types 0, 2 and 3.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `value` | one bit; consumer not traced (the range itself is what marks role-play text) |

## ChatFormatU32

`read FUN_14007ab50` / `write FUN_14007d010`. Body of ChatFormat types 1, 7 and 11.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `value` | type 1: seeds PRNG `FUN_1401ae310` (`vtable+0x10`) in `FUN_140408850` to garble `#`-masked alien ranges into lowercase `a..z` pseudo-words of length `3..12` `[code]`; type 7: written by the client itself; type 11: key of the item store `[code]` |

## ChatFormatItemId

`read FUN_140080d30` / `write FUN_140085420`. Body of ChatFormat type 4.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | item row id (FUN_1400b5df0); Lua `uItem` is the generic item of that id |

## ChatFormatQuestId

`read FUN_14007c3a0` / `write FUN_14007eea0`. Body of ChatFormat type 5.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | quest id (FUN_1405a8a40); Lua `uQuest` |

## ChatFormatArticleId

`read FUN_14007a530` / `write FUN_14007a610`. Body of ChatFormat type 6.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `article_id` | galactic archive article id; Lua `uArchiveArticle` (FUN_14040b420) |

## ChatFormatItemGuid

`read FUN_1400806f0` / `write FUN_14007d840`. Body of ChatFormat type 9.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | guid of an item the client holds (looked up in world+0xa0 by FUN_1403acbb0) |

## ChatFormatNavPoint

`read FUN_140085a60` / `write FUN_140085970`. Body of ChatFormat type 10. Lua `tNavPoint` = {tPosition, nMapZoneId, strZoneName}.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `map_zone_id` | Lua `nMapZoneId`; the zone name is looked up with FUN_140448420 |
| 1 | 32 | f32 | `x` | first component of `tPosition` |
| 2 | 32 | f32 | `z` | second component of `tPosition` (the builder leaves the third 0) |

## ChatFormatItem

`read FUN_140085790` / `write FUN_140085510`, in-memory size 0x60. Body of ChatFormat type 8 and the item records of 0x01C2: a linked
item with its instance data, enough for the tooltip. Only the first two fields are named; the rest is consumed by FUN_1404112e0 (item
object from a record) and was not decoded here.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | the item's guid; 0x01C2 matches it against type 9 records |
| 1 | 18 | bits | `item_id` | item row id (FUN_1400b5df0 on DAT_140c658f0) |
| 2 | 64 | u64 | `unknown_10` |  |
| 3 | 64 | u64 | `unknown_18` | low 56 bits and a top byte are used separately |
| 4 | 32 | u32 | `unknown_20` | packed 3-bit groups |
| 5 | 64 | u64 | `unknown_28` | packed 10-bit groups |
| 6 | 32 | u32 | `unknown_30` |  |
| 7 | 32 | u32 | `unknown_34` | passed to FUN_140445320 |
| 8 | 8 | u8 | `unknown_38` |  |
| 9 | 18 | bits | `unknown_3c` |  |
| 10 | 3 | bits | `count_40` | number of values in the first list |
| 11 | count_40 x 32 | u32[count_40] | `values_48` |  |
| 12 | 4 | bits | `count_50` | number of values in the second list |
| 13 | count_50 x 32 | u32[count_50] | `values_58` |  |

## LocalizedMessage

`read FUN_140080f80`, in-memory size 0x18. A localized string with arguments, formatted by FUN_1406416d0. Carried by 0x0738, 0x073A,
0x0753, 0x075A, 0x075B and 0x075C (and by nothing else: these six are the only world handlers that reach the formatter).
The string's placeholders name their argument; the first argument answers to `self` and the second to `target` in addition to its own
`name`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `text_id` | `LocalizedText` id of the string (0x075A puts a `StoryPanel.tbl` id here instead). With 0 and at least two arguments the text is chosen by FUN_140612e30 for the second argument's creature or unit (its arguments were not recovered) |
| 1 | 32 | u32 | `text_line_id` | `RandomTextLine.tbl` id (row = text id + `randomTextLineSetId`): used by 0x0753 / 0x075C to pick the voice-over variant for the player's race and gender when `text_id` has no sound; 0 for none |
| 2 | 8 | u8 | `arg_count` | number of arguments |
| 3 | arg_count x struct | LocalizedArg[arg_count] | `args` | the arguments |

## LocalizedArg

`read FUN_140080ee0` (body reader table 0x140c1ecf0), in-memory size 0x48 (body at +8). One argument of a LocalizedMessage.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `type` | 0 to 5; the reader rejects 6 and 7 |
| 1 | union | LocalizedArgBody[type] | `body` | chosen by `type` |
| 2 | 32 | u32 | `count` | integer count/value (`+0x38`): `FUN_1406416d0` passes it unconditionally to `WeaselArg::vtable[+0x68]` (`FUN_1400b69f0`, writing `arg+0x08`, read via `vtable[+0x18]` `FUN_1400b6660`), where `IWeasel` (`FUN_1400bd6c0` / `FUN_1400bdd50`) uses it for `$c` (integer), `$p` / `$#` / `$+` (`{p:...}` singular `count == 1` vs plural `count != 1`), `$t` (`ms` duration), and `$?q/.../` quantity branches (send `1` for singular non-counted arguments) `[code]` |
| 3 | struct | AsciiString | `name` | the placeholder name this argument fills (e.g. `"LightningRod_Target"` for `$(LightningRod_Target.name)`); may be empty (`args[0]` and `args[1]` also answer to `self` and `target`, and `args[i]` answers to `1`-based index) `[code]` |

| type | body struct | name | read |
|---|---|---|---|
| 0 | LocalizedArgCreature | `Creature` | FUN_140080d30 |
| 1 | LocalizedArgString | `String` | FUN_140080d20 |
| 2 | LocalizedArgTextId | `TextId` | FUN_140080d50 |
| 3 | LocalizedArgCharacter | `Character` | FUN_140080d70 |
| 4 | LocalizedArgUnit | `Unit` | FUN_140080e80 |
| 5 | LocalizedArgPlayer | `LocalPlayer` | FUN_14007ab50 |

## LocalizedArgCreature

`read FUN_140080d30`. LocalizedArg type 0: a creature by table id (argument object FUN_1404dc400).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `creature_id` | creature row id; gives name and gender forms |

## LocalizedArgString

`read FUN_140080d20`. LocalizedArg type 1: literal text (argument object FUN_1404ddb40).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `text` | inserted as it is |

## LocalizedArgTextId

`read FUN_140080d50`. LocalizedArg type 2: another localized string.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 21 | bits | `text_id` | `LocalizedText` id, set as the argument's `name` |

## LocalizedArgCharacter

`read FUN_140080d70`, in-memory size 0x30. LocalizedArg type 3: a player character described by value (argument object FUN_1404dc000, which sets `faction`, `name`, `level`, `player`, `race`, `class`, `title`, `fulltitle`, `path` and the race words).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | the character's unit id; equal to the local player's sets the `player` flag, and a known unit supplies `fulltitle` |
| 1 | str | wstring | `name` | `name` |
| 2 | 32 | u32 | `level` | `level` |
| 3 | 2 | bits | `gender` | passed to the gender setter FUN_1400b6a10 |
| 4 | 5 | bits | `race` | race id (`race`, FUN_14022d500) |
| 5 | 5 | bits | `class` | class id (`class`, FUN_1401f31e0) |
| 6 | 14 | bits | `faction` | faction id (`faction`; 166 and 167 select `domHuman` / `exiHuman`) |
| 7 | 3 | bits | `path` | `path` (`nopath` when out of range) |
| 8 | 14 | bits | `title_id` | character title id (`title`, FUN_1403ca5f0) |

## LocalizedArgUnit

`read FUN_140080e80`. LocalizedArg type 4: a unit in the world, with a fallback.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | the unit; known to the client: the argument is that unit (FUN_1404db7e0) |
| 1 | 18 | bits | `creature_id` | used as a type 0 argument when the unit is not known |

## LocalizedArgPlayer

`read FUN_14007ab50`. LocalizedArg type 5: the local player's unit.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unused` | read and ignored: the argument is always the local player (world+0x78) |

## AsciiString

`read FUN_140336980`. A narrow (8-bit) string with the same length prefix as the wide string: 1 bit `long`, then the length in 7 bits (0) or 15 bits (1), then that many bytes, unaligned. The reader appends the terminator.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bits | `long_form` | 0: 7-bit length; 1: 15-bit length |
| 1 | union | AsciiStringBody[long_form] | `body` | length and bytes |

| type | body struct | name | read |
|---|---|---|---|
| 0 | AsciiStringShort | `Short` | inline in FUN_140336980 |
| 1 | AsciiStringLong | `Long` | inline in FUN_140336980 |

## AsciiStringShort

AsciiString body with a 7-bit length.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 7 | bits | `length` | number of bytes |
| 1 | length bytes | u8[length] | `chars` | the characters |

## AsciiStringLong

AsciiString body with a 15-bit length.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `length` | number of bytes |
| 1 | length bytes | u8[length] | `chars` | the characters |

## RewardPropertyEntry

`read FUN_1400acec0`, in-memory size 0x20. Element of [0x092C RewardProperties](0x092C-RewardProperties.md); applied to `world+0x1bf8` (`world+0x1c00` RB-tree) by `FUN_1403ab820`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | RewardPropertyHeader | `header` | property key and effective value (`+0x00..+0x0f`) |
| 1 | 8 | u8 | `modifier_count` | number of source modifiers (`+0x10`) |
| 2 | modifier_count x struct | RewardPropertyModifier[modifier_count] | `modifiers` | breakdown entries (`*(+0x18)`, Lua `tModifiers`) |

## RewardPropertyHeader

`read FUN_1400ace10`, in-memory size 0x10. Header of `RewardPropertyEntry`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `property_id` | `RewardProperty.tbl` ID (`+0x00`; e.g. `13` = `BankBagSlots`, `26` = `InventoryBagSlots`, Lua `eRewardProperty`) |
| 1 | 32 | u32 | `object_id` | sub-key (`+0x04`, Lua `nObjectId`; `0` for global character properties) |
| 2 | 2 | bits | `value_type` | `0..2` (`+0x08`, Lua `eValueType`; `3` rejected with `0x80004005`), selects reader in `0x140c1f178` |
| 3 | union | RewardPropertyValue[value_type] | `value` | effective property value (`+0x0c`, Lua `nValue`) |

| type | body struct | name | read |
|---|---|---|---|
| 0 | RewardPropertyFloatValue | `Float0` | FUN_140080c60 |
| 1 | RewardPropertyIntValue | `Int` | FUN_14007ab50 |
| 2 | RewardPropertyFloatValue | `Float2` | FUN_140080c60 |

## RewardPropertyModifier

`read FUN_1400acd60`, in-memory size 0x10. Element of `RewardPropertyEntry.modifiers`, exposed by `FUN_1403aafe0` as `{eOwnerType, nOwnerId, nValue}`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `owner_type` | modifier source kind (`+0x00`, Lua `eOwnerType`) |
| 1 | 32 | u32 | `owner_id` | modifier source ID (`+0x04`, Lua `nOwnerId`) |
| 2 | 2 | bits | `value_type` | `0..2` (`+0x08`; `3` rejected with `0x80004005`), selects reader in `0x140c1f178` |
| 3 | union | RewardPropertyValue[value_type] | `value` | modifier contribution (`+0x0c`, Lua `nValue`) |

| type | body struct | name | read |
|---|---|---|---|
| 0 | RewardPropertyFloatValue | `Float0` | FUN_140080c60 |
| 1 | RewardPropertyIntValue | `Int` | FUN_14007ab50 |
| 2 | RewardPropertyFloatValue | `Float2` | FUN_140080c60 |

## RewardPropertyFloatValue

`read FUN_140080c60`, in-memory size 4. `RewardPropertyValue` variant for `value_type` `0` and `2`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `value` | IEEE 754 float value (default `1.0` when property absent) |

## RewardPropertyIntValue

`read FUN_14007ab50`, in-memory size 4. `RewardPropertyValue` variant for `value_type` `1` (used by `13 BankBagSlots`, `26 InventoryBagSlots`, etc.).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `value` | 32-bit integer value (default `0` when property absent) |

## MailHeaderRecord

`read FUN_1400a9900` / `write FUN_1400a9540` (outer size helper `FUN_1400a9cb0`), in-memory size `0x68`. Element of [0x05A3 MailMessages](0x05A3-MailMessages.md); copied into a `0x88`-byte `CMailMessage` (`vtable 0x140b77d28`) by `FUN_14079fd90` and exposed to Lua via `Mail:GetMessageInfo()` (`FUN_1406b33f0`). Added 2026-11-18; see [_MAIL.md](_MAIL.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `mail_id` | nonzero unique 64-bit mail ID (`+0x00` -> `mail+0x08`, Lua `strId` via `"%I64u"`; retail convention `0x0500000000000000` + `u32_id`, cf. `FUN_1404200d0`) |
| 1 | 32 | u32 | `sender_type` | `MailSystemLib.EmailType_*` (`+0x08` -> `mail+0x10`, Lua `eSenderType` / `Mail:GetSenderType()`): `0` = `Character`, `1` = `Creature` (NPC), `2` = `GMMail`, `4` = `CommodityAuction`, `5` = `ItemAuction` (`3` unused) |
| 2 | 14 | bits | `template_type` | structured body template selector (`+0x0c` -> `mail+0x14`), used by `FUN_1406b1300` when `body_text_id != 0` and `body` is non-empty (`0` for player/plain NPC mail; `1..3, 27..29` Commodity Exchange; `4..8` Item Auction; `61, 69` single-item; `70, 71` multi-item; `95, 96` Store gift) |
| 3 | str | wstring | `subject` | literal UTF-16LE subject (`+0x10` -> `mail+0x18`, `FUN_140336a40`); used as `strSubject` when `subject_text_id == 0` |
| 4 | str | wstring | `body` | literal UTF-16LE body (`+0x18` -> `mail+0x20`, `FUN_140336a40`) when `body_text_id == 0`, or delimiter-separated template arguments for `FUN_1406b1300` when `body_text_id != 0` |
| 5 | 21 | bits | `subject_text_id` | `LocalizedText.tbl` ID (`+0x20` -> `mail+0x28`); when nonzero, overrides `subject` via `FUN_14034bdd0` |
| 6 | 21 | bits | `body_text_id` | `LocalizedText.tbl` ID (`+0x24` -> `mail+0x2c`); when nonzero, overrides `body` via `FUN_1406b1300` (producing both `strBody` and `strBodyAML`) |
| 7 | 18 | bits | `sender_creature_id` | `Creature2.tbl` ID (`+0x28` -> `mail+0x30`); used as fallback `strSenderName` (`Creature2.localizedTextIdName`) when `sender_identity` is `{0, 0}` (`0` -> `LocalizedText` `108` `"Unknown"`) |
| 8 | 4 | bits | `gift_currency_type` | `Money.CodeEnumCurrencyType` (`+0x2c` -> `mail+0x34`): `1..14` (`1` = Credits/Gold; values outside `1..14` default to `1` in `FUN_1406b33f0`) |
| 9 | 64 | u64 | `gift_amount` | attached gift currency amount (`+0x30` -> `mail+0x38`, Lua `monGift`) |
| 10 | 64 | u64 | `cod_amount` | Cash-on-Delivery required amount in Credits (`Money` type `1`, `+0x38` -> `mail+0x40`, Lua `monCod`) |
| 11 | 32 | f32 | `expiration_days` | remaining time until expiration in days (`+0x40`, IEEE 754 float read via 32-bit `FUN_14006c1c0`); converted on arrival to a Windows `FILETIME` deadline at `mail+0x70 = GetSystemTimeAsFileTime() + expiration_days * 864000000000` (`FUN_1401e82f0`), then read back via `FUN_1401e83a0` as `fExpirationTime` |
| 12 | 32 | u32 | `flags` | mail state bitmask (`+0x44` -> `mail+0x4c`): bit 1 (`0x02`) = `bIsRead`; bit 2 (`0x04`) = `bIsSaved`; bit 3 (`0x08`) = **not** returnable (`bIsReturnable = ~(flags >> 3) & 1`); bit 5 (`0x20`) = `bNoExpiry`; bit 6 (`0x40`) = `bIsGift` |
| 13 | struct | ItemCharacterIdentity | `sender_identity` | `{14-bit realm_id, u64 character_id}` (`+0x48` -> `mail+0x50..+0x5f`, `FUN_1400852f0`); when both fields are nonzero, resolves `strSenderName` via `FUN_1403f82f0` (with async callback `FUN_14062a080` -> `RefreshMail`) and enables `Mail:PrepareInfractionReport()` (`FUN_1406b4850`) |
| 14 | 32 | u32 | `attachment_count` | number of `MailAttachmentRecord` entries (`+0x58` -> `mail+0x60` / `mail+0x80`; UI displays at most `10`) |
| 15 | attachment_count x struct | MailAttachmentRecord[attachment_count] | `attachments` | attached item previews (`*(+0x60)` -> `*(mail+0x68)` / `*(mail+0x78)`) |

## MailAttachmentRecord

`read FUN_1400a9450` / `write FUN_1400a9260`, fixed 676 bits (`0x2a4`), in-memory size `0x60`. Element of `MailHeaderRecord.attachments` in [0x05A3 MailMessages](0x05A3-MailMessages.md); unpacked in `FUN_1406b33f0` (`0x1406b3eda..0x1406b42fe`) to construct a preview `Item` userdata (`tAttachment.itemAttached`), `nStackCount`, and 1-based `nServerIndex`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | `Item2.tbl` ID (`+0x00`); `0` or unknown `Item2` row causes `FUN_1406b33f0` to skip the slot |
| 1 | 32 | u32 | `stack_count` | stack size (`+0x04`, Lua `tAttachment.nStackCount`) |
| 2 | 32 | s32 | `unknown_08` | 32-bit signed integer (`+0x08`, written via `FUN_1400a72a0`); not read by `FUN_1406b33f0` (candidate: item charges / durability) |
| 3 | 64 | u64 | `random_stat_data` | per-instance stat/special roll (`+0x10`, unpacked by `FUN_14040bd50`: low 7 bytes + top byte, same encoding as `ItemRecord.unknown_28`) |
| 4 | 32 | u32 | `rune_socket_types` | packed rune/sigil socket layout (`+0x18`, same encoding as `ItemRecord.rune_layout`): bits `0..2` (`3`b), bits `3..5` (`3`b), bit `6` (`1`b flag), and bits `7..30` (`8 x 3`b socket types `0..7`); bit `31` unused |
| 5 | 64 | u64 | `dye_data` | packed dyes (`+0x20`, same encoding as `ItemRecord.unknown_38`): bits `0..3` (`4`b dye mask) + bits `4..13`, `14..23`, `24..33` (`3 x 10`b dye IDs) |
| 6 | 18 | bits | `schematic_id` | crafted schematic ID (`+0x28`, same as `ItemRecord.unknown_70`; `0` for non-crafted items) |
| 7 | 20 bytes | u8[20] | `multipliers_raw` | 20 raw bytes (`+0x2c..+0x3f`, `FUN_140337160` / `FUN_1403360d0`): `f32[5]` crafted stat multipliers (`1.0f` = `0x3f800000` for unused/default multipliers) |
| 8 | 32 bytes | u8[32] | `runes_raw` | 32 raw bytes (`+0x40..+0x5f`, `FUN_140337160` / `FUN_1403360d0`): `u32[8]` socketed rune / microchip IDs (`0` for empty sockets) |

## StoreCategoryEntry

`read FUN_1400a1170`, in-memory size `0x20`. Element of [0x0988 StoreCatalogHeader](0x0988-StoreCatalogHeader.md); stored into `mgr+0x48` by `FUN_14044c170` and linked into a parent/child tree under root `26` (Live) or `51` (PTR, `(*(u8*)(*(u64*)(DAT_140c635f0 + 0x16e8) + 4) & 1) != 0`) by `FUN_14044cff0`. Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | localized category display name (`+0x00` -> `cat+0x10`, `FUN_140336a40`, Lua `strName`) |
| 1 | str | wstring | `description` | localized category description (`+0x08` -> `cat+0x18`, `FUN_140336a40`, Lua `strDescription`) |
| 2 | 32 | u32 | `category_id` | unique category ID (`+0x10` -> `cat+0x00`, Lua `nId`; special client-recognized IDs: root `26` Live / `51` PTR, Featured `76` Live / `77` PTR `GameFormula[1320]`, Signature-only goods `214`, NCoin->ProtoBucks top-up `216`, Loyalty rewards `166`) |
| 3 | 32 | u32 | `parent_id` | parent `category_id` (`+0x14` -> `cat+0x04`; `0` for root `26`/`51` or standalone categories like `76`/`216`, `26`/`51` for primary left-sidebar categories) |
| 4 | 32 | u32 | `priority` | sort priority (`+0x18` -> `cat+0x08`, Lua `nPriority`; positive values sort ascending before `0`) |
| 5 | 1 | bits | `b_displayable` | `1` to include in `StorefrontLib.GetCategories()` sidebar tree (`+0x1c` -> `cat+0x0c`), `0` for hidden/non-sidebar categories (`76` Featured, `216` TopUp, `166` Loyalty) |

## StoreVirtualCurrencyPackage

`read FUN_1400a1230`, in-memory size `0x20`. Element of [0x0988 StoreCatalogHeader](0x0988-StoreCatalogHeader.md) (and unhandled `0x098F`); stored into `mgr+0x38` by `FUN_14044c170` and exposed by `StorefrontLib.GetVirtualCurrencyPackages()` (`FUN_1404eec80`). Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `package_id` | virtual-currency package ID (`+0x00` -> `pkg+0x00`, Lua `nId`, echoed in C2S [0x082C](0x082C-StorefrontPurchaseVirtualCurrencyPackage.md)) |
| 1 | str | wstring | `name` | localized package display name (`+0x08` -> `pkg+0x08`, `FUN_140336a40`, Lua `strName`) |
| 2 | 32 | u32 | `currency_amount` | virtual currency units granted (`+0x10` -> `pkg+0x10`, Lua `monCurrency` in `ProtoBucks = 11` NA/EU or `AccountCurrency = 12` China) |
| 3 | 32 | f32 | `real_price` | real-money price (`+0x14` -> `pkg+0x18`, IEEE 754 float via `FUN_14006c1c0`, Lua `nPrice`, echoed in C2S [0x082C](0x082C-StorefrontPurchaseVirtualCurrencyPackage.md)) |
| 4 | 32 | u32 | `bonus_or_flags` | extra `u32` stored at `pkg+0x14` (`+0x18` in wire struct); unread by `FUN_1404eec80` |

## StoreOfferGroup

`read FUN_1400a0fa0`, in-memory size `0x40`. Element of [0x098B StoreCatalogOffers](0x098B-StoreCatalogOffers.md); stored into `mgr+0x58` (`0x58`-byte runtime node) by `FUN_14044b750` and unpacked for Lua by `FUN_1404ed920` (`StorefrontLib.GetOfferGroupInfo` / `GetOfferInfo`). Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `offer_group_id` | unique offer-group ID (`+0x00` -> `grp+0x00`, Lua `nId`) |
| 1 | 32 | u32 | `display_flags` | `StorefrontLib.CodeEnumDisplayFlag` bitmask (`+0x04` -> `grp+0x04`, Lua `tDisplayFlags`): `0x1` = `New`, `0x2` = `Recommended`, `0x4` = `Popular`, `0x8` = `LimitedTime` |
| 2 | str | wstring | `name` | explicit localized group name (`+0x08` -> `grp+0x30`, `FUN_140336a40`); when empty (`L""`), `FUN_1404ed920` falls back to `StoreDisplayInfo.localizedTextIdName` |
| 3 | str | wstring | `description` | localized group description (`+0x10` -> `grp+0x38`, `FUN_140336a40`, Lua `strDescription` unless overridden by `StoreOffer.variant_description`) |
| 4 | 14 | bits | `display_info_override` | `StoreDisplayInfo.tbl` ID (`+0x18` -> `grp+0x48`); when `0`, `FUN_14044d0a0` resolves from the group's `StoreOfferItem`s' `AccountItem.storeDisplayInfoId` |
| 5 | 32 | u32 | `offer_count` | number of `StoreOffer` variants in this group (`+0x1c`) |
| 6 | offer_count x struct | StoreOffer[offer_count] | `offers` | variant offers (`*(+0x20)`, `FUN_1400a0dc0`) |
| 7 | 32 | u32 | `category_count` | number of `(category_id, priority)` memberships (`+0x28`, single `u32` sizing both arrays below) |
| 8 | category_count x 32 | u32[category_count] | `category_ids` | `category_count * 4` raw bytes (`*(+0x30)`, `FUN_140337160`): `StoreCategoryEntry.category_id` values containing this group |
| 9 | category_count x 32 | u32[category_count] | `category_priorities` | `category_count * 4` raw bytes (`*(+0x38)`, `FUN_140337160`): per-category sort priority (`OfferSort` sorts positive priorities ascending before `0`) |

## StoreOffer

`read FUN_1400a0dc0`, in-memory size `0x50`. Element of `StoreOfferGroup.offers` in [0x098B StoreCatalogOffers](0x098B-StoreCatalogOffers.md); stored into `mgr+0x68` (`0x60`-byte runtime node) by `FUN_14044b750`. Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `offer_id` | unique offer ID (`+0x00` -> `offer+0x00`, Lua `nOfferId`, echoed in [0x082A](0x082A-StorefrontPurchaseOffer.md) / [0x0828](0x0828-StorefrontGiftOffer.md)) |
| 1 | str | wstring | `variant_name` | variant label (`+0x08` -> `offer+0x08`, `FUN_140336a40`, Lua `strVariant` e.g. `"x1"`, `"x5"`, `"30 Days"`) |
| 2 | str | wstring | `variant_description` | variant-specific description override (`+0x10` -> `offer+0x20`, `FUN_140336a40`; if empty, `FUN_1404ed920` uses `StoreOfferGroup.description`) |
| 3 | 8 bytes | u8[8] | `base_prices_raw` | 8 raw bytes (`+0x18..+0x1f`, `FUN_140337160`) = `f32 base_prices[2]` (`offer+0x28..+0x2f`): `[0]` Premium currency (`ProtoBucks = 11` on NA/EU; `NCoin = 7` if category `216`), `[1]` Alternative currency (`Omnibits = 6`, or `Loyalty = 8` if category `166`). **`0.0f` means NOT sold in that currency**; for a free (`0`-price) offer, set `base_prices[i] > 0.0f` and attach a 100% `StoreOfferDiscount` with `discounted_price = 0.0f` |
| 4 | 32 | u32 | `purchase_result_display_type` | `StorefrontLib.CodeEnumPurchaseResultDisplayType` (`+0x20` -> `offer+0x30`, Lua `ePurchaseResultDisplayType`): `0` = `AccountInventory`, `1` = `CurrencyTopUp`, `2` = `SubscriptionTime`, `3` = `LoyaltyRewards` |
| 5 | 64 | u64 | `expiration_filetime` | UTC Windows `FILETIME` (`+0x28` -> `offer+0x38`, 100-ns ticks since `1601-01-01T00:00:00Z`). **Must be in the future** (e.g. `0x022F70D587580000` = `2099-01-01T00:00:00Z`) or `FUN_14044e0d0` deletes the offer immediately after `0x0987` |
| 6 | 8 | u8 | `required_tier` | required premium tier (`+0x30` -> `offer+0x40`, `FUN_14006be30`). Used directly on China (`gmode == 1`); on NA/EU (`gmode == 0`), `FUN_1404ed920` ignores this byte and sets `nRequiredTier = 1` iff the group belongs to category `214` |
| 7 | 32 | u32 | `discount_count` | number of `StoreOfferDiscount` entries (`+0x34`) |
| 8 | discount_count x struct | StoreOfferDiscount[discount_count] | `discounts` | per-currency discounts (`*(+0x38)`, `FUN_1400a0d20`) |
| 9 | 32 | u32 | `item_count` | number of `StoreOfferItem` entries (`+0x40`) |
| 10 | item_count x struct | StoreOfferItem[item_count] | `items` | items/subscriptions granted by this offer (`*(+0x48)`, `FUN_1400a0c90`) |

## StoreOfferDiscount

`read FUN_1400a0d20`, fixed 199 bits (`0xc7`), in-memory size `0x20`. Element of `StoreOffer.discounts` in [0x098B StoreCatalogOffers](0x098B-StoreCatalogOffers.md); evaluated by `FUN_14044fa30` and unpacked by `FUN_1404ed920` (`tPremium` / `tAlternative`). Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `currency_type` | `AccountCurrencyType.tbl` ID (`+0x00`; e.g. `11` = `ProtoBucks`, `6` = `Omnibits`, `8` = `Loyalty`, `7` = `NCoins`) |
| 1 | 32 | f32 | `discounted_price` | effective sale price (`+0x04`, `FUN_14006c1c0`, Lua `monPrice`; `0.0f` is valid here and produces a `0`-cost purchase when `discount_type != 0` and `base_prices[slot] > 0.0f`) |
| 2 | 2 | bits | `discount_type` | `StorefrontLib.CodeEnumDiscountType` (`+0x08`, Lua `eDiscountType`): `0` = `None` (**ignored** by `FUN_14044fa30`!), `1` = `Fixed`, `2` = `Percentage` |
| 3 | 32 | f32 | `discount_amount` | discount magnitude (`+0x0c`, `FUN_14006c1c0`, Lua `nDiscountAmount`, e.g. `100.0f` for 100% off) |
| 4 | 64 | u64 | `start_filetime` | UTC Windows `FILETIME` when discount starts (`+0x10`, `0` = already active) |
| 5 | 64 | u64 | `end_filetime` | UTC Windows `FILETIME` when discount expires (`+0x18`; must exceed `GetSystemTimeAsFileTime()`, e.g. `0x022F70D587580000`) |

## StoreOfferItem

`read FUN_1400a0c90`, in-memory size `0x10`. Element of `StoreOffer.items` in [0x098B StoreCatalogOffers](0x098B-StoreCatalogOffers.md); dispatches `item_type` (`0..2`) through `0x140c1e858` and unpacks to Lua `tItems` via `FUN_1404ee030`. Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `item_type` | `StorefrontLib.CodeEnumOfferItemType` (`+0x00`, `0..2`, Lua `eOfferItemType`), indexes `0x140c1e858` |
| 1 | union | StoreOfferItemTarget[item_type] | `target` | item/subscription payload (`+0x04..+0x0b`) |
| 2 | 32 | u32 | `count` | stack / multiple count (`+0x0c`, Lua `nCount`) |

| type | body struct | name | read |
|---|---|---|---|
| 0 | StoreOfferItemGameItem | `GameItem` | FUN_14007c3a0 |
| 1 | StoreOfferItemSubscription | `Subscription` | FUN_14007a040 |
| 2 | StoreOfferItemInt | `Unknown2` | FUN_14007ab50 |

## StoreOfferItemGameItem

`read FUN_14007c3a0`, in-memory size 4. `StoreOfferItemTarget` variant for `item_type = 0` (`GameItem`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `account_item_id` | `AccountItem.tbl` ID (`+0x04`, unpacked by `FUN_1404e2a00` into Lua `tAccountItem`) |

## StoreOfferItemSubscription

`read FUN_14007a040`, in-memory size 8. `StoreOfferItemTarget` variant for `item_type = 1` (`Subscription`, used for Signature offers).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_type` | `StorefrontLib.CodeEnumDurationType` (`+0x04`, Lua `eUnitType`): `0` = `Undefined`, `1` = `Millisecond`, `2` = `Second`, `3` = `Minute`, `4` = `Day`, `5` = `Week`, `6` = `Month`, `7` = `Year` |
| 1 | 32 | u32 | `duration` | duration count in `unit_type` units (`+0x08`, Lua `nDuration`, e.g. `{unit_type = 4, duration = 30}` for 30 days or `{unit_type = 6, duration = 12}` for 12 months) |

## StoreOfferItemInt

`read FUN_14007ab50`, in-memory size 4. `StoreOfferItemTarget` variant for `item_type = 2` (unexposed by `FUN_1404ee030`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `value` | 32-bit unsigned integer (`+0x04`) |

## StorePurchaseOfferCore

`write FUN_1400acf80`, fixed 225 bits (`0xe1`), in-memory size `0x30`. Body of [0x082A StorefrontPurchaseOffer](0x082A-StorefrontPurchaseOffer.md) and header of [0x0828 StorefrontGiftOffer](0x0828-StorefrontGiftOffer.md), built by `FUN_140450720` / `FUN_1404507e0`. Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `offer_id` | `StoreOffer.offer_id` being purchased (`+0x00`) |
| 1 | 5 | bits | `currency_type` | `AccountCurrencyType.tbl` ID selected by the buyer (`+0x04`: `11` = `ProtoBucks`, `6` = `Omnibits`, `8` = `Loyalty`, `7` = `NCoins`) |
| 2 | 32 | f32 | `unit_price` | client's expected effective per-unit price (`+0x08`, `FUN_14006bd80`; `0.0f` when buying a 100%-discounted free offer; server validates and returns `InvalidPrice = 3` on mismatch) |
| 3 | 14 | bits | `language_id` | client `Language.tbl` ID (`+0x0c`, from `*(u32*)(DAT_140c7aac0 + 8)`) |
| 4 | 32 | u32 | `category_id` | UI category context from which the offer was bought (`+0x10`, `0` when bought outside a category view) |
| 5 | struct | ItemCharacterIdentity | `buyer` | `{14-bit realm_id, u64 character_id}` of the active character (`+0x18..+0x27`, `FUN_140085170`; `{0, 0}` when bought in pregame character select) |
| 6 | 32 | u32 | `quantity` | number of offer units purchased (`+0x28`, `>= 1`) |

## StoreHistoryEntry

`read FUN_1400a14c0`, in-memory size `0x40`. Element of [0x098E StorePurchaseHistory](0x098E-StorePurchaseHistory.md); stored into `mgr+0x1b8` by `FUN_14044c540` and exposed by `StorefrontLib.GetPurchaseHistory()` (`FUN_1404efb10`). Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `purchase_id` | unique transaction ID (`+0x00`, Lua `nId`) |
| 1 | 64 | u64 | `purchase_filetime` | UTC Windows `FILETIME` of purchase (`+0x08`, unpacked via `FileTimeToSystemTime` into Lua `tPurchaseDate`) |
| 2 | 5 | bits | `account_currency` | `AccountCurrencyType.tbl` ID (`+0x10`): nonzero emits Lua `monPrice` (`Money` userdata); `0` marks a real-currency purchase using `real_currency` + `price` |
| 3 | 3 | bits | `real_currency` | `StorefrontLib.CodeEnumRealCurrency` (`+0x14`, used when `account_currency == 0`): `0` = `USD`, `1` = `GBP`, `2` = `EUR` (Lua `eRealCurrency`) |
| 4 | 32 | f32 | `price` | total amount paid (`+0x18`, `FUN_14006c1c0`; converted to integer `monPrice` when `account_currency != 0`, or float `nPrice` when `account_currency == 0`) |
| 5 | str | wstring | `name` | localized offer/package name (`+0x20`, `FUN_140336a40`, Lua `strName`) |
| 6 | 1 | bits | `b_refunded` | `1` if refunded (`+0x28`, Lua `bRefunded`) |
| 7 | 64 | u64 | `refunded_filetime` | UTC Windows `FILETIME` of refund (`+0x30`, unpacked into Lua `tRefundedDate` when `b_refunded == 1`) |
| 8 | 32 | u32 | `quantity` | units purchased (`+0x38`, Lua `nQuantity`) |

## AccountCurrencyEntry

Inline reader in `FUN_1400a0430` (`0x1400a04b8..0x1400a04cf`), fixed 69 bits, in-memory size `0x10`. Element of [0x0966 AccountCurrencyList](0x0966-AccountCurrencyList.md); applied to `mgr+0xd0 + currency_type*8` by `FUN_140005600`. Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `currency_type` | `AccountCurrencyType.tbl` ID (`+0x00`, `4..18`; types `1..3` are ignored by `FUN_140005600` because their balances are counted from bound `AccountItem`s in `mgr+0x68`) |
| 1 | 64 | u64 | `amount` | integer balance (`+0x08`; note `ProtoBucks = 11` and `Omnibits = 6` have `1:1` integer-to-display units) |

## AccountEntitlement

Read inline by `FUN_140080710` (two `FUN_14006c090(.., 0x20)` per element), fixed 64 bits, in-memory size `0x08`; the same layout as the body of [0x0973 AccountEntitlementUpdate](0x0973-AccountEntitlementUpdate.md) (`FUN_14007a040`). Element of [0x0968 AccountEntitlements](0x0968-AccountEntitlements.md); upserted into `mgr+0x98` by `FUN_1400062c0`. Added 2026-12-15.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `entitlement_id` | `Entitlement.tbl` ID (`+0x00`) |
| 1 | 32 | u32 | `count` | account entitlement count (`+0x04`); `0` = not held / cleared |

## AccountItemCooldown

`read FUN_14007a040`, fixed 64 bits, in-memory size `0x08`. Element of [0x0969 AccountItemCooldowns](0x0969-AccountItemCooldowns.md) and body of [0x0974 AccountItemCooldownUpdate](0x0974-AccountItemCooldownUpdate.md); stored into `mgr+0x88` by `FUN_1400051c0` / `FUN_1400061e0`. Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `cooldown_group_id` | `AccountItemCooldownGroup.tbl` ID (`+0x00`, referenced by `AccountItem.accountItemCooldownGroupId`) |
| 1 | 32 | u32 | `remaining_seconds` | remaining cooldown in seconds (`+0x04`; client stores deadline `tick_ms + remaining_seconds * 1000`, or removes entry when `0`) |

## AccountItemRecord

`read FUN_1400a9c20`, fixed 180 bits (`0xb4`), in-memory size `0x28`. Element of [0x096D AccountItemList](0x096D-AccountItemList.md) and body of [0x0975 AccountItemAdd](0x0975-AccountItemAdd.md) (also inside `0x096A` / `0x096B`); stored into bound account inventory `mgr+0x68` by `FUN_140006000` and exposed by `AccountItemLib.GetAccountItems()` (`FUN_1404e3e10`). Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guid` | unique 64-bit bound account-item instance ID (`+0x00` -> `rec+0x00`, Lua `index`, echoed in C2S [0x0839 TakeAccountItem](0x0839-TakeAccountItem.md) and S2C [0x097C AccountItemRemove](0x097C-AccountItemRemove.md)) |
| 1 | 32 | u32 | `account_item_id` | `AccountItem.tbl` ID (`+0x08` -> `rec+0x08`, the ID itself: `FUN_1404e2120` looks the row up from it) |
| 2 | 5 | bits | `unknown_0c` | 5-bit value (`+0x0c` -> `rec+0x10`); unread by `FUN_1404e3e10` (candidate: purchase `AccountCurrencyType` or source tag; `0` safe) |
| 3 | 1 | bits | `unknown_10` | 1-bit flag (`+0x10` -> `rec+0x14`); unread by `FUN_1404e3e10` (`0` safe) |
| 4 | struct | ItemCharacterIdentity | `identity` | `{14-bit realm_id, u64 character_id}` (`+0x18..+0x27` -> `rec+0x18..+0x27`, `FUN_1400852f0`; `{0, 0}` for normal account-wide bound items) |

## AccountPendingItemRecord

`read FUN_1400a9b20`, in-memory size `0x60`. Element of [0x0979 AccountPendingItemsList](0x0979-AccountPendingItemsList.md) and body of [0x0976 AccountPendingItemAdd](0x0976-AccountPendingItemAdd.md); inserted by `FUN_140005bf0` into grouped escrow `mgr+0x38` when `group_id` is non-empty (exposed by `AccountItemLib.GetPendingAccountItemGroups()` `FUN_1404e2120`) or ungrouped `mgr+0x28` when `group_id` is empty (`AccountItemLib.GetPendingAccountSingleItems()` `FUN_1404e3550`, **not** displayed by stock `AccountInventory.lua`!). Added 2026-11-18; see [_STORE.md](_STORE.md).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guid` | unique 64-bit pending item instance ID (`+0x00` -> `rec+0x00`, Lua `index`) |
| 1 | 32 | u32 | `account_item_id` | `AccountItem.tbl` ID (`+0x08` -> `rec+0x08` row ptr) |
| 2 | 64 | u64 | `created_or_expiry_filetime` | UTC Windows `FILETIME` (`+0x10` -> `rec+0x18`); unread by `AccountInventory.lua` |
| 3 | str | wstring | `group_id` | escrow group identifier (`+0x18` -> `rec+0x38`, `FUN_140336a40`, Lua `identifier`, echoed in [0x0233](0x0233-ClaimPendingItemGroup.md), [0x03F1](0x03F1-GiftPendingItemGroupToAccount.md), [0x03F2](0x03F2-GiftPendingItemGroupToCharacter.md), [0x07C6](0x07C6-ReturnPendingGift.md), [0x097D](0x097D-AccountPendingItemGroupRemove.md)). **Must be non-empty** (e.g. `L"1"`) so `AccountInventory.lua`'s Escrow list (`GetPendingAccountItemGroups`) sees it |
| 4 | 32 | u32 | `can_return_flag` | nonzero enables `canReturn` (`+0x20` -> `rec+0x28`, `FUN_1404e2120` sets `canReturn = (rec->can_return_flag != 0)`) |
| 5 | struct | ItemCharacterIdentity | `gifter_identity` | `{14-bit realm_id, u64 character_id}` (`+0x28..+0x37` -> `rec+0x30..+0x3f`, `FUN_1400852f0`); `{0, 0}` for self-purchased escrow items (enables `canGift`), nonzero for received gifts (`NoRegift` disables `canGift`) |
| 6 | 64 | u64 | `unknown_38` | 64-bit integer (`+0x38` -> `rec+0x40`); unread by `FUN_1404e2120` (`0` safe) |
| 7 | 5 | bits | `purchase_currency_type` | `AccountCurrencyType.tbl` ID used to buy the item (`+0x40` -> `rec+0x4c`; `== 6` `Omnibits` disables `canGift` in `FUN_1404e2120`) |
| 8 | 64 | u64 | `gift_return_deadline_filetime` | UTC Windows `FILETIME` (`+0x48` -> `rec+0x58`); when `> GetSystemTimeAsFileTime()`, exposes remaining return time in `giftReturnTimeRemaining` |
| 9 | struct | ItemCharacterIdentity | `recipient_identity` | trailing `{14-bit realm_id, u64 character_id}` (`+0x50..+0x5f`, `FUN_1400852f0`); unread by `FUN_140005bf0` (`{0, 0}` safe) |
## NameLookupRecord

`read FUN_1400a2eb0`, in-memory size `0x60`. Header record of [0x0599 CharacterNameLookupResponse](0x0599-CharacterNameLookupResponse.md); unpacked by `FUN_1403f3b50` to populate the character-name cache (`FUN_1403f8590` when `status == 0`) and wake pending callbacks in `world+0x6808` and `world+0x6810`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `status` | lookup result code (`+0x00`): `0` = resolved (inserts `name` into cache via `FUN_1403f8590`), nonzero = not found or error |
| 1 | 14 | bits | `realm_id` | target character's realm ID (`+0x08`, matched against `callback+0x20`) |
| 2 | 64 | u64 | `character_id` | target character's 64-bit ID (`+0x10`, matched against `callback+0x28`) |
| 3 | 16 + n x 16 | wstring16 | `name` | resolved UTF-16 character name (`+0x18..+0x57`, `FUN_140336bb0`, capacity 0x20) |
| 4 | 14 | bits | `origin_realm_id` | secondary 14-bit realm ID (`+0x58`; unread by `FUN_1403f3b50`) |

## KeyBindingEntry

`read FUN_14008c9d0 / write FUN_14008c6f0`, fixed 398 bits (`0x18e`), in-memory size `0x34`. Element of [0x056F KeyBindingSetData](0x056F-KeyBindingSetData.md); packs one input action's three binding slots (`0..2`) in struct-of-arrays order (`FUN_1404db030` / `FUN_1404d7130`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `action_id` | input action ID (`+0x00`, action table at `*(world+0x7588)`) |
| 1 | 32 | u32 | `slot0_device` | binding slot 0 device or input type (`+0x04`, action entry `+0x9c`) |
| 2 | 32 | u32 | `slot1_device` | binding slot 1 device or input type (`+0x08`, action entry `+0xb8`) |
| 3 | 32 | u32 | `slot2_device` | binding slot 2 device or input type (`+0x0c`, action entry `+0xd4`) |
| 4 | 32 | u32 | `slot0_code` | binding slot 0 key or button code (`+0x10`, action entry `+0xa4`) |
| 5 | 32 | u32 | `slot1_code` | binding slot 1 key or button code (`+0x14`, action entry `+0xc0`) |
| 6 | 32 | u32 | `slot2_code` | binding slot 2 key or button code (`+0x18`, action entry `+0xdc`) |
| 7 | 32 | u32 | `slot0_modifiers` | binding slot 0 modifier bitmask (`+0x1c`, action entry `+0xa0`) |
| 8 | 32 | u32 | `slot1_modifiers` | binding slot 1 modifier bitmask (`+0x20`, action entry `+0xbc`) |
| 9 | 32 | u32 | `slot2_modifiers` | binding slot 2 modifier bitmask (`+0x24`, action entry `+0xd8`) |
| 10 | 32 | u32 | `reserved_28` | zeroed on C2S write by `FUN_1404db030` (`+0x28`) |
| 11 | 32 | u32 | `reserved_2c` | zeroed on C2S write by `FUN_1404db030` (`+0x2c`) |
| 12 | 32 | u32 | `reserved_30` | zeroed on C2S write by `FUN_1404db030` (`+0x30`) |

## StatExperienceEntry

`read FUN_140095660`, fixed 85 bits (`0x55`), in-memory size `0x10`. Element of [0x091B UnitExperienceGainList](0x091B-UnitExperienceGainList.md); applied to the local world/unit progression tracker by `FUN_14046a3d0` when `amount > 0.0f`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `kind` | 3-bit progression category (`+0x00`, first argument to `FUN_14046a3d0`) |
| 1 | 18 | bits | `target_id` | 18-bit table row ID (`+0x04`, second argument to `FUN_14046a3d0`) |
| 2 | 32 | u32 | `sub_id` | 32-bit auxiliary ID (`+0x08`, third argument to `FUN_14046a3d0`) |
| 3 | 32 | f32 | `amount` | float gain amount (`+0x0c`, read via `FUN_14006c1c0`; ignored when `<= 0.0f`) |

## CostumeSlotEntry

`write FUN_1400a63a0`, fixed 114 bits (`0x72`), in-memory size `0x10`. One of the 7 equipment appearance slots in [0x0255 CostumeSaveRequest](0x0255-CostumeSaveRequest.md) (`FUN_14073fe40`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_or_unlock_id` | 18-bit Holo-Wardrobe item or unlock ID (`+0x00`, `costume + 0x18 + 4*i`; `0` = clear/hidden) |
| 1 | 12 bytes | u8[12] | `dyes_raw` | 12 raw bytes (`+0x04..+0x0f`, `FUN_1403360d0`): three `u32` dye IDs (`costume + 0x8c + 12*i`) |

## GenericMapNodeEntry

`read FUN_1400812e0`, fixed 15 bits (`0x0f`), in-memory size `0x08`. Element of [0x0758 GenericMapShow](0x0758-GenericMapShow.md); unpacked by `FUN_1404315c0` into a Lua `{oNode, bEnabled}` entry when `node_id` resolves in `GenericMapNode.tbl` (`FUN_140200aa0`) and belongs to the parent `GenericMap.tbl` row. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `node_id` | `GenericMapNode.tbl` row ID (`+0x00`, `maxid = 171`) |
| 1 | 1 | bool | `enabled` | node availability (`+0x04`, exposed as Lua `bEnabled`) |

## AchievementRecord

`read FUN_14008c450`, fixed 143 bits (`0x8f`), in-memory size `0x18`. Element of [0x00AE AchievementSnapshot](0x00AE-AchievementSnapshot.md) and [0x00AF AchievementUpdate](0x00AF-AchievementUpdate.md); applied to the client achievement manager (`DAT_140c65c28`) by `FUN_140643f00`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `achievement_id` | `Achievement.tbl` row ID (`+0x00`, `maxid = 8306`) |
| 1 | 32 | u32 | `checklist_bitmask` | 32-bit checklist completion mask (`+0x04`, stored at `progress + 0x14`; bits `0..31` tested by `FUN_140642a00` for `Achievement:GetChecklistItems`) |
| 2 | 32 | u32 | `progress_count` | numeric progress counter (`+0x08`, stored at `progress + 0x18`, read by `Achievement:GetNumCompleted`) |
| 3 | 64 | u64 | `completed_filetime` | Windows `FILETIME` of completion (`+0x10`, stored at `progress + 0x20`; `0` = incomplete, nonzero = completed in `Achievement:IsComplete` and formatted by `Achievement:GetDateCompleted`) |

## ZoneCompletionEntry

Inline in `read FUN_14008eb30`, fixed 46 bits (`0x2e`), in-memory size `0x08`. Element of both `CDatacubeManager` (`DAT_140c659b0`) arrays in [0x00E0 ZoneCompletionSnapshot](0x00E0-ZoneCompletionSnapshot.md) (`FUN_1404a75d0`). Updated 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `entry_id` | `Datacube.tbl` row ID in array 1 (`maxid = 887`) or `DatacubeVolume.tbl` row ID in array 2 (`maxid = 446`) (`+0x00`) `[code][table]` |
| 1 | 32 | u32 | `checklist_bitmask` | collection/part bitmask (`+0x04`; popcounted against `Datacube.unlockCount` at `+0x2c` for `Chronicle` entries or volume datacube count in `FUN_1404a8430`) `[code][table]` |

## HazardStateEntry

`read FUN_1400aaff0 / write FUN_1400aaf40` (`size FUN_1400aaef0`), fixed 200 bits (`0xc8`), in-memory size `0x34`. Element of [0x010A HazardStateUpdate](0x010A-HazardStateUpdate.md); stored in `DAT_140c659a8 + 0x30` by `FUN_1404a63a0` and queried on [0x0109 HazardNotify](0x0109-HazardNotify.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `hazard_id` | `Hazard.tbl` row ID (`+0x00`, `maxid = 171`) |
| 1 | 3 | bits | `hazard_scope` | 3-bit scope or category (`+0x04`) |
| 2 | 32 | f32 | `meter_value` | current hazard meter value (`+0x08`, `FUN_14006c1c0`) |
| 3 | 32 | f32 | `meter_threshold` | max or threshold float (`+0x0c`, `FUN_14006c1c0`) |
| 4 | 32 | u32 | `source_id` | volume or unit identifier (`+0x10`, initialized to `0xffffffff` before copy) |
| 5 | 18 | bits | `spell_or_tooltip_id` | 18-bit `Spell4.tbl` or `LocalizedText.tbl` ID (`+0x14`) |
| 6 | 32 | u32 | `minimap_unit_id` | unit ID passed to `HazardShowMinimapUnit` / `HazardRemoveMinimapUnit` (`+0x18`) |
| 7 | 32 | u32 | `aux_value` | auxiliary 32-bit value (`+0x1c`) |
| 8 | 1 | bool | `has_minimap_unit` | enables `HazardShowMinimapUnit` / `HazardRemoveMinimapUnit` when `Hazard.flags & 8` is set (`+0x20`) |
| 9 | 1 | bool | `flag_24` | 1-bit state flag (`+0x24`) |
| 10 | 1 | bool | `flag_28` | 1-bit state flag (`+0x28`) |
| 11 | 1 | bool | `flag_2c` | 1-bit state flag (`+0x2c`) |
| 12 | 1 | bool | `flag_30` | 1-bit state flag (`+0x30`) |

## HazardMarkerPoint

`read FUN_1400ab410 / write FUN_1400ab310`, fixed 65 bits (`0x41`), in-memory size `0x0c`. Element of [0x010B HazardRegionMarkersUpdate](0x010B-HazardRegionMarkersUpdate.md) (`FUN_1404a67a0`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `x` | multiplicative scale on a hazard's meter max (`+0x00`, `FUN_14006c1c0`; read by `FUN_1404a60e0`) |
| 1 | 32 | f32 | `z` | additive offset on a hazard's meter max (`+0x04`, `FUN_14006c1c0`; read by `FUN_1404a60e0`) |
| 2 | 1 | bool | `flag` | 1-bit marker flag (`+0x08`) |

## CharacterTitleEntry

`read FUN_14008e970`, fixed 48 bits (`0x30`), in-memory size `0x10`. Element of [0x018B CharacterTitleList](0x018B-CharacterTitleList.md); unpacked into `world + 0x6308` by `FUN_140615f20`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `title_id` | `CharacterTitle.tbl` row ID (`+0x00`, `maxid = 1236`, stored at `entry + 0x08`) |
| 1 | 1 | bool | `flag_04` | `+0x04`, stored at `entry + 0x14` (`tree_node + 0x3c`): the bit 0x018A's revoke sets; while set the title is unusable (`FUN_1403d6d10`) |
| 2 | 1 | bool | `revoked` | `+0x08`, stored at `entry + 0x18` (`tree_node + 0x40`). Despite the name, `FUN_1403d6d10` reads it as what lets a title with a `scheduleId` be used; 0x018A's revoke sets field 1, not this one (`FUN_140615f20`, `FUN_1403ca390`) |
| 3 | 32 | u32 | `lifetime_remaining_ms` | remaining title lifetime in milliseconds (`+0x0c`, stored at `entry + 0x10`, with the client clock at arrival at `entry + 0x0c`; only read when the row's `lifeTimeSeconds` is non-zero) |

## ChallengeEntry

`read FUN_1400aa930 / write FUN_1400aa550`, fixed 598 bits (`0x256` = 502 bit-packed bits + 12 raw bytes), in-memory size `0x60`. Element of [0x00C7 ChallengeStateList](0x00C7-ChallengeStateList.md); copied into `DAT_140c65948 + 0x30` by `FUN_14048ded0` and exposed by `Challenges` / `ChallengesLib` Lua methods (`FUN_1406850e0..FUN_140686e20`, `FUN_1407109c0..FUN_140711470`). Added 2026-11-18; refined 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `challenge_id` | `Challenge.tbl` row ID (`+0x00`, `maxid = 834`, `Challenges:GetId`) |
| 1 | 4 | bits | `challenge_type` | `Challenge.challengeTypeEnum` (`+0x04`, `0..5`, indexes active slot `mgr + 0x68 + 8 * type`; `type == 5` coerced to `4` `ChallengeType_Item` in `Challenges:GetType` `FUN_140685170`) |
| 2 | 32 | u32 | `target_or_item_id` | dynamic `Item2.tbl` ID synthesized into a temporary `VirtualItem` when `challengeTypeEnum == 5` and `virtualItemIdDisplay == 0` (`+0x08`, `FUN_14048d3d0`) |
| 3 | 32 | u32 | `reserved_0c` | 32-bit state word copied into runtime entry (`+0x0c`, unread on client) |
| 4 | 32 | u32 | `reserved_10` | 32-bit state word copied into runtime entry (`+0x10`, unread on client) |
| 5 | 32 | u32 | `current_count` | discrete progress count (`+0x14`, `Challenges:GetCurrentCount` for non-percent/non-time-tiered; synthesized `VirtualItem` count in `FUN_14048d3d0`) |
| 6 | 32 | u32 | `total_count` | required target count (`+0x18`, `Challenges:GetTotalCount`; `> 1` check in `FUN_14048f880`) |
| 7 | 32 | u32 | `progress_or_checklist_bits` | multi-role progress word (`+0x1c`): time-tiered count when `challengeFlags & 8` (`FUN_140685210`); `Combat` percent hundredths (`val * 0.01f` -> `0..100`) when `type == 0 && (flags & 0x140) == 0 && total_count > 1` (`FUN_14048f9f0`); 32-bit target checklist bitmask when `type == 7` (`FUN_14048d610`) |
| 8 | 32 | u32 | `current_tier` | achieved tier during current run (`+0x20`, `0` = unearned, `1..3` = Bronze..Gold, `Challenges:GetCurrentTier`) |
| 9 | 32 | u32 | `display_tier` | highest achieved `ChallengeTier` (`+0x24`, `0..2` = Bronze..Gold or `0xffffffff` if uncompleted, `Challenges:GetDisplayTier` `FUN_140685540`) |
| 10 | 32 | u32 | `completion_count` | total completions (`+0x28`, `Challenges:GetCompletionCount`; updates `ZoneCompletion` category `2` via `FUN_1404cf010` when `> 0`) |
| 11 | 1 | bool | `in_start_area` | `1` when player is inside the challenge start/eligible area (`+0x2c`, `FUN_14048d5a0`, `ChallengesLib.AtChallengeStartLocation` `FUN_140710f40`) |
| 12 | 1 | bool | `is_activated` | `1` when challenge is currently running (`+0x30`, `Challenges:IsActivated`, timer flag `0x2`) |
| 13 | 1 | bool | `is_in_cooldown` | `1` when challenge is on cooldown (`+0x34`, `Challenges:IsInCooldown`, timer flag `0x4`) |
| 14 | 1 | bool | `left_area_flag` | `1` while out-of-area grace timer is running (`+0x38`, timer flag `0x8` in `FUN_14048dd20`) |
| 15 | 32 | u32 | `active_time_remaining_ms` | active timer ms remaining (`+0x3c`; `+= now_ms` on receipt, read by `ChallengesLib.GetTimeRemaining` flag `0x2`) |
| 16 | 32 | u32 | `duration_ms` | total challenge duration in ms (`+0x40`, `Challenges:GetDuration` returns `* 0.001f`) |
| 17 | 32 | u32 | `cooldown_remaining_ms` | cooldown ms remaining (`+0x44`; `+= now_ms` on receipt, read by `ChallengesLib.GetTimeRemaining` flag `0x4`) |
| 18 | 32 | u32 | `remaining_charges` | remaining activations before cooldown when `challengeFlags & 0x10` is set (`+0x48`, `Challenges:IsInCooldown` `FUN_140685ad0`) |
| 19 | 32 | u32 | `left_area_remaining_ms` | out-of-area warning timer ms remaining (`+0x4c`; `+= now_ms` on receipt, read by `ChallengesLib.GetTimeRemaining` flag `0x8` `FUN_14048dd20`) |
| 20 | 32 | u32 | `reserved_50` | 32-bit state word copied into runtime entry (`+0x50`, unread on client) |
| 21 | 3 x 32 | u32[3] | `tier_goal_counts` | 12 raw bytes (`+0x54..+0x5f`, `FUN_140337160`): three `u32` tier target counts copied into `CChallengeDef + 0x2c..+0x34` on initial receipt |

## PublicEventCustomStatPair

Inline in `read FUN_14007b1f0`, fixed 46 bits (`0x2e`), in-memory size `0x08`. Element of `PublicEventObjectiveCustomStats` (`VirtualItemDepot` `(virtual_item_id, count)` pair in `FUN_1405f2510` / `GetVirtualDepotItems` `FUN_14068e6c0`). Added 2026-11-18; refined 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `virtual_item_id` | `VirtualItem.tbl` row ID (`+0x00`, `maxid = 179`, inserted into `objective + 0xe0` RB-tree by `FUN_1405f2510`) |
| 1 | 32 | u32 | `count` | 32-bit virtual item count (`+0x04`, read by `PublicEventObjective:GetVirtualDepotItems` `FUN_14068e6c0` and `FUN_1405f6560`) |

## PublicEventObjectiveCustomStats

`read FUN_14007b1f0`, in-memory size `0x10`. Variant `3` of `PublicEventObjectiveState`, consumed by `VirtualItemDepot` (`publicEventObjectiveTypeEnum == 28`, vtable `0x140b6e670`, `FUN_1405f2510`). Added 2026-11-18; refined 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `PublicEventCustomStatPair` `(virtual_item_id, count)` entries (`+0x00`) |
| 1 | count x struct | PublicEventCustomStatPair[count] | `entries` | virtual item depot entries (`*(+0x08)`) |

## PublicEventObjectiveByte

`read FUN_14007b1d0`, fixed 8 bits, in-memory size `0x01`. Variant `0` of `PublicEventObjectiveState`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `value` | 8-bit value (`+0x00`, read via `FUN_14006be30`) |

## PublicEventObjectiveState

`read FUN_14007b2d0`, in-memory size `0x28`. Live objective state/progress payload shared by [0x0112 PublicEventJoin](0x0112-PublicEventJoin.md), [0x0132 PublicEventObjectiveSnapshot](0x0132-PublicEventObjectiveSnapshot.md), and [0x0134 PublicEventObjectiveStateUpdate](0x0134-PublicEventObjectiveStateUpdate.md); applied via objective vtable `+0x1b0` (`FUN_1405f1780` base, `FUN_1405f24c0` `CapturePointDefend`/`CapturePoint`, `FUN_1405f2510` `VirtualItemDepot`). Added 2026-11-18; refined 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `status` | `PublicEventStatus` (`0` Inactive, `1` Active, `2` Succeeded, `3` Failed) stored at `objective + 0x10` (`+0x00`, `GetStatus`) |
| 1 | 32 | u32 | `count` | current count (`objective + 0x18`, `+0x04`): discrete progress count, SWAR-popcounted bitmask (`types 4, 18` via `vtable + 0x98` `FUN_1405f76f0`), `PublicEventObjectiveState.tbl` index `0..15` (`type 24`), or `ContestedArea` owning team ID (`type 23` `GetContestedAreaOwningTeam`) |
| 2 | 32 | u32 | `required_count` | required count override stored at `objective + 0x1c` (`+0x08`, checked via `vtable + 0xd8` `FUN_1405f7b10` inside `FUN_1405f7a10`; when `0`, falls back to `Turnstile` scaling for `type 19` or static `PublicEventObjective.count` `+0x2c`, including for `ParticipantsInTriggerVolume` `type 6`) |
| 3 | 32 | f32 | `progress_ratio` | float progress ratio `0.0..1.0` stored at `objective + 0x24` (`+0x0c`, `FUN_14006c1c0`, scaled `* 100.0` in `CapturePoint` `GetCount` and `ContestedArea` `GetContestedAreaRatio`) |
| 4 | 32 | u32 | `extra_state` | secondary state word stored at `objective + 0x20` (`+0x10`, default `3` in `FUN_1405f17a0`) |
| 5 | 3 | bits | `extra_type` | `0..3`; `FUN_14007b2d0` rejects `>= 4` (`0x80004005`) |
| 6 | union | PublicEventObjectiveExtra[extra_type] | `extra` | subclass-specific objective payload (`+0x18`, reader table `0x140c1edc8`) |

| type | body struct | name | read |
|---|---|---|---|
| 0 | PublicEventObjectiveByte | `Byte` | FUN_14007b1d0 (standard objectives) |
| 1 | CommandU32 | `OwningTeamId` | FUN_14007ab50 (`CapturePointDefend` `27` & `CapturePoint` `30`: stored at `objective + 0xe0` by `FUN_1405f24c0`, read by `GetOwningTeam` `FUN_14068f200`) |
| 2 | CommandU32 | `U32B` | FUN_14007ab50 |
| 3 | PublicEventObjectiveCustomStats | `VirtualDepotItems` | FUN_14007b1f0 (`VirtualItemDepot` `28`: stored in `objective + 0xe0` by `FUN_1405f2510`, read by `GetVirtualDepotItems` `FUN_14068e6c0`) |

## PublicEventRegionPair

`read FUN_14007b430`, fixed 31 bits (`0x1f`), in-memory size `0x08`. Zone hex-group region reference in `PublicEventObjectiveEntry` and [0x0138 PublicEventObjectiveRegionUpdate](0x0138-PublicEventObjectiveRegionUpdate.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `world_zone_id` | `WorldZone.tbl` ID (`+0x00`) |
| 1 | 17 | bits | `hex_group_id` | `MapZoneHexGroup.tbl` row ID (`+0x04`, `maxid = 1712`) |

## PublicEventObjectiveEntry

`read FUN_14007b490`, in-memory size `0x58`. Full objective snapshot element of [0x0112 PublicEventJoin](0x0112-PublicEventJoin.md) and body of [0x0132 PublicEventObjectiveSnapshot](0x0132-PublicEventObjectiveSnapshot.md) (`FUN_1405f3520`). Added 2026-11-18; refined 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `objective_id` | `PublicEventObjective.tbl` row ID (`+0x00`, `maxid = 5150`) |
| 1 | struct | PublicEventObjectiveState | `state` | live objective status, counts, ratio, and subclass union payload (`+0x08..+0x2f`) |
| 2 | 1 | bool | `is_busy` | 1-bit busy/pause flag stored at `objective + 0x28` via `vtable + 0x1c0` `FUN_1405f17c0` (`+0x30`, `PublicEventObjective:IsBusy`; hides objective when `objFlags & 0x800`) |
| 3 | 32 | u32 | `elapsed_time_ms` | objective elapsed ms subtracted from `now_ms` into `objective + 0x38` via `vtable + 0x1c0` `FUN_1405f17c0` (`+0x34`, `PublicEventObjective:GetElapsedTime`) |
| 4 | 32 | u32 | `notification_mode` | `PublicEventObjectiveNotificationMode` (`0..5`) stored at `objective + 0x14` via `vtable + 0x1c8` `FUN_1405f1820` (`+0x38`, `GetNotificationMode`, same setter as [0x0133](0x0133-PublicEventObjectiveSecondaryUpdate.md)) |
| 5 | 32 | u32 | `location_count` | number of `WorldLocation2.tbl` IDs (`+0x3c`) |
| 6 | location_count x 32 | u32[location_count] | `location_ids` | raw block of `location_count x 4` bytes (`*(+0x40)`, `FUN_140337160`; added via `vtable + 0x100`) |
| 7 | 32 | u32 | `region_count` | number of `PublicEventRegionPair` entries (`+0x48`) |
| 8 | region_count x struct | PublicEventRegionPair[region_count] | `regions` | map hex-group regions (`*(+0x50)`; added via `vtable + 0x120`) |

## PublicEventStatSet

`read FUN_14007b930`, in-memory size `0x10`. Bitmask-compressed PublicEvent scoreboard stat vector unpacked by `FUN_1405f8c40` (used in `0x00D6`, `0x0130`, `0x0137`, and `PublicEventParticipantStats`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `stat_bitmask` | bitmask of populated scoreboard stat slots (`+0x00`) |
| 1 | 5 | bits | `value_count` | number of 32-bit stat values following (`+0x04`, read via `FUN_14006be30`) |
| 2 | value_count x 32 | u32[value_count] | `values` | raw block of `value_count x 4` bytes (`*(+0x08)`, `FUN_140337160`) |

## PublicEventTeamStats

`read FUN_14007b9e0`, in-memory size `0x18`. Per-team scoreboard entry in [0x00D6 PublicEventEnd](0x00D6-PublicEventEnd.md) and [0x0130 PublicEventLiveStatsUpdate](0x0130-PublicEventLiveStatsUpdate.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `team_id` | `PublicEventTeam.tbl` row ID (`+0x00`, `maxid = 17`) |
| 1 | struct | PublicEventStatSet | `stats` | team stat bitmask and values (`+0x08..+0x17`) |

## PublicEventParticipantStats

`read FUN_14007ba50`, in-memory size `0x30`. Per-player scoreboard row in [0x00D6 PublicEventEnd](0x00D6-PublicEventEnd.md) and [0x0130 PublicEventLiveStatsUpdate](0x0130-PublicEventLiveStatsUpdate.md) (`FUN_1405f3870`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `team_id` | `PublicEventTeam.tbl` row ID (`+0x00`; **must be non-zero/valid** in `FUN_140229540`, e.g. `1` `'Public Team'`, or `FUN_1405f0f90` drops the row) |
| 1 | 32 | u32 | `unit_id` | participant world unit ID (`+0x04`, `unitParticipant` if in AOI) |
| 2 | struct | ItemCharacterIdentity | `identity` | `(realm_id, character_id)` pair (`+0x08..+0x17`, `FUN_1400852f0`; resolved via `world + 0x67e8` name cache in `FUN_1405f1540`) |
| 3 | 32 | u32 | `class_id` | participant class ID (`+0x18`, exported as `eClass` in `FUN_1405f0f90`) |
| 4 | 32 | u32 | `path_id` | participant `PlayerPathType` (`0` Soldier, `1` Settler, `2` Scientist, `3` Explorer; `+0x1c`, exported as `ePlayerPath` in `FUN_1405f0f90`) |
| 5 | struct | PublicEventStatSet | `stats` | participant stat bitmask and values (`+0x20..+0x2f`) |

## PublicEventObjectiveOutcome

Inline in `read FUN_14007bb80`, fixed 47 bits (`0x2f`), in-memory size `0x08`. Per-objective final outcome entry in [0x00D6 PublicEventEnd](0x00D6-PublicEventEnd.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `objective_id` | `PublicEventObjective.tbl` row ID (`+0x00`, exported as `peoObjective` in `FUN_14042d230`) |
| 1 | 32 | u32 | `status` | final `PublicEventStatus` (`0` Inactive, `1` Active, `2` Succeeded, `3` Failed; `+0x04`, exported as `eStatus` in `FUN_14042d230`) |

## PublicEventVoteTally

`read FUN_14007a040`, fixed 64 bits (`0x40`), in-memory size `0x08`. Per-option vote tally pair in [0x06FE PublicEventVoteSync](0x06FE-PublicEventVoteSync.md) (`FUN_1405f4b60`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `choice_index` | 0-based vote option index (`+0x00`, `0..4`) |
| 1 | 32 | u32 | `vote_count` | current tally for `choice_index` (`+0x04`) |

## PublicEventUnitRef

Inline in `read FUN_14007bfb0`, fixed 35 bits (`0x23`), in-memory size `0x08`. Element of [0x08BB PublicEventUnitSnapshot](0x08BB-PublicEventUnitSnapshot.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `target_id` | `PublicEvent.tbl` ID (`ref_type == 0`) or `PublicEventObjective.tbl` ID (`ref_type == 2`) (`+0x00`) |
| 1 | 3 | bits | `ref_type` | `0` = `PublicEvent` (`FUN_14047e7e0`), `2` = `PublicEventObjective` (`FUN_14047e920`) (`+0x04`) |

## PetCustomizationRecord

`read FUN_14008f6c0`, in-memory size `0x20`. Element of [0x012E PetCustomizationSnapshot](0x012E-PetCustomizationSnapshot.md) and body of [0x012F PetCustomizationUpdate](0x012F-PetCustomizationUpdate.md); applied to the `(pet_type, pet_id)` map at `world + 0x7e88` by `FUN_1403a8920` / `FUN_1403a8d60`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `pet_type` | `PetCustomizationLib.PetType` (`+0x00`, `FUN_1406f3de0`): `0` = `Scanbot`, `1` = `GroundMount`, `2` = `HoverBoard` (exposed as Lua `ePetType` in `0x068B`) `[code]` |
| 1 | 32 | u32 | `pet_id` | `PathScientistScanBotProfile.tbl` row ID when `pet_type == 0`, or tier-1 `Spell4.tbl` row ID when `pet_type` is `1` or `2` (`+0x04`, exposed as Lua `idPet`; second half of `(pet_type, pet_id)` key in `world + 0x7e88`) `[code][table]` |
| 2 | str | wstring | `custom_name` | custom name (`+0x08`, `FUN_140336a40`; copied up to 31 UTF-16 code units + NUL into `entry + 0x08..+0x47`) |
| 3 | 4 x 32 | u32[4] | `flair_slot_ids` | raw 16-byte block (`+0x10..+0x1f`, `FUN_140337160`): four LE `u32` words whose low 16 bits (`u16`) are stored at `entry + 0x48..+0x4e` as the equipped `PetFlair.tbl` row IDs in slots `0..3` (`0` = empty) |

## CostumeRecord

`read FUN_1400a4390`, fixed 514 bits (`0x202`), in-memory size `0x44`. Element of [0x00D9 CostumeList](0x00D9-CostumeList.md) and body of [0x00D8 CostumeUpdate](0x00D8-CostumeUpdate.md); unpacked into `world + 0x578` (`costume_scope == 0`, 12 character outfits) or `world + 0x8d8` (`costume_scope == 1`, 5 housing mannequin outfits) by `FUN_1403cc270` / `FUN_1403cc360`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | s32 | `costume_index` | 0-based outfit slot (`+0x00`; `0..11` when `costume_scope == 0`, `0..4` when `costume_scope == 1`; negative ignored) |
| 1 | 32 | u32 | `slot_visibility_mask` | per-slot visibility/sheath bitmask (`+0x04`, stored at `costume + 0x38`) |
| 2 | 2 | bits | `costume_scope` | `0` = character Holo-Wardrobe (`world + 0x578`), `1` = housing mannequin (`world + 0x8d8`) (`+0x08`; other values ignored) |
| 3 | 7 x 32 | u32[7] | `slot_item_ids` | raw 28-byte block (`+0x0c..+0x27`, `FUN_140337160`): 7 `Item2.tbl` IDs stored at `costume + 0x00..+0x18` (`0` = empty) |
| 4 | 7 x 32 | u32[7] | `slot_dyes_packed` | raw 28-byte block (`+0x28..+0x43`, `FUN_140337160`): 7 packed 3-channel `DyeColorRamp.tbl` `u32` words stored at `costume + 0x1c..+0x34` |

## RewardTrackEntry

`read FUN_14008fcb0`, in-memory size `0x28`. Element of [0x07D3 RewardTracksSnapshot](0x07D3-RewardTracksSnapshot.md) and body of [0x07CD RewardTrackEntryUpdate](0x07CD-RewardTrackEntryUpdate.md); applied to the reward-track manager `DAT_140c65a38` by `FUN_1404d16d0`. Added 2026-11-18; refined 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `reward_track_id` | `RewardTrack.tbl` row ID (`+0x00`, `maxid = 40`) |
| 1 | 32 | u32 | `progress_points` | current reward points accumulated on this track (`+0x04`, stored at `track + 0x24`) |
| 2 | 32 | u32 | `claimed_reward_mask` | bitmask of claimed milestone tiers (`+0x08`, stored at `track + 0x20`) |
| 3 | 32 | u32 | `reward_count` | number of `RewardTrackRewards.tbl` milestone IDs in `reward_ids` (`+0x0c`) |
| 4 | 32 | u32 | `completion_count` | track completion count (`+0x10`, stored at `track + 0x28`; checked `> 0` by `FUN_1404d1d50` for parent-completed repeatable tracks) |
| 5 | reward_count x 32 | u32[reward_count] | `reward_ids` | raw block of `reward_count x 4` bytes (`*(+0x18)`, `FUN_140337160`): `RewardTrackRewards.tbl` row IDs (`maxid = 559`, resolved in `DAT_140c65a38 + 0x30` via `FUN_1404d1230` and iterated by `RewardTrack:GetAllRewards` `FUN_1406ba350`) |
| 6 | 1 | bool | `is_active` | `1` if this track is the active track for its `RewardTrack.rewardTrackTypeEnum` (`+0x20`, updates `mgr + 0xb8 + type * 8`) |

## RewardRotationGrant

`read FUN_1400a1ee0`, fixed 107 bits, in-memory size `0x14`. Body of [0x07C7 RewardRotationGrantRemove](0x07C7-RewardRotationGrantRemove.md), [0x07C9 RewardRotationGrantUpdate](0x07C9-RewardRotationGrantUpdate.md) and [0x07CB RewardRotationGrantAdd](0x07CB-RewardRotationGrantAdd.md), element of [0x07C8 RewardRotationGrantsSnapshot](0x07C8-RewardRotationGrantsSnapshot.md). The reward rotation manager (`DAT_140c65c20`) keeps these at `mgr + 0x140` (count `+0x148`), sorted by (`content_type`, `content_id`, `reward_kind`, `reward_id`) (`FUN_14063a8f0`, the binary searches of `FUN_1406368d0` / `FUN_1406369c0` / `FUN_140636ac0`). Added 2026-12-16.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `content_type` | `RewardRotationContent.contentTypeEnum` (`+0x00`; indexes the manager's per-type rotations, `mgr + 8 + type * 0x20`) |
| 1 | 32 | u32 | `content_id` | `RewardRotationContent.tbl` ID (`+0x04`; the key of the rotation within its type) |
| 2 | 32 | u32 | `reward_id` | the reward's row (`+0x08`): `RewardRotationItem.tbl`, `RewardRotationEssence.tbl` or `RewardRotationModifier.tbl` ID by `reward_kind`, matched against a rotation reward's row id |
| 3 | 8 | u8 | `reward_kind` | `GameLib.CodeEnumRewardRotationRewardType` (`+0x0c`): 1 item, 2 essence, 3 modifier |
| 4 | 32 | u32 | `granted_flags` | (`+0x10`) the reward counts as granted when bit 31 is set for an essence, bit 0 for an item or modifier (`FUN_14063a0e0`, `FUN_14063aa90`) |

## RewardRotationEntry

`read FUN_1400a1d90`, fixed 118 bits, in-memory size `0x14`. Element of [0x07CA RewardRotationsUpdate](0x07CA-RewardRotationsUpdate.md), applied by `FUN_140636280`. Added 2026-12-16.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `entry_id` | (`+0x00`) the reward's id within its rotation: an entry whose id the rotation's list of that kind already holds is ignored (kept at reward `+0x04`) |
| 1 | 14 | bits | `content_id` | `RewardRotationContent.tbl` ID (`+0x04`); an entry for an id that is not a row is ignored, the row's `contentTypeEnum` picks the per-type rotations |
| 2 | 32 | f32 | `days_remaining` | (`+0x08`) days the reward stays: it expires at the client's `GetSystemTimeAsFileTime` plus `days * 864 000 000 000` (whole days and fraction converted apart); expired rewards are swept on every 0x07CA |
| 3 | 8 | u8 | `reward_kind` | `GameLib.CodeEnumRewardRotationRewardType` (`+0x0c`): 1 item, 2 essence, 3 modifier; other kinds are ignored |
| 4 | 32 | u32 | `reward_id` | (`+0x10`) `RewardRotationItem.tbl`, `RewardRotationEssence.tbl` or `RewardRotationModifier.tbl` ID by `reward_kind` (kept at reward `+0x00`) |

## FortunesCurrencyReward

`read FUN_140081f00`, fixed 37 bits (`0x25`), in-memory size `0x08`. Account-currency reward entry in [0x03D2 FortunesLootPoolSnapshot](0x03D2-FortunesLootPoolSnapshot.md) (`FUN_1407292a0` / `GetFortunesLootList` `FUN_140766370`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `account_currency_type` | `AccountItemLib.CodeEnumAccountCurrency` enum (`+0x00`, exposed as Lua `eAccountCurrencyType`) |
| 1 | 32 | u32 | `amount` | currency reward amount (`+0x04`, exposed as Lua `nAmount`) |

## WhoFilterLevelRange

`write FUN_14007ec70`, fixed 64 bits (`0x40`, `size FUN_14007d830`), in-memory size 0x08. Variant `0` (`Level`) of `WhoFilter`; constructed by `FUN_140647740` / `FUN_140647c90` from `/who` level tokens (`"level"`, `"10"`, `"10-20"`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `min_level` | inclusive minimum character level (`+0x00`) |
| 1 | 32 | u32 | `max_level_exclusive` | exclusive upper level bound (`+0x04`; `FUN_140647740` / `FUN_140647c90` writes `max_level + 1`) |

## WhoFilterId14

`write FUN_14007a610`, fixed 14 bits (`0x0e`, `size FUN_14007a600`), in-memory size 0x04. Shared 14-bit table ID body for variants `1` (`Race`, `Race.tbl`), `3` (`Class`, `Class.tbl`), and `8` (`Faction`, `Faction2.tbl`: `166` Dominion, `167` Exile via `0x140b6fc80`) of `WhoFilter`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `id` | 14-bit table row ID (`+0x00`, `Race.tbl`, `Class.tbl`, or `Faction2.tbl` depending on `WhoFilter.filter_type`) |

## WhoFilterPath

`write FUN_14007edf0`, fixed 3 bits (`0x03`, `size FUN_14007ede0`), in-memory size 0x04. Variant `2` (`Path`) of `WhoFilter` (`0x140b6fc60`: `0` Soldier, `1` Settler, `2` Scientist, `3` Explorer). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `path_id` | `PlayerPathLib.PlayerPathType` (`+0x00`, `0..3`: Soldier, Settler, Scientist, Explorer; `FUN_1400a7300`) |

## WhoFilterZone

`write FUN_14007eea0`, fixed 15 bits (`0x0f`, `size FUN_14007c610`), in-memory size 0x04. Variant `4` (`Zone`) of `WhoFilter` (`FUN_140647340`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `world_zone_id` | `WorldZone.tbl` row ID (`+0x00`) |

## WhoFilterString

`write FUN_14007ae80`, variable size (`size FUN_14007ae30`), in-memory size 0x08. Shared string pattern body for variants `5` (`Guild`) and `6` (`Player`) of `WhoFilter`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `pattern` | case-insensitive guild or player name substring (`+0x00`, `FUN_140336040`) |

## WhoFilterFreeText

`write FUN_14007efa0`, `wstring` + 60 bits (`size FUN_14007ef50`), in-memory size 0x20. Variant `7` (`FreeText`) of `WhoFilter`; constructed by `FUN_140647c90` when an unprefixed `/who <term>` token is entered so the client pre-resolves matching localized race, path, class, and zone IDs alongside the raw search string. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `text` | raw search token (`+0x00`, `FUN_140336040`) |
| 1 | 14 | bits | `race_id` | matched `Race.tbl` ID from `FUN_140647580`, or `0` (`+0x08`) |
| 2 | 3 | bits | `path_id` | matched path `0..3` from `FUN_1406474c0`, or `4` when unmatched (`+0x0c`, `FUN_1400a7300`) |
| 3 | 14 | bits | `class_id` | matched `Class.tbl` ID from `FUN_140647190`, or `0` (`+0x10`, `FUN_1400a7110`) |
| 4 | 15 | bits | `world_zone_id` | matched `WorldZone.tbl` primary zone ID from `FUN_140647340`, or `0` (`+0x14`) |
| 5 | 14 | bits | `world_zone_alt_id` | matched secondary/parent zone ID from `FUN_140647340`, or `0` (`+0x18`) |

## WhoFilter

`write FUN_14007f0c0`, variable size (`size FUN_14007f1b0`, size table `0x140c1ed20`, writer table `0x140c1ed80`), in-memory size 0x28. Element of [0x0959 WhoRequest](0x0959-WhoRequest.md); parsed from `/who` command arguments by `FUN_140647c90` (`0x140b29ff0` localized keyword table). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `filter_type` | `0..8`; `FUN_14007f0c0` rejects `>= 9` (`0x80004005`) |
| 1 | union | WhoFilterBody[filter_type] | `body` | filter-specific predicate (`+0x08..+0x27`) |

| type | body struct | name | write |
|---|---|---|---|
| 0 | WhoFilterLevelRange | `Level` | FUN_14007ec70 |
| 1 | WhoFilterId14 | `Race` | FUN_14007a610 |
| 2 | WhoFilterPath | `Path` | FUN_14007edf0 |
| 3 | WhoFilterId14 | `Class` | FUN_14007a610 |
| 4 | WhoFilterZone | `Zone` | FUN_14007eea0 |
| 5 | WhoFilterString | `Guild` | FUN_14007ae80 |
| 6 | WhoFilterString | `Player` | FUN_14007ae80 |
| 7 | WhoFilterFreeText | `FreeText` | FUN_14007efa0 |
| 8 | WhoFilterId14 | `Faction` | FUN_14007a610 |

## WhoResponseEntry

`read FUN_14007f410`, two `wstring`s + 76 bits, in-memory size 0x30. Element of [0x095A WhoResponse](0x095A-WhoResponse.md); converted to a Lua result table in `arResults` by `FUN_14042e720`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | character name (`+0x00`, Lua `strName`) |
| 1 | str | wstring | `guild_or_unused_08` | second wide string (`+0x08`, read by `FUN_14007f410` but not pushed to Lua by `FUN_14042e720`; `[inferred]` guild name) |
| 2 | 32 | u32 | `level` | character level (`+0x10`, Lua `nLevel`) |
| 3 | 5 | bits | `race_id` | `Race.tbl` row ID (`+0x14`, Lua `eRaceId` and localized `strRace`) |
| 4 | 5 | bits | `class_id` | `Class.tbl` row ID (`+0x18`, Lua `eClassId` and localized `strClass`) |
| 5 | 2 | bits | `gender` | character gender (`+0x1c`; `1` selects female `LocalizedText` column `+0x14` on `Race.tbl`/`Class.tbl`, else male `+0x10`) |
| 6 | 14 | bits | `faction_id` | `Faction2.tbl` row ID (`+0x20`, Lua `eFactionId` and localized `strFaction`) |
| 7 | 3 | bits | `path_id` | `PlayerPathLib.PlayerPathType` (`+0x24`, `0..3`, Lua `ePlayerPathType` and localized `strPath`) |
| 8 | 15 | bits | `world_zone_id` | `WorldZone.tbl` row ID (`+0x28`, Lua `idWorldZone`, `strZone`, and `strSubZone`) |

## AccountFriendCharacter

`read FUN_14009c460`, `wstring` + 201 bits, in-memory size 0x30. Online WildStar character entry on an account friend in `AccountFriendEntry` ([0x03A3 FriendshipAccountFriendsSnapshot](0x03A3-FriendshipAccountFriendsSnapshot.md)) and [0x0399 FriendshipAccountCharacterOnlineUpdate](0x0399-FriendshipAccountCharacterOnlineUpdate.md); exposed in Lua `arCharacters` by `FUN_1405dbd60`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `character_name` | character name (`+0x00`, Lua `strCharacterName`) |
| 1 | struct | ItemCharacterIdentity | `identity` | `(realm_id, character_id)` pair (`+0x08..+0x17`; `realm_id` resolves `strRealm` via `FUN_140014df0`) |
| 2 | 14 | bits | `class_id` | `Class.tbl` row ID (`+0x18`, Lua `nClassId`) |
| 3 | 14 | bits | `race_id` | `Race.tbl` row ID (`+0x1c`, Lua `nRaceId`) |
| 4 | 32 | u32 | `path_id` | `PlayerPathLib.PlayerPathType` (`+0x20`, Lua `nPathId`) |
| 5 | 32 | u32 | `level` | character level (`+0x24`, Lua `nLevel`) |
| 6 | 15 | bits | `world_zone_id` | `WorldZone.tbl` row ID (`+0x28`, resolves Lua `strWorldZone` via `DAT_140c63718`) |
| 7 | 14 | bits | `faction_id` | `Faction2.tbl` row ID (`+0x2c`, Lua `nFactionId`) |

## AccountFriendEntry

`read FUN_14009c580`, in-memory size 0x40. Element of [0x03A3 FriendshipAccountFriendsSnapshot](0x03A3-FriendshipAccountFriendsSnapshot.md); unpacked into `world + 0x6ac0` by `FUN_1405e0bd0` and exposed by `FriendshipLib.GetAccountList` / `GetAccountById` (`FUN_1405dc130` / `FUN_1405dc440`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `account_key` | session-scoped 32-bit account key matched by `0x0399`, `0x039A`, `0x039C`, `0x03AA`, `0x03AD`, `0x03B1`, and `0x03B2` (`+0x00`, stored at `entry + 0x20`) |
| 1 | 64 | u64 | `friend_uuid` | 64-bit account friendship ID (`+0x08`, Lua `nId`, matched by `0x039D`, `0x03A4`, `0x03AE`, `0x03AF`, and `0x03B0`) |
| 2 | str | wstring | `public_note` | friend's public status note (`+0x10`, Lua `strPublicNote`) |
| 3 | 32 | f32 | `last_online_days` | days elapsed since last online (`+0x18`, `FUN_14006c1c0`; exposed as Lua `fLastOnline` when `character_count == 0`, else `0.0`) |
| 4 | str | wstring | `private_note` | local player's private note on this account friend (`+0x20`, Lua `strPrivateNote`) |
| 5 | str | wstring | `display_name` | friend's public account display name (`+0x28`, exposed under Lua key `strCharacterName` on the top-level account table) |
| 6 | 3 | bits | `presence_state` | `FriendshipLib.AccountPresenceState_*` (`+0x30`, `0` Available, `1` Away, `2` Busy, `3` Invisible; Lua `nPresenceState`) |
| 7 | 32 | u32 | `character_count` | number of online characters in `characters` (`+0x34`) |
| 8 | character_count x struct | AccountFriendCharacter[character_count] | `characters` | currently online WildStar characters (`*(+0x38)`, Lua `arCharacters`) |

## AccountFriendInvite

`read FUN_14009c2e0`, in-memory size 0x28. Element of [0x039F FriendshipAccountInvitesSnapshot](0x039F-FriendshipAccountInvitesSnapshot.md); stored in `world + 0x6b28` by `FUN_1405e1c10` and exposed by `FriendshipLib.GetAccountInviteList` (`FUN_1405dd0c0` / `FUN_1405dd250`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `invite_uuid` | 64-bit account invite ID (`+0x00`, Lua `nId`) |
| 1 | 2 | bits | `invite_type` | 2-bit account invite source/type (`+0x08`, pushed as integer under Lua key `strInviteType`) |
| 2 | str | wstring | `display_name` | inviter's account display name (`+0x10`, Lua `strDisplayName`) |
| 3 | str | wstring | `note` | invite message/note (`+0x18`, Lua `strNote`) |
| 4 | 32 | f32 | `days_until_expired` | days remaining until invite expires (`+0x20`, `FUN_14006c1c0`, Lua `fDaysUntilExpired`) |
| 5 | 32 | u32 | `flags` | invite state flags (`+0x24`; bit `0` = seen, so Lua `bIsNew = (~flags & 1) != 0`; set locally by `AccountInviteMarkSeen` `FUN_1405df020`) |

## AccountFriendLocationEntry

`read FUN_14009ca90`, fixed 157 bits (`0x9d`), in-memory size 0x20. Element of [0x03A4 FriendshipAccountLocationUpdate](0x03A4-FriendshipAccountLocationUpdate.md) (`FUN_1405e1b40` -> `FUN_1405dce30`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friend_uuid` | 64-bit account friendship ID (`+0x00`) |
| 1 | struct | ItemCharacterIdentity | `character` | `(realm_id, character_id)` of the online character whose zone changed (`+0x08..+0x17`) |
| 2 | 15 | bits | `world_zone_id` | updated `WorldZone.tbl` row ID (`+0x18`) |

## CharacterFriendEntry

`read FUN_14009bd70`, `wstring` + 146 bits, in-memory size 0x28. Element of [0x03BE FriendshipSnapshot](0x03BE-FriendshipSnapshot.md) and body of [0x03B5 FriendshipAdded](0x03B5-FriendshipAdded.md) (`read FUN_14009bf00`); copied by `FUN_1405da9f0` into a `0x118`-byte entry on the list at `world + 0x6a90` and exposed by `FriendshipLib.GetList` / `GetById` (`FUN_1405dab80`). Added 2026-11-18; corrected 2026-12-14 (list address; Lua `nId` is the client counter the entry gets at `+0x08`, not this uuid).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `friendship_uuid` | 64-bit social entry ID (`+0x00`, also entry `+0x00`; values `< 0x0001000000000000` set Lua `bTemporary = true`, e.g. session-only ignore/rival) |
| 1 | struct | ItemCharacterIdentity | `character` | target `(realm_id, character_id)` (`+0x08..+0x17`, resolved via character name cache `0x0597`/`0x0599`) |
| 2 | str | wstring | `note` | player's note for this friend/ignore/rival (`+0x18`, Lua `strNote`) |
| 3 | 4 | bits | `friendship_type` | relationship bitmask/enum (`+0x20`: `0` = Friend (`bFriend`), `1` = Ignore (`bIgnore`), `3` = Rival (`bRival`), `4` = Friend + Rival (`bFriend` & `bRival`)) |

## CharacterFriendInvite

`read FUN_14009bfd0`, two `wstring`s + 202 bits, in-memory size 0x40. Element of [0x03BA FriendshipInvitesSnapshot](0x03BA-FriendshipInvitesSnapshot.md); copied by `FUN_1405db4d0` (from `FUN_1405e05d0`) into an `0x80`-byte invite on the list at `world + 0x6a98` and exposed by `FriendshipLib.GetInviteList` (`FUN_1405db6b0`). Added 2026-11-18; corrected 2026-12-14 (list address; Lua `nId` is the client counter at invite `+0x00`, the uuid sits at `+0x10`; `fDaysUntilExpired` is counted from a timestamp `FUN_1401e82f0` sets at `+0x08`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `invite_uuid` | 64-bit character friend invite ID (`+0x00`; invite `+0x10`) |
| 1 | struct | ItemCharacterIdentity | `inviter` | inviter `(realm_id, character_id)` (`+0x08..+0x17`, resolves `strRealmName`) |
| 2 | 3 | bits | `seen_state` | `0` = unseen (`bIsNew = true`), non-zero (`2` set locally by `FUN_1405de890`) = seen (`+0x18`) |
| 3 | 32 | f32 | `days_until_expired` | days remaining until invite expires (`+0x1c`, `FUN_14006c1c0`, Lua `fDaysUntilExpired`) |
| 4 | str | wstring | `note` | invite note (`+0x20`, Lua `strNote`) |
| 5 | str | wstring | `character_name` | inviter character name (`+0x28`, Lua `strCharacterName`) |
| 6 | 14 | bits | `class_id` | `Class.tbl` row ID (`+0x30`, Lua `nClassId`) |
| 7 | 3 | bits | `path_id` | `PlayerPathLib.PlayerPathType` (`+0x34`, `0..3`, Lua `nPathId`) |
| 8 | 8 | u8 | `level` | inviter character level (`+0x38`, `FUN_14006be30`, Lua `nLevel`) |

## GroupMemberStatPair

`read FUN_1400823c0`, fixed 24 bits (`0x18`), in-memory size 0x04. Five-element sub-array in `GroupMemberInfo`, [0x0466 GroupMemberStats](0x0466-GroupMemberStats.md), and `MatchQueueDebugEntry`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `value_0` | 16-bit value (`+0x00`, `FUN_14006bf60`; copied into `member + 0x84`, not exposed to Lua) |
| 1 | 8 | u8 | `value_2` | 8-bit tag/value (`+0x02`, `FUN_14006be30`) |

## GroupMemberLocationInfo

`read FUN_1400a8bf0`, fixed 93 bits (`0x5d`), in-memory size 0x20. Nested location/instance record at `+0x70` of `GroupMemberInfo` (`member + 0xd0..+0xe7`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `realm_id` | member's current realm ID (`+0x08`, `member + 0xd0`) |
| 1 | 15 | bits | `world_id` | `World.tbl` row ID (`+0x0c`, `member + 0xd4`; queried by `GroupLib.CanGotoGroupInstance`) |
| 2 | 32 | u32 | `instance_key_a` | first 32-bit instance key compared by `GroupLib.InInstanceWithMember` (`+0x10`, `member + 0xd8`) |
| 3 | 32 | u32 | `instance_key_b` | second 32-bit instance key compared by `GroupLib.InInstanceWithMember` (`+0x18`, `member + 0xe0`) |

## GroupMemberPrimeLevel

`read FUN_1400ad150`, fixed 31 bits (`0x1f`), in-memory size 0x08. Per-world Prime progression record in `GroupMemberInfo` and `MatchQueueDebugEntry` (`GroupLib.GetPrimeLevelAchieved(idWorld)` via `FUN_14079ef50`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `world_id` | `World.tbl` row ID (`+0x00`) |
| 1 | 16 | u16 | `prime_level` | highest Prime tier unlocked for `world_id` (`+0x04`, `FUN_14006bf60`) |

## GroupMemberInfo

`read FUN_140082420`, in-memory size 0xA8. Member profile carried inside `GroupMember` ([0x0424 GroupJoinRequested](0x0424-GroupJoinRequested.md), [0x0405 GroupMemberAdded](0x0405-GroupMemberAdded.md), [0x0427 GroupJoined](0x0427-GroupJoined.md)) and [0x041F GroupInvited](0x041F-GroupInvited.md) (`GroupLib.GetInvite` `FUN_140606150`, [_GROUPS.md](_GROUPS.md)). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | character name (`+0x00`, Lua `strCharacterName`) |
| 1 | 14 | bits | `faction_id` | `Faction2.tbl` row ID (`+0x08`, Lua `nFactionId`, `member + 0x64`) |
| 2 | 14 | bits | `race_id` | `Race.tbl` row ID (`+0x0c`, Lua `eRaceId`, `member + 0x68`) |
| 3 | 14 | bits | `class_id` | `Class.tbl` row ID (`+0x10`, Lua `eClassId`, `member + 0x6c`) |
| 4 | 2 | bits | `gender` | `1` selects female race/class localized name in `GroupLib.GetInvite` (`+0x14`) |
| 5 | 7 | u8 | `level` | character level (`+0x18`, `FUN_14006be30`, Lua `nLevel`, `member + 0x78`) |
| 6 | 7 | u8 | `effective_level` | rallied/mentored level (`+0x19`, `FUN_14006be30`, Lua `nEffectiveLevel`, `member + 0x7c`) |
| 7 | 3 | bits | `path_id` | `PlayerPathLib.PlayerPathType` (`+0x1c`, `0..3`, Lua `ePathType`, `member + 0x70`) |
| 8 | 17 | bits | `matching_eligibility` | copied to `member + 0x98` (`+0x20`; also updated on local player by [0x05B8 MatchingEligibilityUpdate](0x05B8-MatchingEligibilityUpdate.md)) |
| 9 | 16 | u16 | `unknown_24` | half float: `+0x24` (`member + 0x9c`, same slot as `0x0466` field 5) |
| 10 | 5 x struct | GroupMemberStatPair[5] | `unknown_26` | five `{u16, u8}` pairs (`+0x26..+0x39`, `FUN_1400823c0`) |
| 11 | struct | ItemCharacterIdentity | `mentor` | mentor target `(realm_id, character_id)`, or `0` (`+0x40..+0x4f`, `FUN_140604c70`) |
| 12 | 32 | u32 | `unknown_50` | unread on member add (`+0x50`) |
| 13 | 16 | u16 | `health` | half float: `+0x54` (Lua `nHealth`, same order as `0x0466`) |
| 14 | 16 | u16 | `health_max` | half float: `+0x56` (Lua `nHealthMax`) |
| 15 | 16 | u16 | `shield` | half float: `+0x58` (Lua `nShield`) |
| 16 | 16 | u16 | `shield_max` | half float: `+0x5a` (Lua `nShieldMax`) |
| 17 | 16 | u16 | `interrupt_armor` | half float: `+0x5c` (Lua `nInterruptArmor`) |
| 18 | 16 | u16 | `interrupt_armor_max` | half float: `+0x5e` (Lua `nInterruptArmorMax`) |
| 19 | 16 | u16 | `absorption` | half float: `+0x60` (Lua `nAbsorption`) |
| 20 | 16 | u16 | `absorption_max` | half float: `+0x62` (Lua `nAbsorptionMax`) |
| 21 | 16 | u16 | `mana` | half float: `+0x64` (Lua `nMana`) |
| 22 | 16 | u16 | `mana_max` | half float: `+0x66` (Lua `nManaMax`) |
| 23 | 16 | u16 | `healing_absorb` | half float: `+0x68` (Lua `nHealingAbsorb`) |
| 24 | 16 | u16 | `healing_absorb_max` | half float: `+0x6a` (Lua `nHealingAbsorbMax`) |
| 25 | struct | GroupMemberLocationInfo | `location` | `(realm_id, world_id, instance_key_a, instance_key_b)` (`+0x70..+0x8f`, `FUN_1400a8bf0`) |
| 26 | 1 | bool | `in_group_instance` | `GroupLib.IsMemberInGroupInstance(idx)` (`+0x90`, `member + 0xe8`) |
| 27 | 32 | u32 | `phases_i_see` | member's **occupied** phase mask (`+0x94`, ignored on join/add by `FUN_140607120`; `member + 0xec` is written only by [0x0466](0x0466-GroupMemberStats.md), see [../rules/phasing.md](../rules/phasing.md) `§5`) |
| 28 | 32 | u32 | `phases_see_me` | member's **visible** phase mask (`+0x98`, ignored on join/add by `FUN_140607120`; `member + 0xf0` is written only by [0x0466](0x0466-GroupMemberStats.md)) |
| 29 | 32 | u32 | `prime_count` | number of `prime_levels` entries (`+0x9c`) |
| 30 | prime_count x struct | GroupMemberPrimeLevel[prime_count] | `prime_levels` | per-world Prime unlock tiers (`*(+0xa0)`, `FUN_1400ad150`) |

Note: `GroupMemberInfo` carries **no** combat-role or member-permission bits (`unknown_24` -> `member + 0x9c`, `unknown_26` -> `member + 0x84..+0x97`, and `unknown_50` have no readers in `GroupLib` or `MatchMakingLib`) `[code]`.

## GroupMember

`read FUN_1400828a0`, in-memory size 0xC8. Group member record carried in [0x0424 GroupJoinRequested](0x0424-GroupJoinRequested.md), [0x0405 GroupMemberAdded](0x0405-GroupMemberAdded.md), and `GroupInfo` ([0x0427 GroupJoined](0x0427-GroupJoined.md)); documented in [_GROUPS.md](_GROUPS.md) and [../rules/group-finder.md](../rules/group-finder.md). Added 2026-11-18, updated 2026-11-20.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `identity` | member `(realm_id, character_id)` (`+0x00..+0x0f`, `member + 0x10/+0x18`) `[code]` |
| 1 | 32 | u32 | `flags` | member role/permission/ready bitmask (`+0x10`, copied to `member + 0x08` by `FUN_140607120`, updated live by [0x0437 GroupMemberFlagsChanged](0x0437-GroupMemberFlagsChanged.md) and requested by [0x0408 GroupSetMemberFlags](0x0408-GroupSetMemberFlags.md); unpacked onto Lua `GroupLib.GetGroupMember(idx)` via `FUN_1400fafe0(..., 0x140c39100, 0x0f)` — table below) `[code]` |
| 2 | struct | GroupMemberInfo | `info` | member profile (`+0x18..+0xbf`, `FUN_140082420`) `[code]` |
| 3 | 32 | u32 | `order` | display/join order (`+0xc0`, `member + 0x0c`, Lua `nOrder`) `[code]` |

`GroupMember.flags` bitmask (`0x140c39100` UTF-16 key table, 15 entries `0..14`) `[code]`:

| bit | mask | Lua key (`0x140c39100[bit]`) | meaning |
|---|---|---|---|
| 0 | `0x0001` | `""` (`0x1409f3c54`) | empty key string; unused on client `[code][unproven]` |
| 1 | `0x0002` | `bCanInvite` (`0x140b24a78`) | invite permission (`GroupLib.SetInvitePermission` / `/psetinvite`) `[code][table]` |
| 2 | `0x0004` | `bCanKick` (`0x140b24a40`) | kick permission (`GroupLib.SetKickPermission` / `/psetkick`) `[code][table]` |
| 3 | `0x0008` | `bDisconnected` (`0x140b24a58`) | offline state (`FUN_1406054d0` also sets `bIsOnline = (flags & 0x0008) == 0`; `DoesGroupMeetRequirements` `FUN_1405c2fd0` rejects `0x0008 != 0` with `Result = 5`) `[code]` |
| 4 | `0x0010` | `bPending` (`0x140b24a18`) | pending member state `[code]` |
| 5 | `0x0020` | `bTank` (`0x140b24a30`) | Tank combat role (`GroupLib.SetRoleTank` / `/psetRoleTank`; `GroupDisplay.lua` `"$1n (Tank)"`, `RaidFrameBase.lua` `sprRaid_Icon_RoleTank`) `[code][lua][table]` |
| 6 | `0x0040` | `bHealer` (`0x140b249f8`) | Healer combat role (`GroupLib.SetRoleHealer` / `/psetRoleHealer`; `GroupDisplay.lua` `"$1n (Healer)"`, `RaidFrameBase.lua` `sprRaid_Icon_RoleHealer`) `[code][lua][table]` |
| 7 | `0x0080` | `bDPS` (`0x140b24a08`) | DPS combat role (`GroupLib.SetRoleDPS` / `/psetRoleDps`; `GroupDisplay.lua` `"$1n (DPS)"`, `RaidFrameBase.lua` `sprRaid_Icon_RoleDPS`) `[code][lua][table]` |
| 8 | `0x0100` | `bMainTank` (`0x140b249c8`) | raid Main Tank designation (`GroupLib.SetMainTank` / `/psetMainTank`) `[code][table]` |
| 9 | `0x0200` | `bMainAssist` (`0x140b249e0`) | raid Main Assist designation (`GroupLib.SetMainAssist` / `/psetMainAssist`) `[code][table]` |
| 10 | `0x0400` | `bRaidAssistant` (`0x140b24998`) | raid assistant permission (`GroupLib.SetRaidAssistant` / `/psetRaidAssistant`) `[code][table]` |
| 11 | `0x0800` | `bReady` (`0x140b249b8`) | ready-check affirmative (`GroupLib.SetReady(true)` / `/psetready`) `[code][table]` |
| 12 | `0x1000` | `bRoleLocked` (`0x140b24858`) | locks self role changes (`GroupLib.SetRoleLocked` / `/psetRoleLocked`; set alongside `0x0020`/`0x0040`/`0x0080` on Content Finder matchmade groups; hides self-role buttons in `RaidFrameBase.lua`) `[code][lua][table]` |
| 13 | `0x2000` | `bCanMark` (`0x140b248f8`) | target-marker permission (`GroupLib.SetCanMark` / `/psetCanMark`; required by `FUN_1406020b0` to send `0x0432`) `[code][table]` |
| 14 | `0x4000` | `bHasSetReady` (`0x140b24978`) | ready-check answered (`GroupLib.SetReady` sets `0x4000` for both `true` and `false`) `[code]` |

Note: Matchmaking and invite-response messages (`0x041A`, `0x05EF`, `0x05F3`, `0x05F8`, `0x05F9`, `0x05B2`, `0x05D5`, `0x05DF`, `0x0600`) encode `MatchMakingLib.Roles` (`0 = Tank`, `1 = Healer`, `2 = DPS`) in bits `0..2` (`0x01`, `0x02`, `0x04`), whereas `GroupMember.flags` places `bTank`, `bHealer`, `bDPS` at bits `5..7` (`(role_mask & 0x07) << 5`) `[code]`.

## GroupMarkEntry

Inline in `read FUN_140080710`, fixed 64 bits (`0x40`), in-memory size 0x08. One target marker assignment in `GroupInfo.marks` ([0x0427 GroupJoined](0x0427-GroupJoined.md)); applied by `FUN_140607310` (`TargetMarker.tbl` IDs `1..8`). Added 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `marker_id` | `TargetMarker.tbl` row ID (`+0x00`, `1..8`) `[code][table]` |
| 1 | 32 | u32 | `unit_id` | marked world unit ID, or `0` when unassigned (`+0x04`) `[code]` |

## GroupInfo

`read FUN_140082950` (nested `FUN_1400828a0`, `FUN_1400852f0`, `FUN_140080710`), in-memory size 0x58. Full group state carried at `+0x10..+0x67` of [0x0427 GroupJoined](0x0427-GroupJoined.md) (`FUN_140602320`); documented in [_GROUPS.md](_GROUPS.md). Added 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | unique 64-bit group ID (`+0x00`, stored at `group + 0x48` / matched by subsequent group messages) `[code]` |
| 1 | 32 | u32 | `flags` | group bitmask (`+0x08`, `group + 0x08`: bit `0` `0x01` selects secondary group slot `mgr + 0x48` when primary `mgr + 0x40` is occupied; bit `1` `0x02` raid; see [_GROUPS.md](_GROUPS.md)) `[code]` |
| 2 | 32 | u32 | `member_count` | number of `GroupMember` records in `members` (`+0x0C`) `[code]` |
| 3 | 32 | u32 | `max_size` | maximum roster capacity (`+0x10`, `group + 0x50`, `GroupLib.GetGroupMaxSize()`) `[code]` |
| 4 | 3 | bits | `loot_rule` | `GroupLib.LootRule` below threshold (`+0x14`, `group + 0x28`, Lua `eNormalRule`) `[code]` |
| 5 | 3 | bits | `threshold_rule` | `GroupLib.LootRule` at/above threshold (`+0x18`, `group + 0x2C`, Lua `eThresholdRule`) `[code]` |
| 6 | 4 | bits | `threshold_quality` | `GroupLib.LootThreshold` (`+0x1C`, `group + 0x30`, Lua `eThresholdQuality`) `[code]` |
| 7 | 2 | bits | `harvest_rule` | `GroupLib.HarvestLootRule` (`+0x20`, `group + 0x34`, Lua `eHarvestRule`) `[code]` |
| 8 | member_count x struct | GroupMember[member_count] | `members` | roster entries (`*(+0x28)`, stride `0xC8`, `FUN_1400828a0`) `[code]` |
| 9 | struct | ItemCharacterIdentity | `leader` | group leader `(realm_id, character_id)` (`+0x30..+0x3F`, `FUN_1400852f0` -> `group + 0x10/+0x18`) `[code]` |
| 10 | 14 | bits | `unknown_40` | 14-bit value (`+0x40`, stored at `group + 0x20`, unread by `GroupLib`; `[inferred]` realm ID) `[code][unproven]` |
| 11 | 32 | u32 | `mark_count` | number of `GroupMarkEntry` records (`+0x48`, `FUN_140080710`) `[code]` |
| 12 | mark_count x struct | GroupMarkEntry[mark_count] | `marks` | active target markers (`*(+0x50)`, `FUN_140080710` -> `FUN_140607310`) `[code]` |

## PvpKillPlayer

`read FUN_1400993d0`, fixed 83 bits (`0x53`), in-memory size 0x18. Variant `0` (`Player`) of `PvpKillParticipant` in [0x05E7 PvpKillNotification](0x05E7-PvpKillNotification.md); resolved via character name cache `FUN_1403f82f0` (kind `10`) in `FUN_1405c2530`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `character` | player `(realm_id, character_id)` (`+0x00..+0x0f`) |
| 1 | 5 | bits | `class_id` | `Class.tbl` row ID (`+0x10`, exposed as Lua `eKillerClass` when `killer` is `Player`) |

## PvpKillCreature

`read FUN_140080e80`, fixed 50 bits (`0x32`), in-memory size 0x08. Variant `1` (`Creature`) of `PvpKillParticipant` in [0x05E7 PvpKillNotification](0x05E7-PvpKillNotification.md) (`FUN_1405c2530`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID (`+0x00`, queried first via `FUN_1403d90d0`) |
| 1 | 18 | bits | `creature_id` | `Creature2.tbl` row ID fallback when `unit_id` is not in world (`+0x04`, `FUN_1404835c0`) |

## PvpKillEnvironment

`read FUN_1400807f0`, fixed 1 bit (`0x01`), in-memory size 0x04. Variant `2` (`Environment`) of `PvpKillParticipant` in [0x05E7 PvpKillNotification](0x05E7-PvpKillNotification.md) (`FUN_1405c2530`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `unknown_0` | 1-bit environment/hazard flag (`+0x00`, unread by `FUN_1405c2530`) |

## PvpKillParticipant

`read FUN_140099440` (inline 2-bit tag + reader table `0x140c1e990`), in-memory size 0x20. Killer or victim participant record in [0x05E7 PvpKillNotification](0x05E7-PvpKillNotification.md) (`FUN_1405c26a0` / `FUN_1405c2530`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `participant_type` | `0` = `Player`, `1` = `Creature`, `2` = `Environment`; `FUN_140099440` rejects `>= 3` (`0x80004005`) |
| 1 | union | PvpKillParticipantBody[participant_type] | `body` | participant-specific identity (`+0x08..+0x1f`) |

| type | body struct | name | read |
|---|---|---|---|
| 0 | PvpKillPlayer | `Player` | FUN_1400993d0 |
| 1 | PvpKillCreature | `Creature` | FUN_140080e80 |
| 2 | PvpKillEnvironment | `Environment` | FUN_1400807f0 |

## MatchQueueDebugEntry

`read FUN_140098500`, in-memory size 0x60. Queued player dump record in [0x060A MatchQueueDebugDump](0x060A-MatchQueueDebugDump.md); formatted into debug chat by `FUN_1405c3f50`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `character` | queued player `(realm_id, character_id)` (`+0x00..+0x0f`; `realm_id` printed as `Realm:%d`) |
| 1 | str | wstring | `name` | character name (`+0x10`, printed as `%s`) |
| 2 | 14 | bits | `faction_id` | `Faction2.tbl` row ID (`+0x18`; `167` prints `"Exiles"`, else `"Dominion"`) |
| 3 | 14 | bits | `race_id` | `Race.tbl` row ID (`+0x1c`, `[inferred]` matching `GroupMemberInfo` order) |
| 4 | 14 | bits | `class_id` | `Class.tbl` row ID (`+0x20`, `[inferred]` matching `GroupMemberInfo` order) |
| 5 | 2 | bits | `gender` | 2-bit gender/name variant (`+0x24`, `[inferred]` matching `GroupMemberInfo` order) |
| 6 | 32 | u32 | `level` | character level (`+0x28`, printed as `lvl:%d`) |
| 7 | 3 | bits | `path_id` | `PlayerPathLib.PlayerPathType` (`+0x2c`, `[inferred]` `0..3`) |
| 8 | 32 | u32 | `unknown_30` | unread by `FUN_1405c3f50` (`+0x30`, `[inferred]` role mask) |
| 9 | 1 | bool | `unknown_34` | unread by `FUN_1405c3f50` (`+0x34`) |
| 10 | 32 | u32 | `unknown_38` | unread by `FUN_1405c3f50` (`+0x38`) |
| 11 | 32 | u32 | `unknown_3c` | 32-bit read via `FUN_14006c1c0` (`+0x3c`; an integer or an `f32`, `[inferred]` gear score) |
| 12 | 5 x struct | GroupMemberStatPair[5] | `unknown_40` | five `{u16, u8}` pairs (`+0x40..+0x53`, `FUN_1400823c0`) |
| 13 | 32 | u32 | `prime_count` | number of `prime_levels` entries (`+0x54`) |
| 14 | prime_count x struct | GroupMemberPrimeLevel[prime_count] | `prime_levels` | per-world Prime unlock tiers (`*(+0x58)`, `FUN_1400ad150`) |

## WarplotPlugStateEntry

`read FUN_1400911c0`, fixed 74 bits (`0x4a`), in-memory size 0x10. Element of [0x0958 WarplotBattleStateUpdate](0x0958-WarplotBattleStateUpdate.md); stored in `DAT_140c65b98 + 0x1a0` (indexed by `plug_index`) by `FUN_1405c16d0` and exposed by `MatchingGameLib.GetWarplotBattleState` (`FUN_14076a0e0`, `WarpartyBattle.lua`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `plug_index` | Warplot plug slot index (`+0x00`, `FUN_14006be30`, Lua `nPlugIndex`) |
| 1 | 32 | u32 | `current_health` | current plug structure health (`+0x04`, Lua `nCurrentHealth`) |
| 2 | 32 | u32 | `max_health` | maximum plug structure health (`+0x08`, Lua `nMaxHealth`; `0` omits the slot in `GetWarplotBattleState`) |
| 3 | 2 | bits | `upgrade_tier` | Warplot plug upgrade tier `0..3` (`+0x0c`, Lua `nUpgradeTier`) |

## GuildIdentity

`read FUN_1400852f0 / write FUN_140085170`, fixed 78 bits (`0x4e`), in-memory size 0x10. Identifies a Guild, Circle, Warparty, Arena Team, or Housing Community by `(realm_id, guild_id)` (same 14 + 64 bit codec as `ItemCharacterIdentity`; matched by `FUN_1405845f0` against `guild + 0x00` in `DAT_140c7de18`, and filled on C2S sends from `DAT_140c635f0 + 0x1680` and `guild + 0x00`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `realm_id` | realm ID (`+0x00`; client C2S senders load `*(u32 *)(DAT_140c635f0 + 0x1680)`) |
| 1 | 64 | u64 | `guild_id` | 64-bit guild/circle/warparty/arena/community ID (`+0x08`, matched by `FUN_1405845f0`) |

## GuildStandardPartGroup

`read FUN_140090470 / write FUN_140090230`, fixed 56 bits (`0x38`), in-memory size 0x10. One layer of a `GuildStandard` holomark/banner (`FUN_14069d600` / `FUN_14069dd00`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `part_id` | `GuildStandardPart.tbl` row ID (`+0x00`, `maxid = 171`, Lua `idPart`) |
| 1 | 14 | bits | `dye_ramp_1` | primary `DyeColorRamp.tbl` ID (`+0x04`, Lua `idDye1`) |
| 2 | 14 | bits | `dye_ramp_2` | secondary `DyeColorRamp.tbl` ID (`+0x08`, Lua `idDye2`) |
| 3 | 14 | bits | `dye_ramp_3` | tertiary `DyeColorRamp.tbl` ID (`+0x0c`, Lua `idDye3`) |

## GuildStandard

`read FUN_140090530 / write FUN_1400904f0`, fixed 168 bits (`0xa8`), in-memory size 0x30. Three-layer guild banner/holomark appearance carried in `GuildCharterData` ([0x0481 GuildCreate](0x0481-GuildCreate.md)), `GuildInfo`, [0x04A6 GuildModifyStandard](0x04A6-GuildModifyStandard.md), [0x04CF GuildSetStandard](0x04CF-GuildSetStandard.md), and [0x04D0 GuildStandardChanged](0x04D0-GuildStandardChanged.md); exposed by `Game.Guild:GetStandard` (`FUN_140698750` -> `FUN_14069d3d0`) and parsed by `FUN_14069d750`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildStandardPartGroup | `background_icon` | background emblem layer (`+0x00..+0x0f`, Lua `tBackgroundIcon`) |
| 1 | struct | GuildStandardPartGroup | `foreground_icon` | foreground emblem layer (`+0x10..+0x1f`, Lua `tForegroundIcon`) |
| 2 | struct | GuildStandardPartGroup | `scan_lines` | scan-line/trim layer (`+0x20..+0x2f`, Lua `tScanLines`) |

## GuildCharterData

`write FUN_140090e80`, variable size (`size FUN_140091620`), in-memory size 0x60. Founding parameters carried at `+0x08..+0x67` of [0x0481 GuildCreate](0x0481-GuildCreate.md), populated by `GuildLib.Create` (`FUN_14075b6a0` -> `FUN_140584490` / `FUN_140584360`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `guild_type` | `GuildLib.GuildType_*` (`+0x00`: `1` `Guild`, `2` `Circle`, `3` `WarParty`, `4` `ArenaTeam_2v2`, `5` `ArenaTeam_3v3`, `6` `ArenaTeam_5v5`, `7` `Community`) |
| 1 | str | wstring | `name` | proposed organization name (`+0x08`, `FUN_140336040`) |
| 2 | str | wstring | `master_rank_name` | initial rank 1 (leader) title (`+0x10`, `FUN_140336040`) |
| 3 | str | wstring | `council_rank_name` | initial rank 2 (council/officer) title (`+0x18`, `FUN_140336040`) |
| 4 | str | wstring | `member_rank_name` | initial default member rank title (`+0x20`, `FUN_140336040`) |
| 5 | struct | GuildStandard | `standard` | initial holomark/banner (`+0x28..+0x57`, `FUN_1400904f0`; zeroed for Circles/Arena/Communities) |
| 6 | 1 | bool | `use_alternate_cost` | `1` when founding with alternate currency/token (`+0x58`, `FUN_1400a7250`) |

## GuildRankData

`read FUN_1400901b0`, in-memory size 0x28. One of the 10 rank slots (`0..9`, exposed 1-based `1..10` in Lua) in `GuildInfo` and [0x04C5 GuildRanksUpdate](0x04C5-GuildRanksUpdate.md); copied to `guild + 0x18 + i * 0x28` (`FUN_14057b840` / `FUN_14057c830`) and exposed by `Game.Guild:GetRanks` (`FUN_1406973d0`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | rank title (`+0x00`, `FUN_140336a40`, Lua `strName`; empty string marks `bValid = false`) |
| 1 | 32 | u32 | `permissions` | `GuildPermission.tbl` bitmask (`+0x08`, unpacked into Lua permission boolean keys via `DAT_140c7e9c0`) |
| 2 | 64 | u64 | `bank_tab_permissions` | packed per-tab view/deposit/withdraw-limit bitfield across up to 10 tabs (`+0x10`) |
| 3 | 64 | u64 | `bank_money_limit` | daily Credits withdrawal limit for this rank (`+0x18`; `0xFFFFFFFFFFFFFFFF` = unlimited) |
| 4 | 64 | u64 | `bank_repair_limit` | daily vendor-repair Credits limit for this rank (`+0x20`) |

## GuildPerkRecord

`read FUN_14008d430`, fixed 46 bits (`0x2e`), in-memory size 0x08. Active perk entry in `GuildInfo` (`FUN_14057b840` -> `guild + 0x240` map, read by `Game.Guild:GetPerks` / `GetPerk`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `perk_id` | `GuildPerk.tbl` row ID (`+0x00`, `maxid = 38`) |
| 1 | 32 | f32 | `remaining_days` | remaining active duration in days (`+0x04`, `FUN_14006c1c0`; converted on receipt to `FILETIME` deadline `now + remaining_days * 864000000000`) |

## GuildPvpStats

`read FUN_140090790`, fixed 192 bits (`0xc0`), in-memory size 0x18. Team PvP record embedded at `GuildInfo + 0x27c..+0x293` (`FUN_14057b840` -> `guild + 0x1fc..+0x208`, exposed for Warparties and Arena Teams by `Game.Guild:GetPvpRatings` `FUN_14069ac50`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `wins` | team PvP wins (`+0x00` -> `guild + 0x200`, Lua `nWins`) |
| 1 | 32 | u32 | `losses` | team PvP losses (`+0x04` -> `guild + 0x1fc`, Lua `nLosses`) |
| 2 | 32 | u32 | `draws` | team PvP draws (`+0x08` -> `guild + 0x204`, Lua `nDraws`) |
| 3 | 32 | u32 | `rating` | current PvP team rating (`+0x0c` -> `guild + 0x208`, Lua `nRating`) |
| 4 | 32 | u32 | `unknown_10` | unread by `FUN_14057b840` (`+0x10`, `[inferred]` season/rank stat) |
| 5 | 32 | u32 | `unknown_14` | unread by `FUN_14057b840` (`+0x14`, `[inferred]` season/rank stat) |

## GuildInfo

`read FUN_140090840`, in-memory size 0x298. Full organization state snapshot carried in [0x0493 GuildJoined](0x0493-GuildJoined.md) and [0x0497 GuildSnapshot](0x0497-GuildSnapshot.md); unpacked into a `CGuild` runtime object by `FUN_14057b840` (which also joins the corresponding chat channels via `FUN_140403e90`: `0x0F`/`0x10` Guild & Guild Officer, `0x11` Circle, `0x1D`/`0x1E` Warparty & Warparty Officer, `0x2F` Community). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guild_id` | unique 64-bit guild/circle/warparty/arena/community ID (`+0x00` -> `guild + 0x00`) |
| 1 | str | wstring | `name` | organization display name (`+0x08` -> `guild + 0x08`, `Game.Guild:GetName`) |
| 2 | 32 | u32 | `flags` | guild flags bitmask (`+0x10` -> `guild + 0x14`, `Game.Guild:GetFlags`: bit `0` tax, bit `2` council vote, etc.) |
| 3 | 4 | bits | `guild_type` | `GuildLib.GuildType_*` (`+0x14` -> `guild + 0x10`: `1` `Guild`, `2` `Circle`, `3` `WarParty`, `4..6` `ArenaTeam_2v2/3v3/5v5`, `7` `Community`) |
| 4 | 10 x struct | GuildRankData[10] | `ranks` | 10 rank definitions (`+0x18..+0x1a7`, `FUN_1400901b0` -> `guild + 0x18..+0x1a7`) |
| 5 | struct | GuildStandard | `standard` | 3-layer banner/holomark (`+0x1a8..+0x1d7`, `FUN_140090530` -> `guild + 0x1a8..+0x1d7`) |
| 6 | 32 | u32 | `member_count` | total roster count (`+0x1d8` -> `guild + 0x1d8`, `Game.Guild:GetMemberCount`) |
| 7 | 32 | u32 | `online_member_count` | currently online roster count (`+0x1dc` -> `guild + 0x1e0`, `Game.Guild:GetOnlineMemberCount`) |
| 8 | 32 | u32 | `influence` | current guild influence (`+0x1e0` -> `guild + 0x1e8`, `Game.Guild:GetInfluence`) |
| 9 | 32 | u32 | `bonus_influence_remaining` | remaining weekly bonus influence (`+0x1e4` -> `guild + 0x1ec`, `Game.Guild:GetBonusInfluenceRemaining`) |
| 10 | 64 | u64 | `bank_money` | guild bank balance in Credits (`+0x1e8` -> `guild + 0x1f0`, `Game.Guild:GetMoney`) |
| 11 | 32 | u32 | `war_coins` | Warparty War Coins balance (`+0x1f0` -> `guild + 0x1f8`, `Game.Guild:GetWarCoins`) |
| 12 | 32 | u32 | `bank_tab_count` | unlocked bank tab count (`+0x1f4`, clamped to `<= 10`; allocates `GameFormula` `644` = `128` slots per tab in `guild + 0x270`) |
| 13 | 10 x str | wstring[10] | `bank_tab_names` | 10 bank tab names (`+0x1f8..+0x247`, `FUN_140336a40` -> `tab[i] + 0x18`, `Game.Guild:GetBankTabName`) |
| 14 | 16 bytes | u8[16] | `unlocked_perks_bitmap` | 128-bit (`u64[2]`) unlocked `GuildPerk.tbl` bitmap (`+0x248..+0x257`, `FUN_140337160` -> `guild + 0x210..+0x21f`) |
| 15 | 32 | u32 | `active_perk_count` | number of active `GuildPerkRecord` entries (`+0x258`) |
| 16 | active_perk_count x struct | GuildPerkRecord[active_perk_count] | `active_perks` | currently active perks (`*(+0x260)`, `FUN_14008d430` -> `guild + 0x240`) |
| 17 | str | wstring | `message_of_the_day` | Message of the Day (`+0x268` -> `guild + 0x220`, `Game.Guild:GetMessageOfTheDay`) |
| 18 | str | wstring | `info_message` | guild info text (`+0x270` -> `guild + 0x228`, `Game.Guild:GetInfoMessage`) |
| 19 | 3 | bits | `queue_state` | `GuildLib.GuildQueueState_*` (`+0x278` -> `guild + 0x230`: `0` `Normal`, `2` `Queuing`, `4` `CanLock`, `5` `Locked`, `6` `InBattle`) |
| 20 | struct | GuildPvpStats | `pvp_stats` | Warparty / Arena Team PvP stats (`+0x27c..+0x293`, `FUN_140090790`) |
| 21 | 32 | f32 | `creation_offset_days` | days offset converted by `FUN_1401e82f0` to a `FILETIME` at `guild + 0x238` (`+0x294`, `FUN_14006c1c0`, read by `Game.Guild:GetCreationDate` via `FUN_1401e83a0`) |

## GuildMemberEntry

`read FUN_140090590`, in-memory size 0x50. Roster member record carried in [0x0493 GuildJoined](0x0493-GuildJoined.md), [0x0497 GuildSnapshot](0x0497-GuildSnapshot.md), [0x04A0 GuildRosterBatch](0x04A0-GuildRosterBatch.md), and [0x04A3 GuildMemberUpdated](0x04A3-GuildMemberUpdated.md); copied into `0x58`-byte runtime `CGuildMember` nodes by `FUN_140580d70` and converted to Lua member tables by `FUN_1405808c0`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `identity` | member `(realm_id, character_id)` (`+0x00..+0x0f`; matched against `guild + 0x318/+0x320` for local-player fields) |
| 1 | 32 | u32 | `rank_index` | 0-based rank slot `0..9` (`+0x10`; exposed 1-based as Lua `nRank = rank_index + 1` and `Game.Guild:GetMyRank`) |
| 2 | str | wstring | `name` | character name (`+0x18`, `FUN_140336a40`, Lua `strName`) |
| 3 | 2 | bits | `gender` | gender (`+0x20`; `1` selects female `Class.tbl` name `+0x14`, else male `+0x10` for Lua `strClass`) |
| 4 | 32 | u32 | `class_id` | `Class.tbl` row ID (`+0x24`, Lua `eClass` and `strClass`) |
| 5 | 32 | u32 | `path_id` | `PlayerPathLib.PlayerPathType` (`+0x28`, `0..3`, Lua `ePathType`) |
| 6 | 32 | u32 | `level` | character level (`+0x2c`, Lua `nLevel`) |
| 7 | 32 | f32 | `last_online_days` | `0.0` while online, else days elapsed/offset (`+0x30`, `FUN_14006c1c0`, Lua `fLastOnline`) |
| 8 | 32 | u32 | `pvp_wins` | personal team PvP wins (`+0x34`, Lua `nPvPWins` and `GetMyPvpRatings().nWins`) |
| 9 | 32 | u32 | `pvp_losses` | personal team PvP losses (`+0x38`, Lua `nPvPLosses` and `GetMyPvpRatings().nLosses`) |
| 10 | 32 | u32 | `pvp_draws` | personal team PvP draws (`+0x3c`, stored at `member + 0x40` and `guild + 0x310`; note client bug in `FUN_1405808c0` reads `member + 0x3c` `pvp_losses` again for `nPvPDraws`) |
| 11 | str | wstring | `note` | member note (`+0x40`, `FUN_140336a40`, Lua `strNote`) |
| 12 | 32 | u32 | `member_flags` | member flags (`+0x48`; bit `1` = `0x02` sets `guild + 0x37c` for local player, read by `Game.Guild:GetMyRecruitmentAvailability`) |
| 13 | 32 | u32 | `community_reserved_plot_index` | Housing Community reserved plot index (`+0x4c`, Lua `nCommunityReservedPlotIndex`) |

## GuildBankWithdrawLimits

`read FUN_140090730`, fixed 448 bits (`0x1c0`), in-memory size 0x38. Local player's daily guild bank withdrawal counters carried in [0x0493 GuildJoined](0x0493-GuildJoined.md), [0x0497 GuildSnapshot](0x0497-GuildSnapshot.md), and [0x04A1 GuildBankWithdrawUpdate](0x04A1-GuildBankWithdrawUpdate.md); stored at `guild + 0x260`, `tab[i] + 0x20`, and `guild + 0x268` (`FUN_14057b840` / `FUN_14057d880`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `money_withdrawn_today` | Credits withdrawn today by local player (`+0x00` -> `guild + 0x260`, `Game.Guild:GetBankMoneyWithdrawnToday`) |
| 1 | 10 x 32 | u32[10] | `tab_items_withdrawn_today` | raw 40-byte block (`+0x08..+0x2f`, `FUN_140337160`): items withdrawn today per bank tab `0..9` (`tab[i] + 0x20`, `Game.Guild:GetBankTabItemWithdrawnToday`) |
| 2 | 64 | u64 | `repair_money_used_today` | repair Credits used today by local player (`+0x30` -> `guild + 0x268`, `Game.Guild:GetBankMoneyRepairToday`) |

## GuildEventLogEntry

`read FUN_140091140`, fixed 369 bits (`0x171`), in-memory size 0x38. Guild/bank log record carried in [0x0487 GuildEventLogAdded](0x0487-GuildEventLogAdded.md) and [0x0489 GuildEventLogList](0x0489-GuildEventLogList.md); stored in `guild + 0x338` (`FUN_14057e3c0`) or unpacked directly into `GuildBankLog` Lua tables (`FUN_14057dbd0`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `event_id` | unique 64-bit event log ID (`+0x00`, key in `guild + 0x338`, removed by [0x048A](0x048A-GuildEventLogRemoved.md)) |
| 1 | 17 | bits | `event_type` | `0..9` = `GuildLib.CodeEnumGuildEventType`; `1000` = bank money deposit (`uMoneyDeposit`); `1001` = bank money withdraw (`uMoneyWithdraw`); `2000` = bank repair withdraw (`uRepairWithdraw`); `>= 100000` = bank tab item log (`(event_type - 100000) % 1000`: `0` = `uItemDeposit`, `1` = `uItemWithdraw`) (`+0x08`) |
| 2 | 32 bytes | u8[32] | `args_raw` | raw 32-byte argument union (`+0x10..+0x2f`, `FUN_140337160`): `+0x10` `u64 actor_character_id` (resolved via character name cache `FUN_1403f82f0`), `+0x18` `u64 target_or_item_id` (`u32 Item2.tbl` ID for item logs), `+0x20` `u64 amount_or_stack` (`u64` Credits for money/repair logs, `u32` `nStack` for item logs), `+0x28` `u64 extra_arg` |
| 3 | 32 | f32 | `elapsed_days` | days offset of occurrence (`+0x30`, `FUN_14006c1c0`; negated as Lua `fOccuredAgoDays` in `GuildBankLog` or converted via `FUN_1401e82f0` to `FILETIME` at `entry + 0x38`) |

## GuildIdEntry

Inline in `read FUN_1400930d0`, fixed 64 bits (`0x40`), in-memory size 0x08. One 64-bit guild ID inside the `count * 8` byte block (`FUN_140337160`) of [0x04D4 UnitGuildMembershipsUpdate](0x04D4-UnitGuildMembershipsUpdate.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `guild_id` | 64-bit guild/circle/warparty/arena/community ID (`unit + 0xa0`, queried by `Game.Guild:IsUnitMember`) |

## CommodityOrderRecord

`read FUN_140099bb0 / write FUN_140099940`, fixed 372 bits (`0x174`), in-memory size 0x38. Commodity Exchange buy/sell order carried in [0x06DA PostCommodityOrder](0x06DA-PostCommodityOrder.md), [0x06DB PostCommodityOrderResult](0x06DB-PostCommodityOrderResult.md), [0x024A CommodityOrderFilledPartial](0x024A-CommodityOrderFilledPartial.md), [0x024B CommodityOrderRemoved](0x024B-CommodityOrderRemoved.md), [0x024C CommodityInfoResults](0x024C-CommodityInfoResults.md), and [0x064C OwnedCommodityOrders](0x064C-OwnedCommodityOrders.md); wrapped as `Game.CommodityOrder` Lua userdata (`FUN_1406a0450`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `order_id` | server-assigned order ID (`+0x00`; `0` on C2S submit [0x06DA](0x06DA-PostCommodityOrder.md), nonzero when posted `IsPosted` / [0x0093](0x0093-CancelCommodityOrder.md)) |
| 1 | 18 | bits | `item_id` | `Item2.tbl` commodity item ID (`+0x08`, `CommodityOrder:GetItem`) |
| 2 | 32 | u32 | `count` | unit quantity (`+0x0c`, `1..kMaxCommodityOrder` (`200`), `CommodityOrder:GetCount`) |
| 3 | 64 | u64 | `price_per_unit` | limit/listing price per unit in Credits (`+0x10`, `CommodityOrder:GetPricePerUnit`) |
| 4 | 64 | u64 | `reserve_price_per_unit` | reserve price per unit in Credits (`+0x18`, set equal to `price_per_unit` by `CommodityOrder:SetPrices`, used by `GetReservePricePerUnit` and `GetTax`) |
| 5 | 1 | bool | `is_buy` | `1` for buy order, `0` for sell order (`+0x20`, `CommodityOrder:IsBuy`) |
| 6 | 1 | bool | `force_immediate` | `1` for Buy Now / Sell Now market order, `0` for limit order (`+0x24`, `CommodityOrder:IsForceImmediate`) |
| 7 | 64 | u64 | `list_time_filetime` | UTC Windows `FILETIME` when listed (`+0x28`; `0` on C2S submit, read by `CommodityOrder:GetListTime`) |
| 8 | 64 | u64 | `expiration_filetime` | UTC Windows `FILETIME` when order expires (`+0x30`; `0` on C2S submit, read by `CommodityOrder:GetExpirationTime`) |

## ItemAuctionRecord

`read FUN_140099c90`, in-memory size 0x70. Item Auction House listing carried in [0x055F](0x055F-ItemAuctionBidPosted.md), [0x0560](0x0560-ItemAuctionBidResult.md), [0x0561](0x0561-ItemAuctionExpired.md), [0x0562](0x0562-ItemAuctionOutbid.md), [0x0563](0x0563-ItemAuctionSearchResults.md), [0x0564](0x0564-ItemAuctionWon.md), [0x0565](0x0565-ItemAuctionCancelResult.md), [0x064D](0x064D-OwnedItemAuctions.md), and [0x06DD](0x06DD-PostItemAuctionResult.md); wrapped as `Game.ItemAuction` Lua userdata (`FUN_1406a0620`, `ItemAuction:GetItem` `FUN_1406a1530`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `auction_id` | unique 64-bit auction ID (`+0x00`, echoed in [0x0094](0x0094-CancelItemAuction.md) and [0x055E](0x055E-PlaceItemAuctionBid.md)) |
| 1 | 64 | u64 | `owner_character_id` | seller `character_id` (`+0x08`, compared against `DAT_140c635f0 + 0x16a0` in `ItemAuction:IsOwned`) |
| 2 | 64 | u64 | `min_bid` | minimum acceptable bid in Credits (`+0x10`, `ItemAuction:GetMinBid`) |
| 3 | 64 | u64 | `buyout_price` | buyout price in Credits, or `0` for bid-only (`+0x18`, `ItemAuction:GetBuyoutPrice`) |
| 4 | 64 | u64 | `current_bid` | highest current bid in Credits, or `0` if unbid (`+0x20`, `ItemAuction:GetCurrentBid`) |
| 5 | 64 | u64 | `top_bidder_character_id` | leading bidder `character_id`, or `0` (`+0x28`, compared against `DAT_140c635f0 + 0x16a0` in `ItemAuction:IsTopBidder`) |
| 6 | 64 | u64 | `time_remaining_sec` | seconds remaining until expiration (`+0x30`; `FUN_1406a0620` computes `expiration_filetime = GetSystemTimeAsFileTime() + time_remaining_sec * 10000000` for `GetExpirationTime` and `GetTimeRemainingEnum`) |
| 7 | 18 | bits | `item_id` | `Item2.tbl` row ID (`+0x38`, `ItemAuction:GetItem`) |
| 8 | 32 | u32 | `stack_count` | stack count (`+0x3c`, `ItemAuction:GetCount`) |
| 9 | 18 | bits | `schematic_id` | crafted schematic ID, or `0` (`+0x40`, unpacked in `FUN_1406a1530` like `MailAttachmentRecord.schematic_id`) |
| 10 | 3 | bits | `microchip_count` | number of socketed rune/microchip IDs `0..7` (`+0x44`, `FUN_14006be30`) |
| 11 | microchip_count x 32 | u32[microchip_count] | `microchips` | raw `microchip_count * 4` byte array of socketed rune `Item2.tbl` / microchip IDs (`*(+0x48)`, `FUN_140337160`) |
| 12 | 64 | u64 | `random_stat_data` | per-instance stat/special roll (`+0x50`, low 56 bits + top 8 bits unpacked in `FUN_1406a1530`, same as `ItemRecord.unknown_28`) |
| 13 | 32 | u32 | `rune_socket_types` | packed rune socket layout (`+0x58`, bits `0..2`, `3..5`, bit `6`, and `8 x 3`b socket types `7..30`, same as `ItemRecord.rune_layout`) |
| 14 | 64 | u64 | `dye_data` | packed dyes (`+0x60`, 4-bit mask + `3 x 10`b dye IDs, same as `ItemRecord.unknown_38`) |
| 15 | 32 | u32 | `unknown_68` | trailing 32-bit word (`+0x68`, unread by `FUN_1406a1530`) |

## AuctionFilterPropertyValue

`write FUN_14009a250`, fixed 40 bits (`0x28`, `size FUN_14009a240`), in-memory size 0x08. Shared body for variants `0` (`PropertyMin`, Lua `fMin`) and `1` (`PropertyMax`, Lua `fMax`) of `AuctionSearchFilter` (`FUN_14075f140`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `property_id` | unit/item stat property enum `0..0xC4` (`+0x00`, Lua `nProperty`) |
| 1 | 32 | f32 | `value` | minimum (`PropertyMin`) or maximum (`PropertyMax`) property threshold (`+0x04`, `FUN_14006bd80`) |

## AuctionFilterU32Range

`write FUN_14007ec70`, fixed 64 bits (`0x40`, `size FUN_14007d830`), in-memory size 0x08. Variant `2` (`Level`, `ItemAuctionFilterLevel`) of `AuctionSearchFilter` (`FUN_14075f140`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `min_val` | inclusive minimum required/item level (`+0x00`, Lua `nMin`) |
| 1 | 32 | u32 | `max_val` | inclusive maximum required/item level (`+0x04`, Lua `nMax`) |

## AuctionFilterQualityRange

`write FUN_14009a310`, fixed 8 bits (`0x08`, `size FUN_14009a300`), in-memory size 0x08. Variant `3` (`Quality`, `ItemAuctionFilterQuality`) of `AuctionSearchFilter` (`FUN_14075f140`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 | bits | `min_quality` | minimum `Item.CodeEnumItemQuality` (`+0x00`, `0..7`, Lua `nMin`) |
| 1 | 4 | bits | `max_quality` | maximum `Item.CodeEnumItemQuality` (`+0x04`, `0..7`, Lua `nMax`) |

## AuctionFilterRuneSlot

`write FUN_14009a4a0`, fixed 37 bits (`0x25`, `size FUN_14009a490`), in-memory size 0x08. Variant `4` (`RuneSlot`, `ItemAuctionFilterRuneSlot`) of `AuctionSearchFilter` (`FUN_14075f140`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `microchip_type` | rune/sigil element `Item.CodeEnumMicrochipType` (`+0x00`, `0..17`, Lua `eMicrochipType`) |
| 1 | 32 | u32 | `min_slots` | minimum matching rune slots `0..8` (`+0x04`, Lua `nMin`) |

## AuctionFilterBuyoutMax

`write FUN_14007d840`, fixed 64 bits (`0x40`, `size FUN_14007d830`), in-memory size 0x08. Variant `5` (`BuyoutMax`, `ItemAuctionFilterBuyoutMax`) of `AuctionSearchFilter` (`FUN_14075f140`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `max_buyout` | maximum buyout price in Credits (`+0x00`, `> 0`, Lua `monMax`) |

## AuctionFilterEquippableBy

`write FUN_14007c3d0`, fixed 74 bits (`0x4a`, `size FUN_14007c3c0`), in-memory size 0x10. Variant `6` (`EquippableBy`, `ItemAuctionFilterEquippableBy`) of `AuctionSearchFilter` (`FUN_14075f140`; populated from the local player's race, class, faction, and level when `bUsePlayer` is set). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `race_id` | `Race.tbl` ID, or `0` (`+0x00`, Lua `eRace`) |
| 1 | 14 | bits | `class_id` | `Class.tbl` ID, or `0` (`+0x04`, Lua `eClass`) |
| 2 | 14 | bits | `faction_id` | `Faction2.tbl` ID, or `0` (`+0x08`, Lua `eFaction`) |
| 3 | 32 | u32 | `max_level` | character level cap, or `0` (`+0x0c`, Lua `nLevel`) |

## AuctionSearchFilter

`write FUN_14009a620`, variable size (`size FUN_14009a6e0`, size table `0x140c1e9a8`, writer table `0x140c1e9e0`), in-memory size 0x18. Element of [0x07DC RequestItemAuctions](0x07DC-RequestItemAuctions.md) (up to `kAuctionSearchMaxFilters = 6`); parsed from Lua `arFilters` tables by `FUN_14075f140` (`MarketplaceLib.ItemAuctionFilterData.*`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `filter_type` | `0..6` (`MarketplaceLib.ItemAuctionFilterData.*`); `FUN_14009a620` rejects `>= 7` (`0x80004005`) |
| 1 | union | AuctionSearchFilterBody[filter_type] | `body` | filter-specific predicate (`+0x08..+0x17`) |

| type | body struct | name | write |
|---|---|---|---|
| 0 | AuctionFilterPropertyValue | `PropertyMin` | FUN_14009a250 |
| 1 | AuctionFilterPropertyValue | `PropertyMax` | FUN_14009a250 |
| 2 | AuctionFilterU32Range | `Level` | FUN_14007ec70 |
| 3 | AuctionFilterQualityRange | `Quality` | FUN_14009a310 |
| 4 | AuctionFilterRuneSlot | `RuneSlot` | FUN_14009a4a0 |
| 5 | AuctionFilterBuyoutMax | `BuyoutMax` | FUN_14007d840 |
| 6 | AuctionFilterEquippableBy | `EquippableBy` | FUN_14007c3d0 |

## WarPartyBossTokenEntry

Inline element of [0x0951 WarPartyBossTokensUpdate](0x0951-WarPartyBossTokensUpdate.md) (`FUN_140092990`), fixed 50 bits (`0x32`), in-memory size 0x08. Copied into `guild + 0x288` (`count` at `guild + 0x290`) by `FUN_14057d0f0` and exposed by `Game.Guild:GetBossTokens` (`FUN_140699ae0`, `WarpartyBattle.lua`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `item_id` | `Item2.tbl` row ID of the Warplot Boss Token (`+0x00`, linked via `HousingWarplotBossToken.tbl`, Lua `nItemId`) |
| 1 | 32 | u32 | `count` | quantity of this boss token owned by the Warparty (`+0x04`, Lua `nCount`) |

## WarPartyTeamMatchResult

Inline element of [0x0954 WarPartyMatchResults](0x0954-WarPartyMatchResults.md) (`FUN_140093290` 2-iteration loop), fixed 128 bits (`0x80`), in-memory size 0x10. Converted to a 2-element Lua array `tWarplotResults` (`[1]` and `[2]`) by `FUN_14042ff50` (`PublicEventStats.lua`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `rating` | post-match Warparty rating (`+0x00`, Lua `nRating`) |
| 1 | 32 | u32 | `repair_cost` | Warplot repair cost in War Coins (`+0x04`, Lua `nRepairCost`) |
| 2 | 32 | u32 | `destroyed_plugs` | enemy Warplot plugs destroyed (`+0x08`, Lua `nDestroyedPlugs`) |
| 3 | 32 | u32 | `war_coins_earned` | War Coins earned in the match (`+0x0c`, Lua `nWarCoinsEarned`) |

## RaidLockoutEntry

`read FUN_14008bf80`, fixed 207 bits (`0xcf`), in-memory size 0x20. Element of [0x071A RaidInfoResponse](0x071A-RaidInfoResponse.md); unpacked into `arRaidInfo` Lua tables by `FUN_1406042b0` (`GroupDisplay.lua`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `saved_instance_id` | 64-bit raid lockout instance ID (`+0x00`, formatted `"%I64u"` as Lua `strSavedInstanceId`) |
| 1 | 15 | bits | `world_id` | `World.tbl` row ID of the raid instance (`+0x08`, Lua `nWorldId` and `strWorldName` via `World.localizedTextIdName`) |
| 2 | 64 | u64 | `expire_filetime` | UTC Windows `FILETIME` when the lockout resets (`+0x10`, formatted via `FileTimeToLocalFileTime` + `FileTimeToSystemTime` + `FUN_14034bfc0` as Lua `strDateExpireUTC`) |
| 3 | 32 | f32 | `days_from_now` | fractional days remaining until lockout reset (`+0x18`, `FUN_14006c1c0`, Lua `fDaysFromNow`) |
| 4 | 32 | u32 | `prime_level` | Prime difficulty tier of the lockout, or `0` for non-Prime raids (`+0x1c`, Lua `nPrimeLevel`) |

## PveRatingEntry

`read FUN_14008f9b0`, fixed 168 bits (`0xa8`), in-memory size 0x18. Element of [0x013C PveRatingUpdate](0x013C-PveRatingUpdate.md); stored in `DAT_140c65b98` (`FUN_1405c0040`) keyed by `(season, (is_solo & 3) << 24 | (prime_level & 0xff) << 16 | (matching_map_id & 0xffff))` and queried by `FUN_1405bfd00` (`LeaderboardLib.GetLeaderboard` `tOwnBestEntry`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `season` | PvE rating season (`+0x00`, `FUN_14006be30`; matched against `GameFormula.tbl` ID `2394` `dataint0 = 2` in `FUN_14076dc20`) |
| 1 | 32 | u32 | `matching_map_id` | `MatchingGameMap.tbl` row ID (`+0x04`, node `+0x24`, Lua `tOwnBestEntry.nMgMapId`) |
| 2 | 32 | u32 | `is_solo` | `1` for `PveExpeditionSolo` (`CodeEnumLeaderboardType = 9`), `0` for group Expedition/Dungeon (`+0x08`, node `+0x28`) |
| 3 | 32 | u32 | `prime_level` | Prime difficulty tier (`+0x0c`, node `+0x2c`, Lua `tOwnBestEntry.nPrimeLevel`) |
| 4 | 32 | u32 | `rewarded_tier` | medal tier `PublicEventsLib.PublicEventRewardTier_*` (`0` None, `1` Bronze, `2` Silver, `3` Gold; `+0x10`, node `+0x30`, Lua `tOwnBestEntry.nRewardedTier`) |
| 5 | 32 | u32 | `completion_time_ms` | personal best run time in milliseconds (`+0x14`, node `+0x34`, Lua `tOwnBestEntry.nCompletionTimeMS`) |

## PvpRatingEntry

`read FUN_14008fb20`, fixed 139 bits (`0x8b`), in-memory size 0x18. Element of [0x0140 PvpRatingSnapshot](0x0140-PvpRatingSnapshot.md); stored in `DAT_140c65b98 + 0x20` (`FUN_1405c0420`) keyed by `(season, rating_type)` and queried by `MatchMakingLib.GetPvpRatingByType` (`FUN_14076b1c0` -> `FUN_1405bfe80`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `season` | PvP rating season (`+0x00`, `FUN_14006be30`; active season resolved via `FUN_1403e00e0` / `GameFormula.tbl` ID `815` `dataint0 = 5`) |
| 1 | 3 | bits | `rating_type` | `MatchMakingLib.RatingType`: `0` `Arena2v2`, `1` `Arena3v3`, `2` `Arena5v5`, `3` `RatedBattleground`, `4` `Warplot` (`+0x04`, node `+0x24`) |
| 2 | 32 | u32 | `rating` | personal PvP rating (`+0x08`, node `+0x28`, Lua `nRating`) |
| 3 | 32 | u32 | `wins` | matches won (`+0x0c`, node `+0x2c`, Lua `nWins`) |
| 4 | 32 | u32 | `losses` | matches lost (`+0x10`, node `+0x30`, Lua `nLosses`) |
| 5 | 32 | u32 | `draws` | matches drawn (`+0x14`, node `+0x34`, Lua `nDraws`) |

## LeaderboardTeamMember

`read FUN_1400a3050`, in-memory size 0x10. Party or arena team member entry inside `PveLeaderboardEntry` and `PvpLeaderboardEntry`; exposed in Lua `tTeamMembers` (`FUN_14076dc20`, `Leaderboards.lua`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | team member character name (`+0x00`, `FUN_140336a40`, Lua `strName`) |
| 1 | 5 | bits | `class_id` | `Class.tbl` row ID (`+0x08`, Lua `eClass`) |

## PveLeaderboardEntry

`read FUN_1400a32e0`, in-memory size 0x40. Element of [0x0579 PveLeaderboardData](0x0579-PveLeaderboardData.md); copied into the leaderboard cache (`0x48` bytes per entry) by `FUN_1404d3630` and unpacked into `tEntries` / `tOwnEntry` by `LeaderboardLib.GetLeaderboard` (`FUN_14076dc20`, `Leaderboards.lua`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | entry character ID (`+0x00`; compared against local player `character_id` to populate `tOwnEntry`) |
| 1 | 5 | bits | `class_id` | `Class.tbl` row ID (`+0x08`, Lua `eClass`) |
| 2 | 32 | u32 | `matching_map_id` | `MatchingGameMap.tbl` row ID (`+0x0c`, internal `+0x10`, Lua `nMgMapId`) |
| 3 | 32 | u32 | `prime_level` | Prime difficulty tier (`+0x10`, internal `+0x18`, Lua `nPrimeLevel`) |
| 4 | 32 | u32 | `rewarded_tier` | medal tier `PublicEventsLib.PublicEventRewardTier_*` (`+0x14`, internal `+0x1c`, Lua `nRewardedTier`) |
| 5 | 32 | u32 | `completion_time_ms` | run completion time in milliseconds (`+0x18`, internal `+0x20`, Lua `nCompletionTimeMS`) |
| 6 | 32 | u32 | `rank` | current 1-based leaderboard rank (`+0x1c`, internal `+0x24`, Lua `nRank`) |
| 7 | 32 | u32 | `last_rank` | previous snapshot rank, or `0` if previously unranked (`+0x20`, internal `+0x28`, Lua `nLastRank`) |
| 8 | str | wstring | `name` | character display name (`+0x28`, internal `+0x30`, Lua `strName`) |
| 9 | 32 | u32 | `team_member_count` | number of `LeaderboardTeamMember` records (`+0x30`) |
| 10 | team_member_count x struct | LeaderboardTeamMember[team_member_count] | `team_members` | party members in the run (`*(+0x38)`, Lua `tTeamMembers`) |

## PvpLeaderboardEntry

`read FUN_1400a30a0`, in-memory size 0x30. Element of [0x057A PvpLeaderboardData](0x057A-PvpLeaderboardData.md); copied into the leaderboard cache by `FUN_1404d3470` and unpacked into `tEntries` / `tOwnEntry` by `LeaderboardLib.GetLeaderboard` (`FUN_14076dc20`, `Leaderboards.lua`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `character_id` | entry character ID (`+0x00`; compared against local player `character_id` to populate `tOwnEntry`) |
| 1 | 5 | bits | `class_id` | `Class.tbl` row ID (`+0x08`, Lua `eClass`) |
| 2 | 32 | u32 | `rating` | PvP rating score (`+0x0c`, Lua `nRating`) |
| 3 | 32 | u32 | `rank` | current 1-based leaderboard rank (`+0x10`, Lua `nRank`) |
| 4 | 32 | u32 | `last_rank` | previous snapshot rank, or `0` if previously unranked (`+0x14`, Lua `nLastRank`) |
| 5 | str | wstring | `name` | character or arena team display name (`+0x18`, Lua `strName`) |
| 6 | 32 | u32 | `team_member_count` | number of `LeaderboardTeamMember` records (`+0x20`) |
| 7 | team_member_count x struct | LeaderboardTeamMember[team_member_count] | `team_members` | arena team members (`*(+0x28)`, Lua `tTeamMembers`) |

## AbilityTierEntry

`write FUN_14008a810`, fixed 26 bits (`0x1a`), in-memory size 0x08. Staged ability tier change entry carried in [0x00B1 RequestActionSetChanges](0x00B1-RequestActionSetChanges.md) (`FUN_1403bb480` from `world + 0x1458`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_base_id` | `Spell4Base.tbl` row ID of an ability active in the current spec (`+0x00`) |
| 1 | 8 | u8 | `tier` | requested absolute tier (`1..9`, `+0x04`) |

## HousingResidenceIdentity

`read FUN_1400852f0 / write FUN_140085170`, fixed 78 bits (`0x4e`), in-memory size 0x10. Identifies a housing `Residence` (player house, Warplot, or Community property) by `(realm_id, residence_id)` across housing messages ([0x04DE](0x04DE-HousingDecorRecords.md), [0x04DF](0x04DF-HousingResidenceRecords.md), [0x04E1](0x04E1-HousingPlotRecords.md), [0x04E6](0x04E6-UpdateHousingDecorPropTransform.md), [0x04EA](0x04EA-RequestCommunityRemoveResidence.md), [0x04EC](0x04EC-CrateAllDecor.md), [0x04F5](0x04F5-DonateCommunityDecor.md), [0x0504](0x0504-HousingMessage0504.md), [0x050A](0x050A-ModifyResidenceDecor.md), [0x050B](0x050B-UpdateHousingDecor.md), [0x050D](0x050D-UpdateInteriorWallpaper.md), [0x050E](0x050E-SetResidenceOptions.md), [0x0510](0x0510-UpdateHousingPlug.md), [0x0523](0x0523-HousingMessage0523.md), [0x052F](0x052F-InteractHousingDecorProp.md)). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `realm_id` | residence realm ID (`+0x00`) |
| 1 | 64 | u64 | `residence_id` | unique 64-bit residence ID (`+0x08`) |

## CommunityPlacedResidenceEntry

`read FUN_14009d010`, in-memory size 0x20. Element of [0x04DD HousingPlacedResidences](0x04DD-HousingPlacedResidences.md); unpacked into `HousingCommunityPlacedResidencesListRecieved` Lua tables by `FUN_140429da0`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `owner` | placed member `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_1400852f0`; not exposed on the Lua table) |
| 1 | str | wstring | `player_name` | member display name (`+0x10`, `FUN_140336a40`, Lua `strPlayerName`) |
| 2 | 32 | u32 | `property_index` | 0-based community plot index (`+0x18`, exposed 1-based as Lua `nPropertyIndex = property_index + 1`) |

## HousingDecorEntry

`read FUN_14009d350 / write FUN_14009d0a0`, fixed 700 bits (`0x2bc`), in-memory size 0x68. Shared decor wire record carried in [0x04DE HousingDecorRecords](0x04DE-HousingDecorRecords.md), [0x04F5 DonateCommunityDecor](0x04F5-DonateCommunityDecor.md), [0x050B UpdateHousingDecor](0x050B-UpdateHousingDecor.md), and [0x050D UpdateInteriorWallpaper](0x050D-UpdateInteriorWallpaper.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | target residence `(realm_id, residence_id)` (`+0x00..+0x0f`, 78 bits) |
| 1 | 64 | u64 | `decor_id` | decor instance handle (`+0x10`; exposed as low/high `u32` halves by `Decor:GetId`) |
| 2 | 32 | u32 | `wire_decor_type` | wire decor type (`+0x18`, first `u32` of raw 20-byte block `+0x18..+0x2b`: `0` Crate, `2` DefaultHook, `3` Wallpaper, `4` FreePlace, `6` Landscape, `7` WarplotFreePlace, `8` Mannequin) |
| 3 | 32 | u32 | `type_specific` | type-specific word (`+0x1c`: Mannequin packs `slot_index \| (pose << 16)`; other hooked types copy opaque metadata) |
| 4 | 32 | u32 | `hook_sector` | hook sector / zone word (`+0x20`: player `world_zone_id` on interior wallpaper `0x050D`; `HousingWallpaperInfo.flags` bits `0x340` on exterior wallpaper; hook metadata otherwise) |
| 5 | 32 | u32 | `hook_index` | hook index / option word (`+0x24`: interior wallpaper option `1..6` on `0x050D`; hook index otherwise) |
| 6 | 32 | u32 | `plot_index` | plot index containing the decor, or `0x7FFFFFFF` when not on a plot (`+0x28`, `FUN_1405b0840`) |
| 7 | 32 | f32 | `scale` | uniform scale factor (`+0x2c`, first `f32` of raw 32-byte block `+0x2c..+0x4b`) |
| 8 | 32 | f32 | `pos_x` | translation X (`+0x30`) |
| 9 | 32 | f32 | `pos_y` | translation Y (`+0x34`) |
| 10 | 32 | f32 | `pos_z` | translation Z (`+0x38`) |
| 11 | 32 | f32 | `rot_x` | rotation quaternion X (`+0x3c`) |
| 12 | 32 | f32 | `rot_y` | rotation quaternion Y (`+0x40`) |
| 13 | 32 | f32 | `rot_z` | rotation quaternion Z (`+0x44`) |
| 14 | 32 | f32 | `rot_w` | rotation quaternion W (`+0x48`) |
| 15 | 32 | u32 | `decor_info_id` | `HousingDecorInfo.tbl` ID (`HousingWallpaperInfo.tbl` ID for type `3`); `0` on `0x04DE` deletes the decor; `5` on `0x050D` resets an interior wallpaper slot (`+0x4c`) |
| 16 | 32 | u32 | `unit_id` | bound active-prop world `unit_id` when `HousingDecorInfo.creature2IdActiveProp != 0`, or `0` (`+0x50`) |
| 17 | 64 | u64 | `parent_decor_id` | linked parent `decor_id`, or `0` when unlinked (`+0x58`) |
| 18 | 14 | bits | `color_id` | `ColorShift.tbl` dye ID (`+0x60`, `Decor:GetDecorColor`) |

## HousingResidenceRecord

`read FUN_14009ccc0`, in-memory size 0xb0. Element of [0x04DF HousingResidenceRecords](0x04DF-HousingResidenceRecords.md); applied to the housing residence cache by `FUN_1405b0f50`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | HousingResidenceIdentity | `residence` | residence `(realm_id, residence_id)` (`+0x00..+0x0f`, 78 bits) |
| 1 | 64 | u64 | `unknown_10` | unread by `FUN_1405b0f50` (`+0x10`) |
| 2 | 64 | u64 | `owner_character_id` | personal owner character ID (`+0x18`; matched with local character + realm to identify own residence) |
| 3 | 64 | u64 | `guild_id` | owning Warparty (`type 3`) or Community (`type 7`) guild ID (`+0x20`) |
| 4 | 14 | bits | `residence_type` | `1` player house, `2`/`3` warplot variants, `5` community residence (`+0x28`) |
| 5 | 32 | u32 | `unknown_2c` | unread by `FUN_1405b0f50` (`+0x2c`) |
| 6 | str | wstring | `name` | property display name (`+0x30`, `FUN_140336a40`, `Residence:GetPropertyName`) |
| 7 | 32 | u32 | `property_info_id` | `HousingPropertyInfo.tbl` row ID (`+0x38`; record ignored if row missing) |
| 8 | 32 | u32 | `unknown_3c` | first word of raw 44-byte block `+0x3c..+0x67`, unread (`+0x3c`) |
| 9 | 32 | u32 | `wallpaper_exterior_id` | exterior `HousingWallpaperInfo.tbl` ID (`+0x40`, local hook type `4`) |
| 10 | 32 | u32 | `entryway_id` | entryway `HousingDecorInfo.tbl` ID (`+0x44`, local hook type `2`) |
| 11 | 32 | u32 | `roof_id` | roof `HousingDecorInfo.tbl` ID (`+0x48`, local hook type `1`) |
| 12 | 32 | u32 | `door_id` | door `HousingDecorInfo.tbl` ID (`+0x4c`, local hook type `3`) |
| 13 | 32 | u32 | `sky_id` | sky `HousingWallpaperInfo.tbl` ID (`+0x50`, `GetBakedDecorDetails` option `5`, community option `1`) |
| 14 | 32 | u32 | `music_id` | music `HousingWallpaperInfo.tbl` ID (`+0x54`, option `6`, community option `2`) |
| 15 | 32 | u32 | `ground_id` | ground `HousingWallpaperInfo.tbl` ID (`+0x58`, option `7`, community option `3`) |
| 16 | 32 | u32 | `flags` | residence option flags (`+0x5c`: `0x01` ground clutter hidden, `0x02` skyplots hidden) |
| 17 | 32 | u32 | `neighbor_harvest_split` | neighbor harvest sharing split (`+0x60`, `GetNeighborHarvestSplit`) |
| 18 | 32 | u32 | `neighbor_garden_split` | neighbor garden sharing split (`+0x64`, `GetNeighborGardenSplit`) |
| 19 | 64 bytes | u8[64] | `unknown_68` | raw 64-byte block unread by `FUN_1405b0f50` (`+0x68..+0xa7`, `FUN_140337160`) |
| 20 | 1 | bool | `remove` | `1` destroys the cached residence and its decor (`+0xa8`) |

## HousingPlotRecord

`read FUN_14009e4a0`, fixed 611 bits (`0x263`), in-memory size 0x50. Element of [0x04E1 HousingPlotRecords](0x04E1-HousingPlotRecords.md); applied to residence plot slots by `FUN_1404baf60` / `FUN_1405ada30`. Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | unread by plot handlers; array position is the plot index (`+0x00`) |
| 1 | 32 | u32 | `plug_item_id` | `HousingPlugItem.tbl` row ID, or `0` when empty (`+0x04`, local plot `+0x0c`) |
| 2 | 32 | u32 | `plug_facing` | plug rotation code (`+0x08`, `HousingPlot:GetPlugFacing`) |
| 3 | 32 | u32 | `plot_info_id` | `HousingPlotInfo.tbl` row ID (`+0x0c`, local plot `+0x08`) |
| 4 | 20 bytes | u8[20] | `unknown_10` | raw 20-byte block unread by client (`+0x10..+0x23`, `FUN_140337160`; `[inferred]` upkeep contribution words) |
| 5 | 5 x 32 | u32[5] | `contribution_totals` | raw 20-byte block (`+0x24..+0x37`, `FUN_140337160`): 5 `u32` contribution totals compared against `HousingContributionInfo.contributionPointRequirement` by `NeedsRepair` (NOT a timestamp) |
| 6 | 32 | s32 | `charges_remaining` | signed remaining upkeep charges (`+0x38`, `HousingPlot:GetChargesRemaining`) |
| 7 | 32 | f32 | `upkeep_expiry_days` | relative days until upkeep expiry (`+0x3c`, `FUN_14006c1c0`; converted client-side to local plot `+0x10` calendar struct) |
| 8 | 3 | bits | `state` | wire plot state (`+0x40`; `4` = built, other non-zero = building) |
| 9 | 32 | u32 | `build_stage` | `0..7` index into `HousingBuild.modelSequenceId` (`+0x44`) |
| 10 | 32 | f32 | `build_progress` | `0.0..1.0` build fraction (`+0x48`, `FUN_14006c1c0`, local plot `+0x30`) |
| 11 | 32 | f32 | `build_timer_days` | relative days for build expiry (`+0x4c`, `FUN_14006c1c0`; converted client-side to local plot `+0x20` calendar struct) |

## HousingNeighborhoodRecord

`read FUN_14009cbe0`, in-memory size 0x30. Element of [0x0506 HousingNeighborhoodRecords](0x0506-HousingNeighborhoodRecords.md) and body of [0x0501 HousingNeighborhoodName](0x0501-HousingNeighborhoodName.md) (`FUN_1404ba4f0`, `FUN_1404ba470`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `unknown_0` | unread by `FUN_1404ba4f0` (`+0x00`) |
| 1 | 14 | bits | `unknown_8` | unread by `FUN_1404ba4f0` (`+0x08`) |
| 2 | struct | HousingResidenceIdentity | `identity` | 14-bit + 64-bit identity pair (`+0x0c..+0x17`, unread by `FUN_1404ba4f0`) |
| 3 | str | wstring | `name` | neighborhood display name (`+0x18`, `FUN_140336a40`) |
| 4 | 32 | u32 | `unknown_20` | unread by `FUN_1404ba4f0` (`+0x20`) |
| 5 | 32 | u32 | `unknown_24` | unread by `FUN_1404ba4f0` (`+0x24`) |
| 6 | 32 | u32 | `unknown_28` | unread by `FUN_1404ba4f0` (`+0x28`) |

## HousingNeighborRecord

`read FUN_14009cf10`, fixed 238 bits (`0xee`), in-memory size 0x28. Element of [0x0507 HousingNeighborRecords](0x0507-HousingNeighborRecords.md), `0x0519`, and [0x0516 HousingNeighborEntryResult](0x0516-HousingNeighborEntryResult.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `neighbor_record_id` | 64-bit neighbor key copied to local neighbor `+0x00` (`+0x00`) |
| 1 | 64 | u64 | `unknown_8` | unread by local neighbor constructor (`+0x08`) |
| 2 | struct | ItemCharacterIdentity | `character` | neighbor character `(realm_id, character_id)` (`+0x10..+0x1f`, `FUN_1400852f0`) |
| 3 | 32 | u32 | `permission_level` | `NeighborPermissionLevel`: `0` `Normal`, `1` `Roommate`, `2` `Account` (`+0x20`) |

## HousingPlugCatalogEntry

`read FUN_14008bf00`, fixed 160 bits (`0xa0`), in-memory size 0x18. Element of [0x0508 HousingPlugCatalog](0x0508-HousingPlugCatalog.md) (`FUN_1404bb220`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `unknown_0` | unread by Lua catalog getter (`+0x00`) |
| 1 | 32 | u32 | `plug_item_id` | `HousingPlugItem.tbl` row ID (`+0x08`) |
| 2 | 32 | u32 | `unknown_c` | unread by Lua catalog getter (`+0x0c`) |
| 3 | 32 | u32 | `unknown_10` | unread by Lua catalog getter (`+0x10`) |

## HousingCommunitySearchRecord

`read FUN_14009cf80`, in-memory size 0x20. Element of [0x0526 HousingCommunitySearchRecords](0x0526-HousingCommunitySearchRecords.md); unpacked by `HousingLib.GetRandomCommunityList` (`FUN_140733960`) and visited by `HousingLib.RequestRandomCommunityVisit` (`FUN_140736700`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `community` | community `(realm_id, guild_id)` (`+0x00..+0x0f`, `FUN_1400852f0`; copied into [0x0531](0x0531-VisitHousingResidence.md) `community`) |
| 1 | str | wstring | `residence_name` | community property name (`+0x10`, `FUN_1400a7110`, Lua `strResidenceName`) |
| 2 | str | wstring | `community_leader` | community leader character name (`+0x18`, `FUN_1400a7110`, Lua `strCommunityLeader`) |

## HousingResidenceSearchRecord

`read FUN_14009cf80`, in-memory size 0x20. Element of [0x0527 HousingResidenceSearchRecords](0x0527-HousingResidenceSearchRecords.md); unpacked by `HousingLib.GetRandomResidenceList` (`FUN_140733570`) and visited by `HousingLib.RequestRandomVisit` (`FUN_140736630`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `character` | homeowner `(realm_id, character_id)` (`+0x00..+0x0f`, `FUN_1400852f0`; copied into [0x0531](0x0531-VisitHousingResidence.md) `character`) |
| 1 | str | wstring | `character_name` | homeowner character name (`+0x10`, `FUN_1400a7110`, Lua `strCharacterName`) |
| 2 | str | wstring | `residence_name` | residence property name (`+0x18`, `FUN_1400a7110`, Lua `strResidenceName`) |

## MatchQueueTarget

`read FUN_1400988f0 / write FUN_140098740`, in-memory size 0x18. Shared match-selection header carried in [0x05DF QueueJoined](0x05DF-QueueJoined.md), [0x05EF QueueForMatch](0x05EF-QueueForMatch.md), and [0x05F3 QueuePartyForMatch](0x05F3-QueuePartyForMatch.md). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | `MatchMakingLib.MatchType` (`0..15` on C2S `0x05EF`/`0x05F3`; unread on S2C `0x05DF`, which keys by `join_state.match_type`) |
| 1 | 32 | u32 | `map_count` | number of `MatchingGameMap.tbl` row IDs (`+0x04`) |
| 2 | map_count x 32 | u32[map_count] | `game_map_ids` | raw `map_count * 4` bytes of `MatchingGameMap.tbl` row IDs (`*(+0x08)`, `FUN_140337160` / `FUN_1403360d0`) |
| 3 | 14 | bits | `game_type_id` | `MatchingGameType.tbl` row ID for type-only queues (`3` Arena, `4` Warplot, `6` OpenArena), or `0` (`+0x10`) |
| 4 | 32 | u32 | `options` | queue option flags (`+0x14`: `0x04` group on S2C, `0x20` `bAsMercenary == true`, `0x40` `bAsMercenary == false`, `0x80` `bFindOthers == false`, `0x100` `bVeteran == true`) |

## MatchQueueJoinState

`read FUN_1400989d0`, fixed 70 bits (`0x46`), in-memory size 0x10. Second sub-record of [0x05DF QueueJoined](0x05DF-QueueJoined.md) (`FUN_1405c0b80`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `match_type` | active queue `MatchMakingLib.MatchType` (`+0x00`, map key in `mgr+0x48` and argument to `MatchingJoinQueue`) |
| 1 | 1 | bool | `as_group` | nonzero ORs `0x04` into local queue `options` at `entry+0x40` when `entry+0x3c == 0` (`+0x04`, `0x1405c0d8d`) |
| 2 | 32 | u32 | `queued_ms` | elapsed queue time in milliseconds (`+0x08`; stored as `now - queued_ms` at `entry+0x44`, read by `MatchMakingEntry:GetTimeInQueue`) |
| 3 | 32 | u32 | `average_wait_ms` | estimated wait time in milliseconds (`+0x0c`; stored at `entry+0x48`, read by `MatchMakingEntry:GetAverageWaitTime` as `ms * 0.001`) |

## SettlerImprovementGroupStatus

`read FUN_14007a730`, fixed 110 bits (`0x6e`), in-memory size 0x10. Shared improvement-group status sub-record carried in [0x066E PathMessage066E](0x066E-PathMessage066E.md) and [0x0671 PathMessage0671](0x0671-PathMessage0671.md) (`FUN_140618400`, `FUN_1406187e0`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `group_id` | `PathSettlerImprovementGroup.tbl` row ID within the hub (`+0x00`) |
| 1 | 32 | s32 | `current_tier` | zero-based active tier, or `-1` when inactive (`+0x04` -> `group+0x6c`, `SettlerImprovement:GetCurrentTier`) |
| 2 | 32 | u32 | `remaining_ms` | remaining active time in milliseconds (`+0x08` -> `group+0x68`, `SettlerImprovement:GetRemainingTime` for finite-duration rows) |
| 3 | 32 | u32 | `unknown_c` | stored at `group+0x70`, unread by client handlers and Lua getters (`+0x0c`) |

## SoldierHoldoutUnit

`read FUN_14007a040`, fixed 64 bits (`0x40`), in-memory size 0x08. Shared Soldier holdout `(unit_id, kind)` pair carried in [0x0678 PathMessage0678](0x0678-PathMessage0678.md), [0x067A PathMessage067A](0x067A-PathMessage067A.md), and [0x067B PathMessage067B](0x067B-PathMessage067B.md) (`FUN_1403cb8e0`, `FUN_140617e50`, `FUN_1406163a0`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID (`+0x00`, resolved via `FUN_1403d90d0`; inserted into ordered set `status+0x28`) |
| 1 | 32 | u32 | `kind` | holdout unit role (`+0x04`): `0` defend (`GetDefendUnits`), `1` auxiliary (`GetAuxiliaryUnits`), `2` escaping (`GetEscapingUnits`) |

## PathMissionStateEntry

`read FUN_14008d580`, fixed 80 bits (`0x50`), in-memory size 0x10. Shared path mission progress record carried in [0x06B5 PathEpisodeSnapshot](0x06B5-PathEpisodeSnapshot.md), [0x06BA PathMissionActivations](0x06BA-PathMissionActivations.md) (`PathMissionUnlockEntry`), and as the body of [0x06BB PathMissionUpdate](0x06BB-PathMissionUpdate.md) (`FUN_14056e520`, `FUN_14056f150`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `mission_id` | `PathMission.tbl` row ID (`+0x00`) |
| 1 | 1 | bool | `completed` | nonzero when the mission is completed (`+0x04` -> `mission+0x24`) |
| 2 | 32 | u32 | `progress` | type-specific objective progress or checklist bitmask (`+0x08` -> `mission+0x1c`) |
| 3 | 32 | u32 | `state_flags` | type-specific state bitmask (`+0x0c` -> `mission+0x20`: bit `0` started/revealed, bit `1` scan reveal, bit `30` `ScavengerHunt`) |

## PathMissionUnlockEntry

`read FUN_14008d600`, fixed 115 bits (`0x73`), in-memory size 0x18 (`FUN_14008d600` inlines `PathMissionStateEntry` at `+0x00..+0x0f` followed by `FUN_14006be30` 3-bit `u8` at `+0x10` and `u32` at `+0x14`). Element of [0x06BA PathMissionActivations](0x06BA-PathMissionActivations.md) (`FUN_14056ed20`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | PathMissionStateEntry | `mission` | 80-bit mission state (`+0x00..+0x0f`) |
| 1 | 3 | bits | `announce_selector` | unlock text selector when `batch_key == 0` (`+0x10`: `1` `localizedTextIdUnlock`, `6` `localizedTextIdCommunicator`) |
| 2 | 32 | u32 | `batch_key` | grouping key passed to `PlayerPathAdd(missions, key)`, or `0` for individual unlock handling (`+0x14`) |

## TradeskillTalentBonusEntry

`read FUN_1400a3af0`, fixed 192 bits (`0xc0`), in-memory size 0x18. Element of [0x084C TradeskillTalentRecords](0x084C-TradeskillTalentRecords.md) (`FUN_1405e57f0` -> `FUN_14079e250`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `slot_index` | modifier slot index `0..65` (`+0x00`) |
| 1 | 32 | u32 | `filter_1` | filter word 1 (`+0x04`) |
| 2 | 32 | u32 | `filter_2` | filter word 2 (`+0x08`) |
| 3 | 32 | u32 | `filter_3` | filter word 3 (`+0x0c`) |
| 4 | 32 | f32 | `float_modifier` | floating-point modifier (`+0x10`, `FUN_14006c1c0`) |
| 5 | 32 | u32 | `int_modifier` | integer modifier (`+0x14`) |

## CraftingCastHeader

`write FUN_1400a5b50`, fixed 96 bits (`0x60`), in-memory size 0x0c. Shared C2S crafting cast header carried in [0x084F CompleteCraftExtendedRequest](0x084F-CompleteCraftExtendedRequest.md) and as the body of [0x0850 CompleteCraftRequest](0x0850-CompleteCraftRequest.md) (`FUN_140399780`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `cast_token` | cast context ID from `cast_ctx+0x60` (`+0x00`) |
| 1 | 32 | u32 | `station_unit_id` | active interaction unit ID from `FUN_1403a0d20` (`+0x04`: `0x4f` for profession `22`, `0x57` when schematic flag `0x04` is set and `+0x1c == 0`, else `0x2c`) |
| 2 | 32 | u32 | `schematic_id` | active `TradeskillSchematic2.tbl` row ID from `world+0x1ad0` (`+0x08`) |

## CraftItemHeader

`write FUN_14007d4a0`, fixed 128 bits (`0x80`), in-memory size 0x10. Shared C2S craft-item header carried in [0x0851 CraftItemExtendedRequest](0x0851-CraftItemExtendedRequest.md) and as the body of [0x0852 CraftItemRequest](0x0852-CraftItemRequest.md) (`FUN_1405a1970`, `FUN_140399630`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `cast_token` | `0` on direct send, or `cast_ctx+0x60` on cast-backed send (`+0x00`) |
| 1 | 32 | u32 | `station_unit_id` | active interaction unit ID from `FUN_1403a0d20` (`+0x04`) |
| 2 | 32 | u32 | `schematic_id` | `TradeskillSchematic2.tbl` row ID (`+0x08`) |
| 3 | 32 | u32 | `craft_count` | requested craft count (`+0x0c`, default `1`) |

## TradeskillRecordEntry

`read FUN_1400a3850`, fixed 480 bits (`0x1e0`), in-memory size 0x3c. Element of [0x0856 TradeskillState](0x0856-TradeskillState.md) and body of [0x0860 TradeskillRecord](0x0860-TradeskillRecord.md) (`FUN_1405e4cd0`, `FUN_1405e52f0`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `tradeskill_id` | `Tradeskill.tbl` row ID (`+0x00`) |
| 1 | 32 | u32 | `xp` | total profession XP (`+0x04` -> `prof+0x50`) |
| 2 | 32 | u32 | `flags` | profession flags; bit `0` is active (`+0x08` -> `prof+0x0c`) |
| 3 | 32 | u32 | `unknown_0c` | copied to `prof+0x10`, unread by client (`+0x0c`) |
| 4 | 32 | u32 | `talent_points` | available/earned talent points (`+0x10` -> `prof+0x14`) |
| 5 | 10 x 32 | u32[10] | `talent_ids` | raw 40 bytes (`FUN_140337160(..., 0x28)`) of ten selected `TradeskillBonus.tbl` row IDs (`TradeskillTalentTier.tradeSkillBonusId00..04`), `0` when unselected (`+0x14..+0x3b` -> `prof+0x18..+0x3f`) |

## TradeskillCoordinateEntry

`read FUN_140081df0`, fixed 96 bits (`0x60`), in-memory size 0x0c. Element of [0x0856 TradeskillState](0x0856-TradeskillState.md) (`FUN_1405e4cd0`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `schematic_id` | `TradeskillSchematic2.tbl` row ID (`+0x00`) |
| 1 | 32 | f32 | `x` | revealed coordinate centre `fVectorX` (`+0x04`, `FUN_14006c1c0`) |
| 2 | 32 | f32 | `y` | revealed coordinate centre `fVectorY` (`+0x08`, `FUN_14006c1c0`) |

## SettlerImprovementTierEntry

Inline loop in `read FUN_14007a8d0`, in-memory size 0x10. Element of [0x08B6 PathMessage08B6](0x08B6-PathMessage08B6.md) (`FUN_14047c4b0`, `Unit:GetSettlerImprovementInfo`). Added 2026-11-18.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `contributor_name` | contributor character name (`+0x00`, `FUN_140336a40`, Lua `strName`) |
| 1 | 32 | u32 | `tier_index` | zero-based improvement tier (`+0x08`, exposed to Lua as `nTier = tier_index + 1`) |

## LootRollEntry

`read FUN_140086e70`, fixed 110 bits (`0x6e`), in-memory size 0x18 (`FUN_140086e70` reads `14` bits at `+0x00`, `u64` at `+0x08`, and `u32` at `+0x10`). Carried as `winner` and as each element of `rolls` in [0x08A3 LootRollResult](0x08A3-LootRollResult.md) (`FUN_1400a4e50`, `FUN_1403db610`). Added 2026-11-19.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `character` | character `(realm_id, character_id)` (`+0x00..+0x0f`; all-zero on `winner` = nobody won -> `LootRollAllPassed`) `[code]` |
| 1 | 32 | u32 | `roll` | roll score (`+0x10`): `0xFFFFFFFF` (`-1`) on `winner` = master-loot assignment (`LootAssigned`); otherwise `> 100` = Need roll (`bNeed = true`, displayed roll `roll - 100`), `<= 100` = Greed roll (`bNeed = false`, displayed roll `roll`) `[code][lua]` |

## SplineNodeInfo

`read FUN_1400afa80 / write FUN_1400af9b0`, fixed 320 bits (`0x140` in `FUN_1400afb00`), in-memory size 0x28. Element of `nodes` in [0x081A SplineCreate](0x081A-SplineCreate.md) (`FUN_140633d80`). Unpacked into the `CSpline` node record (`FUN_1407a7140`) identically to static `Spline2Node.tbl` rows loaded in `FUN_140633380` (`delay` `+0x30` set to `0.0f`, ordered by array index) `[code][table]`. Added 2026-11-20.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | f32 | `frame_time` | node timestamp in seconds (`+0x00`, `FUN_14006c1c0` / `FUN_14006bd80`; matches `Spline2Node.frameTime` `+0x2c`) `[code][table]` |
| 1 | struct | Vector3 | `position` | node world coordinates (`+0x04..+0x0f`, `FUN_1400a8a30`; matches `Spline2Node.position0..2` `+0x0c..+0x17`) `[code][table]` |
| 2 | struct | Quaternion | `facing` | node orientation quaternion (`+0x10..+0x1f`, `FUN_14008f650`; matches `Spline2Node.facing0..3` `+0x18..+0x27`) `[code][table]` |
| 3 | 32 | f32 | `fovy` | node camera FOV / scalar (`+0x20`, `FUN_14006c1c0` / `FUN_14006bd80`; matches `Spline2Node.fovy` `+0x34`) `[code][table]` |
| 4 | 32 | u32 | `event_id` | spline node event ID (`+0x24`, `FUN_14006c090(..., 0x20)` / `FUN_1400a7110(..., 0x20)`; matches `Spline2Node.eventId` `+0x28`) `[code][table]` |

## VisualEffectInstance

`read FUN_1400959c0`, in-memory size 0x24. One visual effect the server starts, of [0x0261](0x0261-UnitVisualEffects.md) and [0x0263](0x0263-UnitVisualEffect.md). Added 2026-12-25.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `instance_id` | the effect's id, which ends it ([0x0784](0x0784-VisualEffectEnd.md)) (`+0x00`) `[code]` |
| 1 | 32 | u32 | `unit_id` | the unit it is on, 0 for one at `position` (`+0x04`) `[code]` |
| 2 | 17 | u32 | `visual_effect_id` | `VisualEffect.tbl` row (`+0x08`) `[code][table]` |
| 3 | 17 | u32 | `visual_effect_id_2` | a second `VisualEffect.tbl` row, as `Spell4Visual.visualEffectIdSound` gives a spell's: whose sounds play (`+0x0c`) `[code][table]` |
| 4 | 17 | u32 | `spell4_visual_id` | `Spell4Visual.tbl` row whose `modelOffsetX/Y/Z` place the model (`+0x10`) `[code][table]` |
| 5 | 32 | u32 | `unknown_14` | not read by anything traced (`+0x14`) `[unproven]` |
| 6 | struct | Vector3 | `position` | where, with `unit_id` 0 (`+0x18..+0x20`, `FUN_1400a8a30`) `[code]` |
