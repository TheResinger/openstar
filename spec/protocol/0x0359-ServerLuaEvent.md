---
opcode: 0x0359
name: ServerLuaEvent
direction: S2C
client_functions:
  read: FUN_14008f530 (parameter readers from `0x140c1eb98`)
  dispatcher: 0x1403eee1a
  handler: FUN_1406128b0
  uses: FUN_140211f40 (`LuaEvent.tbl` lookup), FUN_140336980 (narrow string reader), FUN_1400b5df0 (`Item2.tbl` lookup), FUN_1405a8a40 (`Quest2.tbl` lookup)
status: derived
date: 2026-11-19
---

# 0x0359 ServerLuaEvent (S2C)

Fires an Apollo UI Lua event defined in `LuaEvent.tbl` (99 rows: `AlertReputation`, `AlertChallenge`, `StoryPanelDialogShow`, etc.) with up to five typed arguments `[code][table]`.

**Where in the flow:** in world — server scripts trigger client UI alert, story-panel, or tutorial events `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `lua_event_id` | `LuaEvent.tbl` row ID (`+0x00`, looked up via `FUN_140211f40`; unknown ID returns `0x80004005`) `[code][table]` |
| 1 | 32 | u32 | `param_count` | number of `LuaEventParam` entries (`+0x04`; `FUN_1406128b0` pushes at most `5`) `[code]` |
| 2 | param_count x struct | LuaEventParam[param_count] | `params` | typed arguments (`+0x08`, `0x140c1eb98`: `0` `Int` `u32` `'i'`, `1` `String` `AsciiString` `'s'`, `2` `Unit` `u32` `'U'`, `3` `Bool` `bool` `'b'`, `4` `Object` 18-bit `Item2.tbl` ID `'o'`, `5` `Quest` 15-bit `Quest2.tbl` ID `'Q'`; see [LuaEventParam](_STRUCTS.md#luaeventparam)) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1406128b0` constructs the format string from `params[0..min(param_count, 5) - 1].type` (`i`, `s`, `U`, `b`, `o`, `Q` via jump table `0x140612c94`), verifies it equals `LuaEvent.tbl[lua_event_id].parameters`, resolves `o` via `FUN_1400b5df0(DAT_140c658f0, id, 0)` (`Item2.tbl` preview item) and `Q` via `FUN_1405a8a40` (`Quest`), and fires `LuaEvent.eventName` `[code][table]`.

## Evidence

- Registry entry: opcode 857 (`struct_size = 16`, `read = FUN_14008f530`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008f530`, `0x140c1eb98`, `FUN_14008f520` -> `FUN_140336980`, `FUN_1403ec6a0` at `0x1403eee1a`, `FUN_1406128b0`, `FUN_140211f40`, `LuaEvent.tbl`) matched the top-level layout and corrected `LuaEventString` in `_STRUCTS.md` from `wstring` (UTF-16LE) to `AsciiString` (`FUN_140336980` narrow 8-bit string) and resolved `LuaEventObject` as an 18-bit `Item2.tbl` ID (`FUN_1400b5df0`). Kept `status: derived` per standing rule because `LuaEventString`'s wire type in `_STRUCTS.md` was corrected in place.
