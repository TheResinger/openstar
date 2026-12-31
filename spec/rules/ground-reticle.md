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
  - FUN_1405c9900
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
| `+0x6cf4` | mode: 0 an ability of the list (0x009B), 1 an item (0x0943), 2 to 4 a bar's spell (0x0096), 5 a context spell (0x009D), 6 none |
| `+0x6cf8`, `+0x6cfc` | what is cast: for mode 0 the location 4 and the index in the ability list |
| `+0x6d00` | the bar, 9 for none |
| `+0x6d10..+0x6d1c` | the place |
| `+0x6d20` | not 0: the place is not followed |
| `+0x6348` | the reticle's telegraphs |

## 2. Arming and casting (`FUN_14039a040`) `[code]`

Asked to cast an ability, after the player, the ability, a mount in water (279), its charges (182) and, with a target, the
target's side:

1. With nothing armed and `targetType` 4 it arms mode 0 and returns 0. Cooldown, costs and range are not asked about.
2. With something armed, whatever it is, `FUN_1403a1510` cancels it, and the cast goes on. `targetType` 4 then casts at
   the place with [0x009B](../protocol/0x009B-CastAbilitySlotAtPosition.md), any other with
   [0x009A](../protocol/0x009A-CastAbilitySlot.md). So another ground ability pressed while one is armed is cast at once
   at the place, and is not armed itself.
3. A cast that is only refused because the player rides (67, 69) arms it again, and the player gets off.

**The key** (`FUN_1405c9900`). With `spell.holdToContinueCasting` on, a press asks the listing check, the place among it
(§4), then `FUN_1403bd3d0` hands a `targetType` 4 to `FUN_1403bd6d0`, which passes the debounce of `FUN_1403a1630` a second
time, as a release. The release of the key (`FUN_1403bd8b0`) passes the debounce once more, and if it does, sends 0x04DB
`pressed = 0` and **cancels the reticle**. So:

- a tap shorter than the debounce (`GameFormula` 1138 `dataint0`, 200 ms) leaves the reticle armed;
- letting go after a longer hold cancels it;
- a second press refused for its place leaves it armed, but starts no debounce, so letting go cancels it.

Without hold-to-continue the release arms or casts.

**The click** (Select, `FUN_1404d8db0`). An armed reticle takes it first: mode 0 calls `FUN_14039a040` for its ability,
raises `SpellCastFailed` for a refusal, and cancels the reticle whether or not the spell was cast, but for a rider who can
get off. The press targets and untargets nothing. The click does not set the place: §3 has it already.

The button's **release** is a Select of its own when the button's mouse look is on and did not turn the camera
([key-bindings.md](key-bindings.md) §6.9.3, `0x1407ab614..0x1407ab63b`), and by then no reticle is armed. So a still click
casts as it goes down and, as it comes up, selects whatever is under the mouse, which can be the thing just placed.

## 3. The place (`FUN_14053a210`, each frame) `[code]`

- With nothing armed the place is where the unit the player controls stands.
- Else a ray goes from the camera's near plane to its far one under the mouse, into the physics world (flags 0x4041).
  Where it hits at `t`, the place is `near + (far - near) * t * 0.99`. It is **not** kept within range.
- Without a hit the place is the player's position, and the telegraphs go until there is one.
- It is valid when `|distance(player, place) - hit radius|` is within `Spell4.targetMinRange` and `targetMaxRange`, the
  player sees it, and `FUN_140565d40` does not object.
- **Sight** (`FUN_14047d830`): from `max(2 m, hit radius)` over the player's feet a ray to the place, or to 1 m over it, is
  free.
- `FUN_140565d40` asks of spells with an effect of type 105 alone: the place must not be near the creatures of `GameFormula`
  0x22a to 0x22c, by the radius of 0x22d.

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
- Any cast (§2), the release of any ability's key that passes the debounce (§2), and a click (§2).
- 0x016B and 0x016C, for a bar's spell, and leaving the world (`FUN_1403cbc80`).
- `FUN_14055b0e0`, when a friend is targeted, for a spell with `flags` bit 26.

No right click cancels it. While it is armed, automatic mouse mode is off without
`player.mouseLookWhilePositionalAOESpell` ([camera.md](camera.md) §2.1).

## Open

- Openstar has mode 0 alone: a ground spell of an item, a vehicle's or pet's bar or a context shortcut arms nothing yet.
- Openstar leaves out `FUN_140565d40`, and its ray and sight meet the land and the props but no units, where the
  client asks its physics world.
- Openstar cancels the reticle at any 0x016B and 0x016C.
