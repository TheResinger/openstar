---
opcode: 0x0570
name: KeyBindingSetRequest
direction: C2S
client_functions:
  write: FUN_14007d840
  size: FUN_14007d830
  sender: FUN_1404d7330
status: derived
date: 2026-11-18
---

# 0x0570 KeyBindingSetRequest (C2S)

Requests a server-stored keybinding profile (`0` = account keyset, `character_id` = character keyset) when not yet cached in `world+0x7920`. Answered by S2C [0x056F KeyBindingSetData](0x056F-KeyBindingSetData.md). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** world entry / switching keybinding scope: sent by `FUN_1404d7330` on cache miss.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `key_set_owner_id` | `0` for account-wide keybindings; `*(DAT_140c635f0 + 0x16a0)` (`character_id`) for character-specific keybindings |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`64`-bit `u64`) and cache-miss send in `FUN_1404d7330` are `[code]`-proven.
