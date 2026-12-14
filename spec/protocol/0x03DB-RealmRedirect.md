---
opcode: 0x03DB
name: RealmRedirect
direction: S2C
client_functions:
  read: FUN_14007d6a0 (nested FUN_1400a8900)
  dispatcher: FUN_1400370d0 (`login`)
  handler: FUN_140037f30
  uses: FUN_140334bb0 (socket address), FUN_140011800 (`realm_name`), FUN_140027900 (`CharacterScreenLib.GetRealmInfo`)
status: derived
date: 2026-11-19
---

# 0x03DB RealmRedirect (S2C)

Directs the login client to connect to a realm server (`ip:port`), supplying the 16-byte `session` GUID, `realm_token` for `0x058F`, and realm metadata displayed on the character screen `[code]`.

**Where in the flow:** `login` -> `realm_auth` (`FUN_140037f30` opens the realm connection under the startup cipher seed) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `ip` | realm IPv4 address (`+0x00`, passed with `port` to `FUN_140334bb0`) `[code]` |
| 1 | 16 | u16 | `port` | realm TCP port (`+0x04`) `[code]` |
| 2 | struct | Guid16 | `session` | 16-byte session GUID (`+0x08..+0x17`, `FUN_1400a8900` -> `DAT_140c635f0 + 0x1638..+0x1647`); hashed in `FUN_140038120` to derive the session cipher seed and echoed in `0x058F` `[code]` |
| 3 | 32 | u32 | `realm_token` | 32-bit token stored at `DAT_140c635f0 + 0x1668` (`+0x18`) and echoed in `0x058F` `[code]` |
| 4 | str | wstring | `realm_name` | realm display name (`+0x20`, stored at `DAT_140c635f0 + 0x1678` via `FUN_140011800`, exposed as `strName` in `FUN_140027900` and `NetworkStatus` `0x7E105`) `[code]` |
| 5 | 32 | u32 | `unknown_28` | realm flags stored at `DAT_140c635f0 + 0x1684` (`+0x28`, also set from `0x07A1` `+0x28` in `FUN_1400461e0`); bit `4` (`0x10`) is exposed as Lua `bFactionRestricted` in `CharacterScreenLib.GetRealmInfo` (`FUN_140027900`), other bits unread `[code][unproven]` |
| 6 | 2 | bits | `unknown_2c` | 2-bit realm PvP/type enum stored at `DAT_140c635f0 + 0x1688` (`+0x2C`, also set from `0x07A1` `+0x2C` in `FUN_1400461e0`, pushed via `FUN_1400f06f0` in `FUN_140027900` as `nRealmPVPType`) `[code]` |
| 7 | 21 | bits | `unknown_30` | `LocalizedText.tbl` row ID stored at `DAT_140c635f0 + 0x168C` (`+0x30`, also set from `0x07A1` `+0x30` in `FUN_1400461e0`); when nonzero, resolved via `FUN_14034bdd0` as Lua `strRealmNote` in `CharacterScreenLib.GetRealmInfo` (`FUN_140027900`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 987 (`struct_size = 56`, `read = FUN_14007d6a0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d6a0`, `FUN_1400a8900`, `FUN_1400370d0`, `FUN_140037f30`, `FUN_1400461e0`, `FUN_140027900`) matched all 8 wire fields bit-for-bit and newly resolved `unknown_28` (`bFactionRestricted` bit `0x10`), `unknown_2c` (`nRealmPVPType`), and `unknown_30` (`LocalizedText.tbl` `strRealmNote`). Kept `status: derived` because those three fields were newly resolved on this pass and other bits of `unknown_28` remain `[unproven]`.
