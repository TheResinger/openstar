---
opcode: 0x07A1
name: RealmJoinRedirect
direction: S2C
client_functions:
  read: FUN_1400a2110 (nested FUN_1400a8900, FUN_1400a8980)
  dispatcher: FUN_140045a70 (`realm_select`)
  handler: FUN_1400461e0 (state -> 2)
  uses: FUN_140334bb0 (socket address), FUN_140011800 (`realm_name`), FUN_140027900 (`CharacterScreenLib.GetRealmInfo`)
status: derived
date: 2026-11-19
---

# 0x07A1 RealmJoinRedirect (S2C)

After [0x07DF SelectRealm](0x07DF-SelectRealm.md) chooses a realm other than the currently connected one, directs the client to open a new realm connection (`address`) with a fresh 16-byte `session` GUID and realm metadata `[code]`.

**Where in the flow:** `realm_select` -> `realm_auth` (`FUN_1400461e0` connects `param_1 + 0xB8` in state `2`, awaiting `0x0003 ServerHello` -> `FUN_140046340` -> C2S [0x058F SessionAuth](0x058F-SessionAuth.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unknown_0` | 32-bit word (`+0x00`), read by `FUN_1400a2110` and unread by `FUN_1400461e0` (`DAT_140c635f0 + 0x1668` keeps the `realm_token` from `0x03DB`) `[code][unproven]` |
| 1 | struct | Guid16 | `session` | 16-byte session GUID (`+0x04..+0x13`, `FUN_1400a8900` -> `DAT_140c635f0 + 0x1638..+0x1647`, echoed in `0x058F` and hashed for the session cipher) `[code]` |
| 2 | struct | HostPort | `address` | target realm server IPv4 + TCP port (`+0x14` `ip`, `+0x18` `port`, `FUN_1400a8980` -> `FUN_140334bb0`) `[code]` |
| 3 | 1 | bool | `unknown_1c` | 1-bit flag (`+0x1C`), read by `FUN_1400a2110` and unread by `FUN_1400461e0` `[code][unproven]` |
| 4 | str | wstring | `realm_name` | realm display name (`+0x20`, stored at `DAT_140c635f0 + 0x1678` via `FUN_140011800`, exposed as `strName` in `FUN_140027900`) `[code]` |
| 5 | 32 | u32 | `unknown_28` | realm flags stored at `DAT_140c635f0 + 0x1684` (`+0x28`, same slot as `0x03DB` `+0x28`); bit `4` (`0x10`) is exposed as Lua `bFactionRestricted` in `CharacterScreenLib.GetRealmInfo` (`FUN_140027900`), other bits unread `[code][unproven]` |
| 6 | 2 | bits | `unknown_2c` | 2-bit realm PvP type stored at `DAT_140c635f0 + 0x1688` (`+0x2C`, exposed as Lua `nRealmPVPType` in `FUN_140027900`) `[code]` |
| 7 | 21 | bits | `unknown_30` | `LocalizedText.tbl` row ID stored at `DAT_140c635f0 + 0x168C` (`+0x30`); when non-zero, resolved via `FUN_14034bdd0` as Lua `strRealmNote` in `FUN_140027900` `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 1953 (`struct_size = 56`, `read = FUN_1400a2110`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400a2110`, `FUN_1400a8900`, `FUN_1400a8980`, `FUN_140045a70`, `FUN_1400461e0`, `FUN_140046340`, `FUN_140027900`) matched all 8 wire fields bit-for-bit and newly resolved `unknown_28` (`bFactionRestricted` bit `0x10`), `unknown_2c` (`nRealmPVPType`), and `unknown_30` (`LocalizedText.tbl` `strRealmNote`). Kept `status: derived` because `unknown_0`, `unknown_1c`, and the remaining bits of `unknown_28` are unread `[unproven]`.
