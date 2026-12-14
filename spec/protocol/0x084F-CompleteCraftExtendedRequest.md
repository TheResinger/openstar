---
opcode: 0x084F
name: CompleteCraftExtendedRequest
direction: C2S
client_functions:
  write: FUN_1400a5d70
  sub_write: FUN_1400a5b50
  size: FUN_1400a5d50
  sender: FUN_140399780
  uses: FUN_1405a1ee0, FUN_14059d660, FUN_14059bb60
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x084F CompleteCraftExtendedRequest (C2S)

Sent by the socket branch of `CraftingLib.CompleteCraft(socketInfo)` for a profession with flag `0x04` (`0x14059bbb1`–`0x14059bbb9`) `[code]`. It encodes parameters from the player's socket settings `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | CraftingCastHeader | `base` | 96-bit `(cast_token, station_unit_id, schematic_id)` header as in [0x0850](0x0850-CompleteCraftRequest.md) (`+0x00..+0x0B`, `FUN_1400a5b50`; see [CraftingCastHeader](_STRUCTS.md#craftingcastheader)) `[code]` |
| 1 | 64 | u64 | `packed_socket_properties` | Low five bytes are `(eProperty + 1) & 0xff` per supplied slot; byte 7 is `1` for this sender (`+0x10`, `FUN_14006be90`) `[code]` |
| 2 | 18 | bits | `power_core_item_id` | `Item2.tbl` row ID for Lua `itemPowerCore`; `0` if absent (`+0x18`) `[code][table]` |
| 3 | 32 | s32 | `ap_sp_split_delta` | Signed Lua `nApSpSplitDelta`, truncated to integer (`+0x1C`, `FUN_14006bce0(..., 0x20)`) `[code]` |
| 4 | 3 | bits | `socket_count` | Number of charge-delta slots (`5` in `FUN_1405a1ee0`, `+0x20`) `[code]` |
| 5 | socket_count x 32 | u32[socket_count] | `charge_deltas` | Raw `socket_count * 4` bytes (`FUN_1403370d0`) of two's-complement signed `s32` `arStats[i].nChargeDelta` values (`+0x28`; unset slots `0`) `[code]` |

Read from the code: `FUN_14059d660` parses the Lua settings. It stores the split delta at +0x00 (`0x14059d857`), deltas at +0x04 (`0x14059ddbf`), the property bytes at +0x18 (`0x14059de7e`), and the power core Item2 ID at +0x24 (`0x14059d9b8`). `FUN_1405a1ee0` moves these values into the outbound message at `0x1405a1ff7`–`0x1405a2043`. The writer consumes the fields at +0x10, +0x18, +0x1C, +0x20 and +0x28 after writing the base; the byte span at +0x28 is copied with the unaligned block codec in [_MACHINERY.md](_MACHINERY.md).

**Power core identity:** The Lua item goes through `FUN_140410680` → `FUN_1404109e0`. For a real item, `FUN_140413520` reads the item object's Item2 pointer at +0x40 (`0x140413560`) and passes it to `FUN_140412470`, which stores it at working record +0x08 (`0x14041249c`). The parser loads that pointer at `0x14059d9ad` and copies the row's first u32 at `0x14059d9b6`. The +0x40 pointer is the Item2 row set by the [ItemRecord](_STRUCTS.md#itemrecord) constructor; the instance GUID is at +0x18 and is not read here.

The current sender starts with zeroed settings before Lua parsing: property bytes for unsupplied slots are zero, and bytes 5 and 6 of the packed value stay zero in this path `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079aa5`, `FUN_1400a5d70`, `FUN_1400a5b50`, `FUN_1400a5d50`, `FUN_140399780`, `FUN_1405a1ee0`, `FUN_14059d660`) matched the `213 + socket_count * 32` bit layout and Lua packing logic field-for-field. Promoted `status` from `derived` to `verified`.
