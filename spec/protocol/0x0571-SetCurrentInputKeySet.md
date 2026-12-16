---
opcode: 0x0571
name: SetCurrentInputKeySet
direction: C2S
client_functions:
  write: FUN_14007d010
  size: FUN_14007d000
  sender: FUN_1406f5fe0 (GameLib.SetCurrInputKeySet)
status: derived
date: 2026-11-18
---

# 0x0571 SetCurrentInputKeySet (C2S)

Persists the player's selected input keybinding set (`GameLib.CodeEnumInputSets`, e.g. Default, Account `3`, Character `4`) to the server. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** world entry / Keybindings addon: sent when Lua calls `GameLib.SetCurrInputKeySet(eKeySet)` (`FUN_1406f5fe0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `key_set` | active `CodeEnumInputSets` value (`+0x00`): the value `FUN_1406f5fe0` has just stored at `world+0x7590`, unchecked, sent whether or not the keyset was complete (`spec/rules/key-bindings.md` §5) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`32`-bit `u32`) and Lua binding `GameLib.SetCurrInputKeySet` (`FUN_1406f5fe0`) are `[code][lua]`-proven.
