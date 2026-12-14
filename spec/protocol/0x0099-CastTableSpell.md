---
opcode: 0x0099
name: CastTableSpell
direction: C2S
client_functions:
  write: FUN_140093af0
  size: FUN_140093ae0
  sender: FUN_14039bf20 (action executor case 6; FUN_14056fbe0)
  send: FUN_1403f4900
status: verified
date: 2026-11-19
---

# 0x0099 CastTableSpell (C2S)

Explorer scavenger-dig cast request selecting one of the three global Explorer search spells by proximity band `[code][table]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`. `client_cast_id` is the client's per-cast counter (`DAT_140c1e71c`, incremented in `FUN_14053c500`, stored at `cast_object + 0x60`) `[code]`.

**Where in the flow:** in world — Explorer path action (`FUN_14056fbe0`) scavenger-clue dig fallback `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast counter (`+0x00`) `[code]` |
| 1 | 2 | bits | `proximity_band` | `0..2` index (`+0x04`) into `GameFormula.tbl` row `1012` (`0x3F4`, `FUN_140200220(0x3F4)` columns `+0x04`, `+0x08`, `+0x0C`) = `Spell4.tbl` `27712` (`1s`), `27713` (`2s`), `27714` (`3s`) `"Searching"` (`Spell4Base` `14196..14198`) `[code][table]` |
| 2 | 14 | bits | `clue_id` | `PathExplorerScavengerClue.tbl` row ID (`+0x08`, carried by the executor at `world + 0x66A4`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Explorer's path action (`FUN_14056fbe0`) tries a beacon or power-map action before this dig fallback `[code]`. The dig loop resolves stored clues with `FUN_140722000` and keeps type `2` (`Dig`) at `0x14056feac`; the location comes from the map updated by [0x06B8 PathMessage06B8](0x06B8-PathMessage06B8.md) `[code]`.
- At `0x14056ff7b–0x14056ff9e` the sender computes `ratio = 1 - distance / radius` and chooses band `0` (`Spell4` `27712`, `1000 ms` = 1s cast) for `ratio <= 0`, band `1` (`Spell4` `27713`, `2000 ms` = 2s cast) for `0 < ratio <= 0.5`, and band `2` (`Spell4` `27714`, `3000 ms` = 3s cast) for `ratio > 0.5` (`0x140b79e48 == 0.5f`) `[code][table]`.
- Candidates are sorted with `FUN_140573980` (`0x14056fbd0` ratio comparator) and the top candidate's `(proximity_band, clue_id)` is passed to `FUN_14039bf20` at `0x140570087–0x140570095` `[code]`.

## Evidence

- Registry entry: opcode 153 (`struct_size = 12`, `size = FUN_140093ae0`, `write = FUN_140093af0`), from `FUN_14006c290` at `0x140074066` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140074066`, `FUN_140093ae0`, `FUN_140093af0`, `FUN_14039bf20`, `FUN_14056fbe0`, `GameFormula.tbl` row `1012`) matched the fixed 48-bit (`32 + 2 + 14`) layout field-for-field and resolved `GameFormula[1012]` to `Spell4` `27712, 27713, 27714`. Promoted `status` from `derived` to `verified`.
