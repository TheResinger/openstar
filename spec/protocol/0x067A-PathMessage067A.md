---
opcode: 0x067A
name: PathMessage067A
direction: S2C
client_functions:
  read: FUN_14007a2e0
  sub_read: FUN_14007a040
  dispatcher: 0x1403ecfa3
  uses: FUN_140617e50
status: verified
date: 2026-11-18
---

# 0x067A PathMessage067A (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `event_id` | `PathSoldierEvent.tbl` holdout event ID (`+0x00`) `[code][table]` |
| 1 | struct | SoldierHoldoutUnit | `unit_entry` | 64-bit `(unit_id, kind)` pair (`+0x04..+0x0b`, `FUN_14007a040`: `0` defend, `1` auxiliary, `2` escaping; see [SoldierHoldoutUnit](_STRUCTS.md#soldierholdoutunit)) `[code]` |

The dispatcher looks up the event, then removes the exact (unit ID,
kind) pair from status `+0x28` using `FUN_140617e50` at
`0x1403ecfd5` `[code]`. It emits `UpdateSoldierBuild` afterward `[code]`. This is the
removal counterpart to [0x0678](0x0678-PathMessage0678.md); it
does not despawn the world unit or change the stored health maxima `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c40f`, `FUN_14007a2e0`, `FUN_14007a040`, `0x1403ecfa3`, `FUN_140617e50`) matched the fixed 78-bit (`14 + 64`) layout and removal behavior field-for-field. Promoted `status` from `partial` to `verified`.
