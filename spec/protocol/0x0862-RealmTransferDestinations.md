---
opcode: 0x0862
name: RealmTransferDestinations
direction: S2C
client_functions:
  read: FUN_1400acc80 (nested FUN_1400ac130, FUN_1400abc00)
  write: FUN_1400acb90 (registered in FUN_1400a8190; unused by client)
  size: FUN_1400acb10
  handler: FUN_140020ea0 -> FUN_1400226c0 (fires TransferDestinationRealmList with Lua keys nRealmId, strName, strNote, nPopulation, nRealmStatus, nCount, strLastPlayed, nRealmPVPType, bFactionRestricted, bIsFree)
status: derived
date: 2026-11-19
---

# 0x0862 RealmTransferDestinations (S2C)

Delivers the list of destination realms a character may transfer to and fires `TransferDestinationRealmList(arRealms)` `[code][lua]`.

**Where in the flow:** `character_select` (`FUN_140020ea0` -> `FUN_1400226c0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of destination realm entries (`+0x00`) `[code]` |
| 1 | count x struct | RealmEntry + 1 bit | `destinations` | each `0x60`-byte entry (`+0x08`) is a [RealmEntry](_STRUCTS.md#realmentry) (`+0x00..+0x57`, `FUN_1400ac130`) followed by `1` bit `is_free` (`+0x58`, `FUN_14006c090(..., 1)`, Lua `bIsFree`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 2146 (`struct_size = 16`, `size = FUN_1400acb10`, `write = FUN_1400acb90`, `read = FUN_1400acc80`), from `FUN_1400a8190` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_1400a8190`, `FUN_1400acb10`, `FUN_1400acb90`, `FUN_1400acc80`, `FUN_1400ac130`, `FUN_1400abc00`, `FUN_140020ea0`, `FUN_1400226c0`) matched `count` and `RealmEntry + 1 bit is_free` field-for-field and documented the `TransferDestinationRealmList` Lua table keys. Kept `status: derived` because several `RealmEntry` / `RealmNote` subfields (`unknown_24`, `unknown_28`, `unknown_50..56`, `RealmNote.unknown_0`, `RealmNote.unknown_10`) remain `[unproven]`.
