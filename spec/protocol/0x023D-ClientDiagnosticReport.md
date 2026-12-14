---
opcode: 0x023D
name: ClientDiagnosticReport
direction: C2S
client_functions:
  write: FUN_1400821d0
  size: FUN_140082180
  sender: FUN_1403fa810
status: derived
date: 2026-11-18
---

# 0x023D ClientDiagnosticReport (C2S)

Sends a structured client diagnostic/telemetry record containing two bitfields, six 64-bit counters/IDs, and a wide string. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent by `FUN_1403fa810` for client diagnostic reporting.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 6 | bits | `category` | 6-bit diagnostic category (`+0x00`) |
| 1 | 10 | bits | `subcategory` | 10-bit diagnostic code (`+0x04`) |
| 2 | 64 | u64 | `value_08` | 64-bit value (`+0x08`, `FUN_1400a7160`) |
| 3 | 64 | u64 | `value_10` | 64-bit value (`+0x10`, `FUN_1400a7160`) |
| 4 | 64 | u64 | `value_18` | 64-bit value (`+0x18`, `FUN_1400a7160`) |
| 5 | 64 | u64 | `value_20` | 64-bit value (`+0x20`, `FUN_1400a7160`) |
| 6 | 64 | u64 | `value_28` | 64-bit value (`+0x28`, `FUN_1400a7160`) |
| 7 | 64 | u64 | `value_30` | 64-bit value (`+0x30`, `FUN_1400a7160`) |
| 8 | str | wstring | `message` | UTF-16 diagnostic text (`+0x38`, `FUN_140336040`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`6 + 10 + 6*64 = 400` bits `0x190` + `wstring`) and sender `FUN_1403fa810` are `[code]`-proven.
- Unproven: exact server analytics meaning of `value_08..value_30`.
