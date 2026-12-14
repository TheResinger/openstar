---
opcode: 0x06BB
name: PathMissionUpdate
direction: S2C
client_functions:
  read: FUN_14008d580
  dispatcher: 0x1403eccdb
  handler: FUN_14056f150
  uses: FUN_14056ded0, FUN_14079d700
status: verified
date: 2026-11-18
---

# 0x06BB PathMissionUpdate (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `mission_id` | `PathMission.tbl` row ID (`+0x00`) `[code][table]` |
| 1 | 1 | bool | `completed` | Nonzero when the mission is completed (`+0x04` -> `mission+0x24`) `[code]` |
| 2 | 32 | u32 | `progress` | Type-specific objective progress or checklist bitmask (`+0x08` -> `mission+0x1C`) `[code]` |
| 3 | 32 | u32 | `state_flags` | Type-specific state flags (`+0x0C` -> `mission+0x20`) `[code]` |

`FUN_14056f150` resolves the mission row, finds its existing episode
using the row's `+0x20` key, then looks up the mission in that episode
via `FUN_14056ded0` `[code]`. The update does not create a missing mission `[code]`.
Send the episode snapshot ([0x06B5](0x06B5-PathEpisodeSnapshot.md))
before incremental updates for it `[code]`.

`FUN_14079d700` compares the three state fields against mission
object +0x24, +0x1C and +0x20, respectively. Identical updates are
ignored. Changes to the two words run separate callbacks (object
vtable +0xB8 and +0xC0; the +0xC0 call is at `0x14079d835`).
A changed completion value from zero to one runs the completion
branch at `0x14079d75c`. The outer handler can then emit
`PlayerPathMissionUpdate(mission)` through `FUN_14056b530`, and the
completion path may also emit `PlayerPathRewardAvailable`.

The source-to-object mapping is verified in the final client.
The same two words occur in [0x06B5](0x06B5-PathEpisodeSnapshot.md)
and [0x06BA](0x06BA-PathMissionActivations.md). They are not a
uniform pair of counters.

The native state helper `FUN_14056b410` first returns 4 for a
completed mission. Its jump table at `0x14056b4dc` selects these
branches for unfinished missions:

| Mission type | State-flag consumer | Native result |
|---|---|---|
| Scan (2), ScanChecklist (14) | Bit 0, at `0x14056b455` | 1 if clear, 3 if set |
| Assassinate (4), Demolition (5), Rescue (6), SWAT (7) | Bit 0, at `0x14056b4bb` | 2 if clear, 3 if set |
| ScavengerHunt (13) | Bit 30, at `0x14056b46c` | 2 if clear, 3 if set |
| Holdout (0), PowerMap (18) | Event or mission component state through virtual calls, not these flags | 2 or 3 |
| All other types | No flag test in this helper | 3 |

Those are the native helper's results, including 1 for a hidden
scan; they are not values to copy into the wire flags. The update
callback at `0x14056d956–0x14056d965` also tests bit 1 on the
scan reveal path, separately from the state getter.

The client dispatches `GetNumCompleted` by mission type through the
byte map at `0x14056d308` (indexed by type minus 2) and the branch
table at `0x14056d2e8`:

| Types | Client progress calculation | Branch |
|---|---|---|
| 2, 4, 7, 19, 21, 24 | Direct count getter (+0x40); for Scan (2) the count is displayed against 100 | `0x14056d119` |
| 3, 13, 15, 20, 23, 25, 26, 27 | Checklist count getter (+0x48), used for the number of cleared slots | `0x14056d178` |
| 5, 6 | Direct word when the activation row's +0x10 is zero; otherwise population count | `0x14056d20e` |
| 14 | Checklist count getter × 100 / table checklist count; complete returns 100 | `0x14056d134` |
| 17 | Population count of the direct getter's word, provided the checklist row resolves | `0x14056d25a` |
| 16 | Explored percentage from the exploration object, not the packet progress | `0x14056d193` |
| 18 | Power-map component counter incremented by [0x00F4](0x00F4-PathMessage00F4.md), not the packet progress | `0x14056d2be` |

This is the dispatch for the completed-count getter `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071d55`, `FUN_14008d580`, `FUN_14056f150`, `FUN_14079d700`) matched the fixed 80-bit (`15 + 1 + 32 + 32`) layout and per-mission-type state/progress dispatch field-for-field. Promoted `status` from `partial` to `verified`.
