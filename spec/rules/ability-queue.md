---
title: The Ability Queue (casting before a cast or a cooldown has ended)
status: partial
date: 2026-12-23
client_functions:
  - FUN_14039a040
  - FUN_1403afb10
  - FUN_1403b14c0
  - FUN_1403b3320
  - FUN_1403a12a0
  - FUN_1405c8130
  - FUN_1405c8ec0
  - FUN_1405c9900
tables:
  - Spell4.tbl
  - Spell4CastResult.tbl
---

# The Ability Queue (`WildStar64.exe` Build 16042)

Openstar: `openstar-rules`' `ability_queue.rs` (the timers), `openstar-lua`'s `action_bar.rs` (`cast_check`, `may_cast`).

**The client keeps no queue.** `player.abilityQueueMax` only widens its cast check: a press that comes no more than that
long before the last timer ends is sent to the server at once, with the same message as any other press, and the server
holds the cast. A press that comes earlier is refused in the client and nothing is sent.

## 1. The length `[code]`

`player.abilityQueueMax` (UInt, 0 to 500 ms, 500 by default; `DAT_140c4a9d0`, one value per settings layer). The getter
at `0x1405653e0` returns the current one. It is slot `+0x78` of the vtable `0x140b6c720`, the local player's spell
environment (`world + 0x6d90`).

## 2. The check

`FUN_14039a040(world, ability index, failures, check only, target, cast out)` answers with a `Spell4CastResult.tbl` id:
0 for a free ability, a refusal, or **317 (`0x13d`), `Queued`**. The rules are in `FUN_1403afb10` and the function it
calls for the cooldowns, `FUN_1403b14c0`. Both take a flag that allows the queue. Without it any running timer refuses
`[code]`. The action bar's callers are taken to set it (they pass 1 last to `FUN_1403ae8c0` and `FUN_140398800`)
`[inferred]`.

### 2.1 A cast in progress (`FUN_1403afb10`) `[code]`

- The cast is the one the player's cast bar names (`player + 0x1600`, `FUN_140561c30`), else that of the vehicle the
  player rides (`FUN_14039df50`, `FUN_1404695e0`). A cast without a bar holds nothing back.
- It does not count when its own spell has descriptor `+0x108` bit 0x20 (`Spell4.propertyFlags` 0x40), or the pressed
  spell has bit 0x08 or 0x04 (`propertyFlags` 0x10 or 0x01); the descriptor's bits are in `spell-tooltips.md` §0.4.
- It is only looked at when the cast parameters' `+0x14` is set. What sets it is not read; it is taken as set for a
  player's press **PROVISIONAL**.
- What is left is `cast + 0x194` (start) + `cast + 0x50` (duration) - the client clock (`DAT_140c636a8`), at least 0.
- More than the queue left refuses with 13 (`SpellAlreadyCasting`). Otherwise the press can be queued, also with 0 left
  and also with a queue of 0.

### 2.2 The cooldowns (`FUN_1403b14c0`) `[code]`

The player's cooldown list (`player + 0x1608`, `0x0804-SpellCooldown.md`) holds the spell back with:

| Entry | When | Refusal |
|---|---|---|
| type 0, the global cooldown | the spell's `Spell4.globalCooldownEnum` (descriptor `+0x24`) is 0 or 2 | 14 `SpellGlobalCooldown` |
| type 1, a spell | the entry's id is the pressed `Spell4` id | 15 `SpellCooldown` |
| type 2, a group | the entry's id is one of the spell's `spellCoolDownId00..02` | 16 `SpellGroupCooldown` |

The longest of them is compared with the queue: longer refuses, no longer (equal included) can be queued. The refusal
is the last kind of the table that is running, not the longest.

Neither function reads charges itself; `FUN_1403afb10` also asks the player's environment (below), which is not read.

### 2.3 The answer `[code]`

The cast and the cooldowns are tested one after the other, each against the whole length. Every other test (state, crowd
control, costs, requirements, target, ...) still runs, and its refusal wins: 317 is returned only when nothing else
refuses.

## 3. The press

- **By 0x04DB** (`FUN_1405c9900`, state 2): the check runs without casting. On 0 **and** on 317 the press goes on to
  `FUN_1403bd3d0`, which sends `0x04DB` `pressed = 1`. Any other answer goes to `FUN_1403a12a0` (`SpellCastFailed`) and
  nothing is sent `[code]`.
- **By 0x009A / 0x009B** (`FUN_14039a040` casting): the message is sent on 0 and on 317 alike `[code]`. So are
  `0x0097` (`FUN_14039c430`) and `0x017E` (`FUN_1403980a0`), whose checks can also answer 317 `[code]`.
- Nothing in either message says that the cast is early `[code]`.
- The press collects its failures in the shortcut's own list (`shortcut + 0x120`), whose `+0x14` the refresh sets to 1:
  the check then goes on after a failure instead of stopping at it. In that mode `FUN_1403afb10` itself returns its last
  test's answer, so the code the press sees is what `FUN_140398800` makes of the list. It is taken to be the first
  failure **PROVISIONAL**.

## 4. What replaces or clears a queued cast

Nothing in the client. None of the functions read stores a queued cast, starts a timer for one, or sends anything when a
cooldown or a cast ends. A second press is one more request; which one is cast, and what moving, an interrupt or
letting go of the key does to a cast that waits, is the server's to decide `[inferred]`.

- A `0x009A` request stays in the client's list of pending casts until the server accepts it (`0x07FD`) or refuses it
  (`0x07FC`). A `0x07FC` with reason 317 raises no error (`FUN_1403a12a0`) `[code]`.
- The deferred action at `world + 0x6648` is something else: a cast that waits for the character to stand up, or to walk
  into range (`0x009A-CastAbilitySlot.md`).

## 5. What the button shows

- The refresh each frame (`FUN_1405c8ec0`) runs the same check and hands the failures to the shortcut's vtable `+0x88`,
  which is `FUN_1405c8130` (matched by its arguments `[inferred]`). It returns at once when nothing failed (list
  `+0x18`), so **a spell that can be queued looks like a free one**: there is no mark for the queue `[code]`.
- With a failure the colour at `+0xd0` becomes (0.8, 0, 0), the red of the key (`action-bar-button.md` §3.3). A key is
  thus red while a cooldown or a cast has more left than the queue, and turns white when the queue covers it `[code]`.

## Not read

| Function | What it would answer |
|---|---|
| `FUN_140398800` | What a press's check returns when it collected failures (§3), and whether it allows the queue |
| `FUN_1403ae8c0` | The cast parameters' `+0x14` (§2.1) and the flag that allows the queue (§2) |
| `FUN_1403988d0` | The same for the casting path, and what it reports besides |
| `FUN_1403ace00` | The same for spells outside the ability list (`FUN_1403986f0`) |
| `FUN_1403bd3d0`, `FUN_1403bd8b0`, `FUN_1403bd6d0` | Whether a release is sent for a press that was refused, and whether a refused `0x009A` raises the error |
| `FUN_1403c1fd0` | Whether a press the debounce held back is checked again when its timer fires |
| `FUN_14046afc0` | The global cooldown the client predicts when its cast starts: its length and what changes it |
| the player environment's `+0x88`, `+0x98`, `+0xb8` (vtable `0x140b6c720`) | Costs and charges (182, `SpellNoCharges`) of the local player |

## Open

- Openstar has no predicted global cooldown: only one the server sends (`0x0804`, type 0) holds a press back.
- The check in Openstar covers the timers, the costs and the caster's prerequisite. Its costs use `FUN_1403b3320`'s
  comparisons and codes **PROVISIONAL** (the local player's go through the environment, above).
- Not checked against a server or a capture.
