---
opcode: 0x037F
name: UnitEmote
direction: S2C
client_functions:
  read: FUN_1400874a0
  dispatcher: 0x1403efddc
  handler: FUN_1404739b0
  uses: FUN_1403d90d0 (unit lookup), FUN_1401fdbe0 (`Emotes.tbl` lookup), FUN_1404045c0 (`AnimatedEmote` channel `27`)
status: verified
date: 2026-11-19
---

# 0x037F UnitEmote (S2C)

Plays an `Emotes.tbl` animation or stand-state change on `unit_id` and (when `silent == 0`) posts the localized emote line to chat channel `27` (`AnimatedEmote`) `[code][table]`.

**Where in the flow:** in world — server broadcast for [0x037E Emote](0x037E-Emote.md) or scripted NPC emotes `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `emote_id` | `Emotes.tbl` row ID (`+0x00`, looked up via `FUN_1401fdbe0`; `0` = clear emote / stand state) `[code][table]` |
| 1 | 32 | u32 | `seed` | animation variant seed passed to the model sequence player (`+0x04`, matching [0x037E](0x037E-Emote.md) `seed`) `[code]` |
| 2 | 32 | u32 | `unit_id` | emoting world unit ID (`+0x08`, looked up via `FUN_1403d90d0`; unknown IDs are ignored) `[code]` |
| 3 | 32 | u32 | `target_unit_id` | target world unit ID, or `0` (`+0x0C`) `[code]` |
| 4 | 1 | bool | `has_target` | `0` selects `NoArgAnim` / untargeted texts; `1` selects `SelfAnim` when `target_unit_id == unit_id`, else `ArgAnim` (`+0x10`) `[code][table]` |
| 5 | 1 | bool | `silent` | `1` suppresses the `AnimatedEmote` chat line (`+0x14`; chat text is also suppressed when `unit_id`'s player is ignored) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Formats the `Emotes.tbl` row's `localizedTextId*` string with `self` and `target` placeholders onto channel `27` (`AnimatedEmote`) unless `silent != 0` `[code][table]`.
- Rows with `ChangesStandState` update the unit's persistent stand state rather than playing a one-shot animation `[code][table]`.

## Evidence

- Registry entry: opcode 895 (`struct_size = 24`, `read = FUN_1400874a0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400874a0`, `FUN_1403ec6a0` at `0x1403efddc`, `FUN_1404739b0`, `FUN_1401fdbe0`, `Emotes.tbl`) matched the 112-bit (`14 + 32 + 32 + 32 + 1 + 1`) layout and `FUN_1404739b0` animation / channel-27 behaviour field-for-field. Promoted `status` from `derived` to `verified`.
