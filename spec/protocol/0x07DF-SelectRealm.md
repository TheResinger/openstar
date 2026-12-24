---
opcode: 0x07DF
name: SelectRealm
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_140045b70 (`RealmSelectScreenLib.SelectRealm` via FUN_140047680), FUN_140047730 (`RealmSelectScreenLib.ExitToCharacter`), inside 0x0244
status: verified
date: 2026-11-19
---

# 0x07DF SelectRealm (C2S)

Selects `realm_id` on the realm-list screen. When `realm_id` equals the currently connected realm (`DAT_140c635f0 + 0x1680`), the client immediately installs the character-screen handler (`FUN_140020bc0` -> sends [0x07E0](0x07E0-CharacterListRequest.md)); otherwise it enters state `1` awaiting [0x07A1 RealmJoinRedirect](0x07A1-RealmJoinRedirect.md) `[code]`.

**Where in the flow:** `realm_select` — sent inside `0x0244` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `realm_id` | chosen `RealmEntry.realm_id` (`+0x00`; `FUN_140047730` sends the current `*(u32 *)(DAT_140c635f0 + 0x1680)`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 2015 (`struct_size = 4`, `size = FUN_14007d000`, `write = FUN_14007d010`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007d000`, `FUN_14007d010`, `FUN_140045b70`, `FUN_140047680`, `FUN_140047730`) matched the 32-bit `realm_id` and same-realm vs cross-realm transitions field-for-field and documented the second sender `FUN_140047730` (`ExitToCharacter`). Promoted to `status: verified`.
