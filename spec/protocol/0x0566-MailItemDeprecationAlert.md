---
opcode: 0x0566
name: MailItemDeprecationAlert
direction: S2C
client_functions:
  read: FUN_14008e790
  dispatch: 0x1403ef1fd (in FUN_1403ec6a0)
  handler: FUN_14062a3d0 (calls FUN_140430aa0)
status: derived
date: 2026-11-18
---

# 0x0566 MailItemDeprecationAlert (S2C)

Flags one or more mail messages as system item-deprecation replacement/refund notifications, firing the Lua `ItemDeprecationAlert` event once each corresponding mail header is available in `CMailSystem`.

**Where in the flow:** sent on world entry or during play when the server converts/deprecates obsolete items into mail refunds/replacements. See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `mail_ids` (`+0x00`) |
| 1 | count x 64 | u64[count] | `mail_ids` | raw byte block of `count` little-endian 64-bit mail IDs (`*(+0x08)`, read via `FUN_140337160` over `count * 8` bytes) |

Types: `u32` = 32-bit unsigned integer, LSB first in the stream; `u64[count]` = `count * 8` raw bytes read at the current bit cursor via `FUN_140337160`. Total payload size is **`32 + 64 * count` bits**.

## Behaviour

- **Immediate vs deferred alert (`FUN_14062a3d0` + `FUN_140629c20`):**
  - For each `mail_id` in `mail_ids`:
    - If `mail_id != 0` and `mail_id` is **already** present in `CMailSystem` (`world + 0x6be8` binary search), `FUN_14062a3d0` immediately calls `FUN_140430aa0(*(world + 0x7340), mail_ptr)`, firing Apollo event **`"ItemDeprecationAlert"`** with a single table argument `{ mailAlert = <Game.MailSystem userdata> }`.
    - Otherwise (e.g. `0x0566` arrived before [0x05A3 MailMessages](0x05A3-MailMessages.md)), `FUN_14062a3d0` appends `mail_id` to the pending deprecation queue at `world + 0x6c00` (`CMailSystem + 0x38`, count at `+0x40`). When `0x05A3` subsequently delivers that `mail_id` in `FUN_140629c20`, `FUN_140629c20` matches it against `CMailSystem + 0x38`, fires `"ItemDeprecationAlert"`, and removes the pending entry.
- Normal player/NPC/auction mail never needs `0x0566`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** opcode `0x0566` registration (`0x1400727de..0x14007280d`), `32 + 64 * count` wire layout (`FUN_14008e790`), world dispatch (`0x1403ef1fd` -> `FUN_14062a3d0`), deferred matching in `FUN_140629c20`, and `"ItemDeprecationAlert"` payload `{mailAlert = userdata}` (`FUN_140430aa0`).
- **Unproven from client binary alone:** which patch-migration rules on retail generated `0x0566` mails.

## Evidence

- Registry entry: opcode 1382 (`0x1400727de..0x14007280d`).
- Dispatch entry: world dispatcher case 1382 (`0x1403ef1fd` -> `FUN_14062a3d0`).
- Capture verification is pending.
