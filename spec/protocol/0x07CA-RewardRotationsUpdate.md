---
opcode: 0x07CA
name: RewardRotationsUpdate
direction: S2C
client_functions:
  read: FUN_1400a1e20
  handler: FUN_140636280
  uses: FUN_1400a1d90, FUN_14022fb40, FUN_14063a590, FUN_14063aa90, FUN_14063a640
status: derived
date: 2026-12-16
---

# 0x07CA RewardRotationsUpdate (S2C)

Adds rewards to the bonus reward rotations of the reward rotation manager (`DAT_140c65c20`), sweeps the expired ones and fires `RewardRotationsUpdated(eContentType)` for each content type that changed. `GameLib.GetRewardRotation` / `GetRewardRotations` read the result.

**Where in the flow:** in world, after the client asks with [0x07CC RequestRewardRotationUpdate](0x07CC-RequestRewardRotationUpdate.md) (the MatchMaker's bonus rewards tab).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of entries (`+0x00`) |
| 1 | count x struct | RewardRotationEntry[count] | `entries` | (`*(+0x08)`, `FUN_1400a1d90`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Handling (`FUN_140636280`)

The manager keeps, per content type (`mgr + 8 + type * 0x20`, types 0..6), a map from `RewardRotationContent.tbl` ID to a rotation (0x30 bytes, created on first use): three lists of rewards, items (`+0x00`), essences (`+0x10`) and modifiers (`+0x20`), each reward `0x18` bytes: row id (`+0x00`), entry id (`+0x04`), expiry `FILETIME` (`+0x08`), granted (`+0x10`).

For each entry, in order:

1. Skip it when `content_id` is not a `RewardRotationContent.tbl` row (`FUN_14022fb40`); its `contentTypeEnum` (`row + 4`) is the type.
2. Find or create the rotation for `content_id` in that type's map.
3. Expiry = now (`GetSystemTimeAsFileTime`) + `(i64)days * 864 000 000 000 + (days - (int)days) * 8.64e11`.
4. The type's refresh time (`mgr + 0xe0 + type * 8`) becomes that expiry. (The client compares `days_remaining` with the stored `FILETIME` as floats and also when the stored one has passed; for any stored time after 1601 plus a few days the store happens.)
5. For kind 1 / 2 / 3: skip when the matching list already holds a reward with this `entry_id`; else append `{reward_id, entry_id, expiry, granted}` (`FUN_14063a590`), `granted` from the grants list (`FUN_14063aa90`: the grant with this type, `content_id`, kind and `reward_id`, its flag bit, see [RewardRotationGrant](_STRUCTS.md#rewardrotationgrant)), and mark the type changed. Other kinds are skipped.

Then for every type 0..6, every rotation and each of its three lists, rewards whose expiry is not after the time taken at the start of the handler are removed (`FUN_14063a640`) and mark the type changed. Each changed type fires `RewardRotationsUpdated` with the type (`"i"`, `0x140636684`). `[code]`

## Confidence and open questions

- Wire layout (`u32 count` + `RewardRotationEntry[count]`, `FUN_1400a1e20` -> `FUN_1400a1d90`: 32, 14, `f32` (`FUN_14006c1c0`), 8, 32 bits) and the handler's steps are read from the decompilation; not yet checked against a capture.
- `entry_id` is named from its use as the duplicate key; the server's meaning for it is not known.
