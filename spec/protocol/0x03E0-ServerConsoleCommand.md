---
opcode: 0x03E0
name: ServerConsoleCommand
direction: C2S
client_functions:
  write: FUN_14007ae80
  size: FUN_14007ae30
  sender: FUN_14063fb10 (/c and /cc)
status: derived
date: 2026-11-18
---

# 0x03E0 ServerConsoleCommand (C2S)

Forwards a raw server/GM console command string entered via `/c <command>` or `/cc <command>`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent when typing `/c` (`0x1409f40cc`) or `/cc` (`0x140b254b4`), registered at world init in `FUN_14053b4a0` / `FUN_14063fb40`. Non-GM accounts should have this rejected/ignored server-side.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `command` | raw UTF-16 command string after `/c` or `/cc` (`*(param_1 + 8)`, `FUN_140336040`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`wstring`) and `/c` + `/cc` registration in `FUN_14063fb40` / `FUN_14053b4a0` -> `FUN_14063fb10` are `[code]`-proven.
