---
opcode: 0x0594
name: LeaveWorld
direction: S2C
client_functions:
  read: FUN_14007e8f0
  handler: FUN_1403b6a80 (world dispatcher case 0x1403ec81d); FUN_140020ea0 and FUN_140045a70 (pregame) accept it and do nothing
status: verified
date: 2026-11-19
---

# 0x0594 LeaveWorld (S2C)

Takes the client out of the world: back to the character screen on the same connection, or to an error screen with a localized reason text. This completes a logout after the [0x0092](0x0092-LogoutUpdate.md) countdown or [0x00C0](0x00C0-LogoutConfirm.md) `[code]`.

**Where in the flow:** in world: the server's final message of a logout or forced disconnect; `realm_select` (`FUN_140045a70`) and `character_select` (`FUN_140020ea0`) accept and ignore it (`return 0`) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `to_character_select` | `1` = return to the character screen on the existing connection (`+0x00`); `0` = open `ErrorScreen`. Forced to `0` when `reason` is one of `6, 7, 8, 12, 15, 16, 19, 20` `[code]` |
| 1 | 5 | bits | `reason` | 5-bit disconnect/logout reason (`+0x04`), indexing switch jump table `0x1403b6cc8` (table below); any other value (`0..5, 9..11, 13, 14, 17, 18, 21..31`) leaves `to_character_select` intact `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Reason values the client distinguishes

| reason | text id | client text (en-US) |
|---|---|---|
| 6 | 584168 (`0x8E9E8`) | You were logged out by a GM. `[code][table]` |
| 7 | 680846 (`0xA638E`) | You lost connection with the server due to inactivity. `[code][table]` |
| 8 | 584165 (`0x8E9E5`) | Lost connection with user server. `[code][table]` |
| 12 | 584167 (`0x8E9E7`) | Lost connection with gateway server. `[code][table]` |
| 15 | 584166 (`0x8E9E6`) | Lost connection with world server. `[code][table]` |
| 16 | 617189 (`0x96AE5`) | You are out of game time. `[code][table]` |
| 19 | 730766 (`0xB268E`) | This account has been disconnected `[code][table]` |
| 20 | 734720 (`0xB3600`) | You have been disconnected due to a critical transaction failure. `[code][table]` |
| any other (`0..5, 9..11, 13, 14, 17, 18, 21..31`) | 143475 (`0x23073`) | You have lost connection with the server. (shown only when `to_character_select == 0`) `[code][table]` |

The same numbers are the `reason_code` of [0x036A](0x036A-EnterWorldHandoff.md) (`FUN_1400168a0`) `[code]`.

## Behaviour

- Always closes overlay states first (`FUN_1403fa730`, `FUN_1403fa3d0`, `FUN_140016480`) `[code]`.
- **`to_character_select == 1` and `reason` not in `{6, 7, 8, 12, 15, 16, 19, 20}`:** constructs the character-screen handler (`FUN_140020730`) on the existing connection (`world + 0x7928`), runs `FUN_140020bc0` (which sends C2S [0x07E0 CharacterListRequest](0x07E0-CharacterListRequest.md) inside `0x0244` without `0x038C`), installs it via `FUN_140048100` (mode `1`), and fires Apollo event `LogOut` `[code]`.
- **Otherwise:** opens `ErrorScreen` (`vtable 0x140b555d0`, stored at `world + 0x63F8`) with the mapped `LocalizedText.tbl` entry while keeping the connection reference (`FUN_140033d60` enters character select via `0x07E0` if still connected, else login) `[code]`.

## Evidence

- Registry entry: opcode 1428 (`struct_size = 8`, `read = FUN_14007e8f0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007e8f0`, `FUN_1403ec6a0` at `0x1403ec81d`, disassembly and jump-table dump of `FUN_1403b6a80` at `0x1403b6cc8`, `FUN_140045a70`, `FUN_140020ea0`) matched `1 + 5` bits (`to_character_select`, `reason`), all 9 `(reason -> LocalizedText.tbl)` jump-table targets, and the character-screen / `ErrorScreen` transitions instruction-for-instruction. Promoted to `status: verified`.
