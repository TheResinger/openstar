---
opcode: 0x01B5
name: ChatChannelAction
direction: S2C
client_functions:
  read: FUN_1400871c0
  dispatcher: 0x1403efdcd
  handler: FUN_140403e00
status: verified
date: 2026-11-19
---

# 0x01B5 ChatChannelAction (S2C)

Reports a moderation action (`PassOwner`, `AddModerator`, `Kicked`, `Muted`, etc.) on a chat channel the player belongs to `[code]`.

**Where in the flow:** in world — custom chat channel moderation `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | target `(type, id)` (`+0x00..+0x0F`); ignored when the client has no matching channel object `[code]` |
| 1 | str | wstring | `actor_name` | moderator / actor name (`+0x10`, Lua `strActor`) `[code]` |
| 2 | str | wstring | `target_name` | target character name (`+0x18`, Lua `strActedOn`) `[code]` |
| 3 | 4 | bits | `action` | `ChatSystemLib.ChatChannelAction_*` (`+0x20`: `1` PassOwner, `2` AddModerator, `3` RemoveModerator, `4` Muted, `5` Unmuted, `6` Kicked, `8` AddPassword, `9` RemovePassword) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Fires Apollo event `ChatAction(channel, eAction, strActor, strActedOn)` (`"HiSS"`) `[code]`.

## Evidence

- Registry entry: opcode 437 (`struct_size = 40`, `read = FUN_1400871c0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400871c0`, `FUN_1403ec6a0` at `0x1403efdcd`, `FUN_140403e00`) matched `(14 + 64) + wstring + wstring + 4` and `ChatAction` (`"HiSS"`) field-for-field. Promoted `status` from `derived` to `verified`.
