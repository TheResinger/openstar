---
opcode: 0x01BC
name: ChatChannelJoined
direction: S2C
client_functions:
  read: FUN_140086ee0
  dispatcher: 0x1403efd86
  handler: FUN_1404039f0
  uses: FUN_140401690 (channel constructor), FUN_140407590 (lookup), FUN_140407990 (assign `/1..99` command number)
status: derived
date: 2026-11-19
---

# 0x01BC ChatChannelJoined (S2C)

Creates (or re-announces) a joinable chat channel (`ChatChannel.flags & 0x80`: Zone, ZonePvP, Trade, Nexus, language variants, Custom) on the client and fires `ChatJoin` `[code]`.

**Where in the flow:** in world — whenever the server places the player into a joinable channel (required before the client can display or send messages on Zone/Custom channels) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ChatChannelId | `channel` | `(type, id)` of the joined channel (`+0x00..+0x0F`) `[code]` |
| 1 | str | wstring | `name` | explicit channel name (`+0x10`, used for `type == 18` Custom; channels with `ChatChannel.flags & 0x400` take the current zone name from [0x01DA](0x01DA-ChatZoneChanged.md) instead) `[code]` |
| 2 | 32 | u32 | `unknown_18` | 32-bit field (`+0x18`), unread by `FUN_1404039f0` `[code][unproven]` |
| 3 | 32 | u32 | `member_flags` | for `type == 18` Custom: player's channel flags stored at `channel_obj + 0x00` (`+0x1C`: bit `0` owner, bit `1` moderator, bit `2` muted) `[code]` |
| 4 | 32 | u32 | `unknown_20` | requested `/1..99` channel shortcut number (`+0x20`), passed by `FUN_1404039f0` to `FUN_140407990` (`FUN_140407600(0, channel_obj, unknown_20)` assigns it directly when nonzero and free, else `FUN_140407990` consults saved preferences `DAT_140c7b310` or picks the lowest free number `1..99`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Ignored unless the `ChatChannel.tbl` row (`FUN_1401f20e0`) has flag `0x80` `[code][table]`.
- If `(type, id)` is not yet in the sorted channel array (`FUN_140407590`), constructs the channel object (`FUN_140401690`), assigns its `/1..99` shortcut number (`FUN_140407990`), and fires Apollo event `ChatJoin(channel)` (`"H"`) `[code]`.

## Evidence

- Registry entry: opcode 444 (`struct_size = 40`, `read = FUN_140086ee0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086ee0`, `FUN_1403ec6a0` at `0x1403efd86`, `FUN_1404039f0`, `FUN_140407590`, `FUN_140407990`) matched `(14 + 64) + wstring + 32 + 32 + 32` field-for-field and corrected `unknown_20` (`+0x20`), which is passed to `FUN_140407990` as the requested channel command number (`1..99`) rather than being unread. Kept `status: derived` because `unknown_20` was corrected in place and `unknown_18` (`+0x18`) remains unread `[unproven]`.
