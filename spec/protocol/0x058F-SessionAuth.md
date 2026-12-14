---
opcode: 0x058F
name: SessionAuth
direction: C2S
client_functions:
  write: FUN_14007e320 (nested FUN_1400a8780)
  size: FUN_14007e2c0
  senders: FUN_140038120 (after 0x03DB) and FUN_140046340 (after 0x07A1), on realm 0x0003 ServerHello inside 0x0244
status: derived
date: 2026-11-19
---

# 0x058F SessionAuth (C2S)

The client's answer to a realm server's `0x0003 ServerHello`: proves it holds `realm_token` and the 16-byte `session` GUID issued by [0x03DB RealmRedirect](0x03DB-RealmRedirect.md) or [0x07A1 RealmJoinRedirect](0x07A1-RealmJoinRedirect.md) `[code]`.

**Where in the flow:** `realm_auth` — sent inside `0x0244` under the **startup cipher seed** immediately upon receiving `0x0003`; right after transmitting `0x058F`, the client rekeys the connection to the session cipher (`h = 0x718DA9074F2DEB91`; for each of the 16 bytes at `DAT_140c635f0 + 0x1638..+0x1647`, `h = (h + b) * 0xAA7F8EA9`; `FUN_14002a050(conn, h, (h + *(u64 *)(DAT_140c635f0 + 0x1630)) * 0xAA7F8EA9)`) and transitions to the character screen (sending [0x07E0 CharacterListRequest](0x07E0-CharacterListRequest.md) under the new key; see [_CIPHER.md](_CIPHER.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `realm_token` | 32-bit token (`+0x00`, `[RSP + 0x30]` = `*(u32 *)(DAT_140c635f0 + 0x1668)` set from `0x03DB` `+0x18`) `[code]` |
| 1 | struct | Guid16 | `session` | 16-byte session GUID (`+0x04..+0x13`, written by `FUN_1400a8780` from `[RSP + 0x34..0x43]` = `DAT_140c635f0 + 0x1638..+0x1647`, set by `0x03DB` or `0x07A1`) `[code]` |
| 2 | 64 | u64 | `unknown_18` | 64-bit word (`+0x18`, `FUN_1400a7160`); always `0` in both `FUN_140038120` and `FUN_140046340` (`[inferred]` `character_id`) `[code][unproven]` |
| 3 | str | wstring | `account_name` | login account name (`+0x20`, `FUN_140336040`, loaded from `*(wchar_t **)(DAT_140c635f0 + 0x1670)` stored by `FUN_1400114e0` on `0x0591` for `Account.%s.ini`; `realm_name` is at `+0x1678`, not `+0x1670`) `[code]` |
| 4 | 32 | u32 | `constant_3` | 32-bit mode/version word (`+0x28`, `FUN_1400a7110`); always `3` in both `FUN_140038120` and `FUN_140046340` `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Evidence

- Registry entry: opcode 1423 (`struct_size = 48`, `size = FUN_14007e2c0`, `write = FUN_14007e320`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007e2c0`, `FUN_14007e320`, `FUN_1400a8780`, disassembly of `FUN_140038120` at `0x1400381ac..0x1400381e2` and `FUN_140046340` at `0x1400463ac..0x140046409`, `FUN_1400114e0`, `FUN_140011800`) found and corrected **two bugs** in the prior pilot derivation:
1. **Swapped/split wire fields `+0x00..+0x13`:** the prior spec misread Ghidra's little-endian `CONCAT44(*(u32 *)(+0x1638), *(u32 *)(+0x1668))` and placed `session_d0` at `+0x00` and `realm_token` (split into two `u16`s!) inside `Guid16` at `+0x04`. Disassembly confirms `[RSP + 0x30]` (`+0x00`, `u32`) is `DAT_140c635f0 + 0x1668` (`realm_token`) and `[RSP + 0x34..0x43]` (`+0x04..+0x13`) is the contiguous 16-byte `Guid16 session` (`+0x1638..+0x1647`) written by `FUN_1400a8780` `[code]`.
2. **Misidentified string `+0x20` (`DAT_140c635f0 + 0x1670`):** `FUN_1400114e0` stores the login `account_name` (`Account.%s.ini`) at `+0x1670`, whereas `FUN_140011800` stores `realm_name` (`Realm.%s.%s.ini`) at `+0x1678` `[code]`.
Kept `status: derived` because this pass corrected the wire layout and `unknown_18` (`0`) / `constant_3` (`3`) server-side semantics remain `[unproven]`.
