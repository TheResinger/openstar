---
title: Client-side interactions (CSI): confirmations, key presses, taps, memory games and keypads
status: derived
date: 2026-12-24
client_functions:
  - FUN_14053dd00
  - FUN_14077bd10
  - FUN_14039ce20
  - FUN_1407798c0
  - FUN_1407799e0
  - FUN_140779a70
  - FUN_140779660
  - FUN_140779bc0
  - FUN_140779be0
  - FUN_140779980
  - FUN_1407797a0
  - FUN_140779d40
  - FUN_140779e40
  - FUN_14077a000
  - FUN_14077a120
  - FUN_14077a3a0
  - FUN_14077a5c0
  - FUN_14077ab20
  - FUN_14077adb0
  - FUN_14077b650
  - FUN_14077b6f0
  - FUN_14077b7c0
  - FUN_14077b860
  - FUN_14077ba30
  - FUN_14077bb50
  - FUN_14077bbe0
  - FUN_14077bc40
  - FUN_1405465a0
  - FUN_1404d9450
---

# Client-side interactions

A spell whose `Spell4Base.castMethod` is 5 does not run on the server alone: the client runs a small game for it (the
"are you sure" of a terminal, a bar to fill by holding a key, a keypad) and tells the server how it went with
[0x0805 SpellInteractionResult](../protocol/0x0805-SpellInteractionResult.md). That spec has the message, the casts that
qualify and the ways to each result; this one has what the games do. The stock addon `CSI` draws them.

## 1. The row (`ClientSideInteraction.tbl`)

`Spell4Base.clientSideInteractionId` names it; 1,057 rows in build 16042.

| offset | column | read as |
|---|---|---|
| `+0x04` | `interactionType` | the kind, 0..7 (§3) |
| `+0x08` | `threshold` | what it takes, by kind |
| `+0x0c` | `duration` | the time to do it in, ms; 0 for no limit |
| `+0x10` | `incrementValue` | a tap's worth; a memory round's new steps |
| `+0x14` | `windowSize` | how long a tap is in time, ms |
| `+0x18` | `decay` | what the bar loses a second; a metronome's swing, ms |
| `+0x1c` | `flags` | 1: the player may walk away |
| `+0x20`, `+0x24` | `tapTime0`, `tapTime1` | when to tap, ms |
| `+0x28..0x34` | `visualEffectId0..3` | on the player from the start to the end |
| `+0x38..0x48` | `visualEffectIdTarget00..04` | on the target, by moment (§4) |
| `+0x4c..0x5c` | `visualEffectIdCaster00..04` | on the caster, by moment |
| `+0x60` | `localizedTextIdContext` | `strContext` |

## 2. Its life

The object (base vtable `0x140b769c0`) keeps the row at `+0x90`, the caster and the target at `+0x6c` and `+0x70`, the callback
and the cast at `+0x80` and `+0x88`, whether it is over at `+0x08`, whether it runs at `+0xa8`, when it started and last ticked
at `+0x9c` and `+0xa0`, and the ms since at `+0xa4`. `[code]`

1. **Opening** (`FUN_1407798c0`): it becomes the world's one interaction (`world + 0x7188`, `FUN_14039ce20`). One that is
   there is cancelled first. With none there, a kind 1, 2, 3 or 7 is refused within 1000 ms of the last change
   (`world + 0x7190`): it is cancelled at once, unstarted. Then `ProgressClickWindowCompletionLevel(0, false)` (`ib`) and the
   kind's own events. A memory game with a `threshold` or `incrementValue` of 0 is not opened (`FUN_14077b7c0`).
2. **Starting** (vtable `+0x50`, `FUN_140779a70`): result 3, the row's four own effects on the player, the clock. The kinds 4
   and 7 start as they open; the others when the addon calls `StartActiveCSI`, or on the first `CSIProcessInteraction(true)` of kinds
   0 and 1.
3. **Each frame** (vtable `+0x10`, `FUN_1407799e0`, from the world's tick `0x1403e917c`): out of the spell's range it is
   cancelled (`FUN_140779be0`: the caster and the target measured by `FUN_1403ad690` against the spell's least and most distance,
   or the target creature's `activateSpellMinRange` / `activateSpellMaxRange` for a cast with `use_target_cast_info`; always in range
   for a spell without a reach or a unit not known). Running, the kind's own step (vtable `+0x88`), then failure when more than
   `duration` has passed (all kinds but 5). Later in the frame (`0x1403ea092`, vtable `+0x18`) kinds 0, 1, 2, 3 and 7 fire
   `ProgressClickWindowCompletionLevel(percent, reversed)`, started or not, after `ProgressClickHighlightTime(0 or 1, n)` (`ii`) for
   kinds 2 and 3.
4. **Ending** (`FUN_140779660`, once): the result, all effects end, `ProgressClickWindowDisplay(false)` (`b`), and only then is
   `world + 0x7188` cleared, so the addon can still ask what closes; `IsCSIRunning` is false by then.

Cancelling (vtable `+0x58`) gives 0 once it runs and 2 before (`FUN_140779bc0`), and always 0 for kind 4 (`FUN_14077b7b0`).

## 3. The kinds

`t` is the ms since the last frame; bars go from 0 to 1.

| kind | opens with | won when |
|---|---|---|
| 0 `PressAndHold` (`FUN_140779d40`, `FUN_140779e40`) | `SetProgressClickTimes(0, 0, 0, 0)` (`iiii`), `Display(true)` | the bar is full. Held it gains `t / threshold`, let go it loses `t * decay / threshold / 1000`, not below 0. Without a threshold both are `t / 1000` |
| 1 `RapidTapping` (`FUN_14077a000`, `FUN_14077a120`) | `Display(true)`, `SetProgressClickTimes(0, 0, 0, 0)` | the bar is full. It loses `t * decay / threshold / 1000`, then gains `incrementValue / threshold` when a tap came since the last frame (one, however many). Without a threshold a tap is all of it |
| 7 `RapidTappingInverse` (the same) | started, then as 1 | the bar, full at first, is empty: decay and taps both lower it |
| 2 `PrecisionTapping` (`FUN_14077a3a0`, `FUN_14077a5c0`) | `Display(true)`, `SetProgressClickTimes(width, at0, at1, 1)` in percent | the bar, which fills by itself in `duration`, is full and each window had its tap |
| 3 `Metronome` (`FUN_14077ab20`, `FUN_14077adb0`) | the same, with the number of swings | all swings are done: `duration / decay` of them, at most 50, each `decay` ms, up and down in turn |
| 4 `YesNo` (`FUN_14077b650`) | `Display(true)`, then started | the answer is yes; no is result 0 |
| 5 `Memory` (`FUN_14077b7c0`, `FUN_14077b860`) | `Display(true)` | `threshold` rounds are repeated |
| 6 `Keypad` (`FUN_14077bbe0`, `FUN_14077bc40`) | `Display(true)` | the number entered is `threshold`; any other is result 0 |

**Tap windows.** `tapTime` and `windowSize` as parts of the bar's time give a centre and a width in percent; the window is the centre
less and plus half the width. One whose centre is not between 0 and 100 is not there and is passed as 0. A frame's stretch of the
bar that touches the window counts as in it.

**Precision.** A tap in no open window fails it, and so does a window whose end the bar passes untapped.

**Metronome.** A tap in a window is that window's for this swing. A window passed untapped is a miss. A tap in no window is a
miss too and spends the next window ahead. More than `threshold` misses fail it. `reversed` is true on the way down.

**Highlight.** `ProgressClickHighlightTime` counts the ms since the window's tap, 0 before (to 100 or a little over for kind 2; from 1
and reset with each swing for kind 3).

**Memory.** Each round adds `incrementValue` random steps of 1..4 to the ones before. `AcceptProgressInput(false)` (`b`) opens
it, after 500 ms the steps come 750 ms apart as `HighlightProgressOption(step)` (`i`), and 750 ms after the last
`AcceptProgressInput(true)` lets the player in, for `duration` times the round's number (`FUN_14077ba30`, `FUN_14077bb20`). A wrong step or
no answer in time fails it. After the last round comes one more `AcceptProgressInput(false)`.

**Walking away.** Kinds 4, 5 and 6 fail once they run and the player is more than 5 m from where they opened (25 m² at `0x140b7a06c`),
unless `flags` has 1 (`FUN_14077b6f0`, `FUN_14077bc90`).

## 4. Effects

Each moment `n` has a caster and a target effect (`FUN_1407797a0(csi, start, n)`), one of each held at a time; starting one that
still plays does nothing.

| `n` | started | ended |
|---|---|---|
| 0 | held down (0), a tap (1, 7), the first window's tap (2, 3), yes, the last round, the right code | let go (0); with 1 at a mistimed tap (2) |
| 1 | the second window's tap (2, 3), no | |
| 2 | let go (0), a mistimed tap (2, 3), a wrong step or no answer (5), a wrong code or walking away (6) | held down (0) |
| 3 | the start (3, 4), a round done (5), the metronome's turn at the bottom | at the top |
| 4 | the metronome's turn at the top | at the bottom |

On a metronome a window's tap first ends moment 0 on the way up and 1 on the way down.

## 5. The key and the addon

- The Interact key (`FUN_1404d9450`) fires `CSIKeyPressed(down)` (`b`) in place of acting on a unit while there is an interaction whose
  vtable `+0x60` says so: all kinds but 4 and 5 `[code]`. The unit the interaction is with cannot be acted on again meanwhile
  (`FUN_14039d2c0`, vtable `+0x70`).
- `CSIsLib` (`FUN_140755330`): `GetActiveCSI` gives nil or `{eType, strContext, nThreshold}`, the last for kind 3 alone;
  `StartActiveCSI` and `CancelActiveCSI` are vtable `+0x50` and `+0x58`; `CSIProcessInteraction(b)` is `+0x28` for true and `+0x20` for false or
  nothing; `SelectCSIOption(n)` is `+0x30` with `n` cut to an integer, 0 for no number; `GetTimeRemainingForActiveCSI` gives seconds
  (`FUN_140779980`: all of `duration` before the start, 0 for kind 5) and nothing without an interaction.
- A dying unit's casts stop, and their interaction with them (`FUN_14045ec90` -> `FUN_140540070`).
- Each kind but 4 asks for a tutorial popup when it opens (`FUN_140437a10`, 0xa4 for 0, 0xa5 for 1 and 7, 0xa6, 0xa9, 0xa7 and 0xa8 for 2, 3, 5 and 6).
- A second cast with method 5 within 1000 ms of a change to an open kind 1, 2, 3 or 7 is refused by the client itself with
  `Spell4CastResult` 0x106 (`0x14039c515`).
- The action bar key of the interaction's own spell works as `CSIProcessInteraction` (`0x1405c9636`).

## Open questions

- Whether an effect handle's `+0x20`, which ends them all with the interaction, lets a running sequence play out. The moments 0 and 2
  of a result start just before it.
- Whether the client's cast destructor (`0x14053c9a5`), which drops a running interaction and so reports 0, does so before a world
  change has moved the connection on.

## Evidence

- Disassembly of `0x140779580..0x14077c1a0`, `0x140755000..0x140755330` and `0x14039ce20`, build 16042; `ClientSideInteraction.tbl` (1,057 rows).
- Real client, the exit of the Novice tutorial (2026-12-24 20:51:47): row 357, kind 4, results 3 and 1.
