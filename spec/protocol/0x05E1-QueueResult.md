---
opcode: 0x05E1
name: QueueResult
direction: S2C
client_functions:
  read: FUN_1400998c0
  dispatcher: 0x1403ef9d0
  handler: FUN_1405c3d30
  uses: FUN_1405c0760, FUN_1405c42c0
status: derived
date: 2026-11-18
---

# 0x05E1 QueueResult (S2C)

Delivers a matchmaking / vote-kick / surrender result code and state-transition code.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `result` | `MatchMakingLib.MatchQueueResult` (`0..51`) (`+0x00`) |
| 1 | 4 | bits | `update_code` | State-transition code passed to `FUN_1405c0760(mgr, update_code, NULL, 16)` (`+0x04`) |

`FUN_1405c3d30` (`0x1403ef9d0`) first invokes `FUN_1405c0760(mgr, update_code, NULL, 16)` (`0x1405c3d58`) — passing `NULL` for the queue-slot snapshot array — so `update_code` is **not** a per-queue selector:

| `update_code` | Effect in `FUN_1405c0760` (`param_3 == NULL`) |
|---|---|
| `1`, `6` | Cancels an active role check (`mgr+0xa4 = 0`) and fires `MatchingRoleCheckCanceled` |
| `2..5`, `7..9` | No-op (use `2` when sending a standalone result with no state reset) |
| `0`, `10..15` | If `mgr+0x10c != 16`, clears the active match (`FUN_1405c1850`, firing `MatchLeft`) and cancels any active role check |

`FUN_1405c3d30` then handles three special `result` values before looking up a localized chat message via `FUN_1405c42c0` (see [_CONTENT-FINDER.md](_CONTENT-FINDER.md) for the full `MatchQueueResult` enum `0..51`):
- `15` (`RemovedByServer`): fires `MatchLeft`
- `22` (`NotConfirmingRole`): clears `mgr+0xa4` and fires `MatchingRoleCheckCanceled`
- `23` (`NotWaitingToAccept`): clears pending ready state (`mgr+0xa4..+0xb8`), stops `mgr+0xc0`, and fires `MatchingCancelPendingGame`

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140076010`, `FUN_1400998c0`, `FUN_1405c3d30`, `FUN_1405c0760`) confirmed the `6 + 4` bit layout and corrected field 1's meaning in place: `FUN_1405c3d30` passes `+0x04` as the 4-bit transition code `param_2` to `FUN_1405c0760(mgr, update_code, NULL, 16)` (not a queue selector; sending `0` when in a match erases the active match). Kept `status: derived`.
