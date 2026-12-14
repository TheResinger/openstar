---
opcode: 0x0073
name: ActionBarPetCommand
direction: C2S
client_functions:
  write: FUN_14007ec70
  size: FUN_14007d830
  sender: FUN_1405c9b90 (case 12, shortcut_type == 12)
status: derived
date: 2026-11-18
---

# 0x0073 ActionBarPetCommand (C2S)

Executes a generic pet-command shortcut (`shortcut_type == 12` in `FUN_1403c1bf0`, built by `FUN_1405c7f20`) on a temporary/pet shortcut bar (`0x016C` / `0x016B`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: the player clicks or presses a bar button populated with `shortcut_type = 12` (e.g. `ActionBarShortcutSet.tbl` row `29`, slots `0..2`: Attack / Stop / Recharge). Unlike [0x068A ActionBarUnitPetCommand](0x068A-ActionBarUnitPetCommand.md) (`shortcut_type = 11`), `0x0073` does not check for a specific pet `unit_id` on the client.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `bar_index` | `ActionSetLib.CodeEnumShortcutSet` bar index (`shortcut + 0x1f8`, e.g. `1` `PrimaryPetBar` or `2..8`) |
| 1 | 32 | u32 | `slot_index` | 0-based slot index within the bar (`(shortcut + 0x1fc) % 12`, `0..11`) |

Total payload: 64 bits (8 bytes). Note that `bar_index` precedes `slot_index` here — the **reverse** of [0x0096 CastIndexedAction](0x0096-CastIndexedAction.md) (`4b slot_index`, `4b bar_group`).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Shortcut construction (`FUN_1405c7f20`, [code]+[table]):** `object_id` (`shortcut + 0x204`) must be `0` (`L"Icon_PowerSlash"`, Attack), `1` (`L"Icon_SkillMisc_UI_misc_dshbck"`, Stop/Follow), or `2` (`L"Icon_SkillMisc_UI_ss_recharge"`, Recharge); any other `object_id` returns `0x80004005`.
- **Activation (`FUN_1405c9b90` `case 0x0c`, `0x1405c9dc2..0x1405c9e0c`, [code]):** on click or key-up (`param_2 == 0`), normalizes `slot = *(u32 *)(shortcut + 0x1fc) % 12` and sends `{bar_index, slot_index}` (`msg[0] = *(u32 *)(shortcut + 0x1f8)` at `0x1405c9df1` / `0x1405c9e08`; `FUN_1405c7f20` never stores a `unit_id` at `+0x200`) without encoding `object_id` on the wire; the server resolves the command from `(bar_index, slot_index)`.

## Evidence

- Registry entry: opcode 115 (`0x0073`).
- Capture verification is pending.
