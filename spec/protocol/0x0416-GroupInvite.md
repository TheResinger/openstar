---
opcode: 0x0416
name: GroupInvite
direction: C2S
client_functions:
  write: FUN_14007e4b0
  size: FUN_14007e420
  sender: FUN_140742950 (`GroupLib.Invite`), FUN_140660130 (`Unit:InviteToGroup`), FUN_14063bbe0 (`/invite`)
status: verified
date: 2026-11-19
---

# 0x0416 GroupInvite (C2S)

Invites a player character to join the local player's group by character name and optional realm name ([_GROUPS.md](_GROUPS.md)). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — `GroupLib.Invite(strName[, strRealm])`, `Unit:InviteToGroup()`, or `/invite` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `name` | target character name (`+0x00`, `FUN_140336040`; nothing is sent when empty) `[code]` |
| 1 | str | wstring | `realm` | target realm name (`+0x08`, `FUN_140336040`; second argument of `GroupLib.Invite`, else empty string `DAT_1409f3bb4`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- There is no invite-by-identity C2S message: `Unit:InviteToGroup()` (`FUN_140660130`) and `/invite` (`FUN_14063bbe0`) send the target unit's character name with an empty `realm` `[code]`.
- The same writer (`FUN_14007e4b0`) serves `0x0422 GroupJoinRequest` `[code]`.

## Evidence

- Registry entry: opcode 1046 (`struct_size = 16`, `size = FUN_14007e420`, `write = FUN_14007e4b0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007e420`, `FUN_14007e4b0`, `FUN_1403f4900`, `FUN_140742950`, `FUN_140660130`, `FUN_14063bbe0`) matched both `wstring` fields (`name`, `realm`), selector `3`, and all three senders field-for-field and expanded the compact stub into the standard table format with `evidence/0x0416/notes.md`. Promoted to `status: verified`.
