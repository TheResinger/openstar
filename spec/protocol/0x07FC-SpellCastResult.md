---
opcode: 0x07FC
name: SpellCastResult
direction: S2C
client_functions:
  read: FUN_140094fb0
  handler: FUN_1405a5010 (world dispatcher case 0x1403ee1a5)
  uses: FUN_1403a12a0 (fires SpellCastFailed), FUN_14046aa00 (drops predicted global cooldown)
status: verified
date: 2026-11-19
---

# 0x07FC SpellCastResult (S2C)

Negative reply to a client cast request: discards the pending cast matching `client_cast_id` (`DAT_140c65b70+0x7c8`), clears the predicted global cooldown, and reports the failure reason from `Spell4CastResult.tbl` `[code][table]`.

**Where in the flow:** in world: the server rejects a cast requested by this client `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast token (`+0x00`, matched against `cast+0x60` in pending list `DAT_140c65b70+0x7c8`) `[code]` |
| 1 | 18 | bits | `spell4_id` | `Spell4.tbl` row ID that failed (`+0x04`, resolved via `FUN_1405a5b90` / `FUN_1407a0fd0`; `0` suppresses UI display) `[code][table]` |
| 2 | 9 | bits | `reason` | `Spell4CastResult.tbl` row ID (`+0x08`, `< 0x14C` via `FUN_140237240`): `0` `Ok`, `6` `SpellCancelled`, `13` `SpellAlreadyCasting`, `14` `SpellGlobalCooldown`, `15` `SpellCooldown`, `34` `CasterMovement`, `317` `Queued`, ... `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_1403a12a0` fires `SpellCastFailed(eMessageType, eCastResult, unitTarget, unitSource, strMessage, strSpellName)` using `combatMessageTypeEnum` and `localizedTextIdDisplayText` formatted by `FUN_1405648a0` (suppressed for reasons `0`, `2`, `3`, and `317`); for reasons `15` / `16` on a service-token spell it fires `SpellCastWithServiceToken(spellId)` instead `[code][table][lua]`.
- The text (`FUN_1405648a0`) is the row's own but for: a resource the class names itself (50 to 56, 177: `Class.localizedTextIdResourceAlert00..07`), and a prerequisite, which is told by its
  own `Prerequisite.localizedTextIdFailure` when it has one: 151 `Spell4.prerequisiteIdCasterCast`, 281 `prerequisiteIdTargetCast`, 282 `prerequisiteIdCasterPersistence`, 283
  `prerequisiteIdTargetPersistence` `[code]`. An Esper's Spectral Form out of combat: `(49, 151, player, player, "You must be in combat", "Spectral Form")` (real-client capture of 2026-12-26).
- Removes the predicted global cooldown (`FUN_14046aa00(player, 0, 0)`), except on reason `13` (`SpellAlreadyCasting`) when `DAT_140c45e50` is enabled `[code]`.
- Destroys the pending cast via `FUN_140561ad0` `[code]`.

## Evidence

- Registry entry: opcode 2044 (`struct_size = 12`, `read = FUN_140094fb0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140094fb0`, `FUN_1405a5010`, `FUN_1403a12a0`, `FUN_14046aa00`, `FUN_140561ad0`, `Spell4CastResult.tbl`) matched all three fields (`client_cast_id`, `spell4_id`, `reason`) and failure handling field-for-field. Promoted to `status: verified`.
