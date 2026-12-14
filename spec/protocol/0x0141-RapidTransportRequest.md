---
opcode: 0x0141
name: RapidTransportRequest
direction: C2S
client_functions:
  write: FUN_14007ab80
  size: FUN_14007ab70
  sender: FUN_1403993c0 (ActionConfirmButton kind 0x10 `RapidTransport` handler FUN_140520710; queued stand-up executor FUN_14039eaf0 case 12)
status: derived
date: 2026-11-18
---

# 0x0141 RapidTransportRequest (C2S)

Requests a Rapid Transport spell cast (`Spell4` `82922` Cash or `82956` Service Tokens) to a chosen `TaxiNode.tbl` destination. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world: the player opens `TaxiMap` in Rapid Transport mode (`InterfaceMenuList`, `unitTaxi == nil`) and clicks the `ActionConfirmButton` (`RapidTransport` action data `{16, nNodeId}`). See [_TAXI.md](_TAXI.md#5-rapid-transport-0x0141) for the full lifecycle and pricing formulas.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 14 | bits | `taxi_node_id` | `TaxiNode.tbl` destination ID (`msg[0]`, stored at taxi manager `DAT_140c659d0 + 0x188` during local cast validation) |
| 1 | 32 | u32 | `client_cast_id` | client cast counter (`cast_object + 0x60`, incremented from `DAT_140c1e71c` in `FUN_14053c500`) |

Total payload: 46 bits (6 bytes padded). Note that unlike `0x0098` / `0x009A` / `0x009D`, `taxi_node_id` precedes `client_cast_id` on the wire (`FUN_14007ab80`).

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- **Spell selection (`FUN_140520710`, [code]+[table]):** reads `GameFormula` row `1307` (`0x51b`):
  - `dataint0 = 82922` (`Rapid Transport - Global - Tier 1`, `Spell4Base = 58296`, `castTime = 5000` ms, `spellCoolDown = 3,600,000` ms = 1 hour, Cash cost).
  - `dataint01 = 82956` (`Rapid Transport - Global - Service Tokens - Tier 1`, `Spell4Base = 58330`, `castTime = 5000` ms, `spellCoolDown = 0`, Service Token cost).
  - Scans the player's active cooldown list (`player_unit + 0x1608`) for `82922`. If `82922` is not on cooldown, casts `82922`; if `82922` is on cooldown, casts `82956`. Neither spell ID is sent on the wire — the server must apply the same cooldown test on `82922` to choose Cash vs Service Tokens.
- **Local eligibility & cost checks (`FUN_1403993c0` -> `FUN_1403988d0` -> `FUN_1403b1f40` `case 0x8b`, `SpellEffectType` `139`, [code]+[table]):**
  - Destination `TaxiNode` must exist in `T + 0x30` (`taxiNodeTypeEnum != 1`), match player faction (`FUN_1404adb70`), satisfy Rapid Transport unlock (`(flags & 1) != 0 && taxiNodeTypeEnum in {0, 2}`, or unmentored player level `unit + 0x38 >= autoUnlockLevel` via `FUN_1404ada70`), and not lie within `GameFormula[1323].datafloat0 = 200.0` m in the same `worldId` (`FUN_1404adfe0`); otherwise returns `Spell4CastResult` `330` (`0x14a`, `RapidTransport_Invalid`).
  - Cash cost (`82922`, `FUN_1404af1e0`): `base = contentTier * GameFormula[1310].datafloat0 * GameFormula[952].datafloat0 = contentTier * 40.0 * 132.75 = contentTier * 5310.0` copper; same-world adds 3D Euclidean distance `dist(player_pos, dest_pos)`, cross-world adds `contentTier * GameFormula[1310].datafloat01 = contentTier * 2500.0` copper (total `contentTier * 7810` copper). Fails with `Spell4CastResult` `19` (`NotEnoughCash`) if `world + 0x1ba8 < cost`.
  - Service Token cost (`82956`, `FUN_1404af440`): `min(GameFormula[1310].dataint01, GameFormula[1310].dataint0 + max(0, contentTier - 1)) = min(10, 2 + max(0, contentTier - 1))` Service Tokens (account currency `9`). Fails with `Spell4CastResult` `331` (`0x14b`, `ServiceTokens_InsufficentFunds`) if insufficient.
- **Sit / emote stand-up deferral (`FUN_1403993c0` lines 88–97, [code]):** if `controlled_unit + 0x1cc != 0`, sends stand-up (`FUN_1403a2550`) and queues executor action `0x0c` (`world + 0x6648 = 0xc`, `world + 0x6650 = spell_id`, `world + 0x66a0 = taxi_node_id`), returning cast result `2`.
- **Local UI feedback (`FUN_140520710` line 178, [code]):** fires the Window event `"RapidTransportResult"(taxi_node_id, cast_result)` on the `ActionConfirmButton` immediately (`TaxiMap.lua` closes the window when `cast_result == 0`). There is no dedicated S2C Rapid Transport result opcode; the server drives the 5000 ms cast through standard spell S2C messages (`0x07FD` / `0x07FE` / `0x07FC` / `0x0804`) and teleports the player on completion ([inferred] server response from client handlers; not yet capture-verified).

## Evidence

- Registry entry: opcode 321 (`0x0141`).
- Capture verification is pending.
