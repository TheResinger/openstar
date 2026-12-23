---
opcode: 0x088A
name: UnitMiniMapMarkerChanged
direction: S2C
client_functions:
  read: FUN_14007ad00
  dispatcher: 0x1403ede16
  uses: FUN_14047a890, FUN_140217440, FUN_1406586f0
status: verified
date: 2026-11-18
---

# 0x088A UnitMiniMapMarkerChanged (S2C)

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | ID of an existing world unit (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 14 | bits | `minimap_marker_id` | Explicit `MiniMapMarker.tbl` row ID; `0` clears the override (`+0x04` -> `unit+0x360C`) `[code][table]` |

The client reader takes 32 bits at `0x14007ad25` and 14 at `0x14007ad37` `[code]`. The world handler at `0x1403ede16` resolves the unit, writes `packet+4` to `unit+0x360C` at `0x1403ede3a` and fires `UnitMiniMapMarkerChanged` `[code]`. The MiniMap addon listens for the event and rereads the unit's markers `[lua]`.

This updates the same field initialized by [0x0262](0x0262-RegisterWorldUnit.md) `[code]`. `FUN_14047a890` returns a nonzero override directly; with zero, it can resolve a marker through the creature's harvesting data (`TradeskillHarvestingInfo.tbl`) and the player's learned profession `[code][table]`. The Lua getter (`Unit:GetMiniMapMarkers`, `FUN_1406586f0`) passes the selected ID to `FUN_140217440`, whose descriptor at `0x140a6b710` names the `MiniMapMarker` table `[code][table]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007545f`, `FUN_14007ad00`, `0x1403ede16`, `FUN_14047a890`, `FUN_1406586f0`, `MiniMapMarker.tbl`) matched the fixed 46-bit (`32 + 14`) layout and marker resolution field-for-field. Promoted `status` from `derived` to `verified`.
