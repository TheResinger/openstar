---
opcode: 0x0443
name: GroupActionResult
direction: S2C
client_functions:
  read: FUN_1400850c0 (nested FUN_1400852f0)
  dispatcher: 0x1403f0646
  handler: FUN_140604e20
status: verified
date: 2026-11-19
---

# 0x0443 GroupActionResult (S2C)

Reports the outcome (`GroupLib.ActionResult`) of a group management operation on `member` in the primary group and fires `Group_Operation_Result(strMemberName, eActionResult)` ([_GROUPS.md](_GROUPS.md)) `[code]`.

**Where in the flow:** in world — sent in response to group management C2S requests (kick, promote, flags, mentoring, order, ready check, etc.) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `group_id` | primary 64-bit group ID (`+0x00`, checked at `0x1403f0646` against `mgr + 0x40`) `[code]` |
| 1 | struct | ItemCharacterIdentity | `member` | subject member `(realm_id, character_id)` (`+0x08..+0x17`, `FUN_1400852f0`; must exist in the primary group roster) `[code]` |
| 2 | 6 | bits | `result` | `GroupLib.ActionResult` enum (`+0x18`, values `1..33` registered in `FUN_140744d60`; see [_GROUPS.md](_GROUPS.md)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Checked against the primary group (`mgr + 0x40`) only; `FUN_140604e20` looks `member` up in the roster to obtain `strMemberName` (ignoring the message if `member` is not found) and fires Apollo event `Group_Operation_Result(strMemberName, eActionResult)` (`"Si"`) `[code]`.

## Evidence

- Registry entry: opcode 1091 (`struct_size = 32`, `read = FUN_1400850c0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400850c0`, `FUN_1400852f0`, `FUN_1403ec6a0` at `0x1403f0646`, `FUN_140604e20`, `FUN_140744d60`) matched `group_id` + `ItemCharacterIdentity` + 6-bit `result` and `Group_Operation_Result` field-for-field and expanded the compact stub into the standard table format with `evidence/0x0443/notes.md`. Promoted to `status: verified`.
