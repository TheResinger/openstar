---
opcode: 0x044C
name: GroupReadyCheckStarted
direction: S2C
client_functions:
  read: FUN_140084450 (nested FUN_1400852f0)
  dispatcher: 0x1403f0815
  handler: FUN_140603970
status: verified
date: 2026-11-19
---

# 0x044C GroupReadyCheckStarted (S2C)

Starts a group ready check initiated by `initiator` with optional `message`, starts the client's ready-check cooldown timer, and fires `Group_ReadyCheck(nMemberIdx, strMessage)` ([_GROUPS.md](_GROUPS.md)) `[code][table][lua]`.

**Where in the flow:** in world — broadcast to the primary group after C2S `0x044A GroupReadyCheckStart`; per-member answers arrive via [0x0437 GroupMemberFlagsChanged](0x0437-GroupMemberFlagsChanged.md) (`bReady`, `bHasSetReady`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | primary 64-bit group ID (`+0x00`, matched against `mgr + 0x40`) `[code]` |
| 1 | struct | ItemCharacterIdentity | `initiator` | initiating member `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_1400852f0`, resolved to 1-based `nMemberIdx`) `[code]` |
| 2 | str | wstring | `message` | ready-check prompt message (`+0x18`, `FUN_140336a40`, passed as `strMessage`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Primary group only (`mgr + 0x40`): `FUN_140603970` starts cooldown timer `mgr + 0x60` (`LAB_140603a30`) for `GameFormula.tbl` row `1128` (`0x468`) `dataint0` = `15000` ms (`60000` ms fallback), and fires `Group_ReadyCheck(nMemberIdx, strMessage)` (`"iS"`). When the timer expires, `LAB_140603a30` fires `Group_ReadyCheckCooldownExpired()` `[code][table]`.
- There is no dedicated ready-check completion packet: `RaidFrameReady.lua` polls `GroupLib.GetGroupMember(i)` (`bHasSetReady`, `bReady`), which are updated by [0x0437](0x0437-GroupMemberFlagsChanged.md) (`[inferred]` server clears `bReady` / `bHasSetReady` via `0x0437` when starting a check) `[lua]`.

## Evidence

- Registry entry: opcode 1100 (`struct_size = 32`, `read = FUN_140084450`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084450`, `FUN_1400852f0`, `FUN_1403ec6a0` at `0x1403f0815`, `FUN_140603970`, `GameFormula.tbl` row `1128` = `15000`) matched `group_id` + `initiator` + `message`, timer duration, and `Group_ReadyCheck` field-for-field and expanded the compact stub into the standard table format with `evidence/0x044C/notes.md`. Promoted to `status: verified`.
