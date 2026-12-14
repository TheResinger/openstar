---
opcode: 0x0592
name: LoginRequest
direction: C2S
client_functions:
  write: FUN_14007dd40 (nested FUN_1400c2f70, FUN_1400a8780, FUN_14007dc80)
  size: FUN_14007dcd0
  sender: FUN_14003a620 (called from FUN_140037b70 on login 0x0003 ServerHello), sent inside 0x0244
status: derived
date: 2026-11-19
---

# 0x0592 LoginRequest (C2S)

The client's answer to the login server's `0x0003 ServerHello`: client build `0x3EAA`, archive digest, NUL-terminated fixed-capacity account string, STS user/game-token GUIDs, and client/hardware telemetry (`680`-byte struct) `[code]`.

**Where in the flow:** `login` — after `0x0003 ServerHello`, sent inside `0x0244` under the startup cipher seed (see [_CIPHER.md](_CIPHER.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | s32 | `build` | client build `0x3EAA` (`16042`, `+0x00`) `[code]` |
| 1 | 64 | u64 | `unknown_8` | client file-digest accumulator from `DAT_140c635f0 + 0x1628` (`+0x08`) `[code][unproven]` |
| 2 | 16 + n x 16 | wstring16 | `account` | fixed-capacity wide string (`+0x10..+0x205`, `FUN_1400c2f70`, capacity `0xFB`): `u16` count = `wcslen + 1`, followed by `count` UTF-16LE code units **including** the trailing `0x0000` NUL `[code]` |
| 3 | struct | Guid16 | `guid_a` | STS `UserId` from `LoginFinish` (`+0x208..+0x217`, parsed via `UuidFromStringA` from `DAT_140c671c0`) `[code]` |
| 4 | struct | Guid16 | `guid_b` | STS game token from `RequestGameToken` (`+0x218..+0x227`, parsed via `UuidFromStringA` from `DAT_140c67200`) `[code]` |
| 5 | 32 | u32 | `unknown_228` | `FUN_140335360(DAT_140c66ff0)` (`+0x228`, local IPv4 address `[inferred]`) `[code][unproven]` |
| 6 | 32 | u32 | `unknown_22c` | `*(u32 *)(DAT_140c7aac0 + 8)` (`+0x22C`, client locale ID `[inferred]`) `[code][unproven]` |
| 7 | 32 | u32 | `unknown_230` | `*(u32 *)(DAT_140c635f0 + 0x1708)` (`+0x230`) `[code][unproven]` |
| 8 | 32 | u32 | `unknown_234` | `DAT_140c67244` (`+0x234`) `[code][unproven]` |
| 9 | struct | HardwareA | `hardware_a` | three `wstring`s + five `u32`s (`+0x238..+0x267`, `FUN_14007d9c0`, populated from `DAT_140c635f0 + 0x15c..`) `[code][unproven]` |
| 10 | 32 | u32 | `hardware_mid` | 32-bit word (`+0x268`, written by `FUN_14007d010` inside `FUN_14007dc80`) `[code][unproven]` |
| 11 | struct | HardwareB | `hardware_b` | one `wstring` + five `u32`s (`+0x270..+0x28F`, `FUN_14007da70`) `[code][unproven]` |
| 12 | struct | HardwareC | `hardware_c` | four `u32`s (`+0x290..+0x29F`, `FUN_14007d4a0`) `[code][unproven]` |
| 13 | 32 | u32 | `unknown_2a0` | `**(u32 **)(DAT_140c635f0 + 0x16e8)` (`+0x2A0`) `[code][unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Evidence

- Registry entry: opcode 1426 (`struct_size = 680`, `size = FUN_14007dcd0`, `write = FUN_14007dd40`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007dcd0`, `FUN_14007dd40`, `FUN_1400c2f70`, `FUN_14007dc80`, `FUN_14007d9c0`, `FUN_14007da70`, `FUN_14007d4a0`, `FUN_140037b70`, `FUN_14003a620`) matched all 14 wire rows (including `FUN_1400c2f70`'s `u16 (wcslen + 1)` + NUL-terminated UTF-16LE `wstring16` encoding) field-for-field. Kept `status: derived` because the telemetry and hardware fields (`unknown_*`, `HardwareA/B/C`) retain `[unproven]` semantics.
