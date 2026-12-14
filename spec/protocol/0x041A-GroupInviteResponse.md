---
opcode: 0x041A
name: GroupInviteResponse
direction: C2S
client_functions:
  write: FUN_1400847b0
  size: FUN_1400847a0
  sender: FUN_1406019a0 (`GroupLib.AcceptInvite` via FUN_140742c60), FUN_140601a50 (`GroupLib.DeclineInvite` via FUN_140742df0)
status: verified
date: 2026-11-19
---

# 0x041A GroupInviteResponse (C2S)

Accepts or declines the pending group invite (`0x041F`) with an optional preferred-role mask ([_GROUPS.md](_GROUPS.md)). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — `GroupLib.AcceptInvite([tRoles])` or `GroupLib.DeclineInvite()` after [0x041F GroupInvited](0x041F-GroupInvited.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | pending invite group ID (`+0x00`, read from `mgr + 0x00` set by `0x041F`; nothing is sent when `0`) `[code]` |
| 1 | 1 | bool | `accept` | `1` = accept (`FUN_1406019a0`), `0` = decline (`FUN_140601a50`) (`+0x08`) `[code]` |
| 2 | 32 | u32 | `role_mask` | preferred role bitmask (`+0x0C`, always written unconditionally at `0x140084912`: `FUN_140742c60` ORs `1 << role` for each entry `< 3` in `tRoles`; `FUN_140601a50` writes `0`; see [_CONTENT-FINDER.md](_CONTENT-FINDER.md)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- After sending, `FUN_1406019a0` fires `HideInstanceGameModeDialog(true)` and `Group_AcceptInvite()`, whereas `FUN_140601a50` fires `Group_DeclineInvite()`; both clear the stored invite via `FUN_1406070a0` `[code]`.

## Evidence

- Registry entry: opcode 1050 (`struct_size = 16`, `size = FUN_1400847a0` `97 bits`, `write = FUN_1400847b0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400847a0`, `FUN_1400847b0`, `FUN_1403f4900`, `FUN_140742c60`, `FUN_1406019a0`, `FUN_140742df0`, `FUN_140601a50`) matched all 3 wire fields (`64 + 1 + 32 = 97` bits), selector `3`, and accept/decline client behaviour field-for-field and expanded the compact stub into the standard table format with `evidence/0x041A/notes.md`. Promoted to `status: verified`.
