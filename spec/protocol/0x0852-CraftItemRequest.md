---
opcode: 0x0852
name: CraftItemRequest
direction: C2S
client_functions:
  write: FUN_14007d4a0
  size: FUN_14007d490
  sender: FUN_1405a1970, FUN_140399630
  uses: FUN_1403a0d20
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x0852 CraftItemRequest (C2S)

Starts a craft through `CraftingLib.CraftItem` `[code]`. Both native paths use this body, including the cast-backed Runecrafting path `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `cast_token` | `0` for the direct send; cast context `+0x60` for the cast-backed send (`+0x00`) `[code]` |
| 1 | 32 | u32 | `station_unit_id` | Active interaction unit ID returned by `FUN_1403a0d20` for the schematic's station type (`+0x04`) `[code]` |
| 2 | 32 | u32 | `schematic_id` | `TradeSkillSchematic2.tbl` row ID from Lua argument 1 (`+0x08`) `[code][table]` |
| 3 | 32 | u32 | `craft_count` | Optional Lua craft count, default `1` (`+0x0C`; argument 2, or argument 3 when the profession uses the catalyst argument) `[code]` |

`FUN_1405a1970` zeros the packet at `0x1405a1b31`, writes the station, schematic and count at `0x1405a1b67`–`0x1405a1b7c` and sends directly at `0x1405a1d86` `[code]`. It first checks the station and materials; if the schematic has flag `0x08` or profession ID `22`, it takes the cast-backed path instead `[code]`. `FUN_140399630` performs the local spell check, copies the token at `0x140399709`–`0x14039970f`, refreshes the station, and sends at `0x140399751` `[code]`. The station types (`0x4F` for profession `22`, `0x57` when schematic flag `0x04` is set and tier `+0x1C == 0`, else `0x2C`) match [0x0850](0x0850-CompleteCraftRequest.md) `[code]`.

The direct path sends [0x0851](0x0851-CraftItemExtendedRequest.md) instead if the profession uses a catalyst argument `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079a00`, `FUN_14007d4a0`, `FUN_14007d490`, `FUN_1405a1970`, `FUN_140399630`) matched the fixed 128-bit (`4 x 32`) layout and both sender paths field-for-field. Promoted `status` from `derived` to `verified`.
