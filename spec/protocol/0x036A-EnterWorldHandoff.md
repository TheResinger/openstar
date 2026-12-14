---
opcode: 0x036A
name: EnterWorldHandoff
direction: S2C
client_functions:
  read: FUN_14007e950
  handlers: FUN_1400465c0 (`realm_select`, via `FUN_140045a70`), FUN_140020ea0 (`character_select`), FUN_1403b6d10 (`world`, dispatcher case `0x1403ec82f`)
  uses: FUN_1400168a0 (builds `logoutReason` localized text at `client + 0x1700`), FUN_1400481b0
status: derived
date: 2026-11-19
---

# 0x036A EnterWorldHandoff (S2C)

Server-initiated disconnect / forced-logout notice across `realm_select`, `character_select`, and `world`: releases the active realm connection, formats a localized disconnect message (`logoutReason`) into `client + 0x1700`, and transitions to the pregame disconnect/reason screen (`FUN_1400481b0`) (note: despite the historical ledger name `EnterWorldHandoff`, `0x036A` closes the connection rather than entering the world; see `_MACHINERY.md` section 5) `[code]`.

**Where in the flow:** `realm_select`, `character_select`, or `world` — forced disconnect with a reason code `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `reason_code` | 5-bit disconnect/logout reason (`+0x00`), mapped by `FUN_1400168a0` to `LocalizedText.tbl` reason IDs (`6` -> `0x99E57`, `7` -> `0x99E56`, `8` -> `0x99E59`, `12` -> `0x99E5A`, `15` -> `0x9C1AA`, `16` -> `0xA147D`, `19` -> `0xA8577`, `20` -> `0xA89C9`, all other values -> `0x99E58`) and substituted into token `L"logoutReason"` (`0x99E55`) at `client + 0x1700` `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Behaviour

- `realm_select` (`FUN_1400465c0`), `character_select` (`FUN_140020ea0` at `0x140021262`), and `world` (`FUN_1403ec6a0` case `0x1403ec82f` -> `FUN_1403b6d10`) all format `reason_code` via `FUN_1400168a0`, release their connection reference, and route the message through `FUN_1400481b0` `[code]`.

## Evidence

- Registry entry: opcode 874 (`struct_size = 4`, `read = FUN_14007e950`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007e950`, `FUN_140045a70`, `FUN_1400465c0`, `FUN_140020ea0`, `FUN_1403ec6a0` at `0x1403ec82f`, `FUN_1403b6d10`, `FUN_1400168a0`, `FUN_1400481b0`) matched the 5-bit `reason_code` layout field-for-field, added the in-world handler `FUN_1403b6d10`, and resolved all `FUN_1400168a0` `LocalizedText.tbl` switch cases. Kept `status: derived` per standing rule because the in-world handler and reason-code switch table were added on this pass.
