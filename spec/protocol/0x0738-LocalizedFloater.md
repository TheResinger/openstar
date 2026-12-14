---
opcode: 0x0738
name: LocalizedFloater
direction: S2C
client_functions:
  read: FUN_140081080 (a jump into FUN_140080f80)
  handler: FUN_140641ae0 (world dispatcher case 0x1403ee6be)
  uses: FUN_1406416d0, event `GenericFloater`
status: verified
date: 2026-11-21
---

# 0x0738 LocalizedFloater (S2C)

Shows a localized string with arguments as floating text in the middle of the player's screen (`GenericFloater`) `[code][lua]`.

**Where in the flow:** in world, any time: a short screen notice for this player only `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | LocalizedMessage | `message` | localized text (`text_id` is a `LocalizedText.tbl` row ID) and its arguments (`+0x00..+0x17`, `FUN_140080f80`; see [LocalizedMessage](_STRUCTS.md#localizedmessage)) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Formats `message` via `FUN_1406416d0` and fires Apollo event `GenericFloater(unitPlayer, strMessage)` (`"US"`), rendered by `FloatText` without a chat line; nothing is shown if `FUN_1406416d0` fails `[code][lua]`.

## Evidence

- Registry entry: opcode 1848 (`struct_size = 24`, `read = FUN_140081080`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140081080`, `FUN_140080f80`, `FUN_1403ec6a0` at `0x1403ee6be`, `FUN_140641ae0`, `FUN_1406416d0`, `FUN_1400b69f0`, `FUN_1400bd6c0`) matched `LocalizedMessage` (including `LocalizedArg.count`) and `GenericFloater(unitPlayer, strMessage)` field-for-field. Promoted to `status: verified`.
