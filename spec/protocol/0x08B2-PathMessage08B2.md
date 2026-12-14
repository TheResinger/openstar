---
opcode: 0x08B2
name: PathMessage08B2
direction: S2C
client_functions:
  read: FUN_14007ad00
  dispatcher: 0x1403edbae
  handler: FUN_1404842a0
  uses: FUN_1403d90d0, FUN_14021fc40
status: verified
date: 2026-11-18
---

# 0x08B2 PathMessage08B2 (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | World unit ID (`+0x00`, resolved via `FUN_1403d90d0`) `[code]` |
| 1 | 14 | bits | `creature_info_id` | `PathScientistCreatureInfo.tbl` row ID (`+0x04`) `[code][table]` |

The dispatcher resolves the world unit, requires its creature
record, then reads that record's ID to pass to the handler at
`0x1403edbd4` `[code]`. The message targets a unit on the wire, while the
update is keyed by its **creature type** inside the client `[code]`.
`FUN_14021fc40` resolves the row using the binary table descriptor
named `PathScientistCreatureInfo` `[code][table]`. A missing row is ignored `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14006c7ef`, `FUN_14007ad00`, `0x1403edbae`, `FUN_1404842a0`) matched the fixed 46-bit (`32 + 14`) layout and creature-keyed insertion field-for-field. Promoted `status` from `partial` to `verified`.
