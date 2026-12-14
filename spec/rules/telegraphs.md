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
  - FUN_1405a4e60
  - FUN_1405a51a0
tables:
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

When [0x07FE SpellFinish](../protocol/0x07FE-SpellFinish.md), [0x07F9 SpellFinishWithReason](../protocol/0x07F9-SpellFinishWithReason.md), or [0x07FA SpellFailed](../protocol/0x07FA-SpellFailed.md) finishes/destroys the cast (`FUN_14053ff40` -> `FUN_140546730`, `FUN_14053c8e0`), all remaining telegraphs owned by that cast transition to fade-out state `2` (`tel + 0x24 = 2`) and are freed on the next world tick (`FUN_1403e85d0` -> `FUN_14054a080`) `[code]`.

---

## 2. Table Schema, Client Visibility Filter & Timing Rules `[code][table]`

### 2.1 `Spell4Telegraph.tbl` & `TelegraphDamage.tbl` Layout `[code][table]`

`Spell4Telegraph.tbl` (`ID`, `spell4Id`, `telegraphDamageId`) binds a `Spell4` row (`spell_desc + 0x60` pointer, `+0x68` count) to one or more `TelegraphDamage.tbl` records. Each `TelegraphDamage` row (`0x64` bytes in memory, `puVar24` in `FUN_140546e60`) contains:

| Memory Offset | Column | Type | Client Meaning |
|---|---|---|---|
| `+0x00` | `ID` | `u32` | Row ID (`*puVar24`); also used as the 16-bit `telegraph_damage_id` key in [SpellPositionB](../protocol/_STRUCTS.md#spellpositionb) and the per-cast deduplication key in `cast + 0x240` `[code][table]`. |
| `+0x04` | `damageShapeEnum` | `u32` | Shape primitive (`0` Circle/Sector/Cone, `1` Sphere, `2` Rectangle/Box, `3` Cross, etc.) `[code][table]`. |
| `+0x08` | `telegraphSubtypeEnum` | `u32` | Visual subtype (`3` calls `FUN_14054a160` twice to allocate both fill and inner/wave render passes) `[code][table]`. |
| `+0x0c..+0x20` | `param00..05`, `xOffset`, `yOffset`, `zOffset` | `f32` | Shape dimensions/angles (`param00..05`) and local-space origin offset `(xOffset, yOffset, zOffset)` rotated by the telegraph's world yaw (`-Z` = forward along yaw, `+Z` = backward, `-X` = left, `+X` = right) `[code][table]`. |
| `+0x24` | `startTimeMs` | `i32` | Spawn delay (`ms`) relative to `cast->start_ms` (`+0x194`), or relative to `cast->last_phase_ms` (`+0x198`) when `telegraphDamageFlags & 0x2000` `[code][table]`. |
| `+0x28` | `endTimeMs` | `i32` | End time (`ms`) on the same clock (`0` = stays active until stage transition or `0x07FE`/`0x07F9`/`0x07FA`) `[code][table]`. |
| `+0x2c..+0x38` | `moveSpeed`, `rotationSpeedDegX/Y/Z` | `f32` | Client-integrated local motion/spin rates while active (`FUN_14054b1b0`) `[code][table]`. |
| `+0x40` | `phaseFlags` | `i32` | Phase bitmask (`-1` = all phases; otherwise bit `phase` matches `0x07F4.phase`, i.e. `phase 0 -> 0x01`, `phase 1 -> 0x02`, `phase 2 -> 0x04`, `phase 3 -> 0x08`, `phase 4 -> 0x10`: `FUN_140562560` tests `phaseFlags & (1 << p)`; across the tables, 4,550 of the 4,811 multiphase spells with phase-masked rows use no bit at or above their phase count) `[code][table]`. |
| `+0x44` | `telegraphDamageFlags` | `u32` | Visibility, anchoring, and lifecycle flags (see §2.2 & §3) `[code][table]`. |
| `+0x48` | `targetTypeFlags` | `u32` | Anchor selector (`0x01` Caster, `0x02` Primary Target [also default when `0`], `0x04` Secondary Hit Targets, **`0x08` Cast-Start World Position/Yaw**) `[code][table]`. |
| `+0x58` | `displayFlags` | `u32` | Stage & viewer filter (`0x01` local-player caster only, `0x02` non-local caster, **`0x04` show during `0x07FF`/`0x07FD` casting**, **`0x08` show during `0x07F4` executing**) `[code][table]`. |
| `+0x5c` | `opacity` | `u32` | Telegraph fill opacity (`0..100`) `[code][table]`. |
| `+0x60` | `prerequisiteIdCaster` | `u32` | Optional `Prerequisite.tbl` ID evaluated on the caster in `FUN_140546e60` `[code][table]`. |

### 2.2 Client Visibility Gate (`FUN_140542d90`) — Visible vs Server-Only Hit Geometry `[code][table]`

In WildStar, `TelegraphDamage.tbl` holds **both** visual ground telegraphs and invisible server hit-detection volumes. `FUN_140542d90` (`0x140542d90`) filters every row before `FUN_140546e60` can spawn it:

```c
bool ShouldClientDrawTelegraph(const TelegraphDamageRow *row, int cast_state /* cast+0x150 */) {
    if ((row->telegraphDamageFlags & 0x140) != 0) return false; // 0x40 or 0x100 = server-only hit volume!
    if (cast_state == 2) return (row->displayFlags & 0x04) != 0; // 0x07FF / 0x07FD casting stage
    if (cast_state == 3) return (row->displayFlags & 0x08) != 0; // 0x07F4 executing stage
    return false;
}
```

- **Server-only hit geometry (`(telegraphDamageFlags & 0x140) != 0` or `displayFlags == 0`):** Unconditionally skipped by the client (`FUN_140542d90` returns `0`). Encounter designers author one or two smooth composite visual rows (`displayFlags = 0x0C` or `0x0E`, `(flags & 0x140) == 0`) alongside multiple discrete per-phase hit-box rows (`flags = 0x40`, `displayFlags = 0`) `[code][table]`.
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
   - Spells whose `TelegraphDamage` rows specify **`targetTypeFlags = 1`** and `(telegraphDamageFlags & 0x5000) == 0` — such as Blade-Wind's *Sonic Barrier* (`38767`, `TD[1846]`), Aethros's *Tempest* (`39398`, `TD[1967]`), and High Priest Stormtalon's *Static Wave* (`56056`, `TD[6930]`) — use **Mode 1 (`FUN_140549b90`)** on the client and **follow the boss's live position and yaw every frame**. For `targetTypeFlags = 1`, server hit evaluation **must** read the caster's live transform at each pulse `[code][table]`.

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

1. **Server-only `telegraphDamageFlags` bits (`[unproven]`):** Beyond the client-tested bits (`0x40` & `0x100` server-only/hide in `FUN_140542d90`, `0x1000` `SpellPositionA`, `0x2000` phase-relative clock, `0x4000` `SpellPositionB`, `0x20000` freeze rotation on unit-attached telegraph, `0x40000` omit unit-list attachment, `0x80000`/`0x100000`/`0x200000`/`0x400000`/`0x1000000` interruptible/color styling in `FUN_140549e10`/`FUN_14054ae10`), remaining bits (such as `0x20` on `TD[1853]`) govern server-side hit evaluation or rendering shaders not branched on in `FUN_140546e60`.
2. **Trailing `SpellPositionA.unknown_18` (`+0x18`) & `SpellPositionB.unknown_1c` (`+0x1c`) (`[unproven]`):** Both are stored at `tel + 0x7c`, and `SpellPositionA.unknown_18` is passed as `param_7` to `FUN_140545d40 -> FUN_1406008c0` only when `unit_id` is absent from the world (`0` works for all standard world coordinates).
