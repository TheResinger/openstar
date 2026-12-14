---
opcode: 0x0252
name: ContractGoodQualityChanged
direction: S2C
client_functions:
  read: FUN_14008fc90
  handler: FUN_14048a460 (world dispatcher case 0x1403f10f7)
  uses: FUN_140762620 (ContractsLib.GetPeriodicContracts), FUN_14048a2b0
status: derived
date: 2026-11-18
---

# 0x0252 ContractGoodQualityChanged (S2C)

Updates the currently offered `ContractQuality.Good` (`1`) repeatable contracts per `ContractsLib.ContractType` (`DAT_140c65930 + 0x120..+0x128`) and fires `ContractGoodQualityChanged(pvp_contract, pve_contract)`.

**Where in the flow:** in world (Level 50 Contracts board, `Contracts.lua` L77): sent on login and whenever the player completes or rotates their repeatable `Good`-tier PvP or PvE contract (`PeriodicQuestSet.tbl` / `Quest2.tbl`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `none_contract_id` | slot `[0]` (`ContractsLib.ContractType.None = 0`) stored at `DAT_140c65930 + 0x120` (`+0x00`; read in a 12-byte `FUN_140337160` block, unread by `GetPeriodicContracts`) |
| 1 | 32 | u32 | `pvp_contract_id` | active `ContractQuality.Good` (`1`) PvP contract `Quest2.tbl` ID (`ContractsLib.ContractType.Pvp = 1`, `+0x04` -> `DAT_140c65930 + 0x124`, 1st `Game.Contract` arg of `ContractGoodQualityChanged`) |
| 2 | 32 | u32 | `pve_contract_id` | active `ContractQuality.Good` (`1`) PvE contract `Quest2.tbl` ID (`ContractsLib.ContractType.Pve = 2`, `+0x08` -> `DAT_140c65930 + 0x128`, 2nd `Game.Contract` arg of `ContractGoodQualityChanged`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- 12-byte raw wire read (`FUN_14008fc90` -> `FUN_140337160(..., 0xc)` = three LE `u32` words at bit offset 0), storage at `DAT_140c65930 + 0x120..+0x128` indexed by `ContractsLib.ContractType` (`0 = None`, `1 = Pvp`, `2 = Pve`), `Good`-quality (`1`) gate in `FUN_14048a2b0` / `ContractsLib.GetPeriodicContracts` (`FUN_140762620`), and `ContractGoodQualityChanged` (`"BB"`, `Contracts.lua:77`) are `[code][table][lua]`-proven.
- Server value placed in unused slot `[0]` (`none_contract_id`, `0` expected) is unread by Lua getters `[code]`.
