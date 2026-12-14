---
opcode: 0x0175
name: SpecChanged
direction: S2C
client_functions:
  read: FUN_14008e190
  dispatcher: 0x1403f0eea
  handler: FUN_1403cd930
  uses: FUN_1403c23c0, FUN_140749690
status: derived
date: 2026-11-18
---

# 0x0175 SpecChanged (S2C)

Server reply to [0x0174 SetSpec](0x0174-SetSpec.md) reporting the target spec and `AbilityBook.CodeEnumSpecError` status (`0x1403f0eea`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | u8 | `spec_index` | Zero-based target spec index (`+0x00`, `0..3`) |
| 1 | 32 | u32 | `result` | `AbilityBook.CodeEnumSpecError` (`+0x04`): `0` `Ok`, `1` `InvalidIndex`, `2` `NoChange`, `3` `InCombat`, `4` `InvalidPlayer`, `5` `IndexLocked`, `6` `PvPRestricted`, `7` `InVoid` |

At `0x1403f0eea`:
- **`result == 0` (`Ok`):** calls `FUN_1403cd930` to store `world + 0x6dec = spec_index`, clear staged ability tier edits (`world + 0x1458`), reset spent-point cache (`world + 0x6ddc = -1`), clear pending AMPs (`world + 0x6eb8 = 0`), rebuild action bars (`FUN_1403c23c0`), emit combat-log entry `0x20`, and fire Apollo `SpecChanged(spec_index + 1, 0)`.
- **`result != 0`:** does **not** change the active spec; fires `SpecChanged(current_spec + 1, result)`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072344`, `FUN_14008e190`, `0x1403f0eea`, `FUN_1403cd930`) confirmed the `3 + 32` bit layout and corrected `unknown_4` and handler behavior in place: field 1 is `CodeEnumSpecError` `result`, and `FUN_1403cd930` applies the spec switch **only** when `result == 0`. Set `status: derived`.
