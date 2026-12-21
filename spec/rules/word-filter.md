---
title: Word Filter and the Chat Profanity Filter
status: derived
date: 2026-12-20
client_functions:
  - FUN_1403e0b60
  - FUN_1403e09d0
  - FUN_14079c5f0
  - FUN_14079c490
  - FUN_14079be70
  - FUN_140402f20
  - FUN_14093fcb0
  - FUN_140408850
  - FUN_1401ae310
  - FUN_1401ae280
tables:
  - WordFilter.tbl
---

# Word Filter and the Chat Profanity Filter (`WildStar64.exe` Build 16042)

The client masks profanity in chat lines itself; the server sends the text unchanged. Openstar: `openstar-lua`'s
`word_filter` (the filter) and `chat_inbound` (the chat pass).

## 1. Loading `[code][table]`

`FUN_1403e0b60(language)` fills the filter (`DAT_140c65890`) from `WordFilter.tbl`, one row at a time, keeping the rows
whose `languageId` (`+0x18`) is the client's language (`*(int*)(*DAT_140c7aac0 + 8)`: 1 English, 2 German, 3
French). Per row: `filter` (`+0x08`, the word), `userTextFilterClassEnum` (`+0x10`), `wordFilterTypeEnum` (`+0x1c`).

`FUN_14079c5f0` adds a row to three sets, one per class level:

| class | sets |
|------:|------|
| 0 | 0 |
| 1 | 0, 1 |
| 2 | 0, 1, 2 |
| other | none |

Chat searches set 2, so only class-2 rows mask chat.

| type | kept as |
|-----:|---------|
| 2 | pattern `^\Q word \E` (the word starts with it) |
| 3 | pattern `\Q word \E$` (`DAT_1409fa444` = `$`; ends with it) |
| 4 | pattern `\Q word \E` (contains it) |
| 1 | a regular expression (no shipped row has it) |
| other | a plain word, compared whole |

Patterns are compiled with options `0x201` (caseless, ungreedy); plain words are compared case-folded. Build 16042
ships 4165 rows; the special-type ones are `fuck`, `nigger`, `nigga` (type 4), `dotcom` (type 3) and `JewKiller`
(class 0, type 4).

## 2. Search `[code]`

`FUN_14079c490` → `FUN_14079be70` walks the text in UTF-16 units:

1. A word starts only at an ASCII letter or digit; any other unit moves on by one.
2. Its length runs over the following units that are letters (`FUN_1403e09d0`'s list, which includes the Latin-1
   and Latin Extended letters) or digits.
3. If the folded word is a plain word of the set, the hit `(start, length)` is kept and the walk moves on by **one**
   unit. The rest of the word is searched again, so `abc` with plain words `abc` and `bc` gives `(0,3)`, `(1,2)`.
4. Otherwise, if any pattern of the set matches the word, the hit covers the whole word. Either way the walk then
   moves past the word.

## 3. Chat `[code]`

`FUN_140402f20` (an incoming chat line) searches set 2 when the console variable `chat.filter`
(`FUN_14093fcb0`, `DAT_140c45f50`, default on) is on, or when the line's channel is one the chat manager has with
its own profanity flag (`+0x04` bit 0, `ChatChannel:SetProfanity`) set. The client also filters every line in the
Chinese game mode (`DAT_140c635f0 + 0x1708`). Each hit becomes a format range of type 7 (profanity), its value the
client clock (`DAT_140c636a8`). The text keeps its letters; the range is garbled only when the line's segments are
built (§4).

## 4. Garble `[code][lua]`

`FUN_140408850` (a line's `arMessageSegments`) garbles every alien (type 1) and profanity (type 7) range:

1. Each profanity range's characters become `#`. Every character inside an alien or profanity range is marked.
2. A random number generator (`FUN_1401ae310`, vtable `0x140b5ef60`) is seeded (`+0x10`) with the value (`+0x08`, 32
   bits) of the last alien or profanity range in the format list. For profanity that is the clock when the line
   came in, so a line garbles the same way each time it is read and differently from other lines.
   - The generator is `state = state * 0x19660d + 0x3c6ef35f`, returning the new state (`+0x18`).
   - `+0x40 range(lo, hi)` is `lo + (int)(state * 2^-32 * (hi - lo + 1))`.
3. Walking the text with a run count starting at 0:
   - A marked `#` adds one to the run. If `run < range(3, 12)` (drawn anew at each character) it becomes
     `'a' + range(0, 25)`; otherwise it becomes a space and the run restarts.
   - A space restarts the run.
   - Unmarked `#`s stay.

The result is random lower-case "words" of the masked length. The stock ChatLog then draws profanity segments
(`bProfanity`) in its alien font (`ChatLog.lua`: "Note only profanity is scrambled").

The stock ChatLog addon's profanity option sets `chat.filter` and calls `SetProfanity` on every channel.

## 5. Not known

- Case folding uses the client's table at `0x140a41a80` → `0x140a40af0`; Openstar folds with Unicode simple
  lowercase. **PROVISIONAL**.
