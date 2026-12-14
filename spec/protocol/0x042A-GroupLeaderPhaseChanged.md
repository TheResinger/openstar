---
opcode: 0x042A
name: GroupLeaderPhaseChanged
direction: S2C
client_functions:
  read: FUN_14007ea30
  dispatch_case: 0x1403ef213 (inline in FUN_1403ec6a0)
  uses: FUN_1400ea3e0
status: derived
date: 2026-11-19
---

# 0x042A GroupLeaderPhaseChanged (S2C)

Fires the Lua event `"GroupLeaderPhaseChanged"` with format `"bii"` (`(is_in_other_phase, phase_a, phase_b)`) without modifying any C++ group or world state ([_GROUPS.md](_GROUPS.md), [../rules/phasing.md](../rules/phasing.md)) `[code]`.

**Where in the flow:** in world — group leader phase-transition notification (`0` listeners in Build 16042 stock Carbine UI Lua) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `phase_a` | first 32-bit phase value (`+0x00`, passed as 2nd Lua argument `[RSP + 0x20]`) `[code]` |
| 1 | 32 | u32 | `phase_b` | second 32-bit phase value (`+0x04`, passed as 3rd Lua argument `[RSP + 0x28]`) `[code]` |
| 2 | 1 | bool | `is_in_other_phase` | 1-bit flag (`+0x08`, passed as 1st Lua argument `R9D`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `u32` = 32-bit unsigned integer (total payload: 65 bits / 9 bytes after the `0x038C` inner header; in-memory `struct_size = 12`).

## Behaviour

- **Reader (`FUN_14007ea30`, `0x14007ea30..0x14007ea99`):** reads `32` bits into `[RBX + 0x00]`, `32` bits into `[RBX + 0x04]`, and `1` bit into `[RBX + 0x08]` via `FUN_14006c090` `[code]`.
- **World dispatch handler (`0x1403ef213..0x1403ef247` in `FUN_1403ec6a0`):**
  - Calls `FUN_1400ea3e0(*(world + 0x7340), "GroupLeaderPhaseChanged", "bii", msg->is_in_other_phase, msg->phase_a, msg->phase_b)` (`R9D = [RDI + 0x8]`, `[RSP + 0x20] = [RDI]`, `[RSP + 0x28] = [RDI + 0x4]`) `[code]`.
  - Does not touch `CWorld` phase masks (`+0x674c` / `+0x6750`) or `CGroupManager` (`world + 0x6c10`); actual party-frame phase visibility (`Group_WrongPhaseMember` in `GroupDisplay.lua`) is driven by [0x0466 GroupMemberStats](0x0466-GroupMemberStats.md) (`member + 0xEC` / `+0xF0`) and [0x0171 PlayerPhaseMasks](0x0171-PlayerPhaseMasks.md) `[code][lua]`.

## Confidence and open questions

- **High confidence (`[code][lua]`):** S2C registration (`row 1066`, `struct_size = 12`, `FUN_14007ea30`), exact `{32, 32, 1}` wire bit layout, inline `"GroupLeaderPhaseChanged"` `"bii"` argument order (`[+0x08], [+0x00], [+0x04]`), and zero stock addon listeners in Build 16042.
- **Unproven (`[unproven]`):** Whether `phase_a` / `phase_b` represent `{occupied_phase_mask, visible_phase_mask}` or `{old_phase_mask, new_phase_mask}` on the server (`[candidate]`), and whether retail servers still emitted `0x042A`.

## Evidence

- Registry entry: opcode 1066 (`0x042a`, `struct_size = 12`, `read = FUN_14007ea30`) `[code]`.
