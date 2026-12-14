---
opcode: 0x0163
name: SelectInstanceSettings
direction: C2S
client_functions:
  size: FUN_14008ae40
  write: FUN_14008ae50
  sender: FUN_140701650
status: verified
date: 2026-11-18
---

# 0x0163 SelectInstanceSettings (C2S)

The Enter button in [the instance settings dialog](0x0164-InstanceSettingsDialog.md) calls `GameLib.SetInstanceSettings(difficulty, rally, prime_level)`, then closes the form. The native function sends through selector 3 (`FUN_1403f4900`) and clears the pending portal ID at `world + 0x7d84`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `portal_unit_id` | Pending portal unit ID stored by `0x0164` (`+0x00`, copied at `0x14070177e`) |
| 1 | 2 | bits | `difficulty` | `0` Normal, `1` Veteran (`+0x04`; sender rejects values outside `0..1`; Prime uses Veteran with nonzero `prime_level`) |
| 2 | 8 | u8 | `prime_level` | Third Lua argument (`+0x08`, default `0`; `0` for Normal and ordinary Veteran) |
| 3 | 11 | bits | `rally_flags` | Client normalizes the second Lua argument to `0` or `1` (`+0x0c`; writer reserves `11` bits) |

Dismissing the dialog is distinct: `GameLib.OnClosedInstanceSettings(true)` sends C2S 0x00D2 with the stored portal ID (one u32, writer 0x14007d010, sender 0x140701800). The Reset button sends 0x0153 through 0x1407017d0.

Evidence: final WildStar64.exe and the client addon's `InstanceSettings.lua`, `OnOK` and `OnHideDialog`. Capture verification is pending.

This is distinct from [0x0412](0x0412-GroupSetInstanceDifficulty.md):
the Enter button's `GameLib.SetInstanceSettings` is registered to
FUN_140701650, which loads the pending portal ID and writes opcode
0x0163 at 0x140701792. `GroupLib.SetInstanceDifficulty` sends 0x0412
with a group ID and has no portal, rally or prime-level fields.
The client registers Normal=0 and Veteran=1 at
`0x140746890–0x1407468b2`; the S2C dialog's two difficulty **flags**
are a different representation.

## Real-client direction and length cross-check (2026-11-17)

A real-client session (2026-11-17; the trace is not kept in this
repository) recorded C2S 0x0163 at 12:25:14.961834 with length 7,
sent from the Normal walk-in dialog's Enter, followed by arrival in
world 382.
The length agrees with this 53-bit body rounded to seven bytes.
This corroborates the Enter opcode and successful sequence; the
trace excerpt does not expose the seven bytes, so it is not a
field-by-field capture verification.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400711fa`, `FUN_14008ae40`, `FUN_14008ae50`, `FUN_140701650`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
