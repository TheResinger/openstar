---
opcode: 0x0851
name: CraftItemExtendedRequest
direction: C2S
client_functions:
  write: FUN_1400a5a70
  sub_write: FUN_14007d4a0
  size: FUN_140099e80
  sender: FUN_1405a1970
  uses: FUN_1403a0d20, FUN_140244280
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x0851 CraftItemExtendedRequest (C2S)

Starts a craft for a profession with flag `0x08` in the profession record at `+0x10`, provided the schematic does not select the cast-backed path `[code]`. This is the client path used by the coordinate crafting addon when it calls `CraftingLib.CraftItem(schematic, catalyst)` `[code][lua]`. The catalyst is optional; choosing none still uses this packet for the same profession `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CraftItemHeader | `base` | 128-bit `(cast_token, station_unit_id, schematic_id, craft_count)` header as in [0x0852](0x0852-CraftItemRequest.md); `cast_token == 0` on this direct path (`+0x00..+0x0F`, `FUN_14007d4a0`; see [CraftItemHeader](_STRUCTS.md#craftitemheader)) `[code]` |
| 1 | 18 | bits | `global_catalyst_item_id` | `Item2.tbl` row ID of the optional catalyst in Lua argument 2; `0` if absent (`+0x10`) `[code][table]` |

`CraftingGrid.lua` passes the selected item from the global catalyst picker as argument 2 `[lua]`. The native sender parses it at `0x1405a1c88`–`0x1405a1ca0`, checks its global catalyst record against the profession and schematic, and checks the quantity held `[code]`. It copies the first u32 of the item descriptor at `0x1405a1d0b`–`0x1405a1d0d`, the same `Item2` ID used for its quantity lookup at `0x1405a1cf2` `[code][table]`. Sent through `FUN_1403f4900` at `0x1405a1d86` `[code]`. The writer emits the base and then reads the 18-bit field at packet `+0x10` `[code]`. The server shows the accepted catalyst in [0x0854](0x0854-CraftState0854.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079a37`, `FUN_1400a5a70`, `FUN_14007d4a0`, `FUN_140099e80`, `FUN_1405a1970`) matched the fixed 146-bit (`128 + 18`) layout and sender validation field-for-field. Promoted `status` from `derived` to `verified`.
