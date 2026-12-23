---
opcode: 0x06BC
name: PathInitialization
direction: S2C
client_functions:
  read: FUN_14008d480
  dispatcher: 0x1403ecc9b
  handler: FUN_1404927d0
  uses: FUN_14056e070, FUN_1405b3a80
status: verified
date: 2026-11-18
---

# 0x06BC PathInitialization (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `active_path` | Active path index `0..3` (`0` `Soldier`, `1` `Settler`, `2` `Scientist`, `3` `Explorer`, `+0x00`) `[code]` |
| 1 | 4 x 32 | u32[4] | `path_xp` | Raw 16 bytes (`FUN_140337160(..., 0x10)`) of path XP totals in path-index order (`+0x04..+0x13` -> `mgr+0x10..+0x1F`) `[code]` |
| 2 | 4 | bits | `unlocked_path_mask` | Unlocked path bitmask (`FUN_14006be30(..., 4)`, bit `n` = path `n`, `+0x14` -> `mgr+0x0C`) `[code]` |
| 3 | 32 | f32 | `last_change_offset_days` | Offset of last path change from the current wall clock, in days (`+0x18`, `FUN_14006c1c0` -> `mgr+0x30`) `[code]` |

The dispatcher's case (`0x1403ecc9b`) runs only with a player unit: it calls `FUN_1404927d0` and then fires Apollo
`SetPlayerPath` (no arguments, `0x1403eccc3`) `[code]`.

The path indexes registered with the client Lua are 0 Soldier,
1 Settler, 2 Scientist, and 3 Explorer (registration sequence
`0x140679fd6–0x14067a0fa`) `[code]`.

Constructor `FUN_14056e070` applies the 3-bit field, then copies
the four u32 values into manager +0x10..+0x1c.
`GetPathXP` reads those words via `0x1406edf0a`. The 4-bit field
is stored at manager +0x0c; `IsPathUnlocked` tests the indicated
bit at `0x1406f1472`.

The final float goes through `FUN_1401e82f0`, which adds whole
and fractional days to the current Windows file time. It uses
864,000,000,000 100-ns ticks per day. The result is stored at
manager +0x30. `GetPathChangeCooldown` reads this timestamp via
`FUN_140527540`, subtracts it from the current file time,
converts the difference to seconds, and compares it with the
GameFormula 2366 duration. The wire field is the relative
**last-change timestamp**, not the displayed time remaining.
Use zero for a change just made, or a negative value for a change in
the past. For a character with no previous change, encode an offset
older than the cooldown; zero starts a new cooldown.

For entry, a sequence consistent with these client dependencies is
`0x06BC` after local-player setup and `0x025E`, then
[0x08B8](0x08B8-UnitPath.md) for the local unit,
[0x06B5](0x06B5-PathEpisodeSnapshot.md) for each episode being loaded,
and [0x06BF](0x06BF-PathCurrentEpisode.md) to select the current one `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071cc2`, `FUN_14008d480`, `0x1403ecc9b`, `FUN_1404927d0`, `FUN_14056e070`) matched the fixed 167-bit (`3 + 128 + 4 + 32`) layout and path-manager initialization field-for-field. Promoted `status` from `partial` to `verified`.
