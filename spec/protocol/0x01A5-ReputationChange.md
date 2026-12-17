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
date: 2026-12-17
---

# 0x01A5 ReputationChange (S2C)

Applies a signed floating-point `delta` to the player's reputation with one `Faction2.tbl` faction (`world + 0x1B90`) and displays the reputation floater `[code][table]`.

**Where in the flow:** in world — reputation gained or lost from quest completion, kills, or scripted rewards `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `faction_id` | `Faction2.tbl` row ID (`+0x00`, looked up via `FUN_1401ff120`) `[code][table]` |
| 1 | 32 | f32 | `delta` | signed reputation delta added to `entry + 0x24` (`+0x04`, read via `FUN_14006c1c0`; a delta of `0.0f` is ignored outright, `0x1403caefb`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

`FUN_1403cae70` (re-read 2026-12-17) `[code]`:

1. Returns at once with no player (`world + 0x78`), when `faction_id` is the player's base faction (`unit + 0x110`, vtable `+0x18`; 0 without one), or when `delta == 0.0` (`0x1403caefb`). Earlier text said a zero delta created the entry; it does not.
2. The new value is the kept reputation (`world + 0x1b90` tree) plus `delta`; a faction not kept yet is inserted with the faction object's standing (vtable `+0x20`, `FUN_140787690`) plus `delta`.
3. Unless the `Faction2` row is missing, has flag `0x1` or no `localizedTextIdName`, or the value's integer part (`cvttss2si`) is unchanged:
   - `FactionFloater("USiSi": unitPlayer, strMessage, nDelta, strFaction, idFaction)`: text `0x2fff0` (`"$1n $2n ($3n)"`) with the variables `faction` (the name), `delta` (`%.1g` when `|delta| < 1`, else `%.0f`) and `total` (`%d` of the new value); `nDelta` is the delta truncated;
   - a level change (`FUN_1407a2a00`) fires `ReputationLevel("SS": level name, faction name)`; otherwise a positive delta that crosses the level's warning value (`FUN_1407a2aa0`: -20000, -10000, -5000, -2500, 1000, 3500, 7000, 14000, 28000 for levels 1..9) fires `ReputationBoundryWarning("SS": next level's name, faction name)`;
   - the faction's reputation-list entry is rebuilt (`FUN_1403cada0`) and `ReputationChanged("Sif": strFaction, nTotal, fDelta)` fires. `nTotal` is read from the tree node found before the insert, which for a first change is the tree's head node;
   - `FUN_140437a10(.., 0xc4, ..)` (trigger 0xc4).
4. Always after step 2: `world + 0x6f98 = 1` and the communicator's reputation scan (`FUN_14043b4e0` on index `DAT_140c7ccf0`, keyed by `factionIdReputation`) over the rows whose `reputationMin` is above the old value (filter `0x14043db00`).

## Evidence

- Registry entry: opcode 421 (`struct_size = 8`, `read = FUN_14008d430`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008d430`, `FUN_1403ec6a0` at `0x1403ecc0e`, `FUN_1403cae70`, `FUN_1401ff120`, `FUN_1405fccb0`) matched the 46-bit (`14 + f32`) layout and reputation floater / quest-refresh side effects field-for-field. Promoted `status` from `derived` to `verified`.
