---
opcode: 0x04DB
name: AbilityButton
direction: C2S
client_functions:
  write: FUN_140093580
  size: FUN_140093570
  sender: FUN_1403bd3d0 (press = 1), FUN_1403bd8b0 (release = 0), FUN_14039eaf0 case 9 (stand-up queued press); invoked via FUN_1405c9900 (action bar & GCBar Recall shortcuts)
status: derived
date: 2026-11-18
---

# 0x04DB AbilityButton (C2S)

Action-bar and `GCBar` shortcut button press (`pressed = 1`) and release (`pressed = 0`) for an ability in the character's ability list (`world + 0xa90`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: with default client options (`spell.holdToContinueCasting == 1` and `spell.useButtonDownForAbilities == 1`), pressing a LAS ability button or clicking `RecallFrame`'s `RecallActionBtn` / `CooldownCastBtn` (`GCBar` `18/19/21/28/29`) sends `0x04DB` (`pressed = 1` on button-down, `pressed = 0` on button-up) instead of [0x009A CastAbilitySlot](0x009A-CastAbilitySlot.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `slot` | ability-list index (`*(u16 *)(entry->vfunc_20() + 4)`), same number space as `0x009A`'s `slot` into `world + 0xa90` (`count` at `world + 0xa98`, filled by location-`4` item records in `0x025E` / `0x0111`) |
| 1 | 32 | u32 | `target_unit_id` | target unit chosen by `FUN_14055bdc0` (`*(u32 *)(target + 8)`), or `0` when none |
| 2 | 1 | bool | `pressed` | `1` on button-down (`FUN_1403bd3d0`), `0` on button-up (`FUN_1403bd8b0`) |

Total payload: 49 bits (7 bytes padded). Unlike `0x009A`, `0x04DB` carries **no `client_cast_id`**.

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Default action-bar & `GCBar` Recall path (`FUN_1405c9900` -> `FUN_1403bd3d0` / `FUN_1403bd8b0`, [code]):**
  - On button-down (`param_2 == 2`), `FUN_1405c9900` runs a check-only validation `FUN_14039a040(..., param_4 = 1)` (never sends `0x009A`). On result `0` or `0x13D` (`317`, `Queued`), calls `FUN_1403bd3d0(world, spell4_base_id, shortcut)`.
  - `FUN_1403bd3d0` looks up the `spell4_base_id` in `world + 0xa90`, applies a per-ability debounce (`FUN_1403a1630`, `GameFormula[1138].dataint0 = 200` ms, default `150` ms), ignores abilities already held in `world + 0x6368`, queues behind a stand-up (`world + 0x6648 = 9`) if `controlled_unit + 0x1cc != 0`, and otherwise sends `0x04DB` with `pressed = 1` and appends `spell4_base_id` to `world + 0x6368`.
  - On button-up (`param_2 == 3`), `FUN_1405c9900` calls `FUN_1403bd8b0`, which sends `0x04DB` with `pressed = 0` and removes `spell4_base_id` from `world + 0x6368` when `spell.holdToContinueCasting` (`0x140c45e50`) is enabled.
- **When `0x009A` / `0x009B` is sent instead of `0x04DB` ([code]):**
  - Ground-reticle spells (`spell + 0x7c == 4`) delegate to `FUN_1403bd6d0` -> `0x009A` / `0x009B`.
  - Spells whose 5-int property list (`+0x198`, tested by `FUN_1403d8c10`) contains `3`, `4`, `5`, or `10`.
  - Any ability when `spell.holdToContinueCasting` is off (cast on `param_2 == 0` activate via `FUN_1403bd6d0`, or `FUN_1403bdb90` for press-hold / charge-release kinds `{2, 7}`).
  - Pressing the `RecallBind` keybind (`0x1404d85ef`), which invokes `slot->vt+0x40(slot, 0)` directly (`param_2 == 0` with prior state `!= 2`), routing straight to `FUN_1403bd6d0` -> `0x009A`.
- **Server rule ([code] constraint):** a server must accept **both** `0x04DB` (`pressed = 1`) and `0x009A` as cast triggers for any ability in `world + 0xa90` — including Recall spells (`Spell4Base` `7575` BindPoint, `22919` House, `26599` Warplot, `47768` Thayd, `47769` Illium; see [_TAXI.md](_TAXI.md#7-recall-to-bind--teleport-effect-65)).

## Evidence

- Registry entry: opcode 1243 (`0x04DB`); world sender `0x04db`.
- Capture verification is pending.
