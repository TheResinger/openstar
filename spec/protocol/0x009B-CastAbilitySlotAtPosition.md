---
opcode: 0x009B
name: CastAbilitySlotAtPosition
direction: C2S
client_functions:
  write: FUN_140093950
  size: FUN_140093940
  sender: FUN_14039a040 (same call sites as 0x009A, targetType == 4 branch)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x009B CastAbilitySlotAtPosition (C2S)

Ground-targeted spell cast request by `world + 0xA90` ability-list index with a `Vector3` world position instead of a target unit `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`. `client_cast_id` is the client's per-cast counter (`DAT_140c1e71c`, incremented in `FUN_14053c500`, stored at `cast_object + 0x60`) `[code]`.

**Where in the flow:** in world — ground-reticle (`Spell4TargetMechanics.targetType == 4`) cast of an ability in `world + 0xA90`, sent on a click (`FUN_1404d8db0` -> `FUN_14039a040`) or on the ability's second press; the first press only arms the reticle and sends nothing ([ground-reticle.md](../rules/ground-reticle.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast counter (`+0x00`) `[code]` |
| 1 | 16 | u16 | `slot` | 0-based index into `world + 0xA90` active ability list (`+0x04`), as in [0x009A](0x009A-CastAbilitySlot.md) `[code]` |
| 2 | struct | Vector3 | `position` | ground-target world coordinates (`+0x08`, `world + 0x6D10..+0x6D18`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Selected inside `FUN_14039a040` whenever `Spell4TargetMechanics.targetType == 4` (`spell + 0x70 -> +0x7C == 4`) and a reticle was armed; the position is the place under the mouse, which `FUN_14053a210` keeps each frame; see [0x009A CastAbilitySlot](0x009A-CastAbilitySlot.md) for pre-cast validation, stand-up deferral, and movement flush `[code]`.

## Evidence

- Registry entry: opcode 155 (`struct_size = 20`, `size = FUN_140093940`, `write = FUN_140093950`), from `FUN_14006c290` at `0x140073fe6` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140073fe6`, `FUN_140093940`, `FUN_140093950`, `FUN_14039a040`, `FUN_1404d8db0`) matched the fixed 144-bit (`32 + 16 + 96`) layout and ground-targeted cast flow field-for-field. Promoted `status` from `derived` to `verified`.
