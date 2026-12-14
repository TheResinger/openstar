---
opcode: 0x059F
name: EldanForgeRequest
direction: C2S
client_functions:
  write: FUN_1400a5220
  size: FUN_1400a5210
  sender: FUN_1403c1580 (ActionConfirmButton FUN_140515fe0)
  uses: FUN_1403d3800
status: derived
date: 2026-11-18
---

# 0x059F EldanForgeRequest (C2S)

Submits four `ItemLocation` container/slot pairs to combine/fuse items in the Eldan Forge UI (`EldanForgeRequested`). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: sent when clicking the Eldan Forge `ActionConfirmButton` (`FUN_140515fe0` -> `FUN_1403c1580`), setting `world + 0x6f98 = 1` and firing window event `EldanForgeRequested`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 4 x struct | ItemLocation[4] | `locations` | four `(9-bit location, u32 slot)` item locations (`+0x00..+0x1f`, `4 x 41 = 164` bits; each validated `< 300`, `slot != 0xffffffff`, and `FUN_1403d3800` valid) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`4 x 41 = 164` bits `0xa4` in `FUN_1400a5210` / `FUN_1400a5220`), `FUN_1403d3800` validation in `FUN_1403c1580`, and `EldanForgeRequested` window event in `FUN_140515fe0` are `[code]`-proven.
- Unproven: server-side Eldan Forge recipe/fusion output rules (validated server-side after `FUN_1403d3800`).
