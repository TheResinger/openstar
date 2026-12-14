---
opcode: 0x0689
name: PendingWorldRemovalWarning
direction: S2C
client_functions:
  read: FUN_14007fdc0
  dispatcher: 0x1403f0bcb
  handler: FUN_1403c85c0
  uses: FUN_1403c8690
status: verified
date: 2026-11-18
---

# 0x0689 PendingWorldRemovalWarning (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 3 | bits | `reason` | `GameLib.WorldRemovalReason` `0..3` (`+0x00`: `0` `GroupMembership`, `1` `KickedFromCommunity`, `2` `CommunityDisband`, `3` `LeftCommunity`) `[code]` |

A single 3-bit unsigned reason `[code]`. The client passes it to Lua `PendingWorldRemovalWarning` at `0x1403c8658..0x1403c8684` `[code]`. It is not the time `[code]`. Before firing the event, the handler arms the timer at `world+0x6768` using `GameFormula` `1123` (`0x463`), with a `30,000` ms fallback at `0x1403c8607` `[code][table]`. The final client table also sets `dataint0 = 30000` for row `1123`, so its stock duration is 30 seconds `[table]`. On expiry, callback `FUN_1403c8690` clears the timer and fires the cancellation event `[code]`.

| Reason | Client enum |
|---|---|
| 0 | `GroupMembership` |
| 1 | `KickedFromCommunity` |
| 2 | `CommunityDisband` |
| 3 | `LeftCommunity` |

The native registration call at `0x14070c850` supplies exactly four
entries from `0x140c34100` to `GameLib.WorldRemovalReason`.
`InstanceSettings.lua:193` switches on these values to choose the
warning and button captions. To start the countdown when a player
loses group membership in an instance, send reason 0. The UI retrieves
seconds remaining separately via `GetPendingRemovalWarningRemaining`.
`InstanceSettings:OnPendingRemovalTimer` only subtracts one and
updates the label. At native expiry, `0x1403c8690` clears the
timer and emits `PendingWorldRemovalCancel`; that callback does
not send an exit request or move the character. An implementation
therefore needs a server deadline and a separate
[world change](0x00AD-WorldEntryPrepare.md) when expelling the
player. Use [0x0687](0x0687-CancelPendingWorldRemoval0687.md) or
[0x0688](0x0688-CancelPendingWorldRemoval0688.md) to dismiss the
warning early when removal is canceled.

The warning and cancellation are independent of the manual client
[leave request](0x057C-LeavePendingRemovalInstance.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078ac2`, `FUN_14007fdc0`, `FUN_1403c85c0`, `0x140c34100`, `GameFormula.tbl` row `1123`) matched the fixed 3-bit layout, `WorldRemovalReason` enum, and 30-second timer setup field-for-field. Promoted `status` from `derived` to `verified`.
