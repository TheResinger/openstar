---
opcode: 0x07E0
name: CharacterListRequest
direction: C2S
client_functions:
  write: FUN_140001ba0 (writes nothing)
  size: FUN_140001b70
  sender: FUN_140020bc0 (common entry of the character screen; the only sender)
status: verified
date: 2026-11-19
---

# 0x07E0 CharacterListRequest (C2S)

Empty message sent by `FUN_140020bc0` every time the client installs the character-screen handler: after [0x058F SessionAuth](0x058F-SessionAuth.md) (`FUN_140038120` / `FUN_140046340`), after same-realm [0x07DF SelectRealm](0x07DF-SelectRealm.md) (`FUN_140045b70` / `FUN_140047730`), after [0x0594 LeaveWorld](0x0594-LeaveWorld.md) (`to_character_select == 1`), and when leaving `ErrorScreen` with an open connection (`FUN_140033d60`). Travels inside `0x0244{0x07E0}` under the session cipher without a `0x038C` layer `[code]`.

**Where in the flow:** `character_select` — sent on every entry to the character-screen state `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload: `FUN_140001ba0` only checks that the message pointer is non-null `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- `FUN_140020bc0` is the sole sender of `0x07E0`; that S2C [0x0117 CharacterList](0x0117-CharacterList.md) is the server's response is inferred from the login/logout flow `[inferred]`.

## Evidence

- Registry entry: opcode 2016 (`struct_size = 1`, `size = FUN_140001b70`, `write = FUN_140001ba0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140001b70`, `FUN_140001ba0`, `FUN_140020bc0`) matched the empty payload and all character-screen entry call sites field-for-field. Promoted to `status: verified`.
