---
opcode: 0x0241
name: PregameKeepAlive
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_140047e50 (inside 0x0244 via FUN_140332580)
status: derived
date: 2026-11-18
---

# 0x0241 PregameKeepAlive (C2S)

Empty periodic keepalive pulse sent on the pregame connection while the client is active on `realm_select` or `character_select`. Sent in `0x0244` via `FUN_140332580`.

**Where in the flow:** pregame (`realm_select` / `character_select`): sent by `FUN_140047e50` every `config[0x20d]` seconds (default 60 s, `* 1000` ms) while user input has not gone idle.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`FUN_140001b70` / `FUN_140001ba0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and timer logic in `FUN_140047e50` (`0x140048049`: `FUN_140332580(..., 0x241, ...)`) are `[code]`-proven.
- Unproven: whether the server resets an inactivity disconnect timer on receipt; no live capture.
