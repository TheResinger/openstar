---
opcode: 0x0450
name: GroupMemberRemoved
direction: S2C
client_functions:
  read: FUN_140083790 (nested FUN_1400852f0)
  dispatcher: 0x1403f0580
  handler: FUN_1406027e0
  uses: FUN_1405e2530 (recent-group social list)
status: derived
date: 2026-11-19
---

# 0x0450 GroupMemberRemoved (S2C)

Removes another member (`member`) from `group_id` with `GroupLib.RemoveReason` and fires `Group_Remove(strName, eReason)` ([_GROUPS.md](_GROUPS.md)) `[code]`.

**Where in the flow:** in world — broadcast to remaining group members when a member leaves or is removed; the departing member itself receives [0x042D GroupLeft](0x042D-GroupLeft.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | target 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | 32 | u32 | `unknown_8` | 32-bit field (`+0x08`), read by `FUN_140083790` (`FUN_14006c090(..., 0x20)`) but unread by `FUN_1406027e0` `[code][unproven]` |
| 2 | struct | ItemCharacterIdentity | `member` | removed member `(realm_id, character_id)` (`+0x10..+0x1F`, `FUN_1400852f0`) `[code]` |
| 3 | 4 | bits | `reason` | `GroupLib.RemoveReason` (`+0x20`; see [_GROUPS.md](_GROUPS.md)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are the field's offset in the client's in-memory struct.

## Behaviour

- `FUN_1406027e0` removes `member` from the primary or secondary group roster; on the primary group (`mgr + 0x40`), it updates the recent-group social list (`FUN_1405e2530`) if `member.realm_id` matches the local realm and fires Apollo event `Group_Remove(strName, eReason)` (`"Si"`) `[code]`.

## Evidence

- Registry entry: opcode 1104 (`struct_size = 40`, `read = FUN_140083790`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140083790`, `FUN_1400852f0`, `FUN_1403ec6a0` at `0x1403f0580`, `FUN_1406027e0`) matched all 4 wire fields and `Group_Remove(strName, eReason)` field-for-field, normalized `member` to `ItemCharacterIdentity`, and created `evidence/0x0450/notes.md`. Kept `status: derived` because `unknown_8` (`+0x08`) is unread by `FUN_1406027e0` `[unproven]`.
