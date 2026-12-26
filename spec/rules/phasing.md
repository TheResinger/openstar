---
title: Quest-State Phasing, Plane Shifts, Group Visibility & Environment Triggers (Phase 1)
status: derived
date: 2026-11-19
client_functions:
  - FUN_14007a040
  - FUN_14007ea30
  - FUN_140083d30
  - FUN_14008e670
  - FUN_140096fa0
  - FUN_1403b5ad0
  - FUN_1403c1080
  - FUN_1403d9590
  - FUN_1403d9760
  - FUN_1403dc280
  - FUN_1403e1400
  - FUN_1403ec6a0
  - 0x1403ef0e3
  - 0x1403ef129
  - 0x1403ef213
  - FUN_1403f7e50
  - FUN_1403f8070
  - FUN_1403f8270
  - FUN_14043e960
  - FUN_14043f0b0
  - FUN_14043f130
  - FUN_140456960
  - FUN_140458140
  - FUN_140459330
  - FUN_14045e740
  - FUN_14046c300
  - FUN_14046c4d0
  - FUN_14046c6a0
  - FUN_14046c700
  - FUN_14046e720
  - FUN_140479560
  - FUN_1404852b0
  - 0x14049e610
  - 0x14049e640
  - FUN_1404a2100
  - FUN_14054f5e0
  - FUN_14054f710
  - FUN_14056c3ec
  - FUN_140575dd0
  - FUN_1405787d0
  - FUN_1405a8b30
  - FUN_1405f9bb0
  - FUN_1405f9e30
  - FUN_1405fa070
  - FUN_1405fa2d0
  - FUN_1405fa3b0
  - FUN_1405fa4d0
  - FUN_1405fa640
  - FUN_1405fa6c0
  - FUN_1405fa730
  - FUN_1405fac80
  - FUN_1405fade0
  - FUN_1405fb670
  - FUN_1405fb830
  - FUN_1405fbb10
  - FUN_1405fbdc0
  - FUN_140602320
  - FUN_1406026e0
  - FUN_140603380
  - FUN_140607120
  - FUN_140607490
  - FUN_140611710
  - FUN_1406139c0
  - FUN_14061b900
  - FUN_140623d40
  - FUN_14068a500
  - FUN_14068f700
  - FUN_140718120
  - FUN_140744860
  - FUN_14079e980
tables:
  - WorldLocation2.tbl
  - Prerequisite.tbl
  - PrerequisiteType.tbl
  - ClientEvent.tbl
  - ClientEventAction.tbl
  - Creature2.tbl
  - Quest2.tbl
  - QuestObjective.tbl
  - QuestDirection.tbl
  - QuestDirectionEntry.tbl
  - CommunicatorMessages.tbl
  - Spell4.tbl
  - Spell4Effects.tbl
  - VisualEffect.tbl
  - WorldSky.tbl
  - SoundZoneKit.tbl
  - WorldZone.tbl
related_opcodes:
  - 0x0171
  - 0x0172
  - 0x0262
  - 0x0355
  - 0x035C
  - 0x035F
  - 0x0361
  - 0x0405
  - 0x0427
  - 0x042A
  - 0x0466
  - 0x0889
  - 0x088C
  - 0x08AC
---

# Quest-State Phasing, Plane Shifts, Group Visibility, and Environment Triggers (Phase 1)

This document specifies how `WildStar64.exe` (Build 16042) determines what each player sees in the world as quests, spells, and story vignettes progress, which Phase-1 (`L1–22`) episodes use phasing (with a complete worked case study of the Galeras **Q4508 *Taken Away*** Pell raid at the XAS Forward Camp), and the exact packet sequences the server must send when a quest step changes a player's phase.

---

## 1. Five-Layer Phasing Architecture `[code][table][lua]`

WildStar splits "per-player world state" across **five distinct mechanisms** — two world-level bitmask pairs sent over the wire (`0x0171` and `0x0172`), server-side AOI spawn/despawn paired with client-evaluated `Creature2` overrides on shared `CUnit`s, group phase-mask synchronization (`0x0466`), and client-evaluated environment/map-prop actions (`ClientEvent.tbl` + `ClientEventAction.tbl`) `[code][table][lua]`:

| Layer | Wire Sync | Client Storage | Primary `.tbl` / Lua Consumers | Server vs. Client Split |
|---|---|---|---|---|
| **1. World Phase Masks** (`32` phases `0..31`) | **S2C [0x0171-PlayerPhaseMasks.md](../protocol/0x0171-PlayerPhaseMasks.md)** (`u32 occupied`, `u32 visible`) | `world + 0x674c` (occupied), `world + 0x6750` (visible); default `{1, 1}` | `WorldLocation2.phases` (`+0x30`), `PrerequisiteType 24 & 25` (`BT`), `GroupLib.GetMemberVisibility`, controlled-player self-opacity, `ClientEvent` `et == 8`. | Server tracks/computes masks (incl. `SpellEffectType 34` `ChangePhase`) and sends `0x0171`; client filters map pins, quest receivers, prerequisites, and group icons `[code][table][lua]`. |
| **2. World Plane Masks** (`8` planes `0..7`) | **S2C [0x0172-QuestWorldStateUpdate.md](../protocol/0x0172-QuestWorldStateUpdate.md)** (`u8 occupied`, `u8 visible`) | `world + 0x6754` (occupied), `world + 0x6758` (visible); default `{0, 0}` | `PrerequisiteType 232` (`TEST` mask against `world + 0x6758`), `ClientEvent` `et == 9` (*SpellSlinger Void Plane Sky*), `Spell4.prerequisiteIdCasterCast`, `Creature2.prerequisiteIdAnimState`. | Server executes `SpellEffectType 133` (`ChangePlane`, e.g. Spellslinger *Void Slip* `4`) and sends `0x0172` + AOI updates; client swaps Void skybox and gates non-Void spell casts `[code][table]`. |
| **3. Per-Unit (`CUnit`) Spawn & Presentation** | **S2C [0x0262](../protocol/0x0262-RegisterWorldUnit.md)**, **[0x0355](../protocol/0x0355-UnitDestroy.md)**, **[0x08AC](../protocol/0x08AC-UnitVisibility.md)**, **[0x0889](../protocol/0x0889-UnitDisplayFlags.md)** | `unit + 0x214` (forced hidden), `unit + 0x1900` (quest anim state), `unit + 0x35d0` (idle seq override) | `Creature2.prerequisiteIdVisibility` (**server-only**), `questAnimStateId`, `questAnimObjectiveIndex`, `prerequisiteIdAnimState`, `prerequisiteIdPriority00..04`, `VisualEffect.prerequisiteId`. | **Non-controlled units carry no phase mask on the wire.** Server spawns/despawns phased & `prerequisiteIdVisibility` units via `0x0262`/`0x0355`; client locally overrides animations, interactability, and VFX on shared units `[code][table]`. |
| **4. Group Phase Visibility** | **S2C [0x0466-GroupMemberStats.md](../protocol/0x0466-GroupMemberStats.md)** (+ **[0x042A](../protocol/0x042A-GroupLeaderPhaseChanged.md)**) | `member + 0xEC` (occupied), `member + 0xF0` (visible) — **uninitialized on join/add!** | `GroupLib.GetMemberVisibility(idx)` (`FUN_140744860`), `GroupDisplay.lua:842` (`Group_WrongPhaseMember` icon). | Server **must** send `0x0466` after `0x0427`/`0x0405` and re-broadcast `0x0466` whenever any party member's phase masks change `[code][lua]`. |
| **5. World Environment & `.area` Map Props** | Driven by `0x035C`, `0x0361`, `0x0171`, `0x0172`, `0x088C`, Public/Live Events, & chunk streaming | `CClientEventManager` (`DAT_140c65ba8`), `world + 0x7308` (loaded `.area` props), `world + 0x79ec` (`SoundZoneKit`), `world + 0x74f0` (subzone name) | `ClientEvent.tbl` (`228` rows, `et 0..9`), `ClientEventAction.tbl` (`138` rows, `at 0..7`), `WorldSky.tbl`, `SoundZoneKit.tbl`, `.area` `PRPK` `ActivePropId` states. | Zero dedicated wire packet: client evaluates `ClientEvent` prerequisites locally whenever quests, phases, planes, zones, events, or streamed chunks change `[code][table]`. |

> **No `Phase.tbl` in Build 16042 `[table]`:** There is no `Phase.tbl` (or `Phase*.tbl`) in `ClientData.archive`. Phases are raw bit indices `0..31` (`mask = 1u << phase_index`), where **Phase `0` (`0x00000001`)** is the unphased base world and **`0xFFFFFFFF` (`-1` signed)** matches all 32 phases `[code][table]`.

---

## 2. Layer 1: World Phase Bitmasks (`0x0171`, `WorldLocation2`, `PrerequisiteType 24/25`) `[code][table][lua]`

### 2.1 `CWorld` Defaults, `0x0171` Handler, & Controlled-Player Self-Visibility `[code]`

1. **World Construction Default (`FUN_1403e1400`):**
   - Sets `ESI = 1` (`0x1403e1425`) and writes `*(uint32 *)(world + 0x674c) = 1` (`0x1403e2c86`, `occupied_phase_mask`) and `*(uint64 *)(world + 0x6750) = 1` (`0x1403e2c8c`, `visible_phase_mask` = `1` and `world + 0x6754` = `0`) `[code]`.
   - Every fresh world load (`0x0009 WorldChange`) begins in **Phase 0 (`{0x00000001, 0x00000001}`)** before any `0x0171` packet is processed `[code]`.
2. **`S2C 0x0171 PlayerPhaseMasks` (`FUN_14007a040`, inline world case `0x1403ef129..0x1403ef16a`):**
   - Payload (`64` bits): `{ u32 player_phase_mask, u32 visible_phase_mask }` (`player_phase_mask` = phases the player occupies; `visible_phase_mask` = phases the player sees) `[code]`.
   - Stores `*(uint32 *)(world + 0x674c) = player_phase_mask` (`0x1403ef135`) and `*(uint32 *)(world + 0x6750) = visible_phase_mask` (`0x1403ef145`) `[code]`.
   - Fires `FUN_1405f9e30(DAT_140c65ba8, DAT_140c65ba8 + 0x160, 0)` (`ClientEvent` `eventTypeEnum == 8`, Phase Change) -> `FUN_1405fa3b0` -> `FUN_1405fa4d0`, which re-evaluates **all** active singleton environment overrides (`mgr + 0x10`) and `.area` prop state buckets (`mgr + 0x30`) in addition to any `eventTypeEnum == 8` rows `[code]`.
   - Calls `FUN_1405fbb10(*DAT_140c65b80)` -> `FUN_140611710` on every active quest in `CQuestManager + 0x08` to recompute map regions and objective locations against the new `world + 0x674c` mask `[code]`.
3. **Controlled-Unit Self-Visibility Invariant (`(world + 0x674c) & (world + 0x6750) != 0`):**
   - `FUN_140459330` (`0x140459b57..0x140459b65`) tests `(*(uint32 *)(world + 0x6750) & *(uint32 *)(world + 0x674c))` on the controlled player unit (`*(world + 0x78)`); if `0`, it forces the player's own render opacity to `0.0f` `[code]`.
   - `FUN_14061b900` (`0x14061c4f5`) and `FUN_140623d40` (`0x140623db2`) likewise suppress visual effects and model attachments on the controlled unit when `(occupied & visible) == 0` `[code]`.
   - **Server invariant:** For normal gameplay, the server MUST ensure `(player_phase_mask & visible_phase_mask) != 0` (typically `(visible_phase_mask & player_phase_mask) == player_phase_mask`) `[code]`.

### 2.2 `WorldLocation2.tbl` `phases` Filtering (`world + 0x674c`) `[code][table]`

`WorldLocation2.tbl` (**33,396** rows) has layout `+0x00 ID`, `+0x04 radius`, `+0x08 maxVerticalDistance`, `+0x10..+0x18 position[3]`, `+0x1c..+0x24 facing[3]`, `+0x28 worldId` (`u32`), `+0x2c worldZoneId` (`u32`), and **`+0x30 phases` (`u32` bitmask)** `[code][table]`.

Every `WorldLocation2` resolver in `WildStar64.exe` tests **`world + 0x674c` (`occupied_phase_mask`, never `visible_phase_mask` and never `worldZoneId`)** via:
$$\text{match}(\text{wl2}) \iff \bigl(\text{wl2.worldId} == \text{world->GetWorldId()}\bigr) \land \bigl((\text{wl2.phases} \mathbin{\&} \text{*(uint32 *)(world + 0x674c)}) \neq 0\bigr)$$

| Client Resolver | Instruction | Subsystem & `.tbl` Columns Filtered by `WorldLocation2.phases` |
|---|---|---|
| `FUN_1403f7e50` | `0x1403f7f26` | Closest matching location from an array of `WorldLocation2` IDs (`Challenge`, `PublicEventObjective`, `QuestObjective.worldLocationsIdIndicator0..3`, `CityDirection`) `[code]`. |
| `FUN_1403f8070` | `0x1403f8136` | Enumerates all matching `WorldLocation2` points in the current world/phase for zone-map & minimap overlays `[code]`. |
| `FUN_1403f8270` | `0x1403f82c6` | Single `WorldLocation2` validity test (`PathMission` via `FUN_14056c3ec`, `Quest2` receiver/giver fallback, each location of `Quest:GetMapRegions` `FUN_140669350`) `[code]`. |
| `FUN_14068a500` | `0x14068a778` | `QuestDirectionEntry.tbl` (`worldLocation2Id` / `worldLocation2IdInactive`) -> `PublicEvent:GetMapRegions`, which this function is, & `Quest:ShowHintArrow` `[code]`. |
| `FUN_14068f700` | `0x14068f98f`, `0x14068fa79` | Map-region & zone-boundary projection for tracked quests, challenges, and public events `[code]`. |

**Phased Quest Turn-In Alt-Receivers (`Quest2.tbl`, `FUN_14054f5e0` & `FUN_14054f710`) `[code][table]`:**
- Each `Quest2` row defines a primary turn-in (`creature2IdReceiver` + `worldLocation2IdReceiver`) plus up to **3 alternate receivers**: `creature2IdAltReceiver00..02`, `worldLocation2IdAltReceiver00..02`, and `prerequisiteIdAltReceiver00..02` `[code][table]`.
- `FUN_14054f5e0` lists the primary location (`Quest2 + 0xe8`) first, then each alternate whose prerequisite is 0 or passes; it does not test phases, which its caller `Quest:GetMapRegions` does (`FUN_1403f8270`) `[code]`.
- `FUN_14054f710` iterates slots `0..2` first: if `prerequisiteIdAltReceiver[i]` passes (`DAT_140c659a0`) **and** `worldLocation2IdAltReceiver[i]` matches `world + 0x674c`, the client redirects the turn-in NPC name, overhead turn-in indicator, map pin, and hint arrow to that alternate receiver! For example, Algoroc `Q4978` (*Coming in Hot!*) and `Q4982` (*Following Orders*) gate `AltReceiver00` (`WL#13275`, `phases = 0x11`) with `Prerequisite #5575` (`PrerequisiteType 24`, `val = 4`, Phase 4) `[code][table]`.

**`WorldLocation2.phases` Distribution Across All `33,396` Rows `[table]`:**
- `0xFFFFFFFF` (`-1`, all phases): **27,761** rows (`83.1%`).
- `0x00000001` (base Phase `0` only): **4,847** rows (`14.5%`).
- `0x00000000` (disabled/never matches): **2** rows.
- **Non-trivial phased masks (`786` rows):**
  - **Exclude-raid/vignette masks** (hide normal town quest pins while the player is inside a Phase-1 `0x2` raid vignette!): `0x000FFFFD` (`432` rows across Algoroc & Galeras, all phases `0..19` *except* Phase `1`), `0x0000FFFD` (`3` rows in Northern Wilds Ancient Tower & Algoroc Silo 14), `0x000000FD` (`1` row in Tremor Ridge).
  - **Specific vignette or post-progression masks:** `0x00000010` (Phase `4` only, `52` rows), `0x00000004` (Phase `2` only, `48` rows, e.g. Northern Wilds `Q5582`/`Q5610`), `0x00040000` (Phase `18`, `29` rows), `0x00000201` (Phases `{0, 9}`, `18` rows, Stormwing Fortress), `0x00000005` (Phases `{0, 2}`, `18` rows, XAS Forward Camp / Gallow / Whitevale), `0x000FFFFF` (`17` rows), `0x00000021` (Phases `{0, 5}`, `12` rows, Galeras Tempest Refuge), `0x0000FFFF` (`12` rows), `0x00080001` (`6` rows), `0x00010001` (`6` rows), `0x0000000D` (Phases `{0, 2, 3}`, `2` rows, XAS Forward Camp `WL#12335`), `0x00000011` (Phases `{0, 4}`, `3` rows, Algoroc Excavation Base Camp / Belle's Field Lab), `0x00000080` (Phase `7` only, `1` row, Galeras Sandswept Pass `WL#12393`) `[table]`.

### 2.3 `PrerequisiteType` `24` & `25` (`world + 0x6750`, Bit-Index Test) `[code][table]`

In `CPrerequisite::EvalSingle` (`FUN_1404a2100`, `vtable 0x140b67740`), both **`PrerequisiteType 24`** (`vtable + 0x290`, error text `78871`) and **`PrerequisiteType 25`** (`vtable + 0x298`, error text `78872`) dispatch to **`0x14049e640(this, unit, comparison, value)`** (`134` `Prerequisite.tbl` rows / `145` condition slots total; `144` use Type `24`, `1` uses Type `25`) `[code][table]`:

```c
// 0x14049e640 — PrerequisiteType 24 & 25 on client
uint32 mask = *(uint32 *)(g_pWorld + 0x6750); // visible_phase_mask
bool bit_set = (mask >> (value & 0x1f)) & 1;  // BT ECX, R9D @ 0x14049e652
if (comparison == 1) return bit_set;          // Equal -> phase bit is 1
if (comparison == 2) return !bit_set;         // NotEqual -> phase bit is 0
return false;
```

- **Value encoding (`[code]`):** `value` is a **bit index `0..31`** (`BT` instruction), *not* a bitmask (`val = 0` tests `0x1`, `val = 1` tests `0x2`, `val = 2` tests `0x4`, `val = 3` tests `0x8`, `val = 4` tests `0x10`).
- **Client vs. server parameters (`[code][candidate]`):** On the client, `0x14049e640` ignores `unit` and `objectId` and always tests the local player's `visible_phase_mask` (`world + 0x6750`). On the server, `24` vs `25` likely distinguishes caster/player phase vs target unit phase (`[candidate]`, unproven on client).
- **Client-side `.tbl` consumers of `PrerequisiteType 24` `[table]`:**
  - `ClientEvent.tbl`: `#62` (`PvP Asteroid`, Phase `1`) and `#271` (`WS0 - Q9792 Skybox Change`, Phase `2`).
  - `Quest2.tbl`: `#4978` and `#4982` (`prerequisiteIdAltReceiver00 = 5575`, Phase `4`).
  - `CommunicatorMessages.tbl`: `#7450` (`prerequisiteId = 1410`, Phase `2`).
  - `Creature2.tbl`: `22` NPCs on `prerequisiteIdPriority00..02` (including **10 XAS Forward Camp NPCs** using `Prereq #26414` `T24 val = 3` to play celebration sequence `5555` in Phase `3`!), `1` prop on `prerequisiteIdAnimState` (`#63568`), and `3` rows on server-evaluated `prerequisiteIdVisibility` (`#33799`, `#46746`, `#61926`, plus `53` nested via `PrerequisiteType 11` sub-prerequisites).
  - `Spell4.tbl`: `prerequisiteIdCasterCast` (`#85609`, `#85729`), `prerequisiteIdCasterPersistence` (`#66616`), `prerequisiteIdTargetCast` (`#75550`), `prerequisiteIdTargetPersistence` (`#77359`, `#86950`, `#87795`), and `prerequisiteIdAoeTarget` (`#75526`, `#75575`).

### 2.4 `SpellEffectType 34` (`ChangePhase`, `163` Rows) `[code][table][candidate]`

In `CSpellEffect` factory `FUN_140718120`, effect type **`34` (`0x22`, `ChangePhase`)** hits the `default:` branch and allocates a base no-op `CSpellEffect` (`0x150` bytes) — **spell-driven phase shifts are executed 100% on the server**, which updates the target player's phase state and sends `S2C 0x0171` `[code]`.

Across all **163** `Spell4Effects.tbl` rows with `effectType == 34` (`26` in Phase-1 content) `[table][candidate]`:
- **`dataBits00`** (`int32`): **`player_phase_mask` (`occupied`)** bits to set/apply (e.g. `1 = 0x1` Base Phase 0, `2 = 0x2` Phase 1 / Flux, `4 = 0x4` Phase 2, `5 = 0x5` `{0, 2}`, `16 = 0x10` Phase 4). In asymmetric spy/vision spells, `dataBits00` differs from `dataBits01` — e.g. `Spell 61285` (*Transimulator Synchronization*) `db = [5, 1, 0, 0]`, `Spell 62696` (*Signal Symbiotes*) `db = [1, 4, 0, 0]`, `Spell 72278` `db = [0, 2, 0, 0]` `[table][candidate]`.
- **`dataBits01`** (`int32`): **`visible_phase_mask` (`visible`)** bits to set/apply `[table][candidate]`.
- **`dataBits02` / `dataBits03`** (`int32`): `0` on simple phase-replace/aura spells (`146` rows, where applying an aura adds/sets `[d0, d1]` for `duration` ms and aura expiry restores the player's underlying quest phase), or explicit mask modifiers on persistent/multi-tier phase spells (`17` rows), e.g. *Space Madness* sanity tiers `44759..44761` (`[3, 3, 12, 12]`, `[5, 5, 10, 10]`, `[9, 9, 6, 6]`, setting `{0,1}`/`{0,2}`/`{0,3}` while clearing the other sanity bits) or bitwise complement masks like `Spell 35458` (*Harehollow Shroom Shrinkage*, `[1, 1, -1026, -1026]`, where `-1026 = ~0x402`) and `Spell 83379` (`[5, 5, -6, -6]`, where `-6 = ~0x5`) `[table][candidate]`. Exact server bit-combining operator between `(d2, d3)` positive clear-masks vs negative AND-masks is `[unproven]` on the client.

---

## 3. Layer 2: World Plane Bitmasks (`0x0172`, `PrerequisiteType 232`, `SpellEffectType 133`) `[code][table]`

### 3.1 `0x0172 QuestWorldStateUpdate` Is the 8-Bit Plane Mask Packet `[code][table]`

1. **World Construction Default (`FUN_1403e1400`):**
   - Zeroes `*(uint32 *)(world + 0x6754) = 0` (`0x1403e2c8c` high dword) and `*(uint32 *)(world + 0x6758) = 0` (`0x1403e2c93`) `[code]`.
2. **`S2C 0x0172 QuestWorldStateUpdate` (`FUN_14008e670`, inline world case `0x1403ef0e3..0x1403ef124`):**
   - Payload (`16` bits): `{ u8 occupied_plane_mask, u8 visible_plane_mask }` (previously placeholder-named `state_a`, `state_b`) `[code]`.
   - Exact structural 8-bit twin of `0x0171`: stores `*(uint32 *)(world + 0x6754) = msg->occupied_plane_mask` (`[RDI]`), `*(uint32 *)(world + 0x6758) = msg->visible_plane_mask` (`[RDI + 4]`), fires `FUN_1405f9e30(DAT_140c65ba8, DAT_140c65ba8 + 0x180, 0)` (`ClientEvent` `eventTypeEnum == 9`, Plane Change), and calls `FUN_1405fbb10(*DAT_140c65b80)` `[code]`.

### 3.2 `PrerequisiteType 232` (`0x14049e610`, Bitmask `TEST`) & Spellslinger *Void Slip* `[code][table]`

Immediately preceding `0x14049e640` (`PrerequisiteType 24/25`) in `WildStar64.exe` sits **`0x14049e610`** (`vtable + 0x288`, slot `81` in `FUN_1404a2100`), which implements **`PrerequisiteType 232`** (`PrerequisiteType.tbl` error string `273920`: **`"Plane requirement not met"`**) `[code][table]`:

```c
// 0x14049e610 — PrerequisiteType 232 ("Plane requirement not met")
bool match = (*(uint32 *)(g_pWorld + 0x6758) & value) != 0; // TEST [RAX+0x6758], R9D @ 0x14049e61c
if (comparison == 1) return match;                          // Equal -> any bit in `value` is set
if (comparison == 2) return !match;                         // NotEqual -> all bits in `value` are clear
return false;
```

> **Critical Encoding Difference (`BT` vs `TEST`) `[code]`:**
> - **`PrerequisiteType 24/25` (Phase)** uses **`BT`** (`value` = bit index `0..31`, so `val = 4` tests bit `4` = `0x10`).
> - **`PrerequisiteType 232` (Plane)** uses **`TEST`** (`value` = raw bitmask, so `val = 4` tests mask `0x04`, bit `2`)!

All **10** `Prerequisite.tbl` rows using `PrerequisiteType 232` (`val = 1`, `2`, or `4`) and all **14** `Spell4Effects.tbl` rows using **`SpellEffectType 133` (`ChangePlane`, server-executed no-op on client in `FUN_140718120`)** form a single cohesive system `[code][table]`:
- **Spellslinger *Void Slip* (`Spell4` `58428`, Tiers `2..9` `58437..58444`, innate utility unlocked in Phase 1; plus *Homeward Bound* AMP `56975` and Warplot/Dungeon Void mechanics `43923, 70511, 70512, 79236, 79237`):**
  - Applies `SpellEffectType 133` with `duration = 3500..5900 ms`, `delay = 200 ms`, `dataBits = [4, 4, 0, 0, 1, 0]` (shifting the caster into **Void Plane `0x04`** while active, and back to **`0x00`** on expiry/cancel) `[table]`.
  - When the server sends `0x0172 { 4, 4 }` on *Void Slip* entry:
    1. **`ClientEvent` `#137` (`WorldSky 394` exterior, `actionType = 0`) and `#183` (`WorldSky 394` interior+exterior, `actionType = 5`)** trigger via `eventTypeEnum == 9` (`mgr + 0x180`), testing `Prerequisite #28187` (`T232 cmp = 1, val = 4`) and swapping the player's skybox to the purple *SpellSlinger Void Plane Sky* (`WorldSky 394`, `blend = 1`) `[code][table]`.
    2. **`Spell4.prerequisiteIdCasterCast = 16018` (`35363, 36098, 37819`)** on standard abilities/mounts/gadgets tests `T232(cmp = 2, val = 4)` and blocks non-Void spell casts on the client with `"Plane requirement not met"` `[code][table]`.
    3. **`Creature2.prerequisiteIdAnimState = 29468` (`10672`)** on interactive world portals/switches (`Creature2` `10416, 10459, 30003, 36302, 36303, 39017, 39018, 40287, 40288`) disables quest/portal interaction while in the Void Plane `[code][table]`.
  - When *Void Slip* ends and the server sends `0x0172 { 0, 0 }`, `FUN_1405fa640` automatically reverts `ClientEventAction` `#81`/`#105` and restores the zone's normal skybox `[code]`.

---

## 4. Layer 3: Per-Unit (`CUnit` / `CCreature2`) Phasing & Quest-State Presentation `[code][table]`

### 4.1 Server-Authoritative Unit Spawning & `Creature2.prerequisiteIdVisibility` Proof `[code][table]`

1. **No Phase or Plane Mask on `CUnit`:**
   - Neither [0x0262-RegisterWorldUnit.md](../protocol/0x0262-RegisterWorldUnit.md) (`FUN_140096fa0` / `FUN_140456960` / `FUN_140458140`) nor the per-frame opacity calculator `FUN_140459330` stores or tests a phase mask or plane mask on non-controlled units `[code]`.
   - Any unit registered via `0x0262` (with `(unit_flags_80 & 0x20) == 0` and no `0x08AC` hidden override) is rendered regardless of `world + 0x674c..0x6758` `[code]`.
2. **Exhaustive 117-Xref Proof That `Creature2.prerequisiteIdVisibility` Is 100% Server-Evaluated `[code][table]`:**
   - `Creature2.tbl` column `12` (`+0x34`, `prerequisiteIdVisibility`) is non-zero on **4,420** `Creature2` rows (`56` referencing `PrerequisiteType 24` phase conditions and `4,364` referencing quest/objective/public-event prerequisites such as `T6 QuestState`, `T43 QuestObjectiveActive`, `T68 QuestObjectiveCompleted`, `T118 PublicEventObjective`) `[table]`.
   - `FUN_1404852b0` (`CCreature2` cache builder) copies `puVar2[0x0d]` (`Creature2 + 0x34`) into `*(uint32 *)(ccreature2 + 0x38)` `[code]`.
   - Across **all 117 cross-references** to `DAT_140c659a0` (`CPrerequisiteManager`) in `WildStar64.exe`, **zero functions ever read `ccreature2 + 0x38`** (`+0x38` xrefs on `DAT_140c659a0` readers are exclusively `QuestDirectionEntry`, `TradeskillSchematic2`, `Challenge`, and `Achievement`) `[code]`.
   - **Consequence for the server:** Both **phase-mask unit visibility** AND **per-player `Creature2.prerequisiteIdVisibility` quest NPC/prop visibility** MUST be enforced by the server's per-observer AOI filter:
     - When a unit becomes visible to a player (because the player's `visible_phase_mask` / `visible_plane_mask` or quest/objective state now satisfies the spawn's phase mask and `Creature2.prerequisiteIdVisibility`), send **S2C [0x0262-RegisterWorldUnit.md](../protocol/0x0262-RegisterWorldUnit.md)** `[code]`.
     - When an already-spawned unit ceases to be visible to that player (e.g. phase shift, plane shift, or `prerequisiteIdVisibility` becoming false after quest step completion), send **S2C [0x0355-UnitDestroy.md](../protocol/0x0355-UnitDestroy.md)** with **`unknown_4 = 0`** (immediate world removal without playing death/despawn visuals; `unknown_4 = 1` plays death/despawn cleanup via `FUN_14045b250`) `[code]`.

### 4.2 Forced-Hidden Unit Opacity Flag (`unit + 0x214`: `0x0262` & `0x08AC`) and Display Flags (`0x0889`) `[code]`

For scripted encounters where a unit must exist in the client's world index before becoming visible (e.g. an invisible stalker/FX controller, or a boss/vignette actor revealed mid-cutscene without a spawn hitch):
- **Initial spawn hidden bit (`0x0262` `unit_flags_80 & 0x20`):** In `FUN_140456960` at `0x140457913`, the client executes `*(uint32 *)(unit + 0x214) = packet->unit_flags_80 & 0x20` `[code]`.
- **Live toggle (`S2C 0x08AC UnitVisibility`):** [0x08AC-UnitVisibility.md](../protocol/0x08AC-UnitVisibility.md) (`FUN_1403dbdb0` -> `FUN_140468470`) writes `*(uint32 *)(unit + 0x214) = hidden ? 1 : 0` `[code]`.
- Whenever `*(int *)(unit + 0x214) != 0` on a non-controlled unit, `FUN_140459330` forces render opacity to `0.0f` (`unit + 0x210 = 0`) `[code]`.
- **Live interactability / quest-bang / fake-corpse flags (`S2C 0x0889 UnitDisplayFlags`):** [0x0889-UnitDisplayFlags.md](../protocol/0x0889-UnitDisplayFlags.md) updates `unit + 0x28` (`Creature2.flags`, e.g. `0x01` `Unselectable`, `0x10` `NonCombatant`) and `unit + 0x2c` (`Creature2.uiFlags`, e.g. `0x100` fake-dead corpse posture, `0x800` suppress overhead quest marker) on an existing unit `[code]`.

### 4.3 Client-Side Per-Viewer Overrides on Shared `CUnit`s (`FUN_14046c300`) `[code][table]`

When a world prop or NPC is **shared across players in the same phase** (no `0x0262`/`0x0355` churn needed), the client personalizes its animation, interactability, and VFX **per viewer**!

Whenever quests (`0x035F`, `0x035C` `FUN_1405fbdc0`, `0x0361` `FUN_1405fb830`), public events (`FUN_1405f3680`, `0x1403edfeb`), or unit death states (`0x088C` `FUN_14045ec90`) change, the client sets **`*(uint32 *)(world + 0x6f98) = 1`** (or per-unit `*(uint32 *)(unit + 0x18a8) = 1`) `[code]`. On the next world tick, **`FUN_14046c300`** runs on every spawned `CUnit` and evaluates three `Creature2.tbl` mechanisms `[code][table]`:

| `Creature2.tbl` Columns (`CCreature2` Offset) | `.tbl` Rows | Client Evaluator & Exact Effect on `CUnit` |
|---|---:|---|
| `questAnimStateId` (`+0x144` -> `+0xa0`) + `questAnimObjectiveIndex` (`+0x14c` -> `+0xa4`, `-1` = whole quest) | `1,842` | **`FUN_14046c4d0` + `FUN_1405a8b30`:** Queries `CQuestManager` (`DAT_140c65b80`). Sets `unit + 0x1900 = 0` (unbound), `1` (bound quest/objective **not** currently active for viewer -> `FUN_140479560` **suppresses unit activations** so non-quest players cannot click it!), or `2` (active/interacted -> `FUN_14046c6a0` suppresses generic idle activations while enabling quest activation `0x27` and alternate quest anim state) `[code][table]`. |
| `prerequisiteIdAnimState` (`+0x148` -> `+0x9c`) | `752` | **`FUN_14046c4d0` + `FUN_140479560`:** Evaluates `Prerequisite.tbl[id]` via `DAT_140c659a0(unit)`. Sets `unit + 0x1900 = (passed ? 2 : 1)`, toggles model sequence state, and when `passed && !(uiFlags & 0x800)` enables quest activation `0x27` (`unit + 0x240c`) `[code][table]`. |
| `modelSequenceIdAnimationPriority00..04` (`+0x274..+0x284`) + `prerequisiteIdPriority00..04` (`+0x288..+0x298` -> `*(+0xd0)`) | `1,743` | **`FUN_14046c700`:** Tests slots `0..4` in order; the **first passing `prerequisiteIdPriority[i]`** writes `modelSequenceIdAnimationPriority[i]` into **`unit + 0x35d0`** (dynamic idle sequence override, smoothly blended via `ModelSequenceTransition.tbl` in `FUN_14046e720`). Used for e.g. XAS Forward Camp Phase-3 celebration (`seq 5555` via `Prereq #26414`), Q4507/4508 Motion Sensor Alarms (`seq 1120` vs `1118`), and Q4512 Eldan Switches/Ritual Shields (`seq 6670/1120/1118`) `[code][table]`. |

In addition, **`VisualEffect.tbl` column `36` (`+0x94`, `prerequisiteId`)** is evaluated on persistent world/unit VFX instances by **`FUN_140575dd0` -> `FUN_1405787d0`**, which is called directly from `0x035C` (`FUN_1405fb670`), `0x0361` (`FUN_1405fb830`), public-event updates, and player death/revive (`FUN_14045e740`) to start or stop per-viewer beams, shields, and sparkles `[code][table]`.

---

## 5. Layer 4: Group Phasing (`0x0466`, `0x0427`, `0x0405`, `0x042A`, `GroupDisplay.lua`) `[code][lua]`

### 5.1 Exact Semantics of `0x0466` `member + 0xEC` vs. `member + 0xF0` `[code][lua]`

`GroupLib.GetMemberVisibility(nMemberIdx)` (`FUN_140744860`) compares the target group member's cached masks (`member + 0xEC` and `member + 0xF0`) against the local player's world masks (`world + 0x674c` occupied, `world + 0x6750` visible) `[code]`:

```c
// FUN_140744860 — GroupLib.GetMemberVisibility(idx)
bool bCanISee  = (*(uint32 *)(member + 0xEC) & *(uint32 *)(g_pWorld + 0x6750)) != 0; // 0x14074491a
bool bCanSeeMe = (*(uint32 *)(member + 0xF0) & *(uint32 *)(g_pWorld + 0x674c)) != 0; // 0x1407449fc
```

Because `world + 0x6750` is the phases the local player *can see* and `world + 0x674c` is the phases the local player *occupies*, this proves the exact server meaning of the two `u32` phase fields in [0x0466-GroupMemberStats.md](../protocol/0x0466-GroupMemberStats.md) (`+0x50`, `+0x54`) and `GroupMemberInfo` (`+0x94`, `+0x98`) `[code]`:
- **`member + 0xEC` (`0x0466` field 19, `phases_i_see` / `occupied_phase_mask`):** the **member's `player_phase_mask` (occupied phases)** — i.e. *"Can I see them?"* = `(their_occupied & my_visible) != 0` `[code]`.
- **`member + 0xF0` (`0x0466` field 20, `phases_see_me` / `visible_phase_mask`):** the **member's `visible_phase_mask` (visible phases)** — i.e. *"Can they see me?"* = `(their_visible & my_occupied) != 0` `[code]`.

In Carbine's stock `GroupDisplay.lua` (`lines 842–850`), for every party member `idx != 1`, the UI calls `GroupLib.GetMemberVisibility(idx)` and displays the **`Group_WrongPhaseMember`** phased-out icon whenever `not tVisibility.bCanISee or not tVisibility.bCanSeeMe` `[lua]`.

### 5.2 Critical Uninitialized-Memory Invariant After `0x0427` / `0x0405` `[code]`

1. When `0x0427 GroupJoined` (`FUN_140602320`) or `0x0405 GroupMemberAdded` (`FUN_1406026e0`) allocates a `GroupMember` slot (`0x178` bytes), the constructor **`FUN_14079e980`** (`vtable + 0x10 = FUN_140001b70` no-op) does **not** initialize `member + 0xEC` or `member + 0xF0` `[code]`.
2. Even though `GroupMemberInfo` on the wire contains `phases_i_see` (`+0x94`) and `phases_see_me` (`+0x98`), the join/add copy helper **`FUN_140607120` ignores both fields** and never writes `member + 0xEC` or `member + 0xF0` `[code]`.
3. **Only `S2C 0x0466 GroupMemberStats` (`FUN_140603380` -> `FUN_140607490`) writes `member + 0xEC` and `member + 0xF0`!** Unlike health/shield/level (which `GroupLib.GetGroupMember` reads from the live `CUnit` when in AOI), `GroupLib.GetMemberVisibility` **always** reads `member + 0xEC` and `member + 0xF0`, even when the party member is standing right next to the player `[code]`.
4. **Mandatory Server Rule (`[code]`):**
   - Immediately after sending `0x0427 GroupJoined` (for every existing member) or `0x0405 GroupMemberAdded` (for the newly added member), the server **MUST** send `0x0466 GroupMemberStats` with each member's current `{ occupied_phase_mask, visible_phase_mask }` (`{ 1, 1 }` in the base world). Otherwise `member + 0xEC` / `+0xF0` hold heap garbage (frequently `0`), falsely flagging in-range party members with `Group_WrongPhaseMember` `[code][lua]`.
   - Whenever any grouped player's phase masks change (`0x0171`), the server **MUST** also broadcast `0x0466` for that member to the group `[code]`.

### 5.3 `S2C 0x042A GroupLeaderPhaseChanged` `[code][lua]`

- Registered in `FUN_14006c290` (`row 1066`, `struct_size = 12`, reader `FUN_14007ea30`): reads `u32 phase_a` (`+0x00`, `32` bits), `u32 phase_b` (`+0x04`, `32` bits), and `bool is_in_other_phase` (`+0x08`, `1` bit) = `65` bits total ([0x042A-GroupLeaderPhaseChanged.md](../protocol/0x042A-GroupLeaderPhaseChanged.md)) `[code]`.
- Inline world handler `0x1403ef213..0x1403ef247` in `FUN_1403ec6a0` mutates **no** C++ state; it fires Lua event **`GroupLeaderPhaseChanged(flag, phase_a, phase_b)`** (`"bii"`, passing `[RDI + 0x8]` first, `[RDI + 0x0]` second, `[RDI + 0x4]` third) `[code]`.
- Stock Carbine UI addons in Build 16042 register **zero** listeners for `GroupLeaderPhaseChanged` (`0` hits across all `.lua` files) `[lua]`. Whether retail servers still sent `0x042A` on leader phase transitions is `[unproven]`.

---

## 6. Layer 5: Client World Environment & Static `.area` Map Prop Phasing (`ClientEvent.tbl`) `[code][table]`

Static `.area` terrain clutter props (doors, force fields, burning trees, wrecked ships, Eldan beams, storm clouds), zone skyboxes (`WorldSky.tbl`), zone music/ambience (`SoundZoneKit.tbl`), and subzone names are phased **entirely on the client** via **`CClientEventManager`** (`DAT_140c65ba8`, constructed in `FUN_1405fafb0` and indexed in `FUN_1405f9bb0`) `[code][table]`.

### 6.1 All 10 `ClientEvent.eventTypeEnum` Triggers (`228` Rows) `[code][table]`

`FUN_1405f9bb0` indexes all `ClientEvent.tbl` rows (`worldId == 0` global rows + rows matching `world->GetWorldId()`) into 10 red-black trees on `CClientEventManager`, keyed by `eventData` `[code][table]`:

| `eventTypeEnum` | `mgr` Tree | Rows | `eventData` Key | Exact Client Trigger Callers (`FUN_1405f9e30`) |
|---:|---|---:|---|---|
| **`0`** | `+0x60` | 30 | `WorldZone.tbl` ID | `FUN_1405fa730`: fired for the **leaf** subzone ID when the local player changes `WorldZone` (`0x019B` `FUN_1403b5ad0`, movement subzone transitions `FUN_1403c1080`) `[code]`. |
| **`1`** | `+0xa0` | 81 | `Quest2.tbl` ID | Fired on **`0x035C QuestState`** (`FUN_1405fb670` & `FUN_1405fbdc0`), `0x035F QuestInit` (`FUN_1405fbdc0`), and **`0x0361 QuestObjectiveProgress`** (`FUN_1405fb830` at `0x1405fb9b0` — **only when the updated objective's completion bit becomes set**, *not* on partial kill/collect ticks!) *(Note: `16` Grimvault/PocketCaps rows author a prop ID in `edata`; their `et == 4` twin handles initial load.)* `[code][table]` |
| **`2`** | `+0xc0` | 2 | `0` (alive) / `1` (dead) | `FUN_14045e740`: fired when the local player dies (`1`, e.g. `CE#16` `delayMS = 2000` ghost skybox `WorldSky 97`) or resurrects (`0`) `[code][table]`. |
| **`3`** | `+0xe0` | 7 | `LiveEvent.tbl` ID | `FUN_1405f2ae0` / `FUN_1405f2e90`: fired when a `LiveEvent` starts or ends (e.g. Deradune Bloodsky `CE#18`, Shiphand space-travel skyboxes `CE#125..128`, Arcterra blizzard `CE#285, 311`) `[code][table]`. |
| **`4`** | `+0x100` | 53 | `.area` `ActivePropId` | `FUN_14043e960` (`0x14043ec93`): fired **as each `.area` chunk streams in** whenever a placed prop carries a non-zero `ActivePropId` (`prop + 0x108`), setting its initial per-player visual/collision state immediately upon load `[code][table]`. |
| **`5`** | `+0x80` | 29 | `WorldZone.tbl` ID | `FUN_1405fa730`: walks the **entire `WorldZone.parentZoneId` ancestor chain** from leaf subzone up to root zone and fires `et == 5` for every ancestor zone ID `[code]`. |
| **`6`** | `+0x120` | 1 | `PublicEvent.tbl` ID | `FUN_1405f30a0` / `FUN_1405f3520` / `FUN_1405f3c50`: fired when a `PublicEvent` starts/ends (`CE#160` Celestion `PE221`) `[code][table]`. |
| **`7`** | `+0x140` | 23 | `PublicEventObjective.tbl` ID | `FUN_1405f30a0` / `FUN_1405f3680`: fired when a `PublicEventObjective` starts or updates `[code][table]`. |
| **`8`** | `+0x160` | 0 | `0` (Phase change) | `0x1403ef14b`: fired on **`S2C 0x0171 PlayerPhaseMasks`**. Even with `0` rows in `+0x160`, `FUN_1405f9e30` unconditionally runs `FUN_1405fa3b0` -> `FUN_1405fa4d0`, re-evaluating **all** active buckets in `mgr + 0x10` and `mgr + 0x30` (and zone `et 0/5` rows containing `PT 24`, e.g. `CE#271`) `[code][table]`. |
| **`9`** | `+0x180` | 2 | `0` (Plane change) | `0x1403ef105`: fired on **`S2C 0x0172 QuestWorldStateUpdate`** (`CE#137` & `CE#183` *SpellSlinger Void Plane Sky*) `[code][table]`. |

### 6.2 All 8 `ClientEventAction.actionTypeEnum` Actions (`138` Rows) & Priority Buckets `[code][table]`

`FUN_1405fa070` / `FUN_1405fa3b0` / `FUN_1405fa4d0` group candidate `ClientEvent` rows into priority-sorted buckets (**higher `priority` integer wins**; `delayMS > 0` queues a countdown timer in `mgr + 0x50` via `FUN_1405fa6c0` before applying). When the winning `ClientEvent`'s `prerequisiteId` later evaluates to `false`, **`FUN_1405fa640` automatically reverts** singleton overrides (`mgr + 0x10`) or falls back to the next-highest passing `ClientEvent` in that bucket `[code]`:

| `actionTypeEnum` | Bucket Key | Rows | `actionData00` / `01` | Client Execution (`FUN_1405fa2d0`) & Auto-Revert (`FUN_1405fa640`) |
|---:|---|---:|---|---|
| **`0`** | Singleton `(at=0)` in `mgr+0x10` | 53 | `d0 = WorldSky.tbl` ID, `d1` = order | Sets **exterior skybox override** on `CWorld`; reverts to zone's default `WorldSky` when prerequisite becomes false `[code][table]`. |
| **`1`** | Per-prop `d0` in `mgr+0x30` | 19 | `d0 = ActivePropId` | Calls `FUN_14043f0b0(world, d0, 3)` -> sets `.area` prop `ActivePropId == d0` in `world + 0x7308` to **state `3` (`AP_State0`, typically Off / Closed / Intact)** `[code][table]`. |
| **`2`** | Per-prop `d0` in `mgr+0x30` | 20 | `d0 = ActivePropId` | Calls `FUN_14043f0b0(world, d0, 4)` -> sets `.area` prop `d0` to **state `4` (`AP_State1`, typically On / Open / Active / Burning)** `[code][table]`. |
| **`3`** | Per-prop `d0` in `mgr+0x30` | 18 | `d0 = ActivePropId` | Calls `FUN_14043f0b0(world, d0, 5)` -> sets `.area` prop `d0` to **state `5` (`AP_State2`, typically Destroyed / Alternate)** `[code][table]`. |
| **`4`** | Singleton `(at=4)` in `mgr+0x10` | 11 | `d0 = SoundZoneKit.tbl` ID | Writes `*(uint32 *)(world + 0x79ec) = d0` (`"ZoneKit 2 ClientEvent"` music/ambience layer in `FUN_1406139c0`); resets `+0x79ec = 0` on revert `[code][table]`. |
| **`5`** | Singleton `(at=5)` in `mgr+0x10` | 24 | `d0 = WorldSky.tbl` ID, `d1` = order | Sets **interior + exterior skybox override** (overrides interior room skyboxes too, e.g. Ghost death sky `CE#16`, Void Plane `CE#183`, Arkship alert sky `CE#277`) `[code][table]`. |
| **`6`** | Singleton `(at=6)` in `mgr+0x10` | 1 | `localizedTextIdSubZoneName` | Overrides `*(world + 0x74f0)` and fires Lua `SubZoneChanged` (`CE#117` test row) `[code][table]`. |
| **`7`** | Per-prop `d0` in `mgr+0x30` | 1 | `d0 = ActivePropId` | Calls `FUN_14043f0b0(world, d0, 11)` -> sets `.area` prop `d0` to **state `11` (`AP_State3`, e.g. `CE#139..141` Whitevale Terraformer Destroyed `830649`)** `[code][table]`. |

**The skies set** `[code]`. Actions 0 and 5 (`FUN_1405fa840`) make a node per action (`mgr + 0x1a0`): the `WorldSky` id, whether interiors take it too (any type but 0), and `actionData01`, which is an **order, not a blend** (0 in every row about death). `FUN_1403eaa20` puts it in the list at `world + 0x72e8`, kept so that the highest order comes first and of equals the last set. Taking it back (`FUN_1405fa960`) removes the node.

### 6.3 The dead world (`ClientEvent` 16) `[code][table]`

- `FUN_1405f9e30(mgr, mgr + 0xc0, dead)` runs when the local player's dead flag changes (`FUN_14045e740`, 0x088C) and on every 0x01B3 (`FUN_1403c1080`). For a death (data 1) it finds event 16: any world, priority 999 (one row has more), `delayMS` 2000, prerequisite 1951, action 5: type 5, `WorldSky` **97**, `Sky\Death.sky`.
- After the 2 s (`FUN_1405fa6c0` -> `FUN_1405fa070`) it joins its bucket if prerequisite 1951 passes: type 12, the player is dead ([prerequisites.md](prerequisites.md)). One who was revived meanwhile sees nothing of it. For a return (data 0) only event 62 has the type, of world 1204; but every trigger ends by checking the acting events again (`FUN_1405fa3b0`), and 16, whose prerequisite now fails, goes with its sky, at once.
- Each frame the world (`0x1403e87fa..0x1403e88ef`) hands the scene the first sky of the list, or that of a `VisualEffect` (`world + 0x72d8`, `FUN_14071bb50`) when the list's order is not above that one's (`+0x72dc`). The scene (`FUN_140367e00`, `+0xa60`; `FUN_140356560`) fades it in, and one sky into another, at the effect's rate a second or, for 0, the one its `.sky` file has at `+0x10` (`FUN_1407d2f00`), and no faster than the skies in effect together let it; away at theirs ([weather.md](weather.md) §4). That is 0.6 in 1106 of 1290 files, `Death.sky` among them, so the world turns in 1.7 s, as a real-client capture of 2026-12-25 shows it does, 2.0 s after the death. Everstar Grove's own skies have 10,000,000: there it goes at once.
- `Death.sky` `[data]`: saturation **0**, tint (0.254, 0.311, 0.782), brightness 2, bloom from 0.094 at full strength; no sun and no light of its own but its SH, bluish; and the particulate `Death_Sigils_WTE.m3`, white signs drifting around the viewer. The dead world is a deep blue in one colour, bright parts glowing. Nothing else in the renderer looks at death: neither `world + 0x1b68` (which only `GameLib.GetPlayerDeathState` reads) nor the ghost the player may control.

**The tutorial's dark areas** `[table]` (world 3460). Events 1328 to 1331 (type 5, 5 s late, priority 100) put `WorldSky` 1020, `Sky\Boss_NPE_Combat.sky`, over zone 5967 (Warfare Woods) and 1024, `Boss_NPE_IcyPeak.sky`, over zone 5968, until the quest there is far enough (prerequisites 43175 and 43196 to 43198: in the area's parent zone, the faction, and an objective of 10518 or 10519 not done). They leave the light to the units the server puts there for it ([model-lights.md](model-lights.md) §8). Pictures of a session with the client have this sky there.

Openstar: `openstar-rules`' `client_event.rs` (the events that set a sky) and `openstar-client`'s `world_sky.rs`, which triggers types 0 and 5 as the zone changes, 1 when a quest turns one of the prerequisites, and 2. The other types are not wired.

*(Note: Authoring pattern in `ClientEvent.tbl` always pairs an **`et == 4` (`Prop Load`)** row with an **`et == 1` (`Quest Change`)** row for the same `ActivePropId` — `et == 4` sets the prop's state when a player walks into range later, while `et == 1` flips the prop live in front of the player the moment the quest objective/state completes `[code][table]`.)*

---

## 7. Phase-1 Phased Vignettes Catalog (`L1–22`) `[table]`

### 7.1 Worked Case Study: Galeras `Q4508` (*Taken Away*) Pell Raid at the XAS Forward Camp `[table]`

In **Galeras (`worldId = 51`, `z = 943` *XAS Forward Camp*, Episode `384` *The Forward Camp*, `conLevel = 19`, `reqLevel = 16`)**, the Exile storyline uses **four distinct world phases (`Phase 0..3`)** combined with server-evaluated `Creature2.prerequisiteIdVisibility` spawns and client-evaluated `Creature2.prerequisiteIdPriority` animations `[table]`:

```mermaid
flowchart LR
    P0["Phase 0 (0x01)<br/>Peaceful Camp<br/>Q4506 -> Q4507"] -->|"Accept Q4508 / Breach Raid"| P1["Phase 1 (0x02)<br/>Pell Raid Vignette<br/>Q4508 Obj 0..5"]
    P1 -->|"KO Vignette (Obj 5)<br/>Q4508 Achieved"| P2["Phase 2 (0x04)<br/>Ransacked Camp<br/>Armin #16814, Q4509/4510/4512"]
    P2 -->|"Rescue & Ritual<br/>Q4510 + Q4512 Complete"| P3["Phase 3 (0x08)<br/>Camp Restored<br/>Prereq #26414 Seq 5555"]
```

1. **Stage A — Base Camp Before the Raid (`Phase 0`, `0x0171 { 0x01, 0x01 }`) `[table]`:**
   - **Lead Scientist Armin (`Creature2 #16594`)** stands at `WL#12330` (`(5611.1, -1013.1, -2436.6)`) and offers **`Q4506` (*Missing Scientists*)** -> **`Q4507` (*Establish a Perimeter*)** (`given = [4506, 4507, 4508]`, `recv = [4506, 4507, 4508, 4717, 5500]`).
   - During `Q4506`, the player inspects shared camp props **`#18442` (*Doctor Varen's Tent*, `questAnim = (4506, obj 0)`)**, **`#18448` (*Riena Khorich's Tent*, `obj 1`)**, and **`#18449` (*Aryn Zimm's Equipment*, `obj 2`)** — gated per-viewer on the client by `questAnimStateId` (`FUN_14046c4d0`).
   - During `Q4507`, the player activates 8 perimeter **`#16615` (*Motion Sensor*, `questAnim = (4507, obj 0)`)** / **`#22346..22349` (*Motion Sensor Alarm*)** props (`TargetGroup #1573`, `WL`s `phases = 0x01`). Once `Q4507` reaches `Achieved (2)` or `Completed (3)`, `Prereq #7315` (`prerequisiteIdPriority01`) switches the shared alarms to active sequence `1118` on the client.
2. **Stage B — `Q4508` (*Taken Away*) Pell Raid Vignette (`Phase 1`, `0x0171 { 0x02, 0x02 }`) `[table][candidate]`:**
   - Armin (`#16594`) offers **`Q4508` (*Taken Away*)**, which has **6 sequential objectives** (`QuestObjective.flags` `0x03` sequential barriers; see [quests.md](quests.md) `§3.2`):
     - **`obj 0` (`QO #7621`):** `type = 22` (Enter Volume `2502`), `flags = 0x00`, `WL#15778` (`phases = 0xFFFFFFFF`, `(5660.3, -1008.0, -2457.7)`) — *"Investigate the Eastern Perimeter Breach"*. Completing `obj 0` triggers `Prereq #7316` on Alarm `#22346` (`seq 1120` siren!).
     - **`obj 1` (`QO #6157`):** `type = 22` (Enter Volume `2541`), `flags = 0x03`, `WL#15982` (`phases = 0xFFFFFFFF`, `(5612.6, -1011.6, -2506.8)`) — *"Investigate the Northern Perimeter Breach"* (triggers Alarm `#22347` `Prereq #7317`).
     - **`obj 2` (`QO #6158`):** `type = 22` (Enter Volume `2501`), `flags = 0x03`, `WL#15777` (`phases = 0xFFFFFFFF`, `(5578.8, -1012.8, -2463.8)`) — *"Investigate the Western Perimeter Breach"* (triggers Alarm `#22348` `Prereq #7318`).
     - **`obj 3` (`QO #6159`):** `type = 5` (Scripted), `flags = 0x03`, `WL#12358` (`(5602.1, -1012.1, -2424.3)`) — *"Check on Research Assistant Jayna (`#16604`) in the XAS Forward Camp"*.
     - **`obj 4` (`QO #6160`):** `type = 8` (Kill `TargetGroup #1588`: Thundercall Guardian `#21667`, Arcanist `#21669`, Warrior `#21670`, Wind-Speaker `#21671` — all marked `[NO LOOT, NO XP]`), **`flags = 0x207`** (`0x003` sequential + `0x004` + **`0x200` discrete kill count `0..5`** instead of per-mille!), `count = 5`, `WL#12363` (`phases = 0x0000FFFF`, `(5572.7, -1011.7, -2465.4)`) — *"Drive off the attacking Thundercall Pell"*.
     - **`obj 5` (`QO #7612`):** `type = 5` (Scripted), **`flags = 0x0B`** (`0x003` sequential + **`0x008` Hidden**), `count = 1`, `WL#12353`, description `'invis - vignette'` — **Thundercall Shaman (`#21372`)** + hostage researchers (`#16650..16653`, `#21375`) ambush vignette: stuns/knocks out the player, abducts Jayna and the scientists, and completes `obj 5` (`Q4508` -> `Achieved (2)`).
   - Notice why `WL#12358` and `WL#12353` carry `phases = 0x01` while `WL#12363` carries `phases = 0xFFFF` and post-raid `WL#12565`/`#12572` carry `phases = 0x05` (`{0, 2}`, **excluding bit 1 = `0x02`**): the raid ambush (`obj 3..5` or the breach trigger) shifts the player into **Phase 1 (`0x02`)** so peaceful Phase-0 camp NPCs/pins vanish during the Pell attack, and then shifts the player into **Phase 2 (`0x04`)** as the knockout vignette concludes `[table][candidate]`.
3. **Stage C — Ransacked Post-Raid Camp (`Phase 2`, `0x0171 { 0x04, 0x04 }`) `[table]`:**
   - Once `Q4508` finishes `obj 5` (`Achieved`), the camp is in **Phase 2 (`0x04`)**:
     - Despawn Phase-0 Armin (`#16594`), Jayna (`#16595`), and raid attackers (`#21667..21671`, `#21372`); spawn **`Creature2 #16814` (*Lead Scientist Armin — Phase 2*)**, whose `questIdReceive` includes **`4508`** (so the player turns in `Q4508` to panicked Phase-2 Armin!) and whose `questIdGiven` unlocks **`Q4509` (*Urgent Rescue*)**, **`Q4510` (*Rescuing the Taken*)**, and **`Q4512` (*Power Unleashed*)** `[table]`.
     - Side quests **`Q4617` (*All's Well that Ends Pell*, Corporal Morrik `#16941`, `WL#12565` `phases = 0x05`)** and **`Q4621` (*Training the XAS*, Trainer Jaryd `#16965`, `WL#12572` `phases = 0x05`)** match Phases `{0, 2}` (`0x05`) and exclude Phase `1` (`0x02`) `[table]`.
     - Out in Thundering Grotto / Thundercall Village, kidnapped hostages (`#16605`, `#16606` gated by `prerequisiteIdVisibility = 26426` on `Q4510`, and `#16604`, `#16810`, `#16811` gated by `prerequisiteIdVisibility = 26717` until `Q4512` completes) are spawned/despawned per-player by the server `[table]`.
4. **Stage D — Restored Camp & Celebration (`Phase 3`, `0x0171 { 0x08, 0x08 }` or `{ 0x09, 0x09 }`) `[table]`:**
   - Completing the rescue/ritual chain (**`Q4510` + `Q4512`** / **`Q4511` *Storm's Breath***, whose turn-in at Alchemist Adair `#16599` uses **`WL#12335` with `phases = 0x0D` = `{0, 2, 3}`**) transitions the player to **Phase 3 (`bit 3 = 0x08`)** `[table]`.
   - In Phase `3` (`visible_phase_mask` bit `3` set), **`Prerequisite #26414` (`T24 cmp = 1, val = 3`)** automatically evaluates `true` on the client (`0x14049e640`) for Armin (`#16594`), Returned Jayna (`#16595`), Alchemist Adair (`#16599`), and XAS Researchers (`#22025..22028`), switching their idle animation (`unit + 0x35d0`) to celebration sequence **`5555`** `[code][table]`.

### 7.2 Complete Phase-1 Regional Phasing & `ClientEvent` Inventory (`L1–22`) `[table]`

| Zone (`worldId`) | Vignette / Hub & Level | Phase / Plane Masks & `Spell4` IDs | Key Quests, `WorldLocation2` & `ClientEvent` / `.area` Prop IDs |
|---|---|---|---|
| **Novice Tutorial (`w = 3460`)** | *Solitude of Secrets* & *Warfare Woods* (`L1–2`) | `SpellEffectType 34` on *Primal Power* jump-buff orbs: `85708` (`0x0308` / `0x1810`), `86888` (`0x0288` / `0x1410`), `86889` (`0x0188` / `0x0C10`). | `Q10518/10524` (*The Face of the Enemy*) & `Q10519/10522` (*Servicing Circuitry*): `CE#1328..1331` (`et = 5`, `delay = 5000 ms`) darken skybox (`WorldSky 1020`, `1024`) until final objective completes `[table]`. |
| **Dominion Arkship (`w = 1634`)** | *Destiny* Deck & Specimen Rooms (`L1–3`) | Base Phase `0` (`0x01`) + `ClientEvent` interior skyboxes (`at = 5`). | `Q6992`: `CE#277, 278` red alert interior skybox (`WorldSky 925`) while `obj 2` or `5` active; `Q7018`: `CE#287, 292, 293` Boss/Aurin/Mordesh room skyboxes (`914, 904, 903`) `[table]`. |
| **Northern Wilds (`w = 426`)** | Crash Site (`z = 595`) & *Ancient Tower* (`z = 728/852`, `L3–5`) | **Phase `2` (`0x04`)** on `WL#7960..7965, 8095..8127`; **`0xFFFD`** (exclude Phase `1`) on `WL#13567`. | `Q5582` (*Data Grab*) & `Q5610` (*Dreg Mutations*) require `occupied & 0x04 != 0` (`WL#8102`); `Q3953` uses `0xFFFD`; `Q3486` (*Empowered Tower*) triggers `CE#10, 11` (`WorldSky 134`, `delay = 13500 ms`), `CE#45..47` (`SoundZoneKit 112/113`), and `.area` Eldan Tower storm prop `328289` (`CE#32, 33, 35`) `[table]`. |
| **Crimson Isle (`w = 870`)** | Act 1 Finale Shield Generator (`L3–5`) | Base Phase `0` (`0x01`) + `ClientEvent` skybox & `.area` prop states. | `Q5573` / `Q5575`: `CE#106, 107, 240` (`WorldSky 248` / `123`, `delay = 1000 ms`) and `.area` Shield Generator prop `1373867` (`CE#129..131`, `delay = 2000 ms`, `at = 1 -> 2`) `[table]`. |
| **Levian Bay (`w = 1387`)** | *Star-Comm Basin* (`z = 1306/1309`, `L3–6`) | Base Phase `0` (`0x01`) + `ClientEvent` skybox & Power Pod `.area` props. | `Q5860` / `Q5868` (`CE#135, 136, 274` `WorldSky 397/404/308`; teleporter prop `1099272` `CE#159`); `Q5867` Power Pods `1162640, 1163057, 1162937` (`CE#111..113`) `[table]`. |
| **Algoroc (`w = 51`)** | *Tremor Ridge*, *Gallow* (`z = 21/773`), & *Grim's Lumber Mill* (`z = 715`, `L6–11`) | **`0x000FFFFD`** (`300+` `WL` rows excluding **Phase `1` `0x02`** during town raid/vignettes!) + **`0x05` (`{0, 2}`)** post-event Gallow (`WL#14808`). | During Gallow / Tremor Ridge / Lumber Mill Phase-1 (`0x02`) vignettes (`Q4785` *Emergency Extraction*, `Q4786` *An Explosive Disruption*, `Q4741` *Breakout*, `Q4743` *Fiery Vengeance*), normal `0xFFFFD` quest pins hide while `0xFFFFF` pins (`WL#12705, 12994, 13019..13021`) stay visible; post-saved Gallow uses `0x05` (`Q5084`, `Q5171` *Keeping It Steel*) `[table]`. |
| **Algoroc (`w = 51`)** | *Exo-Site 14*, *Annihilator Silo 14* & *Excavation Base Camp* (`z = 28, 786, 1886, 2849`, `L9–13`) | **Phase `4` (`0x10`)** / **`0x11` (`{0, 4}`)** (`WL#13275, 13276`) + **`0xFFFD` / `0xFFFFD`**. | `Q4830` (*Dangerous Science*), `Q4832` (*Unconventional Technology*), `Q4834` (*Trouble at the Excavation*), `Q4856` (*The Best Offense*), `Q4978` (*Coming in Hot!*), `Q4982` (*Following Orders*), `Q4988` (*The Core of Stonemore*), `Q4989` (*Clear a Path to Belle*), `Q5469`. `Q4978` & `Q4982` use `Prereq #5575` (`PT 24 val = 4`, Phase 4) on `AltReceiver00`; `Q4829` (*Precision Strike*) flips `.area` WorldDestroyer prop `1052194` (`CE#71..74`) `[table]`. |
| **Deradune (`w = 22`)** | *Bloodfire Savannah*, *Jagged Rock Cove* & *Wildwood Grove* (`L6–11`) | **`0x80001` (`{0, 19}`)** (`WL#6 rows`) + `ClientEvent` skyboxes & `.area` props. | `Q3160` (*Cornered Prey*): wrecked ship `.area` prop `217874` (`CE#97, 98`); `Q5634` (*Wildwood Terraformer*): skybox `WorldSky 158 -> 52` (`CE#84, 86`) + Terraformer `.area` prop `315391` (`CE#91..94`); LiveEvent `37` Bloodsky (`CE#18, 26`) `[table]`. |
| **Ellevar (`w = 22`)** | *Lightreach*, *Mozyk Quarry* (`z = 60`), *Honeyworks* (`z = 742`) & *Webwood* (`L6–17`) | **`0x10001` (`{0, 16}`)** (`Q3977, Q3985`); **`Spell 36101` (`Phase 2 = 0x04`)** on `Q6889`. | `Q6889` (*Webwood Spiderbot* disguise vehicle) shifts player to Phase `2` (`0x04`, `Eff#81247`); `Q6589` / `Q6578` Stormtalon hurricane -> clear sky (`CE#120..123`, `WorldSky 329 -> 14`, `delay = 12000 ms`); `Q6879` (`CE#138`, `WorldSky 397`) `[table]`. |
| **Celestion (`w = 51`)** | *Verdant Brink*, *Embertrees* (`z = 1639..1641`) & *Sylvan Glade* (`L6–14`) | `Spell 35458` (`M1759` Shrinkage `[1, 1, -1026, -1026]`), `Spell 37403` (`CH531` *Dream Walking* `Phase 2 = 0x04`). | `Q6677`: extinguishes 3 burning Embertree interior+exterior skyboxes (`CE#162..167`, `WorldSky 415`); `Q6986` ICI falling debris sky (`CE#173`, `WorldSky 564`); `PE221` sky (`CE#160, 161`, `WorldSky 243`) `[table]`. |
| **Auroria (`w = 22`)** | *Casca Farmstead*, *Greenfield* & *Poxbrew* (`L14–17`) | **`0x40001` (`{0, 18}`)** (`WL#9 rows`, e.g. `Q5614` *Self-Reliance* `WL#9673`). | `Q6641` hazard-gas skybox (`CE#133, 134`, `WorldSky 315` in `z = 400`) `[table]`. |
| **Galeras (`w = 51`)** | *XAS Forward Camp* (`z = 943`), *Tempest Refuge* (`z = 1101`), *Sandswept Pass* (`z = 942`), *Skywatch / Stormwing* (`z = 975/979`, `L14–21`) | Forward Camp **`0x01 -> 0x02 -> 0x04 -> 0x08`** (`§7.1`); Tempest Refuge **`0x21` (`{0, 5}`)**: `12` `WL` rows; Sandswept Pass **`0x80` (`Phase 7`)**: `WL#12393`; Stormwing **`0x201` (`{0, 9}`)** & **`0x05`**. | Tempest Refuge siege (`Q4749, 4753, 4758, 4767, 4926, 4985, 5124, 5136, 5207` on `0x21`); Sandswept Pass (`Q4531` *Clearing the Canyon*, `Q4532` *Blow Them Away* on `WL#12393` `0x80`); Skywatch/Stormwing (`Q4733`, `Q4930` *Getting Out Alive* `0x201`, `Q4993` `0x05`) `[table]`. |
| **Whitevale Intro & Shiphands** | *Junction Snowshadow* (`L20`), *Void Hunter* (`w = 1606`), *Rage Logic* (`w = 1627`), *Space Madness* (`w = 2149`) | `Q5112` *Escape from Junction Snowshadow* (`0x05`); *Space Madness* sanity phases `Spell 44759..44761` (`0x03`, `0x05`, `0x09`) & `45018` (`0x11`). | *Space Madness* (`w = 2149`) shifts players across Sanity Tiers `0..2` (`Phases 1..3` + Base `0`) so higher insanity tiers reveal hallucination spawns while keeping base-phase co-op allies visible (`bit 0 = 1` in `3, 5, 9`)! `[table]` |

---

## 8. Exact Server Packet Sequence When a Quest Step Changes the Phase `[code]`

When a player accepts, advances, completes, or abandons a quest (or gains/loses a `ChangePhase` / `ChangePlane` aura) that alters their phase or per-viewer NPC set, the server MUST emit the following ordered packet sequence `[code]`:

1. **Send Quest State / Objective Update First (`0x035C` or `0x0361`):**
   - Send [0x035C-QuestState.md](../protocol/0x035C-QuestState.md) (on accept/achieve/complete/botch/abandon) or [0x0361-QuestObjectiveProgress.md](../protocol/0x0361-QuestObjectiveProgress.md) (on objective progress/completion) `[code]`.
   - On the client, this updates `CQuestManager`, sets `world + 0x6f98 = 1` (re-evaluating `questAnimStateId`, `prerequisiteIdAnimState`, and `animationPriority00..04` on all remaining shared units), refreshes `VisualEffect.prerequisiteId` (`FUN_140575dd0`), and (on `0x035C` or objective completion) fires `ClientEvent` `eventTypeEnum == 1` to flip static `.area` props and skyboxes `[code]`.
2. **Send Updated World Phase / Plane Masks (`0x0171` / `0x0172`) When Changed:**
   - If the player's `{ occupied_phase_mask, visible_phase_mask }` changed, send **[0x0171-PlayerPhaseMasks.md](../protocol/0x0171-PlayerPhaseMasks.md)** ensuring `(occupied & visible) != 0` `[code]`.
   - If the player's `{ occupied_plane_mask, visible_plane_mask }` changed, send **[0x0172-QuestWorldStateUpdate.md](../protocol/0x0172-QuestWorldStateUpdate.md)** `[code]`.
   - Receiving `0x0171` / `0x0172` immediately re-evaluates `ClientEvent` buckets (`et == 8` / `9`), `PrerequisiteType 24/25/232` conditions, and all active quest `WorldLocation2.phases` map pins (`FUN_1405fbb10`) `[code]`.
   - *(On login / world entry into a non-default phase, send `0x0171` alongside `0x035F QuestInit` so initial quest map regions resolve against the correct `world + 0x674c` mask `[code]`.)*
3. **Reconcile the Player's AOI Unit Set (`0x0355` Old -> `0x0262` New):**
   - Re-evaluate every nearby world spawn (and other players) against `(spawn_phase_mask & player.visible_phase_mask) != 0`, plane compatibility, and `Creature2.prerequisiteIdVisibility(player)` `[code][table]`:
     - For every previously registered unit in the player's AOI view that **no longer matches**, send **[0x0355-UnitDestroy.md](../protocol/0x0355-UnitDestroy.md)** with **`unknown_4 = 0`** (silent immediate despawn) `[code]`.
     - For every in-range unit that **newly matches**, send **[0x0262-RegisterWorldUnit.md](../protocol/0x0262-RegisterWorldUnit.md)** (including `0x093B` checklist index if applicable) `[code]`.
   - Symmetrically, for **other nearby players**, if this player's `occupied_phase_mask` left or entered another observer's `visible_phase_mask`, send `0x0355 (unknown_4 = 0)` or `0x0262` of this player's `CUnit` to that observer `[code]`.
4. **Broadcast Group Phase Masks (`0x0466`) If Grouped:**
   - If the player belongs to a party/raid (or instance group), broadcast **[0x0466-GroupMemberStats.md](../protocol/0x0466-GroupMemberStats.md)** for that player to all group members with `phases_i_see = player.occupied_phase_mask` (`+0x50`) and `phases_see_me = player.visible_phase_mask` (`+0x54`), updating `GroupDisplay.lua`'s `Group_WrongPhaseMember` indicator `[code][lua]`.

---

## 9. Summary of Proven vs. Server-Only (`[unproven]`) Rules

- **Proven from client binary, `.tbl` data, and UI Lua (`[code]` / `[table]` / `[lua]`):**
  - Exact storage, defaults, and all 19 binary consumers of `world + 0x674c` / `+0x6750` (`0x0171`) and `world + 0x6754` / `+0x6758` (`0x0172`).
  - `PrerequisiteType 24/25` (`0x14049e640` `BT` bit-index test on `world + 0x6750`) vs `PrerequisiteType 232` (`0x14049e610` `TEST` bitmask check on `world + 0x6758`).
  - Complete absence of wire phase masks on non-controlled `CUnit`s and 0-reader proof across all 117 `CPrerequisiteManager` xrefs that `Creature2.prerequisiteIdVisibility` (`+0x34`) is 100% server-evaluated via `0x0262` / `0x0355`.
  - Exact client-side per-viewer unit overrides (`questAnimStateId`, `questAnimObjectiveIndex`, `prerequisiteIdAnimState`, `animationPriority00..04`, `VisualEffect.prerequisiteId`), `unit + 0x214` forced-hidden flag (`0x0262` `unit_flags_80 & 0x20` and `0x08AC`), `0x0466` occupied/visible alignment + mandatory post-`0x0427`/`0x0405` send rule, and all `ClientEvent` (`et 0..9`) / `ClientEventAction` (`at 0..7`) mechanics.
- **Server-only (`[unproven]` from client binary alone):**
  1. Server-side world spawn tables mapping each `Creature2` world spawn to its authored phase mask and trigger scripts (e.g. the exact server Ravel script driving the `Q4508` Shaman knockout transition from `Phase 0 -> Phase 1 -> Phase 2`; `.tbl` rows prove the phase numbers, `WorldLocation2` masks, and `Creature2` records, while spawn coordinates/scripts reside in server data).
  2. Exact server-side distinction between `PrerequisiteType 24` (`error 78871`) and `25` (`error 78872`), and exact server bitwise operator combining `SpellEffectType 34` `dataBits02`/`dataBits03` when positive vs negative.
  3. Whether retail servers still emitted `S2C 0x042A GroupLeaderPhaseChanged` (unused by stock Build 16042 Lua addons).
