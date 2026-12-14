---
opcode: 0x00B2
name: ActionSetCacheClear
direction: S2C
client_functions:
  read: FUN_1400807f0
  dispatcher: 0x1403f0f36
  handler: FUN_1403cd9e0
status: verified
date: 2026-11-19
---

# 0x00B2 ActionSetCacheClear (S2C)

Resets cached staged ability-point / action-set state and fires `AbilityBookChange` `[code]`.

**Where in the flow:** in world — after action sets or learned abilities changed `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 1 | bool | `log_change` | when `1` (`+0x00`), `FUN_1403cd9e0` also records combat-log event type `0x1F` for the local player (`FUN_14060afe0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Resets `*(uint *)(world + 0x6DDC) = 0xFFFFFFFF` and `*(uint64_t *)(world + 0x6EB8) = 0`, fires Apollo event `AbilityBookChange`, and when `log_change != 0` writes combat-log record `0x1F` (`FUN_14060afe0`) for the local player unit (`world + 0x78`) `[code]`.

## Evidence

- Registry entry: opcode 178 (`struct_size = 4`, `read = FUN_1400807f0`), from `FUN_14006c290` at `0x14006d7b9` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006d7b9`, `FUN_1400807f0`, `FUN_1403ec6a0` at `0x1403f0f36`, `FUN_1403cd9e0`) matched the 1-bit `bool` layout and `AbilityBookChange` / combat-log `0x1F` behaviour field-for-field. Promoted `status` from `derived` to `verified`.
