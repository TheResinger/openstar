---
opcode: 0x0179
name: TutorialPopup
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403ef28c
  handler: FUN_140437a10
  uses: FUN_140247320, FUN_140436fb0, FUN_140439fc0, FUN_140430d20
status: verified
date: 2026-11-18
---

# 0x0179 TutorialPopup (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `tutorial_page_id` | `Tutorial.tbl` row ID (not a page's, as the name has it) passed to `FUN_140437a10` (`ShowTutorial`) |

There are no optional wire fields. At `0x1403ef28c–0x1403ef2ad`
the dispatcher calls the tutorial manager with the decoded ID,
four zero arguments and a final argument of 1.

The manager keeps the `Tutorial.tbl` rows by ID, each with its `TutorialPage.tbl` rows (its constructor `FUN_140436fb0` walks
both tables), and `FUN_140437a10` looks the ID up among them. The row's columns are what it checks: `flags` (`+0x04`),
`tutorialCategoryEnum` (`+0x08`), `tutorialAnchorId` (`+0x10`), `requiredLevel` (`+0x14`) and `prerequisiteId` (`+0x18`). In a
recorded session of a new Novice the IDs are those rows' too: 400, whose popup text is "Remember, you can double jump",
showed it when the quest's double jump was done.

What the client does with one, and that it reports nothing back, is in
[rules/tutorials.md](../rules/tutorials.md). The server's send does not bypass the checks.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079352`, `FUN_14007ab50`, `0x1403ef28c`, `FUN_140437a10`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `partial` to `verified`.
