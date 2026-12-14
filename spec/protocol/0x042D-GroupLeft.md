---
opcode: 0x042D
name: GroupLeft
direction: S2C
client_functions:
  read: FUN_140084570
  dispatcher: 0x1403f05ac
  handler: FUN_140602ae0
status: verified
date: 2026-11-19
---

# 0x042D GroupLeft (S2C)

Notifies the local player that they are no longer in `group_id` (left, kicked, vote-kicked, or disbanded), destroys the group state, promotes any secondary group, and fires `Group_Left(eReason)` ([_GROUPS.md](_GROUPS.md)) `[code][lua]`.

**Where in the flow:** in world — sent to the departing member (or all members on disband); remaining members receive [0x0450 GroupMemberRemoved](0x0450-GroupMemberRemoved.md) instead `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | departed 64-bit group ID (`+0x00`, matched against primary `mgr + 0x40` or secondary `mgr + 0x48`) `[code]` |
| 1 | 4 | bits | `reason` | `GroupLib.RemoveReason` (`+0x08`: `1` Kicked, `3` Left, `4` Disband, `5` RemovedByServer, `6` VoteKicked, `9` RemovedByServerForPvPFlag; **never send `2` `Disconnected` on `0x042D`**, see Behaviour) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- When `group_id` matches the primary group (`mgr + 0x40`), `FUN_140602ae0` frees it, promotes `mgr + 0x48` into `mgr + 0x40`, stops the ready-check cooldown timer (`mgr + 0x60`), and fires Apollo event `Group_Left(eReason)` (`"i"`). When `group_id` matches the secondary group (`mgr + 0x48`), it silently frees `mgr + 0x48` `[code]`.
- `GroupDisplay.lua` indexes a localized string table by `eReason` that defines only `1`, `3`, `4`, `5`, `6`, and `9`; sending `reason = 2` (`Disconnected`) raises a Lua nil-error `[lua]`.

## Evidence

- Registry entry: opcode 1069 (`struct_size = 16`, `read = FUN_140084570`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084570`, `FUN_1403ec6a0` at `0x1403f05ac`, `FUN_140602ae0`) matched `64 + 4` bits (`group_id`, `reason`) and `Group_Left(eReason)` field-for-field and expanded the compact stub into the standard table format with `evidence/0x042D/notes.md`. Promoted to `status: verified`.
