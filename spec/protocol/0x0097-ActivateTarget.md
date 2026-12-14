---
opcode: 0x0097
name: ActivateTarget
direction: C2S
client_functions:
  write: FUN_14007ec70
  size: FUN_14007d830
  sender: FUN_14039c430 (action executor case 0; FUN_14039d0f0, FUN_14039d4a0)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x0097 ActivateTarget (C2S)

Interact / activate spell-cast request for the controlled unit's current target `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`. `client_cast_id` is the client's per-cast counter (`DAT_140c1e71c`, incremented in `FUN_14053c500`, stored at `cast_object + 0x60`) `[code]`.

**Where in the flow:** in world — the player interacts with (activates) a targeted unit that has an activation spell `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast counter (`+0x00`, interaction executed as a spell cast) `[code]` |
| 1 | 32 | u32 | `target_unit_id` | world unit ID being activated (`+0x04`, controlled unit's current target `unit + 0x108`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_14039c430` sends `0x0097` only when the target exists, has a creature/object record (`unit + 0x18`), and its activation state (`unit + 0x1908`, refreshed by `FUN_14046c300` which emits `UnitActivationTypeChanged`) indicates it can be activated; otherwise it fails locally with `Spell4CastResult` `0x1F`, `0x5B`, or `100` `[code]`.
- The spell ID is not on the wire: locally `FUN_14039c430` uses the caller-supplied spell or, when `0`, `GameFormula.tbl` row `414` (`0x19E`, `FUN_140200220(0x19E)` `+0x04`) = `Spell4.tbl` `8` (`"Spell Used for Activation"`); the server resolves the unit's activation spell itself `[code][table]`.
- Executor case `0` first selects the unit as target (`0x0185`) when the auto-target client option (`DAT_140c45ed0`) requires it `[code]`.
- Dialogs opened by an activation are closed with [0x07EA SetInteraction](0x07EA-SetInteraction.md) `[code]`.

## Evidence

- Registry entry: opcode 151 (`struct_size = 8`, `size = FUN_14007d830`, `write = FUN_14007ec70`), from `FUN_14006c290` at `0x140073f28` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140073f28`, `FUN_14007d830`, `FUN_14007ec70`, `FUN_14039c430`, `GameFormula.tbl` row `414`) matched the fixed 64-bit (`32 + 32`) layout field-for-field and resolved the fallback spell as `GameFormula[414] = Spell4 8`. Promoted `status` from `derived` to `verified`.
