---
opcode: 0x0823
name: SteamAuthSessionTicket
direction: C2S
client_functions:
  write: FUN_1400a1c20
  size: FUN_1400a1c00
  sender: FUN_140055a40 (via FUN_1400161d0 selector 19)
status: derived
date: 2026-11-18
---

# 0x0823 SteamAuthSessionTicket (C2S)

Submits the local Steam client's `GetAuthSessionTicket` session ticket as an uppercase NUL-terminated ASCII hex byte array alongside the Steam AppID. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** account/world session setup: triggered by `FUN_140003fb0` on receiving [0x0968](0x0968-AccountEntitlements.md) when `SteamUser()` (`SteamAPI`) is active (`FUN_140055a40`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `app_id` | Steam AppID (`+0x00`, returned by `SteamUtils()->GetAppID()`) |
| 1 | 32 | u32 | `length` | byte length of `ticket_hex` (`+0x04`, `2 * raw_ticket_bytes + 1` including trailing NUL byte) |
| 2 | length bytes | u8[length] | `ticket_hex` | raw byte array (`+0x08`, `FUN_1403360d0`): uppercase hex encoding (`"%02X"`) of the raw Steam session ticket plus NUL |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u32 app_id` + `u32 length` + `u8[length]`) and Steam ticket hex formatting in `FUN_140055a40` are `[code]`-proven.
- Unproven: server verification response when non-Steam accounts omit `0x0823` (non-Steam clients simply return early when `SteamUser() == NULL`).
