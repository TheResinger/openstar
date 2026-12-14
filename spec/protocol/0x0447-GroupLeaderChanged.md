---
opcode: 0x0447
name: GroupLeaderChanged
direction: S2C
client_functions:
  read: FUN_140083ac0 (nested FUN_1400852f0)
  dispatcher: 0x1403f0630
  handler: FUN_1406031d0
status: derived
date: 2026-11-19
---

# 0x0447 GroupLeaderChanged (S2C)

Updates the leader of `group_id` to `leader`, refreshes per-member `bIsLeader` flags (`member + 0x130`), and fires `Group_MemberPromoted(strName, bSelf)` ([_GROUPS.md](_GROUPS.md)) `[code]`.

**Where in the flow:** in world — broadcast after C2S `0x0446 GroupPromote` or automatic leadership transfer `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | 32 | u32 | `unknown_8` | 32-bit field (`+0x08`), read by `FUN_140083ac0` (`FUN_14006c090(..., 0x20)`) but unread by `FUN_1406031d0` `[code][unproven]` |
| 2 | struct | ItemCharacterIdentity | `leader` | new leader `(realm_id, character_id)` (`+0x10..+0x1F`, `FUN_1400852f0` -> `group + 0x10/+0x18`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- `FUN_1406031d0` updates `group + 0x10/+0x18` and each member row's leader marker (`member + 0x130`); when `group_id` is the primary group (`mgr + 0x40`), it fires Apollo event `Group_MemberPromoted(strName, bSelf)` (`"Sb"`) `[code]`.

## Evidence

- Registry entry: opcode 1095 (`struct_size = 32`, `read = FUN_140083ac0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140083ac0`, `FUN_1400852f0`, `FUN_1403ec6a0` at `0x1403f0630`, `FUN_1406031d0`) matched `group_id` + `unknown_8` + `leader` and `Group_MemberPromoted` field-for-field and expanded the compact stub into the standard table format with `evidence/0x0447/notes.md`. Kept `status: derived` because `unknown_8` (`+0x08`) is unread by `FUN_1406031d0` `[unproven]`.
