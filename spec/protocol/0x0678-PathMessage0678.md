---
opcode: 0x0678
name: PathMessage0678
direction: S2C
client_functions:
  read: FUN_14007a280
  sub_read: FUN_14007a040
  dispatcher: 0x1403ecf91
  handler: FUN_1403cb8e0
status: verified
date: 2026-11-18
---

# 0x0678 PathMessage0678 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x00`) `[code][table]` |
| 1 | struct | SoldierHoldoutUnit | `unit_entry` | 64-bit `(unit_id, kind)` pair (`+0x04..+0x0b`, `FUN_14007a040`: `0` defend, `1` auxiliary, `2` escaping; see [SoldierHoldoutUnit](_STRUCTS.md#soldierholdoutunit)) `[code]` |
| 2 | 32 | f32 | `max_health` | Role health maximum (`+0x0c`, `FUN_14006c1c0`) `[code]` |

The handler inserts the key pair into the same status `+0x28` set
as [0x067B](0x067B-PathMessage067B.md) at `0x1403cb92e` `[code]`.
Kind `0` writes the float to status `+0x1C`, kind `1` to `+0x20` `[code]`.
Other values still enter the pair in the set, but do not update a
maximum here `[code]`. It then emits `UpdateSoldierBuild` at `0x1403cb96d` `[code]`.
The same pair is removed by [0x067A](0x067A-PathMessage067A.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c3de`, `FUN_14007a280`, `FUN_14007a040`, `FUN_1403cb8e0`) matched the fixed 110-bit (`14 + 64 + 32`) layout and handler behavior field-for-field. Promoted `status` from `partial` to `verified`.
