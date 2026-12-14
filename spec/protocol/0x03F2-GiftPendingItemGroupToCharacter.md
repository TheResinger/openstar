---
opcode: 0x03F2
name: GiftPendingItemGroupToCharacter
direction: C2S
client_functions:
  size: FUN_140080940
  write: FUN_140080990
  sender: FUN_140006d60
  uses: FUN_140016010, FUN_140085170, FUN_1404e5130
status: derived
date: 2026-11-18
---

# 0x03F2 GiftPendingItemGroupToCharacter (C2S)

Gifts an unclaimed escrow group (`mgr+0x38`) to a character friend on the active realm. Wrapped inside C2S `0x038C` selector `0x0B` (`11`) via `FUN_140016010` (world only).

**Where in the flow:** in world (`AccountInventory.lua`): sent by `AccountItemLib.GiftPendingItemGroupToCharacter(group_id, friend_id)` (`FUN_1404e5130` -> `FUN_140006d60`). Answered to sender by S2C [0x097D AccountPendingItemGroupRemove](0x097D-AccountPendingItemGroupRemove.md) + S2C [0x0970 AccountOperationResults](0x0970-AccountOperationResults.md) `{operation_type = 4 (GiftItem), result_code = 0}`, and delivers [0x0976 AccountPendingItemAdd](0x0976-AccountPendingItemAdd.md) to the recipient's account. See [_STORE.md](_STORE.md).

## Fields in wire order

78 fixed bits (`0x4e`) plus 1 `wstring`:

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `group_id` | `AccountPendingItemRecord.group_id` (`+0x00`, `FUN_140336040`) |
| 1 | struct | ItemCharacterIdentity | `friend_character` | `{14-bit realm_id, u64 character_id}` of the target character friend (`+0x08..+0x17`, `FUN_140085170`) |

## Behaviour

- **`FUN_140006d60`:** resolves the friend entry in `FriendshipLib` to `{realm_id, character_id}`, validates `group_id` in `mgr+0x38`, and sends `0x03F2` on selector `11` (`FUN_140016010`).

## Confidence and open questions

- **High confidence:** exact 78-bit + `wstring` layout (`FUN_140080940` / `FUN_140080990`), sender `FUN_140006d60`, and selector `11`.
- **Unproven from client binary alone:** none.

## Evidence
