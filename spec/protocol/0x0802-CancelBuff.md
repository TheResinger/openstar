---
opcode: 0x0802
name: CancelBuff
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_14039cda0 (sole caller: FUN_1405ba010 BuffWindow right-click)
status: derived
date: 2026-11-21
---

# 0x0802 CancelBuff (C2S)

Requests cancellation of an active beneficial buff (`casting_id`) on the local player when the player right-clicks a `BuffWindow` icon. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world, whenever the player right-clicks an eligible buff icon (`FUN_1405ba010 -> FUN_14039cda0`). Unlike [0x0801 CancelCast](0x0801-CancelCast.md) (which aborts an in-progress cast or threshold ability on the caster), `0x0802` asks the server to strip an already-applied buff target node from the player `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | active server cast ID (`*(u32 *)(cast + 0x5c)`) of the right-clicked `CBuff`'s last `casting_id` entry (`buff + 0x40`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer.

## Behaviour

- **Sole UI trigger (`FUN_1405ba010`):** When a `BuffWindow` receives a right-button mouse-up (`param_2 == 1`), is interactive (`*(byte *)(wnd + 0x1c) & 0x80`), is not in its removal/pulse transition (`FUN_1405bcf50(wnd) == 0`), and resolves a `CBuff` (`FUN_1405ba0b0`) with `*(u64 *)(buff + 0x48) != 0` active casts, it looks up the last `casting_id` in `*(u32 **)(buff + 0x40)` via `FUN_140561c30(DAT_140c65b70, casting_id)` and calls `FUN_14039cda0(world, cast)` `[code]`. (`GameLib.CancelPlayerBuff` in `LuaDocData/data.xml` is not registered anywhere in `WildStar64.exe`.)
- **Client eligibility gates (`FUN_14039cda0`):**
  1. `*(int *)(CSpellBase + 0xf8)` (`Spell4Base.spellClass`, `Spell.CodeEnumSpellClass`) **must** equal `14` (`0x0e`, `BuffNonDispelRightClickOk`) or `36` (`0x24`, `BuffDispellable`). Buffs/debuffs with `spellClass` `37` (`BuffNonDispellable`), `38` (`DebuffDispellable`), `39` (`DebuffNonDispellable`), `0`, or `40` are rejected `[code][table]`.
  2. If `*(int *)(CSpellBase + 0x18)` (`Spell4Base.castMethod`) equals `10` (`Aura`), `*(u32 *)(cast + 0x158)` (`caster_unit_id`) **must** equal `*(u32 *)(local_player + 0x08)` — a player can right-click cancel their own `castMethod == 10` aura, but cannot cancel an aura projected onto them by another unit `[code][table]`.
- **No local prediction:** `FUN_14039cda0` does not remove the `CBuff` locally; the icon stays until the server responds with S2C [0x0811 SpellTargetsRemoved](0x0811-SpellTargetsRemoved.md) (and [0x07FE SpellFinish](0x07FE-SpellFinish.md) if no targets remain on the cast, plus any companion stat/absorb/mount/visual cleanup; see [dispels.md](../rules/dispels.md)) `[code]`.

## Confidence and open questions

- Wire layout (`32`-bit `u32 casting_id`), `0x038C` selector `3`, sole `BuffWindow` right-click caller `FUN_1405ba010`, `Spell4Base.spellClass` (`14` / `36`) gate, and `castMethod == 10` self-caster check are `[code]`-proven.
