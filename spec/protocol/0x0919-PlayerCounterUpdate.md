---
opcode: 0x0919
name: PlayerCounterUpdate
direction: S2C
client_functions:
  read: FUN_14008d3b0
  handler: FUN_1403c70e0 (world dispatcher case 0x1403ec9ed)
  uses: FUN_1403b5730 (CurrencyType.tbl 1..14), FUN_14056a430 (type 22 item scaling), FUN_1403c7ac0 (types 23..28 CombatReward.tbl / CombatMomentum)
status: derived
date: 2026-11-19
---

# 0x0919 PlayerCounterUpdate (S2C)

Updates one typed currency, scaling counter, combat-momentum reward, or timer value on the local player `[code]`.

**Where in the flow:** in world: character currency totals (`CurrencyType.tbl`), scaled-item level, `CombatMomentum` / `CombatReward.tbl` events, or account/player timers change `[code][table]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `type` | counter selector (`+0x00`): `0..13` -> `CurrencyType.tbl` ID `type + 1` (`1` Credits, `2` Renown, `3` Elder Gems, `4` Crafting Voucher, `5` Prestige, `6` Shade's Eve, `7` Glory, `9` Winterfest, `10` Triploons, `11..14` Primal Matrix Essences; `14..21` log an error in `FUN_1403b5730`); `22` -> `world+0x1b40` item-scaling value; `23..28` -> `FUN_1403c7ac0` (`CombatFloater.CodeEnumCombatMomentum` at `0x1407536b6`: `23` `Impulse`, `24` `KillingPerformance`, `25` `KillChain`, `26` `Evade`, `27` `Interrupt`, `28` `CCBreak` + `CombatReward.tbl`); `29` -> `world+0x1b58` ms duration + UTC FILETIME deadline `world+0x1b60`; `30` -> `world+0x1670` (`u64`); `31` logs an error `[code][table][lua]` |
| 1 | 64 | u64 | `value` | new currency balance (`0..13`), scaling integer (`22`, low `u32`), momentum/streak count (`23..28`, low `u32`), duration in ms (`29`), or `u64` value (`30`) (`+0x08`) `[code]` |
| 2 | 32 | u32 | `combat_reward_id` | for `type` `23..28`: `CombatReward.tbl` row ID (`+0x10`, looked up by `FUN_1401f4b60` in `FUN_1403c7ac0`; unknown IDs drop the event); unread for other `type` values `[code][table]` |
| 3 | 32 | u32 | `unknown_14` | copied into the `0x18`-byte deferred event for `type` `23` / `25` (`FUN_1403c76d0`, `+0x14`); unread in other branches `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- **Currencies (`type 0..13` -> `FUN_1403b5730`):** stores `value` at `world + 0x15f0 + (type + 1) * 8`, checks `CurrencyType.capAmount` via `FUN_1403b59f0` (printing localized warning `0x69EB3` on cap), and signals UI `+0x1020` `[code][table]`.
- **Scaled items (`type 22`):** stores `(u32)value` at `world+0x1b40` and calls `FUN_14056a430` to rebuild per-instance stats on every item across containers `+0xa0..+0x130` with `(Item2.flags & 0x08) != 0` `[code]`.
- **Combat rewards (`type 23..28` -> `FUN_1403c7ac0`):** `23` (`0x17`) and `25` (`0x19`) emit `CombatLogKillStreak` (`0x140b6f700`) and queue callback `FUN_1403c76d0`; `24` (`0x18`) and `26..28` (`0x1a..0x1c`, mapped to `CombatReward.combatRewardTypeEnum` `4..6`) format `localizedTextIdCombatFloater` / `localizedTextIdCombatLogMessage`, fire `CombatMomentum(type, (u32)value, strMessage)` (`"iiS"`) and `CombatLogString(strLog)` (`"S"`), and play `visualEffectIdVisual00` `[code][table][lua]`.
- **Timer (`type 29`):** stores `value` at `world+0x1b58` and `value * 10000 + utc_filetime_now` at `world+0x1b60` `[code]`.

## Evidence

- Registry entry: opcode 2329 (`struct_size = 24`, `read = FUN_14008d3b0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008d3b0`, `FUN_1403c70e0`, `FUN_1403b5730`, `FUN_14056a430`, `FUN_1403c7ac0`, `CurrencyType.tbl`, `CombatReward.tbl`) matched the `5b, u64, u32, u32` layout and newly resolved `CurrencyType.tbl` `1..14` (`type 0..13`), scaled-item rebuild (`type 22`), `combat_reward_id` (`CombatReward.tbl` at `+0x10` for `type 23..28`), and UTC FILETIME deadline (`type 29`). Kept `status: derived` because those semantics were newly resolved on this pass and `unknown_14` / `type 30` consumers remain `[unproven]`.
