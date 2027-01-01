---
title: Client Ground Telegraphs, Anchoring Modes & Multi-Phase Spells
status: derived
date: 2026-11-21
client_functions:
  - FUN_1401b3170
  - FUN_1403e85d0
  - FUN_14053c8e0
  - FUN_14053d890
  - FUN_14053dd00
  - FUN_14053e5a0
  - FUN_14053ff40
  - FUN_140540430
  - FUN_140540c10
  - FUN_140542d90
  - FUN_140546730
  - FUN_140546b70
  - FUN_140546c40
  - FUN_140546e60
  - FUN_140549b90
  - FUN_140549e10
  - FUN_14054a080
  - FUN_14054a160
  - FUN_14054a370
  - FUN_14054ae10
  - FUN_14054b1b0
  - FUN_14054dd00
  - FUN_14054ddc0
  - FUN_14025afd0
  - FUN_140366270
  - FUN_14035f590
  - FUN_140548db0
  - FUN_140549270
  - FUN_14054a430
  - FUN_14054abc0
  - FUN_14054ca10
  - FUN_14054ceb0
  - FUN_14054cf70
  - FUN_14054d170
  - FUN_14054da10
  - FUN_14054dbc0
  - FUN_1405a4e60
  - FUN_1405a51a0
tables:
  - GameFormula.tbl
  - Race.tbl
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4Effects.tbl
  - Spell4Telegraph.tbl
  - SpellPhase.tbl
  - TelegraphDamage.tbl
supporting_opcodes:
  - 0x07F4
  - 0x07F9
  - 0x07FA
  - 0x07FD
  - 0x07FE
  - 0x07FF
  - 0x0818
---

# Client Ground Telegraphs, Anchoring Modes & Multi-Phase Spells (`WildStar64.exe` Build 16042)

This document specifies how the unmodified WildStar client spawns, filters, anchors, updates, and destroys **spell telegraphs** (`Spell4Telegraph.tbl` -> `TelegraphDamage.tbl`), how multi-phase casts (`SpellPhase.tbl`, `castMethod = 8`) schedule telegraph transitions, and when a telegraph **follows a moving unit live** versus remaining **world-locked at its cast-start position and yaw**.

All findings are derived from read-only inspection of `WildStar64.exe` (Build 16042) and `.tbl` files. Confidence tags follow [README.md](README.md#1-confidence-marks--provenance-boundary).

---

## 1. Wire Surface & Cast-Object Telegraph State `[code]`

There is **no standalone S2C telegraph packet** in `WildStar64.exe` (`FUN_1403ec6a0`) `[code]`. Every telegraph rendered in the world (`world + 0x6340` intrusive doubly-linked list, ticked every frame in `FUN_1403e85d0` via `FUN_14054b1b0`) is driven by an active `CSpellCast` (`0x390` bytes, `FUN_14053c500`):

| Cast Offset | Written By | Wire Field | Role in Client Telegraph Engine (`FUN_140546e60`) |
|---|---|---|---|
| `cast + 0x150` (`i32`) | `0x07FF` / `0x07FD` (`= 2`), `0x07F4` (`= 3`) | — | Cast stage (`2` = casting, `3` = executing); selects `displayFlags & 0x04` vs `& 0x08` in `FUN_140542d90` `[code]`. |
| `cast + 0x154` (`u32`) | `0x07FF` / local cast | `caster_unit_id` | Caster unit ID; followed live in **Mode 1** when `targetTypeFlags & 0x01` `[code]`. |
| `cast + 0x158` (`u32`) | `0x07FF` / `0x07FD` | `target_unit_id` | Primary target unit ID; followed live in **Mode 1** when `targetTypeFlags == 0` or `& 0x02` `[code]`. |
| `cast + 0x48` (list) | `0x07F4` / `0x0818` | `targets[].unit_id` | Secondary hit target nodes (`node + 0x40`); followed live in **Mode 1** when `targetTypeFlags & 0x04` `[code]`. |
| **`cast + 0x160..0x16b`** (`Vector3`) | **`0x07FF` / `0x07FD` only** | **`position`** | **Cast-start world position** (`FUN_1405a51a0`, `FUN_1405a4e60`). **Never overwritten by `0x07F4`**; anchors **Mode 2** (`targetTypeFlags & 0x08`) telegraphs `[code]`. |
| **`cast + 0x170`** (`f32`) | **`0x07FF` / `0x07FD` only** | **`yaw`** | **Cast-start world yaw in radians** ($\psi = \operatorname{atan2}(-f_x, -f_z)$, `0` = `-Z`). **Never overwritten by `0x07F4`**; anchors **Mode 2** (`targetTypeFlags & 0x08`) telegraphs `[code]`. |
| `cast + 0x180..0x18b` (`Vector3`) | `0x07F4` | `position` | Execution world position; **never read by `FUN_140546e60`** (telegraphs never snap to `0x07F4.position`) `[code]`. |
| `cast + 0x194` (`u32`) | `FUN_14053d1f0` | — | Client timestamp (`ms`) when cast started; baseline for default (`(flags & 0x2000) == 0`) `startTimeMs`/`endTimeMs` `[code]`. |
| `cast + 0x198` (`u32`) | `0x07F4` (`FUN_14053e5a0`) | — | Client timestamp (`ms`) of most recent `0x07F4` phase; baseline for phase-relative (`flags & 0x2000`) telegraphs `[code]`. |
| `cast + 0x1b0` (`u8`) | `0x07F4` | `phase` | Current `0`-based execution phase index (`SpellPhase.orderIndex`; `phaseBit = 1 << phase`) `[code][table]`. |
| `cast + 0x240` (RB-tree) | `FUN_140546e60` / `FUN_140546b70` | — | Deduplication set of `TelegraphDamage.ID`s already spawned by this cast `[code]`. |
| **`cast + 0x350`** (RB-tree) | `0x07FF` / `0x07FD` / `0x07F4` (`FUN_14053d890`) | **`positions_a[]`** | `SpellPositionA` map keyed by `unit_id` (`FUN_14054dd00`); anchors **Mode 3** (`flags & 0x1000`) telegraphs `[code]`. |
| **`cast + 0x370`** (RB-tree) | `0x07FF` / `0x07FD` / `0x07F4` (`FUN_14053d890`) | **`positions_b[]`** | `SpellPositionB` map keyed by `(telegraph_damage_id, unit_id)` (`FUN_14054ddc0`); anchors **Mode 4** (`flags & 0x4000`) telegraphs `[code]`. |

When [0x07FE SpellFinish](../protocol/0x07FE-SpellFinish.md), [0x07F9 SpellFinishWithReason](../protocol/0x07F9-SpellFinishWithReason.md), or [0x07FA SpellFailed](../protocol/0x07FA-SpellFailed.md) ends the cast (`FUN_14053e1b0` -> `FUN_14053ff40` -> `FUN_1405465f0`), each telegraph it still owns is either let go of or fades out (state `2`, `tel + 0x24 = 2`; freed by `FUN_1403e85d0` -> `FUN_14054a080`) `[code]`:

- **Let go of**: with result 0, 7, 8 or 0xb9, a telegraph with a `telegraphTimeEndMs` of its own runs on to that end without the cast, unless its row has `displayFlags & 0x10` or it is marked (`tel + 0x80`). So an instant cast's telegraph outlives it: Dematerialize's (`TelegraphDamage` 2784, 500 ms, executing only) appears as 0x07F4 comes and stays its half second though 0x07FE comes at once `[code][capture]`.
- **Faded out at once**: every other telegraph, and all of them with any other result or with 0x07F9's `unknown_c` set.

**PROVISIONAL**: what sets `tel + 0x80` was not followed.

---

## 2. Table Schema, Client Visibility Filter & Timing Rules `[code][table]`

### 2.1 `Spell4Telegraph.tbl` & `TelegraphDamage.tbl` Layout `[code][table]`

`Spell4Telegraph.tbl` (`ID`, `spell4Id`, `telegraphDamageId`) binds a `Spell4` row (`spell_desc + 0x60` pointer, `+0x68` count) to one or more `TelegraphDamage.tbl` records. Each `TelegraphDamage` row (`0x64` bytes in memory, `puVar24` in `FUN_140546e60`) contains:

| Memory Offset | Column | Type | Client Meaning |
|---|---|---|---|
| `+0x00` | `ID` | `u32` | Row ID (`*puVar24`); also used as the 16-bit `telegraph_damage_id` key in [SpellPositionB](../protocol/_STRUCTS.md#spellpositionb) and the per-cast deduplication key in `cast + 0x240` `[code][table]`. |
| `+0x04` | `telegraphSubtypeEnum` | `u32` | `1` and `3` are beneficial, `0` and `2` detrimental (`FUN_14054cf70`): picks the colour with the caster's class (§6.4) `[code][table]`. |
| `+0x08` | `damageShapeEnum` | `u32` | Shape `0..8` (§6.1); `FUN_14054b1b0` drops any other `[code][table]`. |
| `+0x0c..+0x20` | `param00..05` | `f32` | Shape dimensions and angles (§6.1) `[code][table]`. |
| `+0x24` | `telegraphTimeStartMs` | `i32` | Spawn delay (`ms`) relative to `cast->start_ms` (`+0x194`), or to `cast->last_phase_ms` (`+0x198`) when `telegraphDamageFlags & 0x2000` `[code][table]`. |
| `+0x28` | `telegraphTimeEndMs` | `i32` | End time (`ms`) on the same clock (`0` = stays until a stage transition or `0x07FE`/`0x07F9`/`0x07FA`) `[code][table]`. |
| `+0x2c`, `+0x30` | `telegraphTimeRampInMs`, `telegraphTimeRampOutMs` | `i32` | The fades, and the time the shape grows in over (§6.1, §6.2) `[code][table]`. |
| `+0x34..+0x3c` | `xPositionOffset`, `yPositionOffset`, `zPositionOffset` | `f32` | Offset of the origin, turned by the telegraph's yaw: the matrix takes `(-x, +y, -z)`, so `+z` is ahead and `+x` to the left of a telegraph facing `-Z` (§6.1) `[code][table]`. |
| `+0x40` | `rotationDegrees` | `f32` | Turn of the shape about that origin `[code][table]`. |
| `+0x44` | `telegraphDamageFlags` | `u32` | Visibility, anchoring, lifecycle and look (§2.2, §3, §6.2) `[code][table]`. |
| `+0x48` | `targetTypeFlags` | `u32` | Anchor selector (`0x01` Caster, `0x02` Primary Target [also default when `0`], `0x04` Secondary Hit Targets, **`0x08` Cast-Start World Position/Yaw**) `[code][table]`. |
| `+0x4c` | `phaseFlags` | `i32` | Phase bitmask (`-1` = all phases; otherwise bit `phase` matches `0x07F4.phase`, i.e. `phase 0 -> 0x01`, `phase 1 -> 0x02`, `phase 2 -> 0x04`, `phase 3 -> 0x08`, `phase 4 -> 0x10`: `FUN_140562560` tests `phaseFlags & (1 << p)`; across the tables, 4,550 of the 4,811 multiphase spells with phase-masked rows use no bit at or above their phase count) `[code][table]`. |
| `+0x50` | `prerequisiteIdCaster` | `u32` | Optional `Prerequisite.tbl` ID evaluated on the caster in `FUN_140546e60`; 87 of the 9,739 visible rows have one `[code][table]`. |
| `+0x54` | `spellThresholdRestrictionFlags` | `u32` | Not followed `[unproven]`. |
| `+0x58` | `displayFlags` | `u32` | Stage & viewer filter (`0x01` local-player caster only, `0x02` non-local caster, **`0x04` show during `0x07FF`/`0x07FD` casting**, **`0x08` show during `0x07F4` executing**, `0x10` ends with its cast, §1) `[code][table]`. |
| `+0x5c` | `opacityModifier` | `u32` | `0`, `1`, `2` pick `GameFormula` `0x381` `datafloat0`, `01`, `02` (0.75, 0.5, 0.25); anything else (`-1` on most rows) draws in full (`FUN_14054ceb0`) `[code][table]`. |
| `+0x60` | `displayGroup` | `u32` | Not followed `[unproven]`. |

### 2.2 Client Visibility Gate (`FUN_140542d90`) — Visible vs Server-Only Hit Geometry `[code][table]`

In WildStar, `TelegraphDamage.tbl` holds **both** visual ground telegraphs and invisible server hit-detection volumes. `FUN_140542d90` (`0x140542d90`) filters every row before `FUN_140546e60` can spawn it:

```c
bool ShouldClientDrawTelegraph(const TelegraphDamageRow *row, int cast_state /* cast+0x150 */) {
    if ((row->telegraphDamageFlags & 0x140) != 0) return false; // 0x40 = server-only hit volume, 0x100 = ground reticle
    if (cast_state == 2) return (row->displayFlags & 0x04) != 0; // 0x07FF / 0x07FD casting stage
    if (cast_state == 3) return (row->displayFlags & 0x08) != 0; // 0x07F4 executing stage
    return false;
}
```

- **Reticle rows (`telegraphDamageFlags & 0x100`, not `& 0x40`):** never drawn by a cast; `FUN_14053a210` draws them under the mouse while the spell waits for its place ([ground-reticle.md](ground-reticle.md)) `[code]`.
- **Server-only hit geometry (`(telegraphDamageFlags & 0x40) != 0` or `displayFlags == 0`):** Unconditionally skipped by a cast's telegraphs (`FUN_140542d90` returns `0`). Encounter designers author one or two smooth composite visual rows (`displayFlags = 0x0C` or `0x0E`, `(flags & 0x140) == 0`) alongside multiple discrete per-phase hit-box rows (`flags = 0x40`, `displayFlags = 0`) `[code][table]`.
- **Viewer filter (`displayFlags & 0x03` in `FUN_140546e60` at `0x140546fe8..0x140547052`):** If `(displayFlags & 0x03) == 0x01`, only the caster's own client renders the telegraph; if `(displayFlags & 0x03) == 0x02`, only viewers other than the caster render it; if `(displayFlags & 0x03) == 0x03` or `0x00`, both render it (subject to user telegraph options) `[code][table]`.

### 2.3 Sub-Cast Scheduling, Phase-Relative Timing (`0x2000`) & Stage Cleanup `[code][table]`

`FUN_140546e60` runs on cast start (`FUN_140540430`), on every `0x07F4 SpellGo` (`FUN_14053e5a0`), and **every client frame** via the `0 ms` timer at `cast + 0x300` (`0x14054850c`) while the cast is in state `2` or `3` `[code]`:

1. **Cast-start-relative rows (`(telegraphDamageFlags & 0x2000) == 0`, default):**
   - Clock is `elapsed_ms = client_now_ms - *(u32 *)(cast + 0x194)` (time since `0x07FF`/`0x07FD` arrived) `[code]`.
   - The row becomes eligible as soon as `elapsed_ms >= startTimeMs` and `(endTimeMs == 0 || elapsed_ms < endTimeMs)`, regardless of `phaseFlags` `[code]`. Once spawned, its `ID` is inserted into `cast + 0x240` so later frames do not duplicate it, and `FUN_14054b1b0` automatically expires it when `elapsed_ms >= endTimeMs` (`endTimeMs > 0`) `[code]`.
2. **Phase-relative rows (`(telegraphDamageFlags & 0x2000) != 0`):**
   - Requires `cast + 0x150 == 3` (`0x07F4` executing) and `(phaseFlags == -1 || (phaseFlags & (1 << cast->phase)) != 0)` `[code][table]`.
   - Clock resets on each `0x07F4` (`elapsed_ms = client_now_ms - *(u32 *)(cast + 0x198)`) `[code]`.
3. **Transition from `0x07FF` (`state 2`) to `0x07F4` (`state 3`) (`FUN_140546c40` -> `FUN_140546b70`):**
   - On non-channeled spells (`castMethod != 1`), `0x07F4` ends any active telegraph that lacks `displayFlags & 0x08` (when `endTimeMs == 0`, `flags & 0x100`, or `tel + 0x80 != 0`) and removes its `ID` from `cast + 0x240`, while keeping telegraphs with `(displayFlags & 0x08) != 0` alive through their `endTimeMs` `[code]`.
4. **Interruptible (`castMethod == 8`) highlight (`FUN_14054ae10`):**
   - On `castMethod == 8` multiphase spells, if `(telegraphDamageFlags & 0x180000) == 0`, `FUN_14054ae10` walks `SpellPhase.tbl` cumulative `phaseTime` sums and sets `tel + 0x130 = 1` when an interruptible effect (`DAT_140dc3330`) fires within the telegraph's `[startTimeMs, endTimeMs]` window `[code][table]`.

---

## 3. The Four Client Telegraph Anchoring Modes `[code][table]`

In `FUN_140546e60` (`0x1405471c0..0x1405484f0`), every visible `TelegraphDamage` row selects **one of four mutually exclusive anchoring modes** based on `telegraphDamageFlags & 0x5000` (`0x1000 | 0x4000`) and `targetTypeFlags` (`+0x48`):

| Mode | Condition (`TelegraphDamage.tbl`) | Spawner (`tel + 0x5c`) | World Origin & Yaw Source | Follows Unit Movement? |
|---|---|---|---|---|
| **Mode 1: Live Unit-Following** | `(telegraphDamageFlags & 0x5000) == 0` **and** `(targetTypeFlags & 0x08) == 0` | `FUN_140549b90` (`tel + 0x5c = 0`) | Live `CUnit` world position & facing yaw: `targetTypeFlags & 0x01` -> **caster** (`cast + 0x154`); `== 0` or `& 0x02` -> **primary target** (`cast + 0x158`); `& 0x04` -> each **secondary target** in `cast + 0x48` `[code][table]`. | **YES — every frame** (`FUN_14054b1b0` re-reads live unit pos & yaw; `flags & 0x20000` freezes yaw only) `[code]`. |
| **Mode 2: Cast-Start World-Locked** | `(telegraphDamageFlags & 0x5000) == 0` **and** **`(targetTypeFlags & 0x08) != 0`** | `FUN_140549e10` (`tel + 0x5c = 1`) | **`0x07FF.position` / `0x07FD.position` (`cast + 0x160`)** and **`0x07FF.yaw` / `0x07FD.yaw` (`cast + 0x170`)** `[code][table]`. | **NO — world-locked at cast start.** Never follows caster movement and never snaps to `0x07F4.position` `[code]`. |
| **Mode 3: `SpellPositionA`-Locked** | **`(telegraphDamageFlags & 0x1000) != 0`** (`& 0x4000 == 0`) | `FUN_140549e10` (`tel + 0x5c = 1`) | Matching entry in `cast + 0x350` (`positions_a[]` where `SpellPositionA.flags & targetTypeFlags != 0`, or `& 0x02` when `targetTypeFlags == 0`): **`SpellPositionA.position`** and **`SpellPositionA.yaw`** `[code][table]`. | **NO — world-locked** at the `SpellPositionA` snapshot (unless a new `ID` spawns after `0x07F4` updates `positions_a`) `[code]`. |
| **Mode 4: `SpellPositionB`-Locked** | **`(telegraphDamageFlags & 0x4000) != 0`** | `FUN_140549e10` (`tel + 0x5c = 1`) | Entry in `cast + 0x370` (`positions_b[]`) keyed by `(telegraph_damage_id = TelegraphDamage.ID, unit_id = 0` if `targetTypeFlags & 0x08` else `SpellPositionA.unit_id)`: **`SpellPositionB.position`** and **`SpellPositionB.yaw`** `[code][table]`. | **NO — world-locked** at that per-shape `SpellPositionB` coordinate `[code]`. |

### Key Consequences for Server & Encounter Design `[code][table]`

1. **What decides "follow the caster" vs "anchor on the ground at cast start" is `targetTypeFlags` (`0x01` vs `0x08`) and `telegraphDamageFlags & 0x5000` — NOT `castMethod` or `SpellPhase`:**
   - When `targetTypeFlags == 1` (`Caster`) and `(flags & 0x5000) == 0`, the client calls `FUN_140549b90` (`tel + 0x5c = 0`) and **moves and rotates the telegraph with the caster live every frame** across all phases `[code][table]`.
   - When `targetTypeFlags == 8` (`Cast-Start Location`) and `(flags & 0x5000) == 0`, the client calls `FUN_140549e10` (`tel + 0x5c = 1`) passing `cast + 0x160` (`0x07FF.position`) and `cast + 0x170` (`0x07FF.yaw`). Even if a second `TelegraphDamage` row spawns 2,000 ms later during `0x07F4` (e.g. `startTimeMs = 2000`), `FUN_140546e60` **still** passes `cast + 0x160` and `cast + 0x170` (`0x07FF`'s initial position and yaw), **never** the caster's current position and **never** `0x07F4.position` (`cast + 0x180`) `[code]`.
2. **`0x07FF.yaw` (`cast + 0x170`) is mandatory on `targetTypeFlags == 8` directional shapes:**
   - If the server sends `0x07FF.yaw = 0.0f` instead of the caster's/cast's actual yaw $\psi = \operatorname{atan2}(-f_x, -f_z)$, any `targetTypeFlags == 8` line, cone, box, or rotated cross telegraph will always align with world `(0, 0, -1)`/`(-1, 0, 0)` on the client regardless of which way the boss faces `[code]`.

---

## 4. Worked Case Study: Blade-Wind the Invoker — *Thunder Cross* (`Spell4 38786`) `[code][table]`

In Stormtalon's Lair, **Blade-Wind the Invoker** casts *Thunder Cross* (`Spell4 38786`, `Spell4Base 19986`, `castMethod = 8` Multiphase, `castTime = 2000 ms`, `spellDuration = 1500 ms`):

### 4.1 `SpellPhase.tbl` & `Spell4Effects.tbl` Schedule `[table]`

| `0x07F4.phase` | `SpellPhase.ID` (`orderIndex`) | `phaseDelay` (`ms`) | Cumulative Cast Time (`ms`) | `phaseBit` (`1 << phase`) | Effects & Hit Volumes Fired |
|---|---|---|---|---|---|
| *(cast start `0x07FF`)* | — | `0` | **`0 ms`** | — | The client-drawn cast telegraph `TD[1853]` (`0..2000 ms`) `[table]`. |
| `0` | `3721` (`0`) | `2000` | **`2000 ms`** | `0x01` (`1`) | `eff[147461]` `effectType = 35` (`NpcExecutionDelay`, `durationTime = 2000 ms`): holds Blade-Wind's AI through the pulse sequence `[table]`. |
| `1` | `3722` (`1`) | `300` | **`2300 ms`** | `0x02` (`2`) | Center `34 m` cross hit (`TD[1854]`, `phaseFlags = 2`) `[table]`. |
| `2` | `3723` (`2`) | `300` | **`2600 ms`** | `0x04` (`4`) | 4 inner `10 x 10 m` arm squares at `(0, ±23 m)` and `(±23 m, 0)` (`TD[1855, 1858, 1861, 1864]`, `phaseFlags = 4`) `[table]`. |
| `3` | `3724` (`3`) | `300` | **`2900 ms`** | `0x08` (`8`) | 4 middle `10 x 10 m` arm squares at `(0, ±35 m)` and `(±35 m, 0)` (`TD[1856, 1859, 1862, 1865]`, `phaseFlags = 8`) `[table]`. |
| `4` | `3725` (`4`) | `300` | **`3200 ms`** | `0x10` (`16`) | 4 outer `10 x 10 m` arm squares at `(0, ±47 m)` and `(±47 m, 0)` (`TD[1857, 1860, 1863, 1866]`, `phaseFlags = 16`), at the end of the pulse telegraph (`TD[11796].endTimeMs = 3200`), followed by `0x07FE` `[table]`. |

`phaseDelay` is the time since the previous phase (cumulative from the cast start): across the tables, 1,395 single-phase telegraphs end at the cumulative time against 3 at the raw delay `[table]`.

### 4.2 All 15 `TelegraphDamage` Rows on `Spell4 38786` `[code][table]`

| `TelegraphDamage.ID` | Shape & Dimensions (`m`) | Local Offset `(x, z)` | `start..end` (`ms`) | `phaseFlags` | `telegraphDamageFlags` | `displayFlags` | **`targetTypeFlags`** | Client vs Server Behaviour |
|---|---|---|---|---|---|---|---|---|
| **`1853`** | `3` (Cross): `10 x 10 x 103` | `(0, 0)` | `0..2000` | `-1` | `0x00100020` | **`0x0E`** | **`8`** | **Client-drawn** (`0..2000 ms` cast telegraph): **Mode 2 world-locked at `0x07FF.position` & `0x07FF.yaw`** `[code][table]`. |
| **`11796`** | `3` (Cross): `10 x 10 x 103` | `(0, 0)` | `2000..3200` | `-1` | `0x01000020` | **`0x0E`** | **`8`** | **Client-drawn** (`2000..3200 ms` active pulse telegraph): **Mode 2 world-locked at `0x07FF.position` & `0x07FF.yaw`** `[code][table]`. |
| `1854` | `3` (Cross): `10 x 10 x 34` | `(0, 0)` | `0..0` | `2` (`phase 1`) | **`0x00000040`** | `0x00` | **`8`** | **Server-only hit box** (`flags & 0x140 != 0`): center cross at `t = 2300 ms`, anchored at **`0x07FF` `(position, yaw)`** `[code][table]`. |
| `1855, 1858, 1861, 1864` | `2` (Box): `10 x 10` | `(0,-23), (0,+23), (-23,0), (+23,0)` | `0..0` | `4` (`phase 2`) | **`0x00000040`** | `0x00` | **`8`** | **Server-only hit boxes**: inner pulse at `t = 2600 ms`, anchored at **`0x07FF` `(position, yaw)`** `[code][table]`. |
| `1856, 1859, 1862, 1865` | `2` (Box): `10 x 10` | `(0,-35), (0,+35), (-35,0), (+35,0)` | `0..0` | `8` (`phase 3`) | **`0x00000040`** | `0x00` | **`8`** | **Server-only hit boxes**: middle pulse at `t = 2900 ms`, anchored at **`0x07FF` `(position, yaw)`** `[code][table]`. |
| `1857, 1860, 1863, 1866` | `2` (Box): `10 x 10` | `(0,-47), (0,+47), (-47,0), (+47,0)` | `0..0` | `16` (`phase 4`) | **`0x00000040`** | `0x00` | **`8`** | **Server-only hit boxes**: outer pulse at `t = 3200 ms`, anchored at **`0x07FF` `(position, yaw)`** `[code][table]`. |

### 4.3 Direct Answer for *Thunder Cross* (`38786`) vs Caster-Following STL Spells `[code][table]`

1. **On the client, *Thunder Cross* (`38786`) is 100% world-locked at the `0x07FF` cast-start position and yaw (`targetTypeFlags = 8`):**
   - Both client-visible telegraphs (`TD[1853]` during `0..2000 ms` and `TD[11796]` during `2000..3200 ms`) and all 13 server-only hit volumes (`TD[1854..1866]`) carry **`targetTypeFlags = 8`** and `(telegraphDamageFlags & 0x5000) == 0` `[table]`.
   - Wherever Blade-Wind stands or faces during the pulse phases `1..4` (`2300..3200 ms`; `eff[147461]`, `NpcExecutionDelay = 2000 ms` from phase `0` at `t = 2000 ms`, normally holds it until `4000 ms`), the client's `TD[11796]` cross **stays fixed on the floor at `0x07FF.position` and `0x07FF.yaw`** `[code][table]`.
   - Therefore, **the server MUST snapshot `(cast_start_position, cast_start_yaw)` when `0x07FF` is emitted and evaluate all four damage phases (`TD[1854..1866]`) relative to that frozen cast-start transform** — NOT Blade-Wind's live moving position each pulse! Re-centering *Thunder Cross* pulses on Blade-Wind's live position desynchronizes server damage from the stationary cross drawn on every player's screen `[code][table]`.
2. **Contrast with Stormtalon's Lair spells that DO follow the caster (`targetTypeFlags = 1`):**
   - Spells whose `TelegraphDamage` rows specify **`targetTypeFlags = 1`** and `(telegraphDamageFlags & 0x5000) == 0` — such as High Priest Stormtalon's *Static Wave* (`56056`, `TD[6930]`) — use **Mode 1 (`FUN_140549b90`)** on the client and **follow the boss's live position and yaw every frame**. For `targetTypeFlags = 1`, server hit evaluation **must** read the caster's live transform at each pulse `[code][table]`.

---

## 5. Normative Server Contract & `[unproven]` Boundary

### 5.1 Server Rules for Telegraph & Hit-Volume Alignment `[code][table]`

1. **Populate `0x07FF.position` and `0x07FF.yaw` accurately at cast start:** For self/caster-originated world-locked spells (`targetTypeFlags & 0x08`), set `0x07FF.position` to the caster's cast-start world position (or ground-target reticle position for GTAE casts) and `0x07FF.yaw` to $\operatorname{atan2}(-f_x, -f_z)$ `[code]`.
2. **Match server hit-volume origin/yaw to `TelegraphDamage.targetTypeFlags` & `telegraphDamageFlags & 0x5000`:**
   - `targetTypeFlags & 0x08` (with `& 0x5000 == 0`): evaluate every phase's hit geometry in the **frozen `0x07FF` `(position, yaw)`** frame `[code][table]`.
   - `targetTypeFlags & 0x01` (with `& 0x5000 == 0`): evaluate each phase's hit geometry in the **caster's live `(position, yaw)`** at the moment that phase fires (`unless flags & 0x20000`, which freezes the cast-start yaw while following live position) `[code][table]`.
   - `targetTypeFlags == 0` or `& 0x02` (with `& 0x5000 == 0`): evaluate in the **primary target's live `(position, yaw)`** `[code][table]`.
   - `telegraphDamageFlags & 0x1000`: send the frozen per-unit `(unit_id, targetTypeFlags, position, yaw, 0)` entry in `0x07FF.positions_a` (or `0x07F4.positions_a`) and evaluate hit geometry at that snapshot `[code][table]`.
   - `telegraphDamageFlags & 0x4000`: send `(telegraph_damage_id = TelegraphDamage.ID, unit_id, 0, position, yaw, 0)` in `0x07FF.positions_b` (or `0x07F4.positions_b`) and evaluate hit geometry at that per-shape placement `[code][table]`.

### 5.2 Server-Only (`[unproven]`) Boundary

**Server-only `telegraphDamageFlags` bits (`[unproven]`):** Beyond the client-tested bits (`0x40` server-only and `0x100` ground reticle, both hidden in `FUN_140542d90`, `0x1000` `SpellPositionA`, `0x2000` phase-relative clock, `0x4000` `SpellPositionB`, `0x20000` freeze rotation on unit-attached telegraph, `0x40000` omit unit-list attachment, `0x80000`/`0x100000`/`0x200000`/`0x400000`/`0x1000000` interruptible/color styling in `FUN_140549e10`/`FUN_14054ae10`), remaining bits (such as `0x20` on `TD[1853]`) govern server-side hit evaluation or rendering shaders not branched on in `FUN_140546e60`.

The trailing `SpellPositionA.platform_unit_id` (`+0x18`) and `SpellPositionB.platform_unit_id` (`+0x1c`) are the unit the position is relative to, a platform, or 0 for a place in the world: the effect models put there move with it ([spell-animation.md](spell-animation.md) §6.1) `[code]`. A telegraph keeps it at `tel + 0x7c`.

---

## 6. How a Telegraph Is Drawn `[code][table]`

Implemented in `openstar-rules` `telegraph.rs` (shapes, timing, colours), `crates/client/src/telegraph.rs` (casts, anchors, settings) and `crates/client/src/scene/telegraphs.rs` with `telegraph.wgsl` (the passes).

### 6.1 Shape, size and place

`FUN_14054d170` turns a row into one volume, or two for a cross: an outer ellipsoid, an inner one (the hole, with an infinite `y` radius), a box and a sector around `-Z`. A point is inside when it is inside the outer, outside the inner, within the box and within the sector.

A parameter `p` with the hit radius taken `k` times has the size `p + k*r` (`FUN_14054da10`). `r` is the local player's hit radius (`Race.tbl` `hitRadius`, 1.2 for every race, or its display's), or 0 with `telegraphDamageFlags & 0x200`. Over `telegraphTimeRampInMs` it grows from 0 to `1.07p + k*r`, then in two steps of `d = clamp(rampIn / 20, 33, 200)` ms goes to `0.98p + k*r` and `p + k*r`.

| `damageShapeEnum` | Shape | Parameters (`k`) | Visible rows |
|---|---|---|---|
| `0` | Circle | radius `param00` (1) | 4,573 |
| `1` | Ring | inner `param00` (-1), outer `param01` (1) | 410 |
| `2` | Box | `x, y, z` = `param00..02` (2), full lengths | 975 |
| `3` | Cross | the box of `2`, and it again with `x` and `z` swapped | 103 |
| `4` | Cone | inner `param00 - r`, outer `param01` (1), angle `param02` degrees, widened (below) | 2,480 |
| `5` | Inverse cone | inner `param00` (-1), outer `param01` (1), angle `360 - param02`, turned by 180 degrees | 42 |
| `6` | Ellipsoid | radii `param00..02` (1) | 144 |
| `7` | Forward rectangle | `x, y` = `param00, 01` (2), length `param02` (1), from the origin along `-Z` | 967 |
| `8` | Clipped cone | as `4` without the widening, in a box of `param03..05` (2) where above 0 | 45 |

A cone without flag `0x200` is widened for the hit radius by `min(wide - half, 7 degrees)` on each side: `at = max(outer - r, inner + r)`, `half` half the angle (from `pi` down when it is over a half circle, at least 0.01), `wide = atan((tan(half)*at + 2r) / max(at + r, 1))`.

Model to world: `T(anchor) * Ry(yaw) * T(-xOffset, yOffset, -zOffset) * Ry(rotationDegrees + shape turn) * T(shape centre)`. With flag `0x4000` the offset and `rotationDegrees` are left out, as `positions_b` already has them.

### 6.2 Life and strength (`FUN_14054b1b0`, `FUN_14054dbc0`)

1. **Fades.** In, full, out. A row with an end goes out `rampOut` before it and fades 0.1 to 1 and back over `max(ramp, 100)` ms; one without an end is at full strength until it goes. `opacityModifier` scales it.
2. **Wave.** Progress is the age over the row's length, or over the cast's duration without an end; for cast method 10 without an end it is the telegraph's own age over `Spell4.spellDuration` (the 6 s of the Medic's Nullifier), 0 when that is -1 `[code][capture]`. The wave runs out from the inner edge to the outer one, and past it for up to a fifth of the time it took while it dies out. It runs inward (reversed) for cast methods 1, 2, 3, 10 (`FUN_14054a430`) and flag `0x400000`, unless flag `0x200000`; those also come up in strength over the first 2 s, or half of a shorter duration: `clamp(log10(progress / min(0.5, 2000 / duration)) + 1, 0.1, 1)`.
3. **Flash.** 100 ms before completion the telegraph brightens for 100 ms, then falls over 10 ms (the player's own or a player's) or 300 ms. A telegraph with no foreseeable end flashes when it completes. Flag `0x2000000` turns the flash off, `0x1000000` the wave and the flash.
4. **Highlight.** Flag `0x80000` or a reversed wave, unless `0x100000`: other tile textures, an edge that shakes by 0.25 m, and a pulse of `GameFormula` `0x418` `datafloat0` (2 per second) by `datafloat01` (0.1).

### 6.3 The two passes (`FUN_14025afd0`, `FUN_140366270`)

They run in the renderer's state 6, before the opaque scene is lit, into targets of their own.

1. **`TelegraphPS`** draws each volume's box into a cleared mask with MAX blending. It rebuilds the position from the depth, tests it as in §6.1 and writes a level between a base (the flash and pulse) and a peak (the strength), by a ramp texture along the wave and two tiles drifting across each other (12 m and 16 m a repeat, 1 m/s). Levels lie in `1/128 .. 0.5 - 1/128`, moved up by 0.5 for the second class of a channel.
2. **`TelegraphColorPS`** gives each channel's level its class's colour and the fill opacity, outlines it inside its edge (8 neighbours, those within 0.5 m of depth, weights 0.5 and 0.25) with the outline opacity, weakens both on steep ground by `saturate(2 * n.y)`, and shades them with `TelegraphGray_Ramp`. The result is premultiplied and goes into a picture of its own (renderer `+0x790`), cleared to nothing.
3. **The picture is laid over the frame** by `FUN_14035f590`, at the end of the scene's drawing (state 22, `0x140360d1a`): after the clutter, the water, everything translucent and the bloom and grade (`FUN_140262400` in state 21), with the blend ONE, INV_SRC_ALPHA `[code]`. So grass does not cover a telegraph, and the grade does not change its colours. Seen so in a real-client capture of 2026-12-25: the outline is whole over the clover of Everstar Grove.

The mask is drawn only where the stencil has one of the bits `0x18`, and marks what it draws with `0x80`, which the second pass tests `[code]`. Those bits are taken to be terrain and props, not units `[unproven]`.

Openstar draws the ground before the units and cuts out of the picture what they cover; it lays it on after the smoothing (FXAA).

### 6.4 Class, channel and colour (`FUN_14054cf70`, `FUN_140548db0`)

| Class | Caster | Beneficial (channel, half) | Detrimental |
|---|---|---|---|
| `0` enemy player | a player not friendly, when the row is beneficial or both are PvP flagged | 2, upper | 1, lower |
| `1` ally | `FUN_14045a950(player, caster) == 2` | 2, lower | 3, lower |
| `2` own | the player, its pet or its vehicle | 0, lower | 0, lower |
| `3` enemy NPC | anything else | 3, upper | 1, upper |
| `4` harmless | any other player | 0, upper | 0, upper |

`Spell4Base.telegraphFlagsEnum` (`tel + 0x8c`) goes before that. With 1 the class is the row's alone: ally when beneficial, enemy
NPC when not, whoever casts it (`0x14054cf7a`). The mines of the Novice tutorial are such: friendly creatures whose
explosion warns in red. 942 base spells have 1 and 27 have 2 (§6.5). `[code][table]`

RGB of `spell.telegraphColorSet`; harmless is always 168, 128, 128:

| Set | Enemy harm | Enemy help | Ally harm | Ally help | Own |
|---|---|---|---|---|---|
| `0` Default | 255,44,25 | 230,56,255 | 255,152,43 | 52,216,0 | 22,209,255 |
| `1` Deuteranopia | 255,129,0 | 220,0,85 | 0,170,114 | 128,232,0 | 59,20,175 |
| `2` Protanopia | 255,211,0 | 0,158,142 | 0,179,88 | 255,0,0 | 44,23,177 |
| `3` Tritanopia | 255,0,0 | 255,144,0 | 255,225,0 | 0,160,138 | 76,16,174 |
| `4`, `5` Custom | `spell.custom1*TelegraphColorR/G/B`, `spell.custom2*`, read by `FUN_140549270` | | | | |

`spell.fillOpacity<Set>_12`, `_34`, `_56`, `_78` and `spell.outlineOpacity<Set>_*` are the percentages of mask channels 0 to 3.

### 6.5 Which telegraphs show (`FUN_14054abc0`)

The class's own variable first: `spell.enemyTelegraphDisplay` (classes 0 and 3), `allyTelegraphDisplay`, `selfTelegraphDisplay`, `enemyHarmlessTelegraphDisplay`. Own ones then always show, and so do those cast by the player, its pet or its vehicle of another class, and classes 0, 3 and 4 of a spell with `telegraphFlagsEnum` 2. The others also need `spell.<allyPlayer|allyNPC|enemyPlayer|enemyNPC>TelegraphDisplay` and its `Beneficial` or `Detrimental` variable. `partyMemberAllyTelegraphDisplay` keeps allied players' to the group's. `enemyPlayerDetrimentalCanDmgOnlyTelegraphDisplay` needs both PvP flagged. `waveTelegraphDisplay` off draws them without the wave.

### 6.6 Not followed `[unproven]`

A charged spell's wave (method 7 has a ramp texture per tier), the progress of method 2, the highlight of `FUN_14054ae10` (§2.3), and a display's own `hitRadius`.
