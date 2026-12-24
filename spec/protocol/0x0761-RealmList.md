---
opcode: 0x0761
name: RealmList
direction: S2C
client_functions:
  read: FUN_1400ac9d0 (nested FUN_1400ac130, FUN_1400abc00, FUN_1400ac590)
  write: FUN_1400ac770
  handler: FUN_140045e30 (`realm_select`, fires `RealmListChanged`); FUN_140020ea0 (`character_select`, ignores)
  uses: FUN_1400a7cf0 (copy entry), FUN_140046790 (`RealmSelectScreenLib.GetRealmList`)
status: derived
date: 2026-11-19
---

# 0x0761 RealmList (S2C)

Delivers the realm directory (`RealmSelectScreenLib.GetRealmList`) and realm broadcast message groups (`RealmSelectScreenLib.GetRealmMessages`, `FUN_140047480`) and fires `RealmListChanged()` `[code]`.

**Where in the flow:** `realm_select` (`FUN_140045a70` -> `FUN_140045e30`); accepted and ignored (`return 0`) in `character_select` (`FUN_140020ea0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `unknown_0` | 64-bit word (`+0x00`, read via `FUN_14006c120` and unread by `FUN_140045e30`) `[code][unproven]` |
| 1 | 32 | u32 | `realm_count` | number of `RealmEntry` records (`+0x08`) `[code]` |
| 2 | realm_count x struct | RealmEntry[realm_count] | `realms` | realm entries (`*(+0x10)`, stride `0x58`, `FUN_1400ac130` -> `FUN_1400a7cf0` -> `FUN_140046790`; see [RealmEntry](_STRUCTS.md#realmentry)) `[code]` |
| 3 | 32 | u32 | `message_count` | number of `RealmMessageGroup` records (`+0x18`) `[code]` |
| 4 | message_count x struct | RealmMessageGroup[message_count] | `messages` | realm message groups (`*(+0x20)`, stride `0x10`, `FUN_1400ac590`; see [RealmMessageGroup](_STRUCTS.md#realmmessagegroup)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 1889 (`struct_size = 40`, `size = FUN_1400ac660`, `write = FUN_1400ac770`, `read = FUN_1400ac9d0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400ac9d0`, `FUN_1400ac130`, `FUN_1400abc00`, `FUN_1400ac590`, `FUN_140045e30`, `FUN_1400a7cf0`, `FUN_140046790`) matched all 5 top-level wire fields and all nested struct widths field-for-field, newly resolved `RealmEntry.unknown_10..unknown_20` (`strNote`, `bFactionRestricted`, `nRealmPVPType`, `nRealmStatus`, `nPopulation`) and `RealmNote.unknown_4` (`nCount`), and corrected `RealmNote.text` (`strLastPlayed`, not `strNote`) in `protocol/_STRUCTS.md`. Kept `status: derived` because `unknown_0` and several `RealmEntry` / `RealmNote` / `RealmMessageGroup` fields remain unread `[unproven]`.
