---
opcode: 0x01DA
name: ChatZoneChanged
direction: S2C
client_functions:
  read: FUN_14007c3a0
  dispatcher: 0x1403efd4a
  handler: FUN_140403670
  uses: FUN_14024db80 (`WorldZone.tbl` lookup), FUN_14034bdd0 (`LocalizedText.tbl` lookup)
status: verified
date: 2026-11-19
---

# 0x01DA ChatZoneChanged (S2C)

Updates the chat manager's active `WorldZone.tbl` zone (`mgr + 0xC8`), renaming all zone-scoped channels (`ChatChannel.flags & 0x400`) and firing `ChatZoneChange` `[code][table]`.

**Where in the flow:** in world — when the player's chat zone changes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `zone_id` | `WorldZone.tbl` row ID (`+0x00`, looked up via `FUN_14024db80` on `DAT_140c63718` `"WorldZone"`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Stores `zone_id` at `mgr + 0xC8`, updates the display name of every joined channel whose `ChatChannel.tbl` row has flag `0x400` (`Zone`, `ZonePvP`, `Trade`, language variants) to the `WorldZone.tbl` row's localized name, and fires Apollo event `ChatZoneChange(strZoneName)` (`"S"`) `[code][table]`.

## Evidence

- Registry entry: opcode 474 (`struct_size = 4`, `read = FUN_14007c3a0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c3a0`, `FUN_1403ec6a0` at `0x1403efd4a`, `FUN_140403670`, `FUN_14024db80`) matched the 15-bit `zone_id` layout, confirmed `FUN_14024db80` queries `WorldZone.tbl`, and verified `ChatZoneChange` (`"S"`) field-for-field. Promoted `status` from `derived` to `verified`.
