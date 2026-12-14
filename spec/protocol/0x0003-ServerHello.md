---
opcode: 0x0003
name: ServerHello
direction: S2C
client_functions:
  read: FUN_1400a9140
  write: FUN_1400a8e10
  size: FUN_1400a8e00
  handlers: FUN_140037b70 (login), FUN_140038120 (realm from login), FUN_140046340 (realm from realm select)
status: derived
date: 2026-11-19
---

# 0x0003 ServerHello (S2C)

First message on login and realm connections (`login` and `realm_auth` states) `[code]`. The client checks `build` and `message_table_hash`, then answers with [0x0592](0x0592-LoginRequest.md) on a login connection (`FUN_140037b70` -> `FUN_14003a620`) or [0x058F](0x058F-SessionAuth.md) on a realm connection (`FUN_140038120`, `FUN_140046340`) `[code]`. World entry reuses the existing realm connection without a new `0x0003` (`_MACHINERY.md`) `[code]`.

**Where in the flow:** `login` and `realm_auth` — bare unencrypted first message after TCP connect `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `build` | client build (`+0x00`); `FUN_140037b70`, `FUN_140038120`, and `FUN_140046340` require `0x3EAA` (`16042`) and log `"Client(%d) Auth(%d) versions do not match"` otherwise `[code]` |
| 1 | 32 | u32 | `realm_id` | realm ID (`+0x04`); `FUN_140038120` and `FUN_140046340` store `msg+0x04` at `DAT_140c635f0 + 0x1680` when the hello arrives from a realm server (`FUN_140037b70` ignores it on login) `[code]` |
| 2 | 32 | u32 | `unknown_8` | unread by client handlers (`+0x08`) `[code][unproven]` |
| 3 | 32 | u32 | `unknown_c` | unread by client handlers (`+0x0C`) `[code][unproven]` |
| 4 | 64 | u64 | `unknown_10` | unread by client handlers (`+0x10`) `[code][unproven]` |
| 5 | 16 | u16 | `unknown_18` | unread by client handlers (`+0x18`) `[code][unproven]` |
| 6 | 5 | bits | `unknown_1c` | unread by client handlers (`+0x1C`) `[code][unproven]` |
| 7 | 32 | u32 | `message_table_hash` | registered message-table hash (`+0x20`); all three handlers require `0x097998A0` (`DAT_140c635f0` / `FUN_1400a8190`) and log `"Client(0x%8X) Auth(0x%8X) messages do not match"` otherwise `[code]` |
| 8 | 32 | u32 | `unknown_24` | unread by client handlers (`+0x24`) `[code][unproven]` |
| 9 | 64 | u64 | `unknown_28` | unread by client handlers (`+0x28`) `[code][unproven]` |
| 10 | 32 | u32 | `unknown_30` | unread by client handlers (`+0x30`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Evidence

- Registry entry: opcode 3 (`struct_size = 56`, `size = FUN_1400a8e00`, `write = FUN_1400a8e10`, `read = FUN_1400a9140`), from `FUN_14006c290` at `0x140079fb3` `[code]`.
- Registered with `size` (`0x185 = 389` bits) and `write` (`FUN_1400a8e10`) too, though no client send site exists `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079fb3`, `FUN_1400a8e00`, `FUN_1400a8e10`, `FUN_1400a9140`, `FUN_140037b70`, `FUN_140038120`, `FUN_140046340`) matched the 389-bit (`32 + 32 + 32 + 32 + 64 + 16 + 5 + 32 + 32 + 64 + 32`) wire layout and all handler checks (`build == 0x3EAA`, `message_table_hash == 0x097998A0`, `realm_id` stored at `+0x1680`) field-for-field. Clarified that world entry reuses the realm connection without a third hello. Kept `status: derived` because the eight `unknown_*` fields are unread by all client handlers `[unproven]`.
