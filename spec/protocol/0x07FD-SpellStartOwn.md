---
opcode: 0x07FD
name: SpellStartOwn
direction: S2C
client_functions:
  read: FUN_140094e10 (nested FUN_140094970, FUN_140094a00)
  handler: FUN_1405a4e60 (world dispatcher case 0x1403ee16f)
  uses: FUN_14055de80, FUN_14053d890, FUN_14053dd00, FUN_140546e60, FUN_140549e10, FUN_14046afc0, FUN_1407a0390
status: derived
date: 2026-11-21
---

# 0x07FD SpellStartOwn (S2C)

Positive reply to a client cast request: binds the pending cast matching `client_cast_id` (`DAT_140c65b70+0x7c8`) to the server's `casting_id` (`DAT_140c65b70+0x7a0`) and starts it identically to [0x07FF](0x07FF-SpellStart.md) `[code]`.

**Where in the flow:** in world: the server accepts a cast requested by this client via `0x0096`..`0x009D` or [0x0943](0x0943-ItemUseRequest.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast token (`+0x00`, matched against `cast+0x60` by `FUN_14055de80`; ignored if absent) `[code]` |
| 1 | 32 | u32 | `casting_id` | server cast ID (`+0x04` -> `cast+0x5c`, inserted into `DAT_140c65b70+0x7a0`; sent back in [0x0801](0x0801-CancelCast.md)) `[code]` |
| 2 | 32 | u32 | `target_unit_id` | primary target resolved by the server (`+0x08` -> `cast+0x158`) `[code]` |
| 3 | struct | Vector3 | `position` | cast-start world position (`+0x0c..+0x17` -> `cast+0x160`); anchors world-locked (`TelegraphDamage.targetTypeFlags & 0x08`) telegraphs (`FUN_140546e60` -> `FUN_140549e10`; see [telegraphs.md](../rules/telegraphs.md)) `[code][table]` |
| 4 | 32 | f32 | `yaw` | cast-start world yaw in radians (`+0x18` -> `cast+0x170`, `atan2(-f_x, -f_z)` where `0` = `-Z`); anchors world-locked (`TelegraphDamage.targetTypeFlags & 0x08`) telegraphs in `FUN_140546e60` -> `FUN_140549e10` `[code][table]` |
| 5 | 8 | u8 | `position_a_count` | number of `SpellPositionA` records (`+0x1c`) `[code]` |
| 6 | position_a_count x struct | SpellPositionA[position_a_count] | `positions_a` | unit placement records (`+0x20` -> `cast+0x350`, consumed by `telegraphDamageFlags & 0x1000` in `FUN_140546e60`; see [SpellPositionA](_STRUCTS.md#spellpositiona)) `[code][table]` |
| 7 | 8 | u8 | `position_b_count` | number of `SpellPositionB` records (`+0x28`) `[code]` |
| 8 | position_b_count x struct | SpellPositionB[position_b_count] | `positions_b` | `(telegraph_damage_id, unit_id)`-keyed placement records (`+0x30` -> `cast+0x370`, consumed by `telegraphDamageFlags & 0x4000` in `FUN_140546e60`; see [SpellPositionB](_STRUCTS.md#spellpositionb)) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `f32` = 32 bits read with the 32-bit float primitive; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_14055de80` drops older pending casts of the same spell (`client_cast_id` smaller than this one) via `FUN_140561ad0` when binding `[code]`.
- Starts the cast via `FUN_14053dd00` (`unit+0x1600`), starts the predicted global cooldown via `FUN_14046afc0` ([global-cooldown.md](../rules/global-cooldown.md)), removes the spell's type-1 and type-2 cooldown entries via `FUN_1407a0390`, and notifies the ability-book object (`world+0x6d90` `vtable+0xc0`) `[code]`.
- Negative replies arrive on [0x07FC](0x07FC-SpellCastResult.md) `[code]`.

## Evidence

- Registry entry: opcode 2045 (`struct_size = 56`, `read = FUN_140094e10`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140094e10`, `FUN_140094970`, `FUN_140094a00`, `FUN_1405a4e60`, `FUN_14055de80`, `FUN_14053d890`, `FUN_14053dd00`) matched all nine fields and pending-cast binding behaviour field-for-field. On 2026-11-21 (`FUN_140546e60`, `FUN_140549e10`), resolved `yaw` (`cast+0x170`) and the telegraph-anchoring consumers of `position`, `SpellPositionA`, and `SpellPositionB` (see [telegraphs.md](../rules/telegraphs.md)); kept `status: derived` because trailing `SpellPositionA.unknown_18` / `SpellPositionB.unknown_1c` and `SpellPositionB.flags` remain `[unproven]`.
