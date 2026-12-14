---
opcode: 0x0508
name: HousingPlugCatalog
direction: S2C
client_functions:
  read: FUN_14009e7f0
  entry: FUN_14008bf00
  dispatcher: 0x1403efe34
  handler: FUN_1404bb220
  uses: FUN_1407333a0, FUN_1406a6c80
status: derived
date: 2026-11-18
---

# 0x0508 HousingPlugCatalog (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of `HousingPlugCatalogEntry` records (`+0x00`) |
| 1 | count x struct | HousingPlugCatalogEntry[count] | `entries` | 160-bit catalog records (`*(+0x08)`, `FUN_14008bf00`, 24-byte in-memory stride; see [HousingPlugCatalogEntry](_STRUCTS.md#housingplugcatalogentry)) |
| 2 | 2 | bits | `selector` | Catalog selector (`+0x10`; `FUN_1404bb220` processes only `selector == 0`) |

The ordinary landscape shop requests this catalog with
[0x0525](0x0525-RequestPlugCatalog.md), kind `0`. The response handler
at `0x1404bb22f` ignores nonzero selectors. For `selector == 0`, it replaces
the shared housing manager list at `+0xF0` (even if `count == 0`)
and fires `HousingVendorListRecieved` at `0x1404bb2d9` (literal spelling).

`HousingLib.GetVendorList()` (`FUN_1407333a0`) reads `plug_item_id` (`+0x08`) at `0x1407334a6`, resolves each row in `HousingPlugItem.tbl` (`0x140a6a980`), and builds Lua tables via `FUN_1406a6c80`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400775aa`, `FUN_14009e7f0`, `FUN_14008bf00`, `FUN_1404bb220`) matched the `32 + count * 160 + 2` bit layout field-for-field. Set `status: derived` because `unknown_0`, `unknown_c`, `unknown_10`, and nonzero `selector` values are unread in the client binary.
