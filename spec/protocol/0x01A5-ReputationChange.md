---
opcode: 0x01A5
name: ReputationChange
direction: S2C
client_functions:
  read: FUN_14008d430
  dispatcher: 0x1403ecc0e
  handler: FUN_1403cae70
  uses: FUN_1401ff120 (`Faction2.tbl` lookup), FUN_1405fccb0 (quest refresh)
status: verified
date: 2026-11-19
---

# 0x01A5 ReputationChange (S2C)

Applies a signed floating-point `delta` to the player's reputation with one `Faction2.tbl` faction (`world + 0x1B90`) and displays the reputation floater `[code][table]`.

**Where in the flow:** in world — reputation gained or lost from quest completion, kills, or scripted rewards `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `faction_id` | `Faction2.tbl` row ID (`+0x00`, looked up via `FUN_1401ff120`) `[code][table]` |
| 1 | 32 | f32 | `delta` | signed reputation delta added to `entry + 0x24` (`+0x04`, read via `FUN_14006c1c0`; `0.0f` creates/initializes the faction entry without firing floaters) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Fires `FactionFloater(unitPlayer, strMessage, nDelta, strFaction, idFaction)`, `ReputationChanged(...)`, and on standing-level crossings `ReputationLevel` or `ReputationBoundryWarning` `[code]`.
- Calls `FUN_1405fccb0` to refresh quest availability for reputation-gated quests `[code]`.

## Evidence

- Registry entry: opcode 421 (`struct_size = 8`, `read = FUN_14008d430`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008d430`, `FUN_1403ec6a0` at `0x1403ecc0e`, `FUN_1403cae70`, `FUN_1401ff120`, `FUN_1405fccb0`) matched the 46-bit (`14 + f32`) layout and reputation floater / quest-refresh side effects field-for-field. Promoted `status` from `derived` to `verified`.
