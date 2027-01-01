---
title: The Ground Reticle (aiming a spell at a place on the ground)
status: derived
date: 2026-12-31
client_functions:
  - FUN_14039a040
  - FUN_1403998e0
  - FUN_14039ac90
  - FUN_14039b340
  - FUN_1403a1510
  - FUN_1403a1600
  - FUN_1403a1630
  - FUN_1403b0880
  - FUN_1403b9920
  - FUN_1403b9c60
  - FUN_1403bd3d0
  - FUN_1403bd6d0
  - FUN_1403bd8b0
  - FUN_1403cbc80
  - FUN_1403e1400
  - FUN_14047d830
  - FUN_1404d8a90
  - FUN_1404d8db0
  - FUN_14053a210
  - FUN_140549e10
  - FUN_14054b1b0
  - FUN_140565d40
  - FUN_1405c97a0
  - FUN_1405c9900
  - FUN_1405c9b90
tables:
  - GameFormula.tbl
  - Spell4.tbl
  - Spell4TargetMechanics.tbl
  - Spell4Telegraph.tbl
  - TelegraphDamage.tbl
supporting_opcodes:
  - 0x0096
  - 0x009B
  - 0x009D
  - 0x0943
---

# The Ground Reticle (`WildStar64.exe` Build 16042)

**In Openstar**: `openstar-lua`'s `ground_reticle.rs` and `action_bar.rs` (arming, casting, cancelling),
`openstar-client`'s `play.rs` (`aim_reticle`, the place under the mouse) and `telegraph.rs` (`Reticle`, the circle).

A spell whose `Spell4TargetMechanics.targetType` is 4 (`+0x7c` of the spell's data) is aimed at a place on the ground: the
Stalker's *Tether Mine* (38860), the Spellslinger's *Voidspring* (39134). 1296 `Spell4` rows are `[table]`. The first
press arms a reticle and sends nothing; its shape follows the mouse; a click or a second press casts at the place. The field
is not `castMethod` (`+0x18`), as earlier readings had it.

## 1. State `[code]`

| World field | Meaning |
|---|---|
| `+0x6ce8` | the armed spell, 0 for none. `FUN_1403a1600` says whether one of `targetType` 4, 7 or 8 is armed |
| `+0x6cf0` | the caster's id |
| `+0x6cf4` | mode: 0 an ability of the list (0x009B), 1 an item (0x0943), 2 to 4 a bar's spell (0x0096) cast by the player (2), by one of their pets (3, `world + 0x6fa8`) or by the kind 3 vehicle they ride (4), 5 a context spell (0x009D), 6 a bar's spell with another caster: a click then casts nothing |
| `+0x6cf8`, `+0x6cfc` | what is cast: for mode 0 the location 4 and the index in the ability list |
| `+0x6d00` | the bar, 9 for none |
| `+0x6d10..+0x6d1c` | the place |
| `+0x6d20` | not 0: the place is not followed |
| `+0x6348` | the reticle's telegraphs |

## 2. Arming and casting (`FUN_14039a040`) `[code]`

This is mode 0; §2.1 has the others. Asked to cast an ability, after the player, the ability, a mount in water (279), its charges (182) and, with a target, the
target's side:

1. With nothing armed and `targetType` 4 it arms mode 0 and returns 0. Cooldown, costs and range are not asked about.
2. With something armed, whatever it is, `FUN_1403a1510` cancels it, and the cast goes on. `targetType` 4 then casts at
   the place with [0x009B](../protocol/0x009B-CastAbilitySlotAtPosition.md), any other with
   [0x009A](../protocol/0x009A-CastAbilitySlot.md). So another ground ability pressed while one is armed is cast at once
   at the place, and is not armed itself.
3. A cast that is only refused because the player rides (67, 69) arms it again, and the player gets off. `FUN_1403988d0` takes
   `Queued` (317) from its second check as no failure, so a cooldown short enough to queue behind does not keep them on.

**The key** (`FUN_1405c9900`). With `spell.holdToContinueCasting` on, a press asks the listing check, the place among it
(§4), then `FUN_1403bd3d0` hands a `targetType` 4 to `FUN_1403bd6d0`, which passes the debounce of `FUN_1403a1630` a second
time, as a release. The release of the key (`FUN_1403bd8b0`) passes the debounce once more, and if it does, sends 0x04DB
`pressed = 0` and **cancels the reticle**. So:

- a tap shorter than the debounce (`GameFormula` 1138 `dataint0`, 200 ms) leaves the reticle armed;
- letting go after a longer hold cancels it;
- a second press refused for its place leaves it armed, but starts no debounce, so letting go cancels it.

Without hold-to-continue the release arms or casts.

**The click** (Select, `FUN_1404d8db0`). An armed reticle takes it first: it calls the mode's own cast (mode 0
`FUN_14039a040`, 1 `FUN_1403998e0`, 2 to 4 `FUN_14039ac90`, 5 `FUN_14039b340`), raises `SpellCastFailed` for a refusal, and cancels the reticle whether or not the spell was cast, but for a rider who can
get off. The press targets and untargets nothing. The click does not set the place: §3 has it already.

The button's **release** is a Select of its own when the button's mouse look is on and did not turn the camera
([key-bindings.md](key-bindings.md) §6.9.3, `0x1407ab614..0x1407ab63b`), and by then no reticle is armed. So a still click
casts as it goes down and, as it comes up, selects whatever is under the mouse, which can be the thing just placed.

### 2.1 Items, bars and context spells `[code]`

Unlike an ability, each asks the cast check (conditions, cooldowns, costs) before it arms, all but the place (and, for an item,
its cooldown: below); a spell that is refused arms nothing.

| | Item (`FUN_1403998e0`) | Bar (`FUN_14039ac90`) | Context spell (`FUN_14039b340`) |
|---|---|---|---|
| Asked first | `FUN_14056a070`, each time | a caster (0x1e), the spell (0x16) | offered by 0x0176 (1), the spell (0x16), the debounce of `FUN_1403a1630` as a release (0xd) |
| Refused to arm | `SpellCastFailed` | `SpellCastFailed`, and 0 is returned | the reason is returned |
| With one armed | cancels it, then charges (0x19), level (0x1a) and the cast check | a ground spell cancels it; **any other leaves it armed** | as the bar |
| Sends | 0x0943, `position` always the place | 0x0096, the target's position, else the place | 0x009D, the same |
| Player has to get off | held as kind 1; the item used again then arms it anew | held as kind 3, redone with the player as caster | held as kind 5 |

A bar's shortcut that is refused only shakes its button; the click raises `SpellCastFailed`. A pet (unit kind 0x18) is cast
for without a check; any other caster goes through the whole check as the player does, less what is the player's alone.

An item's listing check (`FUN_14056a070`, mask 0x60 and params `+0x14` = 0, 0x14056a19a to 0x14056a1e2) ignores the caster
conditions 0x60, so riding does not refuse the arming. It lists a cooldown without refusing for it, so an item on cooldown can
be aimed and is refused at the throw. A target out of range does refuse (105). The check before the request then finds the range again, and is what starts the walk
([interaction.md](interaction.md) §3.4).

A spell that helps and is refused for want of a friend (0x5b, 0x63) arms a mode of its own, in which the next unit clicked is
its target. Openstar refuses it instead.

## 3. The place (`FUN_14053a210`, each frame) `[code]`

- With nothing armed the place is where the unit the player controls stands.
- Else a ray goes from the camera's near plane to its far one under the mouse, into the physics world (flags 0x4041).
  They meet what a mover collides with: the land, the props' collision meshes and the units that collide. A creature one
  walks through does not stop the ray. Where it hits at `t`, the place is `near + (far - near) * t * 0.99`. It is **not** kept within range.
- Without a hit the place is the player's position, and the telegraphs go until there is one.
- It is valid when `|distance(player, place) - hit radius|` is within `Spell4.targetMinRange` and `targetMaxRange`, the
  player sees it, and `FUN_140565d40` does not object.
- **Sight** (`FUN_14047d830`): from `max(2 m, hit radius)` over the player's feet a ray to the place, or to 1 m over it, is
  free.
- `FUN_140565d40` asks of spells with an effect of type 105 alone: the place must not be near the creatures of `GameFormula`
  0x22a to 0x22c, by the radius of 0x22d: a campfire is not placed beside another.

## 4. The cast's check of it (`FUN_1403b0880`) `[code]`

For `targetType` 4, 7 and 8, unless the place is the origin, with the distance in three dimensions less the hit radius:

| Result | When |
|---|---|
| 104 | nearer than `targetMinRange` |
| 105 | farther than `targetMaxRange` |
| 183 | `targetVerticalRange` over -1, and higher or lower than it |
| 166 | not in sight, unless `Spell4TargetMechanics.flags` has bit 11 or 18 (`0x40800`) |

## 5. The shape `[code][table]`

- One telegraph for each `TelegraphDamage` row of the spell with `telegraphDamageFlags & 0x100` and not `& 0x40`, whose
  `prerequisiteIdCaster` holds. 242 of the 1296 spells have one. *Tether Mine*'s is row 1961, a disc of 5 m; *Voidspring*'s
  2112, of 10 m. The cast itself never draws these rows ([telegraphs.md](telegraphs.md) §2.2).
- They are made by `FUN_140549e10` at the place, with the player's yaw, and follow both.
- Their state (`tel + 0x88`) is 1 where the place is valid, in the player's own colour, and 2 where it is not, in that of
  an enemy creature's harmful telegraph (`FUN_14054b1b0`). `spell.selfTelegraphDisplay` hides both.
- With no cast behind them (`tel + 0x128`) they have no wave, flash or pulse, are drawn at full strength, and take no notice
  of the row's `telegraphTimeEndMs` (1 ms in *Tether Mine*'s).
- The cursor does not change: the `PendingSpell` cursors are for spells with `Spell4TargetMechanics.flags` bit 26 and
  `targetType` 1, 3, 5 or 8.

## 6. What cancels it (`FUN_1403a1510`) `[code]`

- Escape (`FUN_1404d8a90`), as a step of its own: before windows close, and nothing else happens
  ([key-bindings.md](key-bindings.md) §6.8).
- Any cast of an ability (§2), a ground spell of the other kinds (§2.1), the release of any ability's key that passes the debounce (§2), and a click (§2).
- 0x016B and 0x016C when they **empty** a bar (no slots, set 0) that had the armed spell in one of its slots
  (`0x1403b999b`, `0x1403b9cdb`), and leaving the world (`FUN_1403cbc80`).
- `FUN_14055b0e0`, when a friend is targeted, for a spell with `flags` bit 26.

No right click cancels it. While it is armed, automatic mouse mode is off without
`player.mouseLookWhilePositionalAOESpell` ([camera.md](camera.md) §2.1).

## Open

- **Which units collide** `[code]`: those of the kinds 11 `Platform` and 32 `SimpleCollidable` alone (the actor's vtable
  `+0x128`, `0x14038d520`, sets `+0xe4`). A door collides through its world prop. Openstar's ray and sight meet the land and
  the props, doors among them, but not these two kinds: its collision has no units. The ray's test of a unit
  (`FUN_14038ce10` -> `FUN_14038c490`) is not read.
- 0x0804 names no unit, so Openstar takes the cooldowns of a bar's other caster to be the player's (**PROVISIONAL**).
