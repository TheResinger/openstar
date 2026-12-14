---
opcode: 0x0819
name: SpellTargetEffectsExpired
direction: S2C
client_functions:
  read: FUN_14007a040
  handler: world dispatcher case 0x1403ee3af (FUN_140718af0(node))
status: verified
date: 2026-11-19
---

# 0x0819 SpellTargetEffectsExpired (S2C)

Expires non-permanent effects on one target node of a cast-method-`10` spell (`FUN_140718af0`), recomputes its duration, and removes all stacks/node if no effects or duration remain. Note the reversed wire order compared with [0x0813](0x0813-SpellTargetStackRemoved.md): `target_unit_id` precedes `casting_id` `[code]`.

**Where in the flow:** in world: timed effects on one unit expire for a `Spell4.castMethod == 10` spell `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `target_unit_id` | target node unit ID (`+0x00`, matched against `node+0x40`) `[code]` |
| 1 | 32 | u32 | `casting_id` | active cast ID (`+0x04`, looked up via `FUN_140561c30`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- Ignored unless `*(u32 *)(spell_info + 0x18) == 10` (`castMethod == 10`) `[code]`.

## Evidence

- Registry entry: opcode 2073 (`struct_size = 8`, `read = FUN_14007a040`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007a040`, world dispatcher case `0x1403ee3af`, `FUN_140718af0`) confirmed the `(target_unit_id, casting_id)` wire order (`MOV EDX, [RDI+4]` -> `FUN_140561c30`, `CMP [RCX+0x40], [RDI]`) and cast-method-`10` expiration behaviour field-for-field. Promoted to `status: verified`.
