---
opcode: 0x0171
name: PlayerPhaseMasks
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatch_case: 0x1403ef129
  uses: FUN_1403e1400, FUN_1405f9e30, FUN_1405fbb10, FUN_140744860, FUN_1403f7e50, FUN_1403f8070, FUN_1403f8270, FUN_14068a500, FUN_14068f700, 0x14049e640, FUN_140459330, FUN_14061b900, FUN_140623d40
status: derived
date: 2026-11-18
---

# 0x0171 PlayerPhaseMasks (S2C)

Sets the controlled player's two 32-bit phase bitmasks on the client world object (`world+0x674c` and `world+0x6750`), then re-evaluates phase-gated client world events (`ClientEventAction.tbl` / `Prerequisite.tbl`) and refreshes active quest objective map locations (`WorldLocation2.tbl`). For the complete 5-layer quest phasing, group visibility, `ClientEvent`, and Phase-1 vignette specification (including `SpellEffectType 34` `ChangePhase` and Galeras `Q4508`), see [../rules/phasing.md](../rules/phasing.md).

**Where in the flow:** in world: sent whenever the controlled player's occupied phase mask or visible phase mask changes from the world-construction default `{0x00000001, 0x00000001}` (or on zone/world entry if the player is placed into a non-default phase).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `player_phase_mask` | bitmask of phases (`0..31`) the controlled player occupies; stored at `world+0x674c` |
| 1 | 32 | u32 | `visible_phase_mask` | bitmask of phases (`0..31`) visible to the controlled player; stored at `world+0x6750` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer (total payload: 64 bits / 8 bytes after the `0x038C` inner header).

## Behaviour

- **Default / reset state (`FUN_1403e1400`):** `CWorld` construction initializes `ESI = 1` (`0x1403e1425`) and stores `*(u32*)(world+0x674c) = 1` (`0x1403e2c86`) and `*(u64*)(world+0x6750) = 1` (`0x1403e2c8c`). Bit `0` (`0x00000001`) is the unphased base world; a newly constructed world already has both masks set to `1` before any `0x0171` arrives.
- **World dispatch handler (`0x1403ef129..0x1403ef16a` in `FUN_1403ec6a0`):**
  1. Writes `*(u32*)(world+0x674c) = msg->player_phase_mask` (`0x1403ef135`) and `*(u32*)(world+0x6750) = msg->visible_phase_mask` (`0x1403ef145`).
  2. Calls `FUN_1405f9e30(*(DAT_140c65ba8), *(DAT_140c65ba8) + 0x160, 0)` (`0x1403ef14b`), firing trigger `0` on the client event manager (`DAT_140c65ba8`) and tail-calling `FUN_1405fa3b0` -> `FUN_1405fa4d0` to re-evaluate `Prerequisite.tbl` conditions on active client world/skybox/audio/clutter events (`ClientEventAction.tbl`).
  3. If `**(u64**)DAT_140c65b80 != 0` (the quest log manager), calls `FUN_1405fbb10` (`0x1403ef163`), iterating every active quest node in `questMgr+0x08` and calling `FUN_140611710` (`-> FUN_140611390` / `FUN_140553790`) to recompute quest objective map indicators.
- **Downstream client effects (all 19 instructions referencing `+0x674c` or `+0x6750` in `WildStar64.exe`):**
  1. **Controlled-unit self-visibility (`(world+0x674c & world+0x6750) == 0`):**
     - `FUN_140459330` (`0x140459b57..0x140459b65`) tests `(*(u32*)(world+0x6750) & *(u32*)(world+0x674c))`; when `0`, it forces the controlled unit's render opacity to `0.0f`.
     - `FUN_14061b900` (`0x14061c4f5..0x14061c503`) and `FUN_140623d40` (`0x140623db2..0x140623dc0`) skip visual effect and attachment spawns on the controlled unit when `(world+0x674c & world+0x6750) == 0`.
     - **Server invariant:** `player_phase_mask & visible_phase_mask` must remain non-zero during normal play; sending `{0, 0}` turns the player's own model invisible and suppresses its VFX.
  2. **Group member phase visibility (`GroupLib.GetMemberVisibility(idx)`, `FUN_140744860`):**
     - Compares the local world masks against the group member's masks received in [0x0466](0x0466-GroupMemberStats.md) (`member+0xEC` and `member+0xF0`):
       - `bCanISee = (*(u32*)(member+0xEC) & *(u32*)(world+0x6750)) != 0` (`0x14074491a`)
       - `bCanSeeMe = (*(u32*)(member+0xF0) & *(u32*)(world+0x674c)) != 0` (`0x1407449fc`)
     - Consumed by `GroupDisplay.lua:842` (`not tVisibility.bCanISee` shows the `Group_WrongPhaseMember` phased-out icon). Note that because `world+0x674c` is the phases the local player *occupies* and `world+0x6750` is the phases the local player *sees*, `member+0xEC` (labelled `phases_i_see` in [0x0466](0x0466-GroupMemberStats.md) and [_GROUPS.md](_GROUPS.md)) represents the member's occupied `player_phase_mask`, while `member+0xF0` (`phases_see_me` in `0x0466`) represents the member's `visible_phase_mask`.
  3. **`WorldLocation2.tbl` phase filtering (`world+0x674c`):**
     - `WorldLocation2.tbl` stores `+0x28 worldId` (`u32`), `+0x2c worldZoneId` (`u32`), and `+0x30 phases` (`u32` bitmask: `1` = base phase 0, `0xFFFFFFFF` = all phases).
     - Map, quest, and path location resolvers `FUN_1403f7e50` (`0x1403f7f26`), `FUN_1403f8070` (`0x1403f8136`), `FUN_1403f8270` (`0x1403f82c6`), `FUN_14068a500` (`0x14068a778`), and `FUN_14068f700` (`0x14068f98f`, `0x14068fa79`) require bitwise `(worldLocation2->phases & *(u32*)(world+0x674c)) != 0` alongside equality `worldLocation2->worldId == world->GetWorldId()`, testing `player_phase_mask` (never `worldZoneId`).
  4. **`Prerequisite.tbl` phase conditions (`world+0x6750`, `0x14049e640`):**
     - `FUN_1404a2100` dispatches `PrerequisiteType` `24` (`vtable+0x290`, `0x140b679d0`) and `25` (`vtable+0x298`, `0x140b679d8`) to the same function `0x14049e640(this, unit, comparison, value)` (145 condition slots across `Prerequisite.tbl`).
     - `0x14049e640` executes `BT dword ptr [world+0x6750], value` (`0x14049e652`), testing bit `(value & 0x1f)` of `visible_phase_mask`: returns `bit == 1` when `comparison == 1`, `bit == 0` when `comparison == 2`, and `0` otherwise.
  5. **Non-controlled units:** the client does not filter `0x0262` (`RegisterWorldUnit`) units by phase mask; spawning and despawning non-controlled units across phases is enforced server-side via AOI visibility.

## Confidence and open questions

- **High confidence (derived directly from client binary, `.tbl` data, and UI Lua):** S2C-only registration (`0x140072659`), 64-bit `{u32 player_phase_mask, u32 visible_phase_mask}` layout (`FUN_14007a040`), `{1, 1}` world initialization (`FUN_1403e1400`), inline world handler (`0x1403ef129`), and all 19 binary consumers of `world+0x674c` and `world+0x6750`.
- **Unproven from client binary alone:**
  1. Server-side distinction between `PrerequisiteType` `24` and `25` (`localizedTextIdError` `78871` vs `78872` in `PrerequisiteType.tbl`, e.g. player vs target unit phase on the server): on the client both vtable slots point to `0x14049e640`, ignore the `unit` and `objectId` parameters, and test `world+0x6750`.
  2. Exact server rules computing `player_phase_mask` vs `visible_phase_mask` from active quests/spells (server-side phase management).

## Evidence

- Registry entry: opcode 369 (`0x140072659..0x140072685`).
- Capture verification is pending.
