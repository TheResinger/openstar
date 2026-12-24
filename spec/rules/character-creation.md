---
title: The Character List: Creating, Deleting and Renaming
status: derived
date: 2026-12-24
client_functions:
  - FUN_140020ea0
  - FUN_140021540
  - FUN_140021bb0
  - FUN_140021d40
  - FUN_140021fb0
  - FUN_140022190
  - FUN_1400232f0
  - FUN_140023400
  - FUN_1400235d0
  - FUN_140023e90
  - FUN_140024c10
  - FUN_140024dd0
  - FUN_140024fc0
  - FUN_140025070
  - FUN_1400266f0
  - FUN_1400268c0
  - FUN_140028ec0
  - FUN_140029820
  - FUN_140041420
  - FUN_140041d40
  - FUN_140041dc0
  - FUN_1403e1170
tables:
  - CharacterCreation.tbl
  - XpPerLevel.tbl
  - GameFormula.tbl
  - Entitlement.tbl
  - RandomPlayerName.tbl
  - RewardPropertyPremiumModifier.tbl
---

# The Character List: Creating, Deleting and Renaming (`WildStar64.exe` Build 16042)

What the client decides on the character screen (`DAT_140c66da8`, below `screen`) and what it leaves to the server.
Openstar: `openstar-rules`' `character_creation` (sections 1 to 4, 7), `openstar-client`'s `charscreen` (the screen and
`CharacterScreenLib`) and `openstar-lua`'s `user_text` (section 5).

## 1. Requests `[code]`

`screen + 0x170` is the request under way. While it is not 0, or the subscription has expired (`screen + 0x21c`, 0x033D),
`CreateCharacter`, `DeleteCharacter`, `RenameCharacter` and `SelectCharacter` do nothing.

| state | request | sent | answer | event |
|------:|---------|------|--------|-------|
| 1 | `CreateCharacter(strName, nCharacterCreateId, actor, ePath)` | 0x025B | 0x00DC | `CharacterCreateFailed(eResult)` on failure |
| 2 | `DeleteCharacter(nIndex)` | 0x0352 | 0x00E6 | `CharacterDelete(eResult, nData)` |
| 3 | `RenameCharacter(nIndex, strName)` | 0x0786 | 0x014B | `CharacterRename(eResult, strName)` |
| 4 | `SelectCharacter(nIndex)` | 0x07DD | 0x00AD, or 0x0162 | `CharacterSelectFail(eResult)` on failure |
| 5, 6 | the screen is being left | | every message is ignored | |

- An answer whose request is not under way is ignored. Every answer sets the state back to 0.
- `nIndex` counts from 1 in the list as the client holds it now; an index outside it does nothing.
- The list (0x0117) is asked for once, when the screen is entered (0x07E0), and never after an action: the client edits
  its own copy. 0x00E6 with result 0 removes the entry asked for; 0x014B with result 18 replaces the name of the entry
  with the message's id and clears its `bRequiresRename`. A delete that empties the list also clears the faction
  restriction (`screen + 0x23c`).
- A character created (0x00DC, result 3) is entered with at once, after the opening cinematic for the starts that have
  one (spec 0x00DC). It never shows on the list first.
- A 0x0117 that does arrive replaces the list and fires `CharacterList(nMaxNumCharacters, arCharacters,
  tCharacterInWorld, eFactionRestriction)`; the third is always a table, empty unless 0x0117 names a listed character
  that is still in the world.
- `CharacterDisabled(nIndex, bDisabled)` (0x00E7) fires before the entry changes.

## 2. Which characters can be created `[code][table]`

A `CharacterCreation.tbl` row is a class, race, sex, faction and start. The client keeps two sets of rows, rebuilt with
every 0x0117 (and on the first call of a native that needs them):

1. **Offered** (`screen + 0x128`, `FUN_140021bb0`): not in 0x0117's second id list, and `enabled` in the table or in its
   first id list. `GetCharacterCreation(eStart)`, `GetCharacterCreationById` and `GetCharacterCreationIdsByValues` give
   only these, in table order.
2. **Allowed** (`screen + 0x148`, `FUN_140021d40`; also rebuilt by 0x0036 and by an account entitlement not held before),
   of the offered ones:
   - with an `entitlementIdRequired`: when the account holds that entitlement, whatever the level;
   - else with an `accountCurrencyAmountCost`: always (the price is checked on creation);
   - else when the row's start level is at most `max(1, highest level reached)` (0x0036; 0 until it arrives). The demo
     build (`client + 0x1648`) skips this.

   A row's `enabled` / `bEnabled`, `arEnabledIds` against `arDisabledIds`, and `IsCharacterCreationStartAllowed(eStart)`
   (some row of that start) read this set.

The start level (`FUN_140029820`) is the `XpPerLevel.tbl` level of the row's `xp`, found by bisection between the first
row and the row at index `GameFormula` 145 `dataint0` (50). It is negative, and so stops nothing, when `xp` is outside
them.

| `characterCreationStartEnum` | rows | `xp` | needs |
|-----------------------------:|-----:|-----:|-------|
| 0 Arkship | 64 | 0 | not `enabled` |
| 1 Demo01 | 14 | 1710, 936310 | level 3 or 25 |
| 2 Demo02 | 5 | 340950 | level 20 |
| 3 Nexus | 131 | 1710 | a character of level 3 |
| 4 PreTutorial | 67 | 0 | nothing |
| 5 Level50 | 67 | 26360090 | one promotion token (account currency 13), or a free one (section 4) |
| 99 CostumeOnly | 2 | 0 | |

Entitlement 61 is needed for the Chua Warrior and 62 for the Aurin Engineer. The stock scripts build the create screen from
`GetCharacterCreation(PreTutorial)` and look the row to send up with the chosen start `[lua]`. The path is free: no table
or check ties it to a race or class.

## 3. What stops a create before it is sent (`FUN_140023e90`) `[code]`

In this order; each fires `CharacterCreateFailed` with the code instead of sending:

| check | code | `LocalizedText` |
|-------|-----:|-----------------|
| no name | 10 `CreateFailed_InvalidName` | `0x230AE` |
| the name is not valid (section 5) | 10 | `0x230B2` |
| no such `CharacterCreation.tbl` row | 4 `CreateFailed` | `0x230A5` |
| the row needs an entitlement the account does not hold | 58 `CreateFailed_MissingEntitlement` | `0xB8E6B` |
| the path is above 3 | 4 | `0x230A5` |
| the row has a price, no free level 50 pays it, and the account has less of the currency | 57 `CreateFailed_InsufficientFunds` | `0xB8E59` |

That the row is offered or allowed is not checked here, nor whether the account has a slot left: those are the server's
(9 `CreateFailed_AccountFull`, 56 `CreateFailed_MaxLevel`). The event returns whether an addon showed the failure
(`"i>b"`); the stock `Character` addon does. When none did, `FUN_1400232f0` leaves the screen for the error screen with
the text above.

With an actor the client also writes `<user folder>\CreationCodes\<name> <date>.txt` with the character's slider code
before sending; Openstar does not.

## 4. Slots and free level 50 characters `[code][table]`

- `GetBaseCharacterSlots()` (`FUN_140024fc0`) is the static `CharacterSlots` reward property (29) of tier 0, without the
  entitlement modifiers: 2 in the Western client (`RewardPropertyPremiumModifier.tbl` 117).
- The screen counts slots itself `[lua]`: that property for the account's tier, plus its `BaseCharacterSlots` entitlement
  (12, at most 12); without the entitlement, at least as many as it has characters. The highest number is the property
  with entitlement modifiers: 14.
- `GetNumCharacterReservations()` and the event's `nMaxNumCharacters` are 0x0117's; no stock script uses either beyond
  keeping the latter.
- `GetFreeLevel50sRemaining()` (`FUN_140028ec0`): 0 unless 0x0117's last bit is set, else `Entitlement` 73's `maxCount` (1)
  less the account's count of it, at least 0. While it is above 0 a level 50 row costs nothing, and its Lua table has
  `nFreeCreationsRemaining`.

## 5. Names (`FUN_1403e1170`) `[code]`

The validator takes a text type (`CodeEnumUserText`) whose flags, minimum length and length bound startup sets
(`FUN_1403e0b60`).

| | type 0, a whole name | type 25, a first or last name |
|---|---|---|
| used by | `CreateCharacter`, `RenameCharacter`, `IsCharacterNameValid` | `IsCharacterNamePartValid` |
| length | 5 to 30 | 1 to 28 |
| spaces | exactly one, not at either end | none |
| characters | letters only | letters only |

A letter is `A-Z`, `a-z`, one of the accented Latin-1 letters the client lists (`FUN_1403e09d0`), `Œ`, `œ` or `Ÿ`.
Capitals are not required. `PreGameLib.GetTextTypeMaxLength` (`FUN_140041d40`) gives the bound less one, less two for type
0 (29, the letters without the space), and `GetTextTypeMinLength` (`FUN_140041dc0`) the minimum less one (4). Words the
name may not contain, and names taken, are the server's to refuse.

## 6. Values shown `[code]`

`GetRaceName(eRace, eGender)` and `GetClassName(eClass, eGender)`: the `Race.tbl` / `Class.tbl` row's
`localizedTextIdNameFemale` for gender 1, else its `localizedTextId`, unparsed (`Granok{p:Granok}`); texts `0x3CD02` and
`0x3CD01` without a row. `GetPlayerPaths()`: `{ path, name }` for 0 to 3, texts `0x1B150` to `0x1B153`. A character's
`strZone` is the name of the map zone found at its position ([map-zones.md](map-zones.md) §3), left out when none is;
`fLastLoggedOutDays` is left out when 0.

## 7. Random names (`PreGameLib.GetRandomName(eRace, eGender, eFaction)`, `FUN_140041420`) `[code][table]`

`RandomPlayerName.tbl` holds name halves: `nameFragmentTypeEnum` 0 and 1 make the first name, 2 and 3 the last. One row
of each kind is drawn, evenly, among those of the race, the faction and the client's language (`languageFlags` bit
`1 << language`; English is 1), the first name's also of the gender. The result is `{ strFirstName, strLastName }`, or an
empty table when a kind has no row. The halves are joined as they are, so a name can break the rules of section 5 only by
its length.

## Open

- The opening cinematic is not built in Openstar: the world follows the create directly.
- `tLinkInfo` (`{ nOfferGroupId, nVariantIndex }`, `FUN_14044fe00`), the store offer for a row's missing entitlement, is
  left out of the row's table in Openstar: it needs the store's catalogue.
- What the server checks of the looks a create carries is not known.
