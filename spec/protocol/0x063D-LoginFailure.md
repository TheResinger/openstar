---
opcode: 0x063D
name: LoginFailure
direction: S2C
client_functions:
  read: FUN_140081b60
  dispatcher: FUN_1400370d0 (`login`)
  handler: FUN_140037db0 -> FUN_1400383a0 / FUN_1400384b0 (`LoginError`)
status: verified
date: 2026-11-19
---

# 0x063D LoginFailure (S2C)

Refuses a login attempt and fires `LoginError` with either a rate-limit wait message (`code == 0x15`) or an error code from `detail` `[code]`.

**Where in the flow:** `login` — sent in response to C2S [0x0592 LoginRequest](0x0592-LoginRequest.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `code` | `0x15` (`21`) = too many login attempts (`+0x00`, formats `LocalizedText.tbl` `0x95D19` with `retry_seconds`); any other value passes `detail` to `FUN_1400383a0` `[code][table]` |
| 1 | 32 | u32 | `detail` | secondary error code (`+0x04`), passed to `FUN_1400383a0` -> `LoginError` when `code != 0x15` `[code]` |
| 2 | 32 | f32 | `retry_seconds` | wait duration, in days (`+0x08`, `FUN_14006c1c0`), scaled by `DAT_140b7a064` (24) to the hours the text speaks of and formatted as `L"%-1.1f"` into `0x95D19` when `code == 0x15` `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `f32` = 32 bits read with `FUN_14006c1c0` and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Evidence

- Registry entry: opcode 1597 (`struct_size = 12`, `read = FUN_140081b60`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140081b60`, `FUN_1400370d0`, `FUN_140037db0`, `FUN_1400383a0`, `FUN_1400384b0`) matched all 3 wire fields (`u32 code`, `u32 detail`, `f32 retry_seconds`) and the `code == 0x15` vs `FUN_1400383a0` dispatch field-for-field. Promoted to `status: verified`.
