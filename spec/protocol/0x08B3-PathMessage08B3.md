---
opcode: 0x08B3
name: PathMessage08B3
direction: S2C
client_functions:
  read: FUN_14007ea30
  dispatcher: 0x1403edb9c
  handler: FUN_1403ded30
  uses: FUN_14049fef0, FUN_140570c90, FUN_140573dc0, FUN_140573e90, FUN_1405740b0, FUN_140574160, FUN_140574b70, FUN_140574cf0, FUN_140655100
status: verified
date: 2026-11-19
---

# 0x08B3 PathMessage08B3 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | World unit ID (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 32 | u32 | `scan_exclusion_mask` | Scientist per-unit scan exhaustion bitmask (`+0x04` -> `unit+0x3750`) `[code]` |
| 2 | 1 | bool | `scannable` | Scientist scan eligibility flag (`+0x08` -> `unit+0x3754`) `[code]` |

The handler (`FUN_1403ded30`) stores `scan_exclusion_mask` at `unit + 0x3750` and `scannable` at `unit + 0x3754`, then refreshes the unit's overhead activation state (`0x59` `ScientistScannable` / `0x5A` `ScientistRawScannable` in `FUN_140479560` via `FUN_14049fef0`) `[code]`.

## Bit Definitions (`unit + 0x3750`) and `Unit:GetRewardInfo` (`FUN_140570c90`, `FUN_140655100`)

`scan_exclusion_mask` is an **exhaustion / already-credited mask**: each bit `0..4`, when set (`1`), suppresses a specific Scientist scan reward or mission credit on that unit (`FUN_140570c90` and its helper predicates test `(~(*(u32 *)(unit + 0x3750) >> bit) & 1) != 0`, and require `scannable != 0` at `unit + 0x3754` for active Scanbot scans in `FUN_14049fef0`) `[code][table][lua]`:

| Bit (Mask) | Helper Predicate | Internal Discriminator (`FUN_140570c90`) | `Unit:GetRewardInfo` (`FUN_140655100`) Projection | Client Meaning |
|---|---|---|---|---|
| `0` (`0x01`) | `FUN_140573dc0` | `0` (`+ pmMission`) | `strType = "Scientist"`, `pmMission` | **Mission Scan (`2` `Scan` / `14` `ScanChecklist`)** already credited on this unit `[code][lua]`. |
| `1` (`0x02`) | `FUN_140574b70` | `1` | `strType = "Scientist"` (no `pmMission`) | **Non-mission raw Scientist scan** (`PathScientistCreatureInfo.prerequisiteIdPlayerNoMission` / `prerequisiteIdCreatureNoMission`, activation `0x5A` `ScientistRawScannable`) already credited `[code][table][lua]`. |
| `2` (`0x04`) | `FUN_140573e90` | `2` (`+ spell4Id`) | `strType = "ScientistSpell"`, `splReward` | **Scientist ScanBot Buff Spell** (`PathScientistScanBotSpell.tbl` resolved via [0x08B2](0x08B2-PathMessage08B2.md) + `FUN_140574cf0`) already triggered on this unit `[code][table][lua]`. |
| `3` (`0x08`) | `FUN_140574160` | `4` (`+ pmMission`) | `strType = "Scientist"`, `pmMission` | **Specimen Survey (`23`)** scan (associated by [0x08B4](0x08B4-PathMessage08B4.md)) already credited on this unit `[code][table][lua]`. |
| `4` (`0x10`) | `FUN_1405740b0` | `6` | `strType = "Scientist"` (no `pmMission`) | **Scientist Bonus Scan Loot** (`PathScientistCreatureInfo.lootId != 0` at `+0x38`, associated by [0x08B2](0x08B2-PathMessage08B2.md)) already awarded on this unit `[code][table][lua]`. |

(`FUN_140570c90` also emits internal discriminator `3` `+ pmMission` -> `strType = "Scientist"` for incomplete `FieldStudy` (`20`) missions associated by [0x08B5](0x08B5-PathMessage08B5.md), gated by the mission's per-entry completion mask rather than a `unit + 0x3750` bit `[code]`.)

Higher bits `5..31` of `scan_exclusion_mask` have no client reader `[code]`. Whether the server tracks exhaustion per spawned `unit_id` or per `(player, unit_id)` is server-side `[unproven]`. See [rules/paths.md](../rules/paths.md) for the full Scientist scan reward and `PathScientistScanBotSpell` tier-scaling rules.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400753fd`, `FUN_14007ea30`, `0x1403edb9c`, `FUN_1403ded30`, `FUN_140570c90`, `FUN_140655100`) matched the fixed 65-bit (`32 + 32 + 1`) layout and proved all 5 client-consumed exhaustion bits (`0..4`) and all `Unit:GetRewardInfo` discriminator projections (`0, 1, 2, 3, 4, 6`). Promoted `status` to `verified`.
