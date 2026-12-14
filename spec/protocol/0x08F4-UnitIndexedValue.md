---
opcode: 0x08F4
name: UnitIndexedValue
direction: S2C
client_functions:
  read: FUN_140097620
  dispatcher: 0x1403ed7a3
  uses: FUN_1403d90d0, FUN_14055b0e0, FUN_1403b2240, FUN_1403b43f0, FUN_140454380
status: derived
date: 2026-11-18
---

# 0x08F4 UnitIndexedValue (S2C)

Updates an entry in a unit's 24-slot spell-immunity / invulnerability counter array at `unit+0x510..+0x56F` (`FUN_140454380`, `FUN_1403b2240`, `FUN_1403b43f0`) `[code][table]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | World unit ID (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 5 | bits | `index` | Slot index `0..23` (`+0x04`; values `>= 24` are ignored at `0x1403ed7b7`) `[code]` |
| 2 | 32 | u32 | `value` | Counter/flag value stored at `unit + 0x510 + 4 * index` (`+0x08`) `[code]` |

Inline dispatch branch `0x1403ed7a3` resolves `unit_id` via `FUN_1403d90d0`, rejects `index >= 24`, and writes `value` to `*(uint32_t *)(unit + 0x510 + 4 * index)` `[code]`. When `index == 6` (`unit+0x528`) becomes nonzero while the local player's current target is `unit_id`, the handler calls `FUN_14055b0e0(world, 0)` to clear the target (sending C2S [0x0185](0x0185-TargetUnitChanged.md)) `[code]`.

## Proven slot meanings (`unit + 0x510 + 4 * index`)

`CUnit` constructor `FUN_140454380` zero-initializes all 24 `u32` words at `unit+0x510..+0x56F` `[code]`. Client spell-cast target checks read slots `3..12` as nonzero immunity/invulnerability counters `[code][table]`:

| `index` | `CUnit` offset | Client consumer | Effect when nonzero |
|---|---|---|---|
| `3`, `4`, `5` | `+0x51C`, `+0x520`, `+0x524` | `FUN_1403b43f0` | Target immune to all spells of `spellSchool` `0`, `1`, `2` (`*(spell_row+0xF4)`), failing with `Spell4CastResult` `92` (`Target_ImmuneToSpellType`) `[code][table]` |
| `6` | `+0x528` | `FUN_1403b2240`, `0x1403ed7a3` | Target invulnerable, failing harmful/targeted casts with `Spell4CastResult` `96` (`Target_Invulnerable`) and clearing local player target on transition `[code][table]` |
| `7`, `8`, `9` | `+0x52C`, `+0x530`, `+0x534` | `FUN_1403b43f0` | Target immune to harmful spells (`(spell_flags_10C & 0x04000000) == 0`) of `spellSchool` `0`, `1`, `2` (`Spell4CastResult` `92`) `[code][table]` |
| `10`, `11`, `12` | `+0x538`, `+0x53C`, `+0x540` | `FUN_1403b43f0` | Target immune to beneficial spells (`(spell_flags_10C & 0x04000000) != 0`) of `spellSchool` `0`, `1`, `2` (`Spell4CastResult` `92`) `[code][table]` |
| `0..2`, `13..23` | `+0x510..+0x518`, `+0x544..+0x56C` | Stored by `0x1403ed7a3` | Not read by client cast-eligibility checks; exact server-side spell-immunity categories remain unproven `[code]` |

## Evidence

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007508b`, `FUN_140097620`, `0x1403ed7a3`, `FUN_140454380`, `FUN_1403b2240`, `FUN_1403b43f0`, `Spell4CastResult.tbl` rows `92`/`96`) matched the fixed 69-bit (`32 + 5 + 32`) wire layout field-for-field and resolved `unit+0x510` slots `3..12` as spell-school immunity and invulnerability counters. Kept `status: derived` because slots `0..2` and `13..23` are not read by client spell checks.
