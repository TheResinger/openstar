---
opcode: 0x033D
name: AccountStatus
direction: S2C
client_functions:
  read: FUN_14007e970
  dispatcher: FUN_140020ea0 (`character_select`)
  handler: FUN_1400225e0
  uses: FUN_140027900 (`CharacterScreenLib.GetRealmInfo`), FUN_140024d60 (`SelectCharacter`)
status: verified
date: 2026-11-19
---

# 0x033D AccountStatus (S2C)

Delivers account realm-transfer flags, subscription-expiry state, and remaining game-time hours on the character selection screen `[code]`.

**Where in the flow:** `character_select` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `realm_transfer_flags` | stored at `char_select + 0x214` (`+0x00`); bit `0` (`0x1`) is exposed as Lua `bFreeRealmTransfer` by `CharacterScreenLib.GetRealmInfo` (`FUN_140027900`); fires `RealmTransferFlags` (`""`) `[code]` |
| 1 | 1 | bool | `subscription_expired` | stored at `char_select + 0x21C` (`+0x04`); blocks `SelectCharacter` (`FUN_140024d60`) and fires `SubscriptionExpired` (`""`) when nonzero `[code]` |
| 2 | 32 | f32 | `game_time_hours_remaining` | IEEE 754 float read via `FUN_14006c1c0` (`+0x08`); multiplied by `3.6e10` (100-ns `FILETIME` ticks per hour) and added to `GetSystemTimeAsFileTime()` at `char_select + 0x220`, then fires `GameTimeHoursRemaining` (`""`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 829 (`struct_size = 12`, `read = FUN_14007e970`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007e970`, `FUN_140020ea0`, `FUN_1400225e0`, `FUN_140027900`, `FUN_140024d60`) matched the 65-bit (`32 + 1 + f32`) layout, `bFreeRealmTransfer` flag bit, `FILETIME` deadline calculation, and all three pregame events field-for-field. Promoted `status` from `derived` to `verified`.
