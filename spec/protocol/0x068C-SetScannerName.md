---
opcode: 0x068C
name: SetScannerName
direction: C2S
client_functions:
  write: FUN_14008b700
  size: FUN_14008b6b0
  sender: FUN_140398540
  send: FUN_1403f4900
status: derived
date: 2026-11-18
---

# 0x068C SetScannerName (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `rename_kind` | Rename kind; `0` in the ScanBot sender `FUN_140398540` (`+0x00`; non-zero values `1..3` unproven) `[code]` |
| 1 | 32 | u32 | `scanbot_profile_id` | `PathScientistScanBotProfile.tbl` row ID (`+0x04`) `[code][table]` |
| 2 | str | wstring | `name` | UTF-16 ScanBot name (`+0x08`, `FUN_140336040`) `[code]` |

`PlayerPathLib.SetScannerName(name)` is used by
PathScientistCustomize.lua `[lua]`. The sender copies at most 16 UTF-16 code
units (length clamp at `0x1403985fd–0x140398606`), writes kind zero,
and copies the same profile ID used for deployment
([0x0180](0x0180-PathMessage0180.md)) from the client table indexed by
the current setting `[code][table]`. It sends through selector 3 (`FUN_1403f4900`) `[code]`. The writer encodes
the name with `FUN_140336040` at `0x14008b85c`; see
[_MACHINERY.md](_MACHINERY.md) `[code]`. Non-zero `rename_kind` values have no client sender and remain unproven `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400714fc`, `FUN_14008b700`, `FUN_14008b6b0`, `FUN_140398540`) matched the `2 + 32 + wstring` bit layout field-for-field. Kept `status: derived` because non-zero values of `rename_kind` have no client sender.
