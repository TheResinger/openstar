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
| 0 | 32 | u32 | `tutorial_page_id` | `TutorialPage.tbl` row ID passed to `FUN_140437a10` (`ShowTutorial`) |

There are no optional wire fields. At `0x1403ef28c–0x1403ef2ad`
the dispatcher calls the tutorial manager with the decoded ID,
four zero arguments and a final argument of 1.

The manager indexes client `TutorialPage` rows by ID. Its
constructor at `0x140436fb0` walks the table, whose loader
`FUN_140247320` references the table-name string at
`0x140aadb00`. `FUN_140437a10` requires a world and local
player, and returns without opening a popup for an unknown
ID (`0x140437a2e–0x140437ab2`, `0x140437b64–0x140437bb5`).
It also checks whether the entry is already in the manager's
suppression collection, checks row flags/category and the
minimum level, and evaluates the row's nonzero prerequisite
against the local player (`0x140437bbc–0x140437c2f`).
The server send does not bypass those checks.

On the display path, `FUN_140439fc0` resolves localized
content from the row, and `FUN_140430d20` invokes the
Apollo event `ShowTutorial` (string at `0x140afa988`).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079352`, `FUN_14007ab50`, `0x1403ef28c`, `FUN_140437a10`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `partial` to `verified`.
