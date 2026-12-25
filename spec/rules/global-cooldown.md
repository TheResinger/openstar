---
title: The Global Cooldown (started, changed and dropped by the client)
status: derived
date: 2026-12-23
client_functions:
  - FUN_14046afc0
  - FUN_14046a760
  - FUN_14046a3d0
  - FUN_14046aa00
  - FUN_14046b7f0
  - FUN_14023dc80
  - FUN_14053fca0
  - FUN_1403988d0
  - FUN_1403bf9d0
  - FUN_1405a4e60
  - FUN_1405a5010
  - FUN_1405a51a0
  - FUN_1405a5550
  - FUN_1405a56b0
  - FUN_1407a0390
tables:
  - Spell4.tbl
  - Spell4Effects.tbl
  - SpellCoolDown.tbl
  - GameFormula.tbl
---

# The Global Cooldown (`WildStar64.exe` Build 16042)

Openstar: `openstar-rules`' `global_cooldown.rs` (which row, how long), `openstar-lua`'s `combat_state.rs`
(`start_global_cooldown`, `own_cast_started`), `cast.rs` and `action_bar.rs` (when).

The client starts the player's global cooldown itself. It is an entry of type 0 in the player's cooldown list
(`player + 0x1608`), the same one `0x0804-SpellCooldown.md` fills. What it holds back is in `ability-queue.md` §2.2, how
a button shows it in `action-bar-button.md` §4a.

## 1. Which spells `[code][table]`

`FUN_14046afc0(unit, spell, cast parameters)` starts it, only when `Spell4.globalCooldownEnum` (descriptor `+0x24`) is
below 2 and `Spell4.spellCoolDownIdGlobal` (`+0x28`) is not 0. With the test of `ability-queue.md` §2.2 the values read:

| `globalCooldownEnum` | A cast starts it | It holds the spell back |
|---|---|---|
| 0 | yes | yes |
| 1 | yes | no |
| 2 | no | yes |
| 3 | no | no |

With cast parameters, which only a request being sent has (§3), three cast methods (`+0x18`) differ. The spell is then
the one the parameters name as the root (`+0x6c`), or itself:

- 2 (press-hold) starts none without a `thresholdTime` (`+0x184`);
- 7 (charge-release) starts none without one either, unless `FUN_1403bf9d0` agrees: it needs
  `spell.useButtonDownForAbilities` (`DAT_140c45e90`) on;
- 6 always goes by its own spell.

For the local player the spell first goes through the class object at `world + 0x6d90` (vtable `+0x18`). It answers the
same spell for every class but the Medic (`0x1405e7e50`, which may swap it). **PROVISIONAL**: that swap is not built.

## 2. How long `[code][table]`

`SpellCoolDown.cooldownTime` of the row (`FUN_14023dc80`): 1,500 ms for row 100, which most spells name; the player
classes' abilities have rows of their own, such as 104 (Esper, 1,250 ms) and 103 (Warrior's Bolstering Strike, 500 ms).

`FUN_14046a760(unit, row, ms)` then applies the unit's cooldown modifiers (`unit + 0x1610`, count `+0x1618`) that have
`dataBits00` 3 and the row's id in `dataBits01`, in list order, by `dataBits02` with the float `dataBits03`:

| Op | Result |
|---|---|
| 0 | the row's length times the value, never more than the row's length |
| 1 | the length so far times the value |
| 2 | the length so far plus the value |
| 3 | the value |

Op 0 starts from the row's length again, whatever the modifiers before it did. The list holds the active effects of type
73, `ModifySpellCooldown`, that last (`FUN_14046b7f0` adds one; `spell-effects.md`), by their layout `[inferred]`.
`Spell4Effects.tbl` has such effects for rows 127, 109 and 121, among others. **Openstar does not track the list.**
Cooldown reduction (property 136) does not shorten the global cooldown.

`FUN_14046a3d0(unit, 0, 0, row, ms)` then keeps the longer: one that has more left than the new one stays, otherwise it
starts anew. A length of 0 removes it. The entry's id is not compared: there is one global cooldown.

## 3. When it starts `[code]`

1. **As a request is sent**, when the check answered 0. A cast the ability queue covers (317) starts none yet.
   - `FUN_1403988d0` (at `0x140398c76`), the casts that carry a client cast id: `0x009A`, `0x009B`, `0x0097`, `0x009D`.
   - With no cast parameters: `0x00E3`, `0x00E4`, `0x017E` (sprint), `0x00DE` (dash), `0x015C`.
2. **On `0x07FD`** (`FUN_1405a4e60`), for the pending cast it starts. This is where a queued request's begins.
3. **On `0x07FF`** (`FUN_1405a51a0`), when the caster is the unit the player controls.
4. **On sending `0x0182`** (at `0x1403c1ae6`) while `player + 0x2ac` is set (in combat): `GameFormula` 329's `dataint0`,
   1,500 ms without the row.

**A `0x04DB` press starts nothing itself** (`FUN_1403bd3d0`): its global cooldown begins with the server's `0x07FF` or
`0x07FD`.

After starting it, 2 and 3 also look for an entry made for the cast's spell (`entry + 0x08`). With one, the type 1 entry of
that spell and the type 2 entries of its `spellCoolDownId00..02` are **removed** (`FUN_1407a0390`), until the server's
`0x0804` start them again.

## 4. What drops it (`FUN_14046aa00(player, 0, 0)`) `[code]`

- `0x07FC` (`FUN_1405a5010`), whatever cast it refuses and for any reason, 317 included; only 13 (`SpellAlreadyCasting`)
  leaves it while `spell.holdToContinueCasting` (`DAT_140c45e50`) is on.
- `0x07F9` and `0x07FA` (`FUN_1405a5550`, `FUN_1405a56b0`), when `FUN_14053fca0(cast)` answers 1: the spell's
  `globalCooldownEnum` is below 2 and the cast has not executed (`cast + 0x190` is 0), except a cast method of 7 without a
  `thresholdTime`. A cast method of 8 also goes by `cast + 0x148` and `+0x14c`, which are not read **PROVISIONAL**.
  Neither handler compares the caster with the player: another unit's cast that stops early drops it as well.
- `0x0804` type 0 with 0 ms, and `0x080E`.

## Not built

- The starts of §3.1's second line and of §3.4: Openstar leaves them to the server's `0x07FF`.
- The spell's own cooldown and its groups', which the client starts itself at the first `0x07F4` of a cast with `unknown_4` 0
  (`FUN_14046b1e0`) unless the list has an entry made for the spell already. The test server's `0x0804` comes before that
  `0x07F4`, so nothing shows of it there.
- The modifiers (§2), the Medic's swap (§1) and the button-down path (`FUN_1403bdb90`).

## Stealth's cooldown `[data]`

The Stalker's Stealth (`Spell4` 46073) has 25 s and the groups 182 and 248. What it runs sets group 182 by effects of type 73
with op 3: Stealth on (38784) to 1 s, but only out of combat (prerequisite 390); Stealth off (38783) to 1 s; leaving combat
(63366, a proc of the stances) to 0.25 s. The test server sends these as `0x0804` of type 1 for 46073: 25 s and at once 1 s out
of combat, 25 s alone in combat, 250 ms when combat ends.

## Open

- Not checked against a server or a capture.
