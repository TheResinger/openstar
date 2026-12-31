---
title: Text Layout (glyph advances, line breaks and placement)
status: derived
date: 2026-12-22
client_functions:
  - FUN_140283d30
  - FUN_1402bb1f0
  - FUN_1402b98b0
  - FUN_1402ba4f0
  - FUN_1402ba770
  - FUN_1402bba10
  - FUN_140286b90
  - FUN_140286c80
  - FUN_140286aa0
  - FUN_140116a00
  - FUN_14011fc40
  - FUN_1402bc620
---

# Text Layout (`WildStar64.exe` Build 16042)

Openstar: `openstar-ui`'s `font` (measuring and breaking), `glyph` (the glyphs) and `render` (`draw_text`).

`[measured]` marks what was read off screenshots of the unmodified client (1758x971): GDI drew the same text with the
same font and the place where it matches best was compared with the window's rect. 172 single-line texts found in both
the client's screenshot and Openstar's sit on the same pixel in both, over thirteen windows (Character, Collectibles,
Holo-Wardrobe, Keybindings, Who, Support Ticket, Primal Matrix, Quest Log, Inventory, Group Finder, Tradeskills,
Achievements, Social) and the HUD around them. None sits elsewhere.

## 1. The text object

`FUN_1402bb1f0` builds it, and `FUN_140283d30` keeps it by font, text and flags. It runs the text through Uniscribe:
`ScriptItemize` with no control or state, then `ScriptShape`, `ScriptPlace` and `ScriptBreak` for each item, with the
font's device context (font `+0x68`) and script cache (`+0xf0`) `[code]`.

- Characters from 0x1c up to and including the next `;` are left out `[code]`.
- With flag 1 (a password box) every character becomes U+2022 `[code]`.
- An advance is `ScriptPlace`'s whole number times the font's scale (`+0x24`) `[code]`. There is no kerning and no
  ligature in the game's fonts `[measured]`.
- A single character 9, 10 or 13, or one Uniscribe calls invalid, gets no advance, the space's glyph (`+0xfc`) and the
  blank flag. **A tab has no width and draws nothing** without `DT_EXPANDTABS` `[code]`. No stock form sets that flag.

A line may break before a character `[code]`:

- where `ScriptBreak` sets `fSoftBreak`: before a word that follows blanks. It also does so between some pairs of
  punctuation marks (`?` and `#`, `)` and `(`), not after a slash, a backslash or a dash;
- before the first character that is not blank after blanks;
- after a single `-`, from the third character of the text on: the character before it is `-` and the character itself
  is neither blank nor `-`.

## 2. The font

A GDI font of `CLEARTYPE_QUALITY` made from the game's own files (`UI/Fonts`), not from the system's font of the same
name `[measured]` (a match of 0.985 against 0.939).

- Its height is `-round(Size * 96 / 72)` pixels: 9 points are 12 pixels, 10 are 13, 11 are 15, 12 are 16 `[measured]`.
- An advance is the width the glyph's own instructions give it at that size as for a black and white glyph, a whole
  number of pixels `[measured]`: no difference over the printable characters in the four Segoe UI cuts and Eras.
- Ascent and descent are the `VDMX` table's for the size, else `usWinAscent` and `usWinDescent` scaled and rounded
  `[measured]` (161 of 161 faces and sizes against `GetTextMetrics`).
- The face `Courier` (12 points, the Addon Error dialog's text) is not among the game's files. GDI takes Windows'
  bitmap font `coure.fon`, whose 9x16 cells are in the screenshot `[measured]`.

## 3. A glyph's pixels `[measured]`

The client keeps one coverage value per pixel: the green channel of the `ClearType` glyph, used as alpha. It is
`(n / 6) ^ (1 / 1.2)` with n of six samples across the pixel inside the outline, and one sample down, at its middle.
The outline is hinted.

A font with `GfxFont_Italic="1"` whose face ships no italic cut (the `CRB_Floater*` fonts of `ApolloFonts.xml`, all
`Eras Medium`) is slanted by GDI: the upright glyph sheared about the baseline by sin 20 degrees (0.342), its advance
unchanged. Measured on GDI's glyphs of `ErasMediumBold.ttf` at 21, 27, 37 and 45 pixels (0.338 to 0.344); the
real-client capture of 2026-12-25 shows the damage and XP numbers so.

**PROVISIONAL**: Openstar stretches a glyph with horizontal instructions to its hinted advance. That leaves stems of
upright Segoe UI at 12 and 13 pixels up to a third of a pixel wider or narrower than GDI's. The function that reads the
glyphs is `FUN_1402b8f30`, not read yet.

## 4. Lines

`FUN_1402b98b0` takes a rect and the `DT_*` flags (1 centre, 2 right, 4 vertical centre, 8 bottom, 0x10 word break,
0x20 single line, 0x40 expand tabs, 0x100 no clip, 0x400 measure only) `[code]`.

Lines break by width only with `DT_WORDBREAK`, without `DT_SINGLELINE`, in a rect that has a width. The limit is the
width rounded up. For each character, with `pen` the line's width so far:

- `\n` ends the line, unless `DT_SINGLELINE` is set. No line follows a `\n` at the text's end;
- a character that is not blank and takes `pen` beyond the limit ends the line before the last break. The word goes
  to the next line. If the word alone is too wide, the line ends before the character instead;
- a blank starts a new line if `pen` has reached the limit. Otherwise it stays, its advance cut to what is left. So a
  space at the end of a line never moves a word.

`FUN_1402ba4f0` ends a line: the blanks at its end lose their advance, the line's width is the sum of the others, and
the text's height grows by the line height (`+0x34`). That height is `tmHeight`, without the external leading
`[measured]`: one line of Cube 13 (15 high, 1 leading) is centred as 15 pixels.

`Apollo.GetTextWidth(strFont or wnd, strText)` (`FUN_14011fc40`) does not go by lines `[code]`: it asks the text object where the
pen is behind the last character (`FUN_1402bc620`). So **blanks at the end count**, a `\n` begins no line, and the text drawn is
narrower than the width it gives. TwinkiePlates spaces its level from the name so: "50" and three blanks, centred in a window of
that width. Without a font or a text the width is 0.

## 5. Placement

- The rect is in whole pixels: window and client rects are integers (`FUN_140116a00` reads `+0x2cc`, `+0x2d0`)
  `[code]`. Where anchors give a fraction it is cut off `[measured]`: a client rect from 199.5 to 219.5 places its text
  as 199 to 219 does.
- `WindowTextXMargin` and `WindowTextYMargin` inset a plain window's text on each side `[measured]`. The Collectibles
  hint is 318 wide with a margin of 10: "bottom" would end at 316 and wraps. The Primal Matrix dialog is 358 wide with
  a margin of 20: a line of 317 fits and one of 333 does not.
- Across, the text as wide as its widest line starts at the left, at `(left + right - width) / 2` or at
  `right - width`. Down, at the top, at `(top + bottom - height) / 2` or at `bottom - height`. A text taller than its
  rect is still centred `[code]`.
- Within that, `FUN_1402ba770` moves a shorter line right by `floor((width - line) / 2 + 0.5)` or `width - line`
  `[code]`.
- Glyphs land on whole pixels, halves going up `[measured]` (37 texts with a half across, 75 with one down).
- With a shadow or outline (`+0x28 & 0x18`) and a shadow colour that is not transparent, the lines are drawn twice, the
  shadow first with a clip rect 3 pixels wider and 2 higher `[code]`.

## 6. MLWindow

An `MLWindow`'s document starts at its client rect's top left, less the scroll positions (`FUN_140116a00`) `[code]`.
**`DT_VCENTER` and `DT_BOTTOM` do nothing there**: the Character window's stat names have the flag and their values do
not, and both are at the same height `[measured]`.

**PROVISIONAL**: a document line takes one pixel more than the same text in another window, both ways.

- A line of 13 pixel Segoe UI is 18 pixels high, not 17 `[measured]` (chat, the Holo-Wardrobe's help, the quest log).
- A line exactly as wide as the window wraps `[measured]`, once: "You haven't unlocked any items!" is 186 wide in the
  Holo-Wardrobe's 186 pixel help text, and "items!" is on the next line.

Openstar does so for every font. Where a line ends and how far that moves down is in [text-formatter.md](text-formatter.md) §6
(`FUN_140140390`); the rest of the document's layout is not read. The window text margins (§5)
are not applied to a document: `FUN_140116a00` adds only global constants to the client rect `[code]`.

## 7. Open

- The value of the font's `+0x50`, which `FUN_1402b98b0` starts every line with. The measured places leave it at most
  half a pixel, and Openstar takes 0.
- The document's own line layout (§6).
- Whether the line height the UI code reads (`+0x5c`) is `+0x34`.
