---
title: Tutorials: Popups, Callouts, What Raises Them and What Is Remembered
status: derived
date: 2026-12-25
client_functions:
  - FUN_140436fb0
  - FUN_140437990
  - FUN_140437a10
  - FUN_140437dd0
  - FUN_140437f00
  - FUN_140438080
  - FUN_140438480
  - FUN_140438f60
  - FUN_140439fc0
  - FUN_140430d20
  - FUN_14042e610
  - FUN_1406fbfe0
tables:
  - Tutorial.tbl
  - TutorialPage.tbl
  - TutorialLayout.tbl
  - TutorialAnchor.tbl
---

# Tutorials

The tutorial manager (`DAT_140c658d8`) shows the popups and callouts that explain the game. The server starts some
([0x0179](../protocol/0x0179-TutorialPopup.md)), the client others by itself (§3), the addons the rest
(`Event_ShowTutorial`). What was seen is kept on the player's computer; the server is told nothing.

## 1. Raising one: `FUN_140437a10(mgr, id, bInstant, context, a, b, c)` `[code]`

In this order, and nothing happens when one fails:

1. There is a world and a local player.
2. The ID is not in the viewed set (`mgr + 0x20`).
3. It is not in the pending set of the player's character (`mgr + 0x40`, by the unit's `+0x1a8`).
4. The manager holds the tutorial (`mgr + 0x00`, `Tutorial.tbl` with its pages).
5. `flags & 2`, or the bit `tutorialCategoryEnum` of the console variable `tutorial.visibilityFlags` (all on by default).
6. The player's level is at least `requiredLevel`.
7. `prerequisiteId` is 0 or passes for the player. The server sends the six class tutorials to everybody and leaves the
   choice to this.

Then the Apollo event `ShowTutorial(id, bInstant, strPopup, eAnchor, bForce)` fires (`FUN_140430d20`, `"ibSib"`): the text of
`localizedTextIdContextualPopup`, formatted, `tutorialAnchorId` and `flags & 2`. With a context (a window and three
numbers, only from `Event_ShowTutorial`) these follow (`"ibSibWiii"`).

A tutorial that is neither asked for as instant nor has `flags & 1` first goes into the character's pending set, and the
manager saves (§4); any other fires with `bInstant` 1 and is not pending. `MarkTutorialViewed` (`FUN_140437dd0`) moves one from
pending to viewed.

`Tutorial.flags`: 1 shown at once, 2 shown whatever is hidden, 4 no page alert (`IsTutorialNoPageAlert`), 8 not in the lists.

## 2. What the stock addon makes of it (`TutorialPrompts.lua`) `[lua]`

- With an anchor and a popup text it asks the other addons for the anchor's window (`Tutorial_RequestUIAnchor`); the one that
  has it answers with `Tutorial_ShowCallout`, and the text shows beside that window with an arrow
  (`TutorialAnchor.tbl`: the side and the offset). It closes itself after 30 s. That is all for `flags & 4`.
- An instant one is marked viewed and its first page drawn, in the form of the page's `TutorialLayout.tbl` row; a new one
  replaces the last. Of two that come at once only the second is seen.
- The others wait as icons beside the minimap (`UpdateAlerts`), to be clicked.
- `GetTutorial` gives each page three sprites and three texts by position, empty ones as "" (`FUN_1406fbfe0`): the large
  layout has its pictures left and right and no first one, and the addon tells them apart by their index.
- `TutorialLayout` 8 names `TutorialForm_Transparent`. The shipped `TutorialPrompts.xml` has no such form, so loading it fails
  in the unmodified client too; no page uses the layout, and the addon skips a form that does not load.

## 3. The client's own tutorials `[code]`

By the function that raises them: `FUN_140005730` 395, `FUN_14039d4a0` 351, `FUN_1403a71f0` 338, `FUN_1403b77d0` 56, 343, 352, 116 and 335,
`FUN_1403b9fb0` 126, `FUN_1403c74d0` 395, `FUN_1403c7ac0` 132, `FUN_1403cae70` 196 (a reputation), `FUN_1403cbb10` 74, `FUN_1403ddc60` 398,
`FUN_140459330` 144, `FUN_14045d440` 387, `FUN_14045e740` 289 (a death), `FUN_14048e2b0` 68 and 70 (challenges), `FUN_140499a20` 111,
`FUN_1404a6560` 106, `FUN_14056d690` 75, `FUN_14056d740` 82, `FUN_14056d920` 93 and 83, `FUN_14056ded0` 76, `FUN_14056e610` 385,
`FUN_14056ed20` 78 (paths), `FUN_1405e52f0` and `FUN_1405e69e0` a tradeskill's `tutorialId`, `FUN_1405e6690` 28, `FUN_1405f2ae0` 108,
`FUN_140602320` 194, `FUN_140643f00` 72 (an achievement), `FUN_14077bd10` 164 to 169 (client-side interactions).

The quests, the communicator and the dialog:

| ID | When | Raised in |
|---:|---|---|
| 63 | a quest becomes Accepted | `FUN_1405fbdc0` |
| 374 | the same with another quest active | `FUN_1405fbdc0` |
| 64 | a quest becomes Achieved, by its state or by an objective | `FUN_1405fbdc0`, `FUN_1405fb830` |
| 66 | the same of one turned in by communicator (`Quest2.flags` 0x8) | `FUN_1405fbdc0`, `FUN_1405fb830` |
| 65 | a quest becomes Botched | `FUN_1405fbdc0` |
| 62 | a call comes in | `FUN_14043bf30` |
| 146 | its ringing ends | `FUN_14043b1b0` |
| 177 | it is ignored, or its quest declined | `FUN_1407579d0`, `FUN_140556de0` |
| 353 | an NPC has a quest to offer | `FUN_140555350` |
| 354 | the dialog shows a quest that is offered | `FUN_140558930` |

Openstar raises those of this table. **PROVISIONAL**: the ones above it are not raised.

## 4. What is remembered `[code]` `[data]`

`Tutorials.xml` in the user folder (`%APPDATA%\\NCSOFT\\WildStar`), read as the manager is made (`FUN_140438480`) and written with every
change (`FUN_140438f60`). It has two root elements, the viewed ones for every account together and the pending ones by
character ID (`"%I64d"`):

```xml
<?xml version="1.0" encoding="UTF-8"?>
<ViewedTutorials>
    <Tutorial ID="122"/>
</ViewedTutorials>

<PendingTutorials>
    <Character ID="77">
        <Tutorial ID="63"/>
    </Character>
</PendingTutorials>
```

So a player who has seen a tutorial does not see it again with a new character.
