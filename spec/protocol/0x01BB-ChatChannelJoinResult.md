---
opcode: 0x01BB
name: ChatChannelJoinResult
direction: S2C
client_functions:
  read: FUN_140086fa0
  dispatcher: 0x1403efd95 (inline handler)
status: derived
date: 2026-11-19
---

# 0x01BB ChatChannelJoinResult (S2C)

Reports a failure or status notice for a request to join a chat channel by name `[code]`.

**Where in the flow:** in world — server reply when joining a custom or joinable channel fails `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `channel_type` | `ChatChannel.tbl` row ID (`+0x00`; read by `FUN_140086fa0` but unread by inline handler `0x1403efd95`) `[code][unproven]` |
| 1 | str | wstring | `name` | requested channel name (`+0x08`, Lua `strChanName`) `[code]` |
| 2 | 5 | bits | `result` | `ChatSystemLib.ChatChannelResult_*` (`+0x10`, same enum as [0x01D3 ChatResult](0x01D3-ChatResult.md)) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Fires Apollo event `ChatJoinResult(strChanName, eResult)` (`"Si"`); `ChatLog` prints the corresponding error notice in the Command channel `[code][lua]`.

## Evidence

- Registry entry: opcode 443 (`struct_size = 24`, `read = FUN_140086fa0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140086fa0`, `FUN_1403ec6a0` at `0x1403efd95`) matched `14 + wstring + 5` and `ChatJoinResult` (`"Si"`) field-for-field. Kept `status: derived` because `channel_type` (`+0x00`) is unread by the client handler `[unproven]`.
