---
opcode: 0x087F
name: UnitCCStateSet
direction: S2C
client_functions:
  read: FUN_140097620
  handler: world dispatcher case 0x1403ed818 (FUN_14045d310(unit, msg) -> FUN_14045d440 / FUN_14045d890)
status: verified
date: 2026-11-19
---

# 0x087F UnitCCStateSet (S2C)

Applies one crowd-control state (`CCStates.tbl`) to a unit and fires `ApplyCCState(eState, unit)` (`"iU"`; plus `ActivateCCStateStun` when stunning the local player) `[code][table][lua]`.

**Where in the flow:** in world: a crowd-control state starts on a unit `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | target unit ID (`+0x00`, resolved via `FUN_1403d90d0`); unknown IDs are ignored `[code]` |
| 1 | 5 | bits | `cc_state` | `CCStates.tbl` row ID (`+0x04`, `0..27` accepted, name table `0x140c38870`): `0` Stun, `1` Sleep, `2` Root, `3` Disarm, `4` Silence, `5` Polymorph, `6` Fear, `7` Hold, `8` Knockdown, `9` Vulnerability, `10` VulnerabilityWithAct, `11` Disorient, `12` Disable, `13` Taunt, `14` DeTaunt, `15` Blind, `16` Knockback, `17` Pushback, `18` Pull, `19` PositionSwitch, `20` Tether, `21` Snare, `22` Interrupt, `23` Daze, `24` Subdue, `25` Grounded, `26` DisableCinematic, `27` AbilityRestriction `[code][table]` |
| 2 | 32 | u32 | `effect_instance_id` | `SpellEffect` instance ID (`+0x08`, matched against `effect+0x64` in `unit+0x15d0` / `unit+0x15d8`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Mandatory two-sided rendezvous (`unit + 0x498[cc_state]`):** `FUN_14045d310` checks whether `effect_instance_id` (`effect + 0x64`) is already present on `unit + 0x15d0` / `unit + 0x15d8` from [0x07F4 SpellGo](0x07F4-SpellGo.md) or [0x0818 SpellTargetAdded](0x0818-SpellTargetAdded.md) (`effectType == 4` `CCStateSet`). If `0x07F4`/`0x0818` arrived first, `FUN_1405d8730` left the effect pending until `0x087F` arrives to run `FUN_14045d440`; if `0x087F` arrives first, `FUN_14045d890` records a pending entry in `unit + 0x498[cc_state]` until `0x07F4`/`0x0818` supplies the matching `effect_instance_id` and `Spell4Effects` row (`dataBits04..06` VFX overrides, `dataBits07` `CCStateAdditionalData.tbl` ID). Neither message activates the CC state alone `[code][table]`.
- **The state's visual effects** (`FUN_14045d440`): with the record added, up to three `VisualEffect`s start on the unit, for `i` in `0..3`: `CCStates.tbl` `visualEffectId0i` of the effect's state, replaced by the `Spell4Effects` row's `dataBits04 + i` when that is not 0. An override naming no row leaves the slot empty (36 rows hold `0xFFFFFFFF`). Each is started with `FUN_140578770` -> `FUN_1405787d0`, not through a cast, and its handle kept in the record (`record + 0x30 + 8i`) whatever its duration. Each cause of a state has a record and effects of its own. How each type plays is in [spell-animation.md](../rules/spell-animation.md) §3.1 `[code][table]`.
  - `[table]` Stun: `VisualEffect` 55 (type 5, `Stun_15.m3` at attachment 15) and 5372 (type 0, loop 429 at priority 100, until ended). Sleep: 56 and 5372. Knockdown: 55 and 6501 (type 0: 5438, 5439, 5440 at priority 103).
  - `[table]` The default ids are all of type 0 or 5. The overrides also name types 7 (a sound alone), 6 (218, 1000, 8095, 11146, 45160), 12 (19513, 27093), 1 (6589) and 2 (9015).
- **Companion messages by state:** for `cc_state == 0` (`Stun`) on the local player, send [0x00C4 StunBreakoutDirection](0x00C4-StunBreakoutDirection.md) **before** `0x087F` + `0x07F4` so `world + 0x6dc8` holds the breakout key mask when `ActivateCCStateStun` fires; for `cc_state == 20` (`Tether`), send [0x0881 UnitTetherAnchor](0x0881-UnitTetherAnchor.md) (`local_unit + 0x50c`) `[code][lua]`.

## Evidence

- Registry entry: opcode 2175 (`struct_size = 12`, `read = FUN_140097620`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140097620`, world dispatcher case `0x1403ed818`, `FUN_14045d310`, `FUN_14045d440`, `FUN_14045d890`, `CCStates.tbl`) matched all three fields (`unit_id`, `5b cc_state`, `effect_instance_id`) and CC state application behaviour field-for-field. Promoted to `status: verified`.
