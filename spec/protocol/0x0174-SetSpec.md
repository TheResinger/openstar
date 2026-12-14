---
opcode: 0x0174
name: SetSpec
direction: C2S
client_functions:
  size: FUN_14007ede0
  write: FUN_1400881c0
  sender: FUN_1403cd800
  uses: FUN_14063e510, FUN_140749690
status: verified
date: 2026-11-18
---

# 0x0174 SetSpec (C2S)

Requests switching the active action-set spec (`AbilityBook.SetCurrentSpec`, `NextSpec`, `PrevSpec`, and `FUN_14063e510` -> `FUN_1403cd800` at `0x1403cd917`, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | u8 | `spec_index` | Zero-based target spec index (`0..3`; Lua `SetCurrentSpec(n)` passes `n - 1`) |

Client guards in `FUN_1403cd800` fire `SpecChanged(spec + 1, err)` locally instead of sending when `spec_index > 3` (`1` `InvalidIndex`), `spec_index == current` (`2` `NoChange`), in combat (`3` `InCombat`), target spec unlocked bit `0` in `world + 0x1448[spec]` is clear (`5` `IndexLocked`), or in a restricted zone (`6` `PvPRestricted`). The client waits for S2C [0x0175](0x0175-SpecChanged.md) before applying the switch.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140070214`, `FUN_14007ede0`, `FUN_1400881c0`, `FUN_1403cd800`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `partial` to `verified`.
