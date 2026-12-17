---
opcode: 0x0854
name: CraftState0854
direction: S2C
client_functions:
  read: FUN_1400a46b0
  dispatcher: 0x1403ef310
  handler: FUN_1405e6830
  uses: FUN_14059b2f0, FUN_1405924b0
status: derived
date: 2026-11-18
---

# 0x0854 CraftState0854 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `schematic_id` | Active `TradeSkillSchematic2.tbl` row ID (`+0x00` -> `GetCurrentCraft().nSchematicId`) `[code][table]` |
| 1 | 64 | u64 | `packed_craft_parameters` | Eight low-to-high circuit settings bytes (`+0x08`, `FUN_14006c120`) `[code]` |
| 2 | 32 | u32 | `packed_group_settings` | Low byte and five 3-bit group selectors (`+0x10`) `[code]` |
| 3 | 32 | u32 | `schematic_count` | `GetCurrentCraft().nSchematicCount` (`+0x14`) `[code]` |
| 4 | 32 | u32 | `additive_count` | Coordinate craft `nAdditiveCount` (`+0x18`) `[code]` |
| 5 | 32 | u32 | `additive_list_count` | Scan length `0..5` used by the available-catalysts picker (`+0x1C`, world `+0x1b1c`) `[code]` |
| 6 | 5 x 32 | u32[5] | `additive_ids` | Raw 20 bytes (`FUN_140337160(..., 0x14)`) of used additive `Item2.tbl` IDs (`+0x20..+0x33`) `[code][table]` |
| 7 | 18 | bits | `global_catalyst_item_id` | Coordinate craft `itemGlobalCatalyst` `Item2.tbl` ID; `0` omits (`+0x34`) `[code][table]` |
| 8 | 32 | f32 | `vector_x` | Coordinate craft `fVectorX` (`+0x38`, `FUN_14006c1c0`) `[code]` |
| 9 | 32 | f32 | `vector_y` | Coordinate craft `fVectorY` (`+0x3C`, `FUN_14006c1c0`) `[code]` |
| 10 | 32 | f32 | `discovery_radius_multiplier` | Multiplier on `fRadius` (`+0x40`, `FUN_14006c1c0`) `[code]` |
| 11 | 32 | f32 | `unknown_44` | Stored in `world+0x1B2C`, no direct reader found (`+0x44`, `FUN_14006c1c0`) `[code]` |
| 12 | 32 | f32 | `discovery_extent_multiplier` | Multiplier scaling `fDiscoveryDistanceMin` / `fDiscoveryDistanceMax` (`+0x48`, `FUN_14006c1c0`) `[code]` |

`FUN_1405e6830` installs the state before firing `CraftingUpdateCurrent` `[code]`. The raw bytes use the unaligned block codec in [_MACHINERY.md](_MACHINERY.md) `[code]`. The installer copies them as five 32-bit values, without any intervening count or padding `[code]`.

For a nonzero u64, the installer unpacks its eight bytes low to high, storing seven bytes at world+0x1ADC..0x1AE2 and the last as a u32 at +0x1AE4. Zero instead selects seven zero bytes and a final value of one.

For a nonzero first u32, the installer copies its low byte as an integer, then decodes five successive 3-bit selectors starting at bit 8. Selector 0 becomes 0; selectors 1–7 become `1 << (selector - 1)` (`0x1405e68e2`–`0x1405e6924`). The high nine bits are ignored. A zero packed word selects one for the low-byte value and zero for all five masks.

### Circuit input to the stat calculation

The circuit branch copies the packed fields into two contiguous inputs: a 12-byte record (the first eight wire bytes expanded as seven u8 values, one padding byte, then a u32) and five u32 masks. The low byte of the packed u32 is a separate u32, preceding the five masks.

`FUN_1405924b0` edits a local copy of the 12-byte record before computing the display. If the last u32 is 1 and the UI supplies overrides with a mode byte of 1, the function replaces byte 6 from the UI and replaces bytes 0–4 only for the corresponding entries whose circuit table value is 4. Bytes 5 and 7 are not changed by this merge. `FUN_14040bdb0` serializes these local bytes back in the same byte order (offsets 0–6, then the low byte of the u32 at +8); `FUN_14040bdf0` performs the reverse operation.

The calculation receives the masks in their original order (`0x14059b683` → `0x140591a02`). Its five group outputs are the values exposed as `arStats[i].eCraftingGroup` at `0x1405a0c9a`–`0x1405a0cc9`. The low five packed bytes in the companion [0x084F](0x084F-CompleteCraftExtendedRequest.md) request are the UI socket properties plus one; the receiver here makes the same record layout and merges these same five positions. This gives their client role as retained property selections, subject to the circuit table check above. The inputs are selectors for the calculation, so the packet does not carry a final list of five property IDs or calculated budgets.

## Evidence and limits

- `GetCurrentCraft` (`FUN_14059b2f0`) reads the schematic ID and count at `0x14059b3f3` and `0x14059b43d`. For a schematic with the 0x08 flag it calls `FUN_1405a0050`, which exports the coordinates and additive count at `0x1405a00eb`, `0x1405a01f2`, and `0x1405a0518`. For the active schematic, the available-catalysts picker (`GetAvailableCatalysts`, `FUN_14059be70`) reads the list count into both R8D and R10D at `0x14059c074–0x14059c082`, then excludes a matching item ID at `0x14059c089–0x14059c0b7`. Neither comparison clamps the count to the five decoded entries; larger counts make the picker read into the fields that follow the list. The catalyst lookup at `0x1405a0621` is assigned to the Lua key `itemGlobalCatalyst` at `0x1405a0635`.
- For a discovery preview, the radius is the schematic float at +0x58 times the profession modifier for selector 0x11 times the packet float at +0x40. The variant preview repeats the same calculation at `0x14059f34c–0x14059f36d`. The multiply at `0x14059ea14` is assigned to `fRadius` (key at `0x140b20030`).
- The discovery extent is the same schematic float times the profession modifier for selector 0x14 times the packet float at +0x48. The client writes `schematic[+0x50] - extent` as `fDiscoveryDistanceMin` at `0x14059f546` and `schematic[+0x54] + extent` as `fDiscoveryDistanceMax` at `0x14059f602`. The UTF-16 keys are at `0x140b20230` and `0x140b202a0`. CraftingGrid.lua uses both to size the discovery area.
- The installer stores packet +0x44 at profession manager +0x494 (world +0x1B2C) at `0x1405e69b6`. Neither offset has a direct load in the crafting code examined here. This does not rule out an indirect use.
- For profession 22, `GetCurrentCraft` builds `tResult.monCraftingCost` locally: `FUN_1405a1790` looks up the schematic output item, requires item category 33, then truncates `float(Item2 vendor value) * GameFormula(1257).float0` to a signed 64-bit integer. Only a positive result is exposed as `Game.Money`. There is no fee field in this packet for that branch. This proves how the UI value is populated, not that any currency was debited.
- For circuit crafting, the getter copies the nine u32 words at `world+0x1ADC` through `+0x1AFC` into the stat computation at `0x14059b624` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007950b`, `FUN_1400a46b0`, `FUN_1405e6830`, `FUN_14059b2f0`) matched the fixed 545-bit layout and session installer field-for-field. Promoted `status` from `partial` to `derived`; `unknown_44` (`world+0x1B2C`) has no reader in the client.
