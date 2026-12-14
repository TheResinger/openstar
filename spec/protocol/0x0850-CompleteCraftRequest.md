---
opcode: 0x0850
name: CompleteCraftRequest
direction: C2S
client_functions:
  write: FUN_1400a5b50
  size: FUN_14007d0b0
  sender: FUN_140399780
  uses: FUN_1405a1df0, FUN_14059bb60, FUN_1403a0d20
  send: FUN_1403f4900
status: derived
date: 2026-11-18
---

# 0x0850 CompleteCraftRequest (C2S)

Sent by the no-socket completion branch of `CraftingLib.CompleteCraft` `[code]`. The Lua dispatcher uses this branch when the profession flags contain `0x08` and do not contain `0x04` (`0x14059bbac`–`0x14059bbc5`) `[code]`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `cast_token` | Cast context ID at `+0x60` after the local cast check (`+0x00`, copied at `0x14039985d`–`0x140399863`) `[code]` |
| 1 | 32 | u32 | `station_unit_id` | Active interaction unit ID returned by `FUN_1403a0d20` (`+0x04`, copied at `0x14039989a`) `[code]` |
| 2 | 32 | u32 | `schematic_id` | Active `TradeSkillSchematic2.tbl` row ID from `world+0x1AD0` (`+0x08`, copied at `0x1405a1e8d`) `[code][table]` |

The station lookup in `FUN_140399780` (`0x140399868–0x140399891`) uses interaction type `0x4F` for profession `22` (`*(int *)(schematic + 0x08) == 0x16`), `0x57` for schematics with flag `0x04` and a **zero** tier field at `+0x1C` (`(*(byte *)(schematic + 0x20) & 0x04) != 0 && *(int *)(schematic + 0x1C) == 0`), and `0x2C` otherwise `[code]`. The local craft spell is looked up using `GameFormula` `417`, value at `+0x04` `[code][table]`. A failed station lookup or a rejected local cast check can prevent the request `[code]`.

The shared sender sends [0x084F](0x084F-CompleteCraftExtendedRequest.md) instead when passed the circuit extension `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079a6e`, `FUN_1400a5b50`, `FUN_14007d0b0`, `FUN_140399780`, `FUN_1405a1df0`) matched the fixed 96-bit (`32 + 32 + 32`) wire layout field-for-field and corrected the `0x57` station-type condition (`*(int *)(schematic + 0x1C) == 0`, not nonzero). Kept `status: derived` per standing rule because an error in the station-selection rule was corrected in place.
