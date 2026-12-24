---
opcode: 0x0717
name: QueueStatus
direction: S2C
client_functions:
  read: FUN_14007ea30
  handlers: FUN_140020ea0 (`character_select`, fires `QueueStatus`); FUN_140045a70 (`realm_select`, accepts and ignores)
status: derived
date: 2026-11-19
---

# 0x0717 QueueStatus (S2C)

Reports realm login queue status via `QueueStatus(nPositionInQueue, nEstimatedWaitInSeconds, bIsGuest)` (`"iib"`) `[code][lua]`.

**Where in the flow:** `character_select` (`FUN_140020ea0`); `realm_select` (`FUN_140045a70`) accepts and ignores it (`return 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `position_a` | first integer argument of `QueueStatus` (`+0x00`): the position in the queue (`Character:OnQueueStatus`) `[code][lua]` |
| 1 | 32 | u32 | `position_b` | second integer argument of `QueueStatus` (`+0x04`): the estimated wait in seconds `[code][lua]` |
| 2 | 1 | bool | `flag` | third boolean argument of `QueueStatus` (`+0x08`): the account is a guest, shown as `GuestOnlyMessage` `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 1815 (`struct_size = 12`, `read = FUN_14007ea30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007ea30`, `FUN_140020ea0`, `FUN_140045a70`) matched `32 + 32 + 1 = 65` bits and `QueueStatus` (`"iib"`) field-for-field. The arguments' names are those of the stock `Character:OnQueueStatus`.
