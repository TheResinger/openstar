---
opcode: 0x084A
name: AddCraftingAdditive
direction: C2S
client_functions:
  write: FUN_1400a5f20
  size: FUN_1400a2c90
  sender: FUN_14059b7c0
  uses: FUN_1403a0d20, FUN_140244280
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x084A AddCraftingAdditive (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `station_unit_id` | Active interaction unit ID returned by `FUN_1403a0d20` for the current schematic's station type, as in [0x0850](0x0850-CompleteCraftRequest.md) (`+0x00`) `[code]` |
| 1 | 18 | bits | `additive_item_id` | Additive `Item2.tbl` row ID from Lua argument 1 (`+0x04`) `[code][table]` |
| 2 | 18 | bits | `optional_catalyst_item_id` | Optional trial catalyst `Item2.tbl` row ID from Lua argument 2, or `0` when absent (`+0x08`) `[code][table]` |

The sender builds the record at `0x14059ba93–0x14059bad5`; it reads
argument 2 with the same userdata helper as argument 1 and validates
the optional item before sending `[code]`. The writer reads record offsets 0,
4 and 8 in order `[code]`. The schematic determines the station lookup and is
not sent in this request `[code]`.

### Optional catalyst

The native sender takes the second item's descriptor key at `+0x1C4`
and calls the same lookup (`FUN_140244280`) as the global catalyst
path in [0x0851](0x0851-CraftItemExtendedRequest.md) `[code]`. Both compare the
returned record at `+4` and `+8` against the active schematic's `+8` and
`+0x1C` respectively `[code]`. The additive sender additionally requires at least
one of the five effect selectors at row `+0x0C` to be 1–9 or 14 and checks
that `world+0x1B18 + 1` is below five (`0x14059ba22–0x14059ba88`) `[code]`.

The stock CraftingGrid.lua calls `CraftingLib.AddAdditive(itemData)`
with only one argument, so it sends zero here `[lua]`. The existing global
catalyst picker instead supplies its item when starting a craft, via
[0x0851](0x0851-CraftItemExtendedRequest.md); the server reports that choice in
[0x0854](0x0854-CraftState0854.md) `[code][lua]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079adc`, `FUN_1400a5f20`, `FUN_1400a2c90`, `FUN_14059b7c0`) matched the fixed 68-bit (`32 + 18 + 18`) layout and `Item2.tbl` / catalyst validation field-for-field. Promoted `status` from `partial` to `verified`.
