---
opcode: 0x068A
name: ActionBarUnitPetCommand
direction: C2S
client_functions:
  write: FUN_14007ec70
  size: FUN_14007d830
  sender: FUN_1405c9b90 (case 11, shortcut_type == 11)
status: derived
date: 2026-11-18
---

# 0x068A ActionBarUnitPetCommand (C2S)

Executes a unit-bound pet-command shortcut (`shortcut_type == 11` in `FUN_1403c1bf0`, built by `FUN_1405c7de0`) on a pet/auxiliary shortcut bar (`0x016C` / `0x016B`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: the player clicks or presses a bar button populated with `shortcut_type = 11` (Attack / Stop / Recharge) whose bar was assigned a nonzero `unit_id` in `0x016C` or `0x016B`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `bar_index` | `ActionSetLib.CodeEnumShortcutSet` bar index (`shortcut + 0x1f8`, e.g. `1` `PrimaryPetBar` or `2..6` `PetMiniBar0..4`) |
| 1 | 32 | u32 | `slot_index` | 0-based slot index within the bar (`(shortcut + 0x1fc) % 12`, `0..11`) |

Total payload: 64 bits (8 bytes). Note that `bar_index` precedes `slot_index` here — the **reverse** of [0x0096 CastIndexedAction](0x0096-CastIndexedAction.md) (`4b slot_index`, `4b bar_group`).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Shortcut construction (`FUN_1405c7de0`, [code]):** stores `bar_index` (`+0x1f8`), `slot` (`+0x1fc`), `unit_id` (`+0x200`), and `command_id = object_id` (`+0x204`: `0` `L"Icon_PowerSlash"` Attack, `1` `L"Icon_SkillMisc_UI_misc_dshbck"` Stop/Follow, `2` `L"Icon_SkillMisc_UI_ss_recharge"` Recharge; any other value fails with `0x80004005`).
- **Activation (`FUN_1405c9b90` `case 0x0b`, `0x1405c9d46..0x1405c9dad`, [code]):** resolves `FUN_1403d90d0(world, *(u32 *)(shortcut + 0x200))` (`0x1405c9d46`). Only when the unit currently exists in the client world **and** `param_2 == 0` (click / key-up) does it send `{bar_index, slot_index}`, loading `msg[0] = *(u32 *)(shortcut + 0x1f8)` (`bar_index` at `0x1405c9d92` / `0x1405c9da9`, **not** `unit_id` at `+0x200`) and `msg[1] = slot % 12` (`0x1405c9d98`). Neither `unit_id` nor `command_id` is encoded on the wire; the server resolves both from the bar state it sent for `bar_index`.

## Evidence

- Registry entry: opcode 1674 (`0x068A`).
- Capture verification is pending.
