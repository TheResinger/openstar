---
opcode: 0x07A4
name: RealmListRefreshRequest
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_140045760 (inside 0x0244 via FUN_140332920)
status: derived
date: 2026-11-18
---

# 0x07A4 RealmListRefreshRequest (C2S)

Empty pregame C2S request sent when entering the `RealmSelect` screen to request or refresh the realm list. Sent in `0x0244` via `FUN_140332920`.

**Where in the flow:** pregame `realm_select`: sent by `FUN_140045760` right before opening the `RealmSelect` UI state.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | 0-bit payload (`size FUN_140001b70` returns 0, `write FUN_140001ba0` writes nothing) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (0 bits) and pregame `0x0244` send site `FUN_140045760` -> `FUN_140332920(..., 0x7a4, ...)` are `[code]`-proven.
- The screen waits for [0x0761 RealmList](0x0761-RealmList.md), and shows "Retrieving realm list" until it comes (`spec/rules/login-and-realm-select.md`).
