---
opcode: 0x04F5
name: DonateCommunityDecor
direction: C2S
client_functions:
  size: FUN_14009d9d0
  write: FUN_14009da00
  write_record: FUN_14009d0a0
  send: FUN_1404b9ca0
  lua: FUN_1406acea0
status: derived
date: 2026-11-18
---

# 0x04F5 DonateCommunityDecor (C2S)

Donates crated decor to a Housing Community (`Residence:DonateDecorToCommunityFromCrate(idLow, idHi)` `FUN_1406acea0` -> `FUN_1404b9ca0`, world selector `3`).

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of 700-bit `HousingDecorEntry` records (`+0x00`; always `1` in `FUN_1404b9ca0`) |
| 1 | count x struct | HousingDecorEntry[count] | `entries` | 700-bit decor records (`*(+0x08)`, `FUN_14009d0a0`; see [HousingDecorEntry](_STRUCTS.md#housingdecorentry)) |

`FUN_1404b9ca0` refuses locally when `HousingDecorInfo.flags` has `0x08` (`FUN_140203da0`) or when the community donation rate limit (`10` per `1000` ms) is exceeded. It zero-initializes one `0x68`-byte `HousingDecorEntry`, populates `residence` (`+0x00/+0x08`), `decor_id` (`+0x10`), and `decor_info_id` (`+0x4c`), and leaves the remaining fields zero.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140076ffb`, `FUN_14009d9d0`, `FUN_14009da00`, `FUN_14009d0a0`, `FUN_1404b9ca0`) matched the `32 + count * 700` bit layout field-for-field and linked the shared `HousingDecorEntry` definition. Set `status: derived` because server handling of `count > 1` and non-zero auxiliary `HousingDecorEntry` fields is unproven in the client binary.
