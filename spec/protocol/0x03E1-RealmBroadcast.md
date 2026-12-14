---
opcode: 0x03E1
name: RealmBroadcast
direction: S2C
client_functions:
  read: FUN_1400a3760
  handlers: FUN_140045a70 (`realm_select`), FUN_140020ea0 (`character_select`), world dispatcher case `0x1403ec722` (inline)
  uses: FUN_140003890 (channel `25` `Realm` line)
status: verified
date: 2026-11-19
---

# 0x03E1 RealmBroadcast (S2C)

Delivers a server-wide broadcast message in `realm_select`, `character_select`, and `world` `[code]`.

**Where in the flow:** `realm_select`, `character_select`, and `world` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `tier` | broadcast alert tier (`+0x00`): in `world`, `0` fires `RealmBroadcastTierHigh(text)`, `1` fires `RealmBroadcastTierMedium(text)`, `2` and `3` post to chat channel `25` only; in pregame, passed as second argument of `RealmBroadcast(text, tier)` `[code]` |
| 1 | str | wstring | `text` | broadcast text (`+0x08`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **In `world` (`0x1403ec722`):** fires `RealmBroadcastTierHigh(text)` (`"S"`) for `tier == 0` or `RealmBroadcastTierMedium(text)` (`"S"`) for `tier == 1`, then posts `text` to chat channel `25` (`Realm`) with an empty sender name via `FUN_140003890` for every tier `[code][lua]`.
- **In `realm_select` (`FUN_140045a70`) and `character_select` (`FUN_140020ea0`):** fires `RealmBroadcast(text, tier)` (`"Si"`) `[code]`.

## Evidence

- Registry entry: opcode 993 (`struct_size = 16`, `read = FUN_1400a3760`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a3760`, `FUN_140045a70`, `FUN_140020ea0`, `FUN_1403ec6a0` at `0x1403ec722`, `FUN_140003890`) matched `2 + wstring` and both pregame and world broadcast paths field-for-field. Promoted `status` from `derived` to `verified`.
