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
  - FUN_140398800
  - FUN_1403ae8c0
  - FUN_1403988d0
  - FUN_1403ace00
  - FUN_1403bd3d0
  - FUN_1403bd6d0
  - FUN_1403bd8b0
  - FUN_1403c1fd0
  - FUN_1405a6c30
  - FUN_1405a7020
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
at `0x1405653e0` returns the current one. It is slot `+0x78` of the vtable `0x140b6c720`, the spell manager's
(`DAT_140c65b70`), through which both functions of §2 call it.

## 2. The check

`FUN_14039a040(world, ability index, failures, check only, target, cast out)` answers with a `Spell4CastResult.tbl` id:
0 for a free ability, a refusal, or **317 (`0x13d`), `Queued`**. The rules are in `FUN_1403afb10` and the function it
calls for the cooldowns, `FUN_1403b14c0`. Both take a flag that allows the queue. Without it any running timer refuses
`[code]`. It is 1 for the action bar's checks, for the refresh and for most other callers. Two pass 0, so theirs are never
queued: an item's cast (`FUN_1403988d0` passes whether there is no item) and a dash (`FUN_14039eff0`) `[code]`.

### 2.1 A cast in progress (`FUN_1403afb10`) `[code]`

**It holds nothing back in the client.** The test is there, but it is only made with the cast parameters' `+0x14` set. The parameters are cleared by each
caller (`FUN_14039a040`, the abilities; `FUN_1403986f0`, items, pets and vehicles; `FUN_14039c430`; the dashes `FUN_14039eff0`), and none of them, nor
`FUN_140398800` or `FUN_1403988d0` on the way, writes that field. On the real client the abilities that the global cooldown does not hold stay lit while a held
Telekinetic Strike is cast (capture of 2026-12-26), and Openstar has no such test. What the test would say:

- The cast is the one the player's cast bar names (`player + 0x1600`, `FUN_140561c30`), else that of the vehicle the
  player rides (`FUN_14039df50`, `FUN_1404695e0`). A cast without a bar holds nothing back.
- It does not count when its own spell has descriptor `+0x108` bit 0x20 (`Spell4.propertyFlags` 0x40), or the pressed
  spell has bit 0x08 or 0x04 (`propertyFlags` 0x10 or 0x01); the descriptor's bits are in `spell-tooltips.md` §0.4.
- What is left is `cast + 0x194` (start) + `cast + 0x50` (duration) - the client clock (`DAT_140c636a8`), at least 0.
- More than the queue left refuses with 13 (`SpellAlreadyCasting`). Otherwise the press can be queued, also with 0 left
  and also with a queue of 0.

### 2.2 The cooldowns (`FUN_1403b14c0`) `[code]`

The player's cooldown list (`player + 0x1608`, `0x0804-SpellCooldown.md`) holds the spell back with:

| Entry | When | Refusal |
|---|---|---|
| type 0, the global cooldown (`global-cooldown.md`) | the spell's `Spell4.globalCooldownEnum` (descriptor `+0x24`) is 0 or 2, and it is not one being held (below) | 14 `SpellGlobalCooldown` |
| type 1, a spell | the entry's id is the pressed `Spell4` id | 15 `SpellCooldown` |
| type 2, a group | the entry's id is one of the spell's `spellCoolDownId00..02` | 16 `SpellGroupCooldown` |

A press-hold or charge-release spell (cast methods 2, 6 and 7) goes through `FUN_1403bfd60` first: while the player holds it (the set at
`world + 0x1588`) the global cooldown its own press began does not refuse it. On the real client a held Soothe keeps its white key while the other keys turn
red (capture of 2026-12-26). **PROVISIONAL** in Openstar: the spell of the cast in progress is taken to be the one in the set.

The longest of them is compared with the queue: longer refuses, no longer (equal included) can be queued. The refusal
is the last kind of the table that is running, not the longest.

### 2.2a Charges and costs `[code]`

- `FUN_14039a040` itself refuses with 182 (`SpellNoCharges`), before the timers, an ability that has charges
  (`FUN_1405a7020`) and none left (`FUN_1405a6c30`).
- `FUN_1403afb10` also asks the class object at `world + 0x6d90`. Its vtable is the class's own, set at `0x1403c9f69`
  (`0x140b6e570`, `0x140b6e3d0`, `0x140b66550`, `0x140b66630`, `0x140b66700`, or the base `0x140b6e4a0`), with:
  - `+0x88` (`0x140001ba0`): always 0, nothing to refuse;
  - `+0x98` (`0x1405e7be0`, through `+0xa0`, `0x1405e7b80`): the spell's two costs, each by `FUN_1403b3320`;
  - `+0xb8` (`0x1405e7c30`): 17 when descriptor `+0x118` has bit 0x800 and its `+0x11c` is not the base spell last cast,
    which `+0xc0` (`0x1405e7c60`) keeps from each `0x07FD`. Taken to be a spell that must follow another
    **PROVISIONAL**; not built.

### 2.3 The answer `[code]`

Every other test (state, crowd
control, costs, requirements, target, ...) still runs, and its refusal wins: 317 is returned only when nothing else
refuses.

## 3. The press

- **By 0x04DB** (`FUN_1405c9900`, state 2): the check runs without casting. On 0 **and** on 317 the press goes on to
  `FUN_1403bd3d0`, which sends `0x04DB` `pressed = 1`. Any other answer goes to `FUN_1403a12a0` (`SpellCastFailed`) and
  nothing is sent `[code]`. Which answers those are is below.
- **By 0x009A / 0x009B** (`FUN_14039a040` casting): the message is sent on 0 and on 317 alike `[code]`. So are
  `0x0097` (`FUN_14039c430`) and `0x017E` (`FUN_1403980a0`), whose checks can also answer 317 `[code]`. The check has no
  list here, so it **stops at the first failure**; that one is reported (`FUN_1403bd6d0` -> `FUN_1403a12a0`) and nothing
  is sent `[code]`.
- Nothing in either message says that the cast is early `[code]`.
- **The release** (`FUN_1403bd8b0`) goes by the shortcut's last state, which is 2 after a press whatever its check said:
  with hold-to-continue on, `0x04DB` `pressed = 0` is sent after a refused press too, when the debounce lets it `[code]`.
- **A press the debounce held back** is pressed when its timer fires (`FUN_1403a1840` -> `FUN_1403c1fd0` ->
  `FUN_1403bd3d0`) without a new check, if the ability is still in the action set `[code]`.

### 3.1 What stops a 0x04DB press `[code]`

The press collects its failures in the shortcut's own list (`shortcut + 0x120`), sorted by id without repeats: `+0x10`
is the last one added and `+0x18` whether there is any. The refresh sets the list's `+0x14` to 1 (at `0x1405c93e8`), which
makes the check go on after a failure. The value it returns is then only:

- a failure of the first tests of `FUN_14039a040`: 4, 22, 285, 279, 182 (charges) and the target's side (`FUN_1403ad540`, below);
- 91, for a spell that has no target;
- a failure of the caster's or target's prerequisite (151, 281), in `FUN_1403ace00`;
- the last test's answer, about the target (`FUN_1403b0880`, `action-bar-button.md` §6.2 step 10);
- 317 when the timers ended in it, else 0.

**The caster's states, a cooldown, the global cooldown or a missing cost is listed but not returned.** It turns the key red
(§5), but the press is sent all the same, and the server refuses it with `0x07FC`.

**The target's side** (`FUN_1403ad540(spell, caster, target, party)`), asked of a target that is not the caster, answers 99:

- never with bit 4 of the spell's `+0x110` (`Spell4ValidTargets.targetBitmask` 0x02);
- for a friend (`FUN_14045a950` 2), or anyone of the caster's party (`FUN_140561e60`), unless `Spell4TargetMechanics.flags` has 0x08;
- for an enemy (0) unless they have 0x10;
- for a neutral unit (1) if the spell helps (0x01).

A player whom `FUN_140466b90` refuses gives 181 first (not read, not built).

`FUN_1403b1f40` is the check of an item's spell effects (28 cases by effect type: a target wanted, a mount or an unlock already had) and no part of a
press.

Openstar does the same: the press goes out and the key is red, and one of the answers above stops it with `SpellCastFailed`. On the test server two presses of a builder 0.3 s apart
both cast, the second held by the server (2026-12-23).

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
  which is `FUN_1405c8130`. It returns at once when nothing failed (list
  `+0x18`), so **a spell that can be queued looks like a free one**: there is no mark for the queue `[code]`.
- With a failure the colour at `+0xd0` becomes (0.8, 0, 0), the red of the key (`action-bar-button.md` §3.3). A key is
  thus red while a cooldown or a cast has more left than the queue, and turns white when the queue covers it `[code]`.

## Not read

| Function | What it would answer |
|---|---|
| `FUN_140466b90` | Which players may not be a target (181) |

## Open

- What the check in Openstar leaves out is in `action-bar-button.md`, "Open".
- Whether a 0x04DB press during a cooldown really leaves the client (§3.1) can be seen in a capture of its traffic; none
  has been taken.
- Not checked against a server or a capture.
