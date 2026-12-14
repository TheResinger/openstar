---
title: Aura Spell4Visual Attachment, Late-Viewer 0x0262.entries_c8, Caster-to-Target Channel Beams, and InvisibleMan.m3 Visual Carriers
status: derived
date: 2026-11-22
client_functions:
  - FUN_140094aa0
  - FUN_140094bf0
  - FUN_140096fa0
  - FUN_1403d90d0
  - FUN_140456960
  - FUN_140458a40
  - FUN_140458fe0
  - FUN_140459330
  - FUN_1404674c0
  - FUN_140467990
  - FUN_140467f50
  - FUN_1404697a0
  - FUN_140480ed0
  - FUN_14053d1f0
  - FUN_14053d680
  - FUN_14053da80
  - FUN_14053dd00
  - FUN_14053e1b0
  - FUN_14053e5a0
  - FUN_14053f710
  - FUN_14053fbf0
  - FUN_14053ff40
  - FUN_140540c10
  - FUN_140541130
  - FUN_140543630
  - FUN_1405450f0
  - FUN_140545760
  - FUN_1405458e0
  - FUN_140545d40
  - FUN_140546060
  - FUN_140546360
  - FUN_14054e9f0
  - FUN_14055e180
  - FUN_140561780
  - FUN_140562560
  - FUN_1405663f0
  - FUN_140568540
  - FUN_140576bf0
  - FUN_140578460
  - FUN_140579600
  - FUN_1405a51a0
  - FUN_1406008c0
  - FUN_140601260
  - FUN_14061a840
  - FUN_1407177b0
  - FUN_140717990
tables:
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4TargetMechanics.tbl
  - Spell4Effects.tbl
  - Spell4VisualGroup.tbl
  - Spell4Visual.tbl
  - VisualEffect.tbl
  - Spell4ClientMissile.tbl
  - Spell4Telegraph.tbl
  - TelegraphDamage.tbl
  - Creature2.tbl
  - Creature2DisplayGroupEntry.tbl
  - Creature2DisplayInfo.tbl
  - ModelAttachment.tbl
supporting_opcodes:
  - 0x0262
  - 0x0638
  - 0x07F4
  - 0x07FE
  - 0x07FF
  - 0x0811
  - 0x0818
  - 0x08AC
  - 0x08CF
  - 0x08F5
  - 0x0938
  - 0x093D
---

# Aura `Spell4Visual` Attachment, Late-Viewer `0x0262.entries_c8`, Channel Beams, and `InvisibleMan.m3` Visual Carriers

This document specifies how `WildStar64.exe` (Build 16042) attaches and retains persistent `Spell4Visual` aura models on units (both live and for late AOI viewers), how it constructs unit-to-unit channel beams via `Spell4ClientMissile.tbl`, and how invisible carrier creatures (`InvisibleMan.m3`) render floating encounter hazards. It also provides exact table data and wire contracts for **Blade-Wind the Invoker** (`Creature2 17160` / `33405`), **Thundercall Channeler** (`17173`), and **Static Wisp** (`36598` / `67379`) in Stormtalon's Lair (`[STL] e312`).

---

## 1. Executive Triage Summary (Why All Three Blade-Wind Visuals Failed to Render)

| Encounter Element | Server Attempt | Exact Client Rejection / Failure Mechanism (`[code][table]`) | Required Server Fix |
|---|---|---|---|
| **(a) Thundercall Channeler (`17173`) *Static Barrier* (`Spell4 26613`) bubble** (`SVG 6448` -> `SV 15554` -> `VE 18529` `Shield_MysticBarrier_BLU.m3`) | Late-viewer `0x0262` (`count_c0 = 0`), followed by replay of `0x07FF` / `0x07F4` / `0x0818` (or `0x07FE`). | 1. **`0x0818` (`FUN_14053f710`) never spawns primary-target visuals:** `SV 15554` has `targetTypeFlags = 2` (`target_bucket = 1`, Primary Target). `0x0818` hardcodes `target_bucket = 2` (`targetTypeFlags & 0x04`, Secondary Target) and ignores `Bucket 1` completely.<br>2. **`0x07F4` (`FUN_140541130`) requires `0x07FF.target_unit_id == targets[i].unit_id`:** `Spell4TargetMechanics[4].targetType == 1` (`SingleTarget`), which is outside self/AE mask `0x85` (`{0, 2, 7}`). If `0x07FF.target_unit_id == 0` **or** `0x07F4.targets[]` omits `channeler_id` (relying on `0x0818`), `FUN_140541130` skips `SV 15554`.<br>3. **Premature `0x07FE` (or duplicate `0x07F4`) kills the bubble immediately:** `VE 18529` has `flags = 4` (`0x04` cast-lifetime persistent) and links onto `cast + 0x218`. Sending `0x07FE` calls `FUN_14053e1b0 -> FUN_14053ff40`, destroying `cast + 0x218` on arrival. | **Late viewers:** populate `0x0262.entries_c8` (`UnitActiveSpell` with `caster_unit_id = target_unit_id = channeler_id`, `is_casting = 0`, `targets = [{unit_id = channeler_id, ...}]`) and **do not** replay `0x07FF`/`0x07F4`.<br>**Live cast:** send `0x07FF` (`caster = target = channeler_id`) + `0x07F4` (`targets = [{unit_id = channeler_id, ...}]`), and **withhold `0x07FE`** until the barrier is broken/removed (`0x0811` + `0x07FE`). |
| **(b) 60% HP Channeler (`17173`) -> Blade-Wind (`17160`) channel beam** | Cast `Spell4 45481` (*Sonic Barrier - Fluff Intro*). | `Spell4 45481` has **`spell4ClientMissileId00..05 = 0`** and its `SVG 9331` contains zero `visualType == 10` `VisualEffect`s (only unit-attached impact/shield `.m3`s). All unit-to-unit beams in `WildStar64.exe` are `CSpellMissile` instances (`FUN_14061a840`) driven by `Spell4ClientMissile.tbl`. | Have each Channeler cast STL Pell electric beam **`Spell4 39988`** (*Conduction*, `SCM 5062` `Shock_ElectroStaticCharge_BLU.m3`, `castStage = 1`, `targetFlags = 2`) via **`0x07FF`** (`caster_unit_id = channeler_id`, `target_unit_id = invoker_id`, after **both** `0x0262`s exist on client) — or continuous beam `69618` / `69068` (`castStage = 0` via `0x07FF` + `0x07F4`) — and end with **`0x07FE`** on death/interrupt. Also cast **`36601`** (*Sonic Barrier*) on Blade-Wind (`0x07F4.phase = 0`) for the boss's `2.025x` barrier bubble `[retail-log][table]`. |
| **(c) *Static Wisps* (`Creature2 36598` / `67379`) invisible** | Spawned `36598` without `display_info_id = 22896` and/or without an active *Jolt - Proxy* orb aura. | `Creature2 36598` has `uiFlags = 47` (`0x2f`, hides nameplate & vitals), `spell4VisualGroupIdAttached = 0`, and `DisplayGroup 25483 -> CDI 22896` = **`Art\NPC\InvisibleMan\InvisibleMan.m3`** (an invisible attachment rig). Without `display_info_id = 22896`, `unit + 0x16e8` (`IModel*`) remains `NULL` so **no spell visual can ever attach**; with `22896` alone, `InvisibleMan.m3` has zero visible triangles until an orb `Spell4Visual` attaches to `ModelAttachment 1` (`NAME`). | Send `0x0262` with **`display_info_id = 22896`**, `unit_flags_80` bits `0x10`/`0x20` = **`0`**, `scale = 1.0`, **plus** retail *Jolt - Proxy* (**`39916` / `39932` / `39933` / `39934`** for concentric `r = 35/25/15/5 m` rotating pivot wisps `[retail-log][table]`, or **`63358`** for a `(0, +1.25, 0)` zero-XZ-offset `3.0x` `Shock_Ball_BLE.m3` orb if moving individual wisp units) in `0x0262.entries_c8` (or `0x07FF` + `0x07F4`, no `0x07FE`). |

---

## 2. Aura & Spell Visual Attachment Architecture (`Spell4VisualGroup`, `0x0262`, `0x07FF`, `0x07F4`, `0x0818`, `0x07FE`) `[code][table]`

### 2.1 The 5-Tuple `Spell4VisualGroup` Lookup Tree (`FUN_140562560`, `FUN_1405663f0`) `[code][table]`

During `CSpellManager` initialization (`FUN_14055e180` -> `FUN_140562560`), the client indexes every `Spell4Visual.tbl` row referenced by a `Spell4VisualGroup.tbl` (`spell4VisualId00..35`) into a red-black tree at `DAT_140c65b70 + 0x650`, queried via `FUN_1405663f0` with a 5-`int32` key:

$$\text{Key} = (\text{is\_phase\_spell},\; \text{visualGroupId},\; \text{target\_bucket},\; \text{stage\_key},\; \text{phase\_idx})$$

1. **`is_phase_spell` (`key[0]`):** `1` iff `Spell4Base.castMethod == 8` (multi-phase / threshold spell, e.g. Blade-Wind *Sonic Barrier* `36601`), else `0` (`castMethod == 0, 1, 10`, etc.) `[code]`.
2. **`visualGroupId` (`key[1]`):** `Spell4.spell4VisualGroupId` (stored on the active `CSpellCast` at `cast + 0x348` in `FUN_14053d1f0`) `[code][table]`.
3. **`target_bucket` (`key[2]`) — Bitwise Decomposition of `Spell4Visual.targetTypeFlags` (`row + 0x04`):**
   A single `Spell4Visual` row is inserted into **every** `target_bucket` whose bit is set in `targetTypeFlags` (`FUN_140562560`) `[code][table]`:

   | `targetTypeFlags` Bit | `target_bucket` | Meaning & Client Spawner(s) |
   |---|---|---|
   | `0x01` (`bit 0`) | **`0` (Caster)** | Caster unit (`cast + 0x154`). Spawned in `0x07FF` (`stageType 1`), `0x07F4` (`stageType 2`), `0x07FE` (`stageType 3/6`), etc. `[code]` |
   | `0x02` (`bit 1`) | **`1` (Primary Target)** | Primary target unit (`cast + 0x158`, or `caster` on `0x85` self/PBAE mechanics). Spawned **only** in `0x07FF` (`stageType 1`), **`0x07F4` (`FUN_140541130`, `stageType 2/4`)**, `0x0262.entries_c8` (`unit + 0x16d8` -> `FUN_140541130`), and `0x07FE` (`stageType 3/6`). **Never queried by `0x0818`!** `[code]` |
   | `0x04` (`bit 2`) | **`2` (Secondary / Hit Target)** | Per-target hit/aura visuals. Spawned in **`0x07F4` (`FUN_140541130`)** and **`0x0818` (`FUN_14053f710`)**, gated by `(SpellTargetInfo.flags & 0x04) != 0` `[code]`. |
   | `0x08` (`bit 3`) | **`3` (Position / World)** | World-position or `SpellPositionA` (`cast + 0x350`) visuals (`FUN_140541130`) `[code]`. |
   | `0x10` (`bit 4`) | **`4` (`TelegraphDamage`)** | Telegraph-volume-attached visuals (`FUN_140541130`) `[code]`. |
   | `0x20, 0x40, 0x80` | **`5, 6, 7`** | Auxiliary placement buckets (`FUN_140562560`) `[code]`. |

4. **`stage_key` (`key[3]`) — Mapping of `Spell4Visual.stageType` (`row + 0x08`) & `stageFlags` (`row + 0x0c`):**
   - `stageType = 0` (`Telegraph` / pre-cast), `1` (`Cast` / `0x07FF`), `2` (`Execute` / `0x07F4`), `3` (`Finish` / `0x07FE` normal completion), `5` (`Threshold`), `6` (`Cancel` / `0x07FE` interrupted) `[code][table]`.
   - **Dual `2` / `4` indexing for `stageType == 2`:** in `FUN_140562560`, every `stageType == 2` row is inserted under `stage_key = 2` (unless `(stageFlags & 0x02) != 0`) **and** under `stage_key = 4` (primary-hit stage, unless `(stageFlags & 0x01) != 0`) `[code]`.
5. **`phase_idx` (`key[4]`):** `0` when `is_phase_spell == 0`; when `is_phase_spell == 1` (`castMethod == 8`), `FUN_140562560` inserts the row for each `0`-based phase `p` where `(Spell4Visual.phaseFlags & (1 << p)) != 0`, and `FUN_140541130` looks the row up by the `0x07F4.phase` byte (`phaseFlags == -1` matches all phases; `phaseFlags == 1` matches `p = 0`, i.e. `0x07F4.phase = 0`: *Furious Dash* `44146`'s four `Dagun_DashTrail` visuals `18379/18386/18399/18419` carry `1/2/4/8` and attach to the telegraphs of the same bits, `TD 3868/3881/3882/3896`, which end at phases `0..3`, `1500/2000/2500/3000 ms`) `[code][table]`.

---

### 2.2 The Four Client Gates That Prevented *Static Barrier* (`Spell4 26613`) From Drawing `[code][table]`

In Build 16042, **Thundercall Channeler** (`Creature2 17173`) casts **`Spell4 26613`** (`[STL] e312 - Invoker - Static Barrier - Channeler - Tier 1`):
- `Spell4Base 13107` (*Static Barrier*): `castMethod = 0` (`Normal`), `spell4TargetMechanicId = 4` -> **`Spell4TargetMechanics[4].targetType = 1` (`SingleTarget`)**, `spell4HitResultId = 3` `[table]`.
- `Spell4 26613`: `castTime = 0`, `spellDuration = 0`, `uiFlags = 2` (`HideOnCaster` — hides the buff icon on the caster's unit frame while keeping the 3D bubble), `Spell4Effects 43686` (`effectType = 29` `Absorption`, `targetFlags = 2`, `durationTime = 0`, `flags = 2`), `spell4VisualGroupId = 6448` `[table]`.
- `Spell4VisualGroup 6448` -> **`Spell4Visual 15554`**: `stageType = 2` (`Execute`), **`targetTypeFlags = 2` (`target_bucket = 1`, Primary Target)**, `stageFlags = 0`, `phaseFlags = -1`, `modelScale = 1.0`, `visualEffectId = 18529`, `visualEffectIdSound = 38302` `[table]`.
- **`VisualEffect 18529`**: `visualType = 5` (unit-attached `.m3` via `FUN_140578460 -> FUN_140576bf0`), `modelAssetPath = "Art\\FX\\Model\\OT\\Caster\\Shield_MysticBarrier\\Shield_MysticBarrier_BLU.m3"`, `modelAttachmentId = 180` (`CENTER`), `modelSequenceIdTarget00 = 150` (`Default_Birth` / loop), `modelScale = 1.2`, `duration = 0`, **`flags = 4` (`0x04` = cast-lifetime persistent)** `[table]`.

Tracing `WildStar64.exe` proves four distinct gates, **all** of which must be satisfied for `VE 18529` to attach and remain visible:

#### Gate 1 — `0x0818 SpellTargetAdded` (`FUN_14053f710`) Never Spawns `targetTypeFlags = 2` (`Bucket 1`) Visuals `[code]`
In `FUN_14053f710` (world handler for [0x0818 SpellTargetAdded](../protocol/0x0818-SpellTargetAdded.md)), after `FUN_14053d680` creates the `CBuff` / `CSpellEffect` node on `unit + 0x15f0`, the visual lookup hardcodes **`target_bucket = 2`**:
- Pass 1 (when `(target.hit_kind & 0x0f) == 1`): queries `{0, vg, 2, 4, 0}`.
- Pass 2: queries `{0, vg, 2, 2, 0}`.

Both passes require `(target.flags & 0x04) != 0` (or `stageFlags & 0x200`) and **only** match `Spell4Visual` rows with `(targetTypeFlags & 0x04) != 0`. Because `SV 15554` has `targetTypeFlags = 2` (`target_bucket = 1`), **`0x0818` can never attach `Shield_MysticBarrier_BLU.m3`** `[code][table]`.

#### Gate 2 — `0x07F4 SpellGo` (`FUN_140541130`) Skips `Bucket 1` Unless Both `0x07FF.target_unit_id` AND `0x07F4.targets[]` Name the Unit `[code]`
In `FUN_140541130` (`OnSpellGo` visual spawner, called by [0x07F4 SpellGo](../protocol/0x07F4-SpellGo.md) and by `0x0262.entries_c8`'s deferred `unit + 0x16d8` queue), the `target_bucket == 1` (`targetTypeFlags & 0x02`) branch tests:
```c
uint targetType = *(uint *)(spell_desc->sub_70 + 0x7c); // Spell4TargetMechanics.targetType
bool self_or_pbae = (targetType <= 7) && (((0x85u >> targetType) & 1u) != 0); // targetType in {0, 2, 7}
```
- When `self_or_pbae` is **`true`** (`targetType` `0` `Self`, `2` `PBAE`, or `7`), `FUN_140541130` attaches `Bucket 1` visuals directly to `cast->caster_unit_id` (`cast + 0x154`) even if `target_unit_id == 0` and `targets[]` is empty `[code]`.
- When `self_or_pbae` is **`false`** — which includes **`targetType == 1` (`SingleTarget`) on `Spell4 26613`**! — and `castMethod != 3` and `(SV.stageFlags & 0x200) == 0`, `FUN_140541130` loops over `SpellGo.targets[0 .. target_count - 1]` looking for:
  ```c
  targets[i].unit_id == *(uint32_t *)(cast + 0x158) // cast->target_unit_id!
  ```
  `cast + 0x158` is initialized **exclusively** from `0x07FF.target_unit_id` (or `0x0262.entries_c8[].target_unit_id`) and is **never** updated by `0x07F4`. Therefore:
  1. If `0x07FF.target_unit_id == 0` (treating a self-buff as untargeted), `targets[i].unit_id == 0` never matches -> **zero visual spawned** `[code]`.
  2. If `0x07F4.target_count == 0` (sending an empty `0x07F4` and relying on `0x0818` to add the aura target), the loop executes zero iterations -> **zero visual spawned** `[code]`.
  - **Rule for Single-Target Self-Buffs (`26613`):** Both `caster_unit_id` **and** `target_unit_id` **must** equal `channeler_unit_id`, **and** `targets[0].unit_id` in `0x07F4` (or `0x0262.entries_c8`) **must** also equal `channeler_unit_id` `[code][table]`.

#### Gate 3 — `VisualEffect.flags & 0x04` Links the Bubble to the Open `CSpellCast` (`cast + 0x218`): `0x07FE` Destroys It Immediately `[code][table]`
In `FUN_14054e9f0`, whenever `(VisualEffect.flags & 0x04) != 0` or `VisualEffect.duration == -1`, `param_1[3] = 1` marks the effect as cast-persistent (`VE 18529` has `duration = 0, flags = 4`). `FUN_140543630` then passes `cast + 0x218` (and `cast + 0x220` when `stageType != 3 && stageType != 6`) as the owner list to `FUN_140578460` `[code][table]`:
- **Never send [0x07FE SpellFinish](../protocol/0x07FE-SpellFinish.md) while the aura is active:** `0x07FE` calls `FUN_14053e1b0`, which immediately executes `FUN_14053ff40(cast + 0x218)` and `FUN_1407177b0` (destroying the `Shield_MysticBarrier_BLU.m3` model on the exact tick `0x07FE` arrives!) `[code]`. Keep `casting_id` open until the barrier breaks or expires, then send [0x0811 SpellTargetRemoved](../protocol/0x0811-SpellTargetsRemoved.md) followed by [0x07FE SpellFinish](../protocol/0x07FE-SpellFinish.md) `[code]`.
- **Never send a duplicate `0x07F4` or duplicate `0x07FF` on the same `casting_id`:** at the top of `FUN_140541130`, if `spellDuration == 0` and `castMethod == 0`, a second `0x07F4` calls `FUN_14053ff40(cast + 0x218)` before processing; and sending `0x07FF` for a `casting_id` already registered by `0x0262.entries_c8` hits `FUN_140561780 -> FUN_14053fbf0`, wiping the cast's visual lists `[code]`.

#### Gate 4 — Valid `display_info_id` & Asynchronous `.m3` Model-Load Deferral (`unit + 0x16e8`, `unit + 0x5b8`, `unit + 0x16d8`) `[code]`
`VE 18529` (`visualType = 5`, `FUN_140576bf0`) attaches to `ModelAttachment 180` (`CENTER`) on the unit's `IModel*` (`*(unit + 0x16e8)`). When `0x0262` arrives, `FUN_1404674c0 -> FUN_140467990` starts loading the `.m3` asynchronously (`unit + 0x16e8 == NULL` initially):
1. `0x0262` **must** carry a non-zero `display_info_id` (`27135` for Normal `17173`, `21321` for Veteran `34702`); if `display_info_id == 0`, `unit + 0x16e8` stays `NULL` forever `[code][table]`.
2. If the aura is sent inline in **`0x0262.entries_c8`**, `FUN_140458fe0` queues a synthetic `SpellGo` into **`unit + 0x16d8`**, and `CUnit::Update` (`FUN_140459330`) runs `FUN_140541130(cast, 2, entry)` on the first tick where `unit + 0x16e8 != NULL` `[code]`.
3. If the aura is cast live via **`0x07FF` + `0x07F4`** while `unit + 0x16e8 == NULL`, `FUN_140578460` queues the pending `VisualEffect` node on **`unit + 0x5b8`** (and links it to `cast + 0x218`), and `CUnit::OnModelLoaded` (`FUN_140467f50 -> FUN_140579600`) attaches it as soon as the `.m3` finishes loading `[code]`.

---

### 2.3 Late-Viewer Aura & Cast Synchronization Inside `0x0262` (`entries_c8` & `active_casting_id`) `[code]`

[0x0262 RegisterWorldUnit](../protocol/0x0262-RegisterWorldUnit.md) natively carries all active auras, buffs, persistent proxy spells, and in-progress casts on the spawned unit via `count_c0` (`9` bits at `pkt + 0xc0`), `entries_c8` (`pkt + 0xc8`, decoded by `FUN_140094bf0` as [UnitActiveSpell](../protocol/_STRUCTS.md#unitactivespell)), and `active_casting_id` (`32` bits at `pkt + 0xd0`, applied by `FUN_1404697a0` to `unit + 0x1600`) `[code]`:

| Wire Order in `UnitActiveSpell` (`entries_c8[i]`) | Bits | Type | Value for Active Self-Aura (e.g. `26613`) | Client Consumer (`FUN_140458fe0` -> `FUN_14053da80` / `FUN_140459330`) |
|---|---|---|---|---|
| `caster_unit_id` | 32 | `u32` | `channeler_unit_id` | Stored at `cast + 0x154` `[code]`. |
| `target_unit_id` | 32 | `u32` | **`channeler_unit_id`** (not `0`!) | Stored at `cast + 0x158`; matched against `targets[j].unit_id` in `FUN_140541130` `[code]`. |
| `casting_id` | 32 | `u32` | Server's active `casting_id` (`!= 0`) | Registered in `DAT_140c65b70 + 0x7a0`; used later by `0x0811` / `0x07FE` `[code]`. |
| `spell4_id` | 18 | `bits` | `26613` | Resolves `Spell4` + `spell4VisualGroupId` (`cast + 0x348 = 6448`) `[code][table]`. |
| `is_casting` | 1 | `bool` | **`0`** (`false`) | `0` sets `cast + 0x150 = 3` (executing); `1` sets `cast + 0x150 = 2` (casting — pair with `0x0262.active_casting_id = casting_id`) `[code]`. |
| `target_count` | 32 | `u32` | **`1`** (`1..255`) | Cloned as `u8` into `unit + 0x16d8` `[code]`. |
| `targets[0]` (`SpellTargetInfo`) | var | struct | `unit_id = channeler_unit_id`, `unknown_4 = 0`, `flags = 0x04`, `stack_count = 1`, `hit_kind = 1`, `effect_count = 1`, `effects[0] = {spell4_effect_id = 43686, effect_instance_id, delay_ms = 0, duration_ms = 0, body_type = 0, body = {0}}` | `FUN_14053da80` creates `CBuff`/`CSpellEffect` (`unit` is already in `world + 0x6f08` at `0x140457aa8` before `FUN_140458fe0` runs at `0x140457b39`), and `FUN_140459330` passes `targets[]` to `FUN_140541130` once `unit + 0x16e8 != NULL` `[code]`. |
| `position_a_count` | 8 | `u8` | `0` | Optional `SpellPositionA[]` (`cast + 0x350` & `unit + 0x16d8`) `[code]`. |
| `position_b_count` | 8 | `u8` | `0` | Optional `SpellPositionB[]` (`cast + 0x370`) `[code]`. |

> **Cross-unit `entries_c8` ordering note (`[code]`):** `FUN_14053da80` resolves each `targets[j].unit_id` via `FUN_1403d90d0(world, unit_id)` synchronously during `0x0262`. Self-auras (`targets[0].unit_id == pkt.unit_id`) always succeed because `FUN_140456960` inserts `pkt.unit_id` into `world + 0x6f08` *before* calling `FUN_140458fe0`. If a unit's `entries_c8` affects *other* units, register those target units via `0x0262` first (or add them afterward with `0x0818`).

---

### 2.4 Complete Encounter Barrier Recipes: Channeler *Static Barrier* (`26613`) & Blade-Wind *Sonic Barrier* (`36601`) `[code][table][retail-log]`

1. **Thundercall Channeler (`Creature2 17173`) — *Static Barrier* (`Spell4 26613`, `1.2x` Bubble on Channeler):**
   - **`0x0262` Spawn Fields (`17173`):** `unit_kind = 0`, `creature_record_id = 17173`, `quest_objective_bit_index = -1` (`0xff`), `unit_flags_80 = 0x00`, `faction_id = initial_faction_id = 586`, `display_info_id = 27135` (`Pell_Base.m3`, `Creature2.modelScale = 1.3`, `itemIdDisplayItemRight = 144` staff auto-equipped from `Creature2`), `outfit_info_id = 0` `[table][code]`.
   - **If *Static Barrier* is already up on spawn / late AOI entry:** set `count_c0 = 1`, `entries_c8[0]` as in the table above (`spell4_id = 26613`, `caster_unit_id = target_unit_id = channeler_id`, `is_casting = 0`, `targets = [channeler_id, effect 43686]`), `active_casting_id = 0`. **Do not** follow with `0x07FF` or `0x07F4` for that `casting_id` `[code]`.
   - **When cast live after spawn:**
     1. **`0x07FF SpellStart`:** `casting_id = C`, `spell4_id = 26613`, `root_spell4_id = 0`, `parent_spell4_id = 0`, **`caster_unit_id = channeler_id`**, `unknown_14 = 0`, **`target_unit_id = channeler_id`**, `position = channeler_pos`, `yaw = channeler_yaw`, `position_a_count = 0`, `position_b_count = 0`, `unknown_48 = 0`, `use_target_cast_info = 0` `[code][table]`.
     2. **`0x07F4 SpellGo`:** `casting_id = C`, `unknown_4 = 0`, `position = channeler_pos`, **`target_count = 1`**, **`targets[0] = { unit_id = channeler_id, unknown_4 = 0, flags = 0x04, stack_count = 1, hit_kind = 1, effect_count = 1, effects = [{ spell4_effect_id = 43686, effect_instance_id = E, delay_ms = 0, duration_ms = 0, body_type = 0, body = {0} }] }`**, `position_a_count = 0`, `position_b_count = 0`, `missile_count = 0`, `phase = 0` `[code][table]`.
     3. *(Optional absorb bar sync)*: if `26613` grants a finite absorb pool, send [0x093D](../protocol/0x093D-UnitStatMax.md) (`stat = 22`, `max_absorb`) + [0x0938](../protocol/0x0938-UnitStatInteger.md) (`stat = 22`, `current_absorb`) (see [spell-effects.md](spell-effects.md#72-damage-absorption-shields-effecttype-29--148-codetablelua)) `[code][table]`.
     4. **Keep cast `C` open** (no `0x07FE`) for the entire duration of the shield. When broken/dispelled/killed, send **`0x0811 SpellTargetsRemoved`** (`casting_id = C`, `unit_count = 1`, `unit_ids = [channeler_id]`) + **`0x07FE SpellFinish`** (`casting_id = C`, `interrupted = 0`) `[code]`.

2. **Blade-Wind the Invoker (`Creature2 17160` Normal / `33405` Veteran) — *Sonic Barrier* (`Spell4 36601`, `2.025x` Bubble on Boss) `[retail-log][table][code]`:**
   - Retail Stormtalon's Lair combat logs (`encounterID 4050`) prove that at the 60% phase transition, **Blade-Wind himself** casts **`Spell4 36601`** (*Sonic Barrier*, `[STL] e312 - Invoker - Sonic Barrier - Invoker - Tier 1`, `Spell4Base 13106` `castMethod = 8` multi-phase, `castTime = 5500 ms`, `uiFlags = 2`, `SVG 6447`) `[retail-log][table]`:
     - `SVG 6447` -> **`SV 40347`**: `stageType = 2`, **`targetTypeFlags = 1` (`target_bucket = 0`, Caster)**, **`phaseFlags = 2` (`1 << (0 + 1)` -> `0x07F4.phase = 0`)**, `modelScale = 0.45`, **`VE 17487`** (`Shield_MysticBarrier_BLU.m3`, `modelAttachmentId = 180` `CENTER`, `modelScale = 4.5`, `flags = 4` persistent -> effective scale `4.5 * 0.45 = 2.025x` on Blade-Wind!) `[table]`.
     - Send `0x07FF` (`spell4_id = 36601`, `caster_unit_id = invoker_id`, `target_unit_id = invoker_id`), then **`0x07F4` with `phase = 0`** (`targets = [{unit_id = invoker_id, effects = [43683, 43684, 59449]}]`), and **withhold `0x07FE`** until all Thundercall Channelers die and the phase ends (`0x0811` + `0x07FE`) `[code][table][retail-log]`.

---

## 3. Caster-to-Target Channel Beams (`Spell4ClientMissile`, `0x07FF`, `0x07F4`, `0x07FE`) `[code][table]`

### 3.1 Negative Proofs: Why `Spell4 45481` and `0x08CF` Draw No Beam `[code][table]`

1. **`Spell4 45481` (`[STL] e312 - Invoker - Sonic Barrier - Fluff Intro - Tier 1`) has no beam or missile `[table]`:**
   - `Spell4[45481]` has **`spell4ClientMissileId00..05 = 0`**, and its `Spell4VisualGroup 9331` (`SV 20469, 40348, 15548, 15552, 42080`) contains only caster animation `VE 22436` (`visualType = 9`), target-attached `Shield_MysticBarrier_BLU.m3` (`VE 17487`), `Shock_Default_BLE.m3` (`VE 17968`), `Shock_BallBurst_BLU.m3` (`VE 17971`), and `VE 6589` (`visualType = 1`). None of `VisualEffect` types `0..9, 12` in `FUN_140578460` span two units `[code][table]`.
2. **`0x08CF UnitLinkTargetUpdate` (`unit + 0x35d0`) draws no 3D beam `[code]`:**
   - [0x08CF](../protocol/0x08CF-UnitLinkTargetUpdate.md) updates quest/UI link target state only; it never instantiates a model or `CSpellMissile`.

---

### 3.2 How `WildStar64.exe` Constructs Unit-to-Unit Beams (`CSpellMissile`) `[code][table]`

Every unit-to-unit beam or tether in the client is a **`CSpellMissile`** (`FUN_14061a840`), configured by a **`Spell4ClientMissile.tbl`** row referenced via `Spell4.spell4ClientMissileId00..05` (or via `VisualEffect` `visualType == 10` where `data00 = Spell4ClientMissile.ID` in `FUN_140543630`, used on only 7 quest `Spell4VisualGroup`s in Build 16042) `[code][table]`:

1. **Beam `missileType` (`row + 0x04`, `FUN_14061a840`):**
   - **`missileType == 1` (Continuous Scaled Beam):** loads `modelPath` / `beamPath` alongside `Art\Dev\BeamScale.m3` (`u_Art_Dev_BeamScale_m3_140b8bf58`) and stretches the beam dynamically every frame between the origin unit's `modelAttachmentIdCaster` and the target unit's `modelAttachmentIdTarget` `[code][table]`.
   - **`missileType == 2` (Tether / Arc / Multi-Bolt Beam):** spawns a beam/ribbon (`beamPath`) between the origin attachment and target attachment (instantaneous unit-to-unit tether when `speedMps == 0`, or leading projectile + trailing `beamPath` when `speedMps > 0`) `[code][table]`.

2. **Launch Trigger Stage (`Spell4ClientMissile.castStage` at `row + 0x08`):**
   - **`castStage == 1` — Launched Immediately on [0x07FF SpellStart](../protocol/0x07FF-SpellStart.md):**
     `FUN_1405a51a0` (`0x07FF`) -> `FUN_14053dd00` -> `FUN_140540c10(cast)` -> **`FUN_140546060(cast, 1)`** -> `FUN_1405458e0(cast, scm_row)` (after `clientDelay` ms). **No `0x07F4` is required to make a `castStage == 1` beam appear** `[code]`.
   - **`castStage == 0` — Launched on [0x07F4 SpellGo](../protocol/0x07F4-SpellGo.md):**
     `FUN_14053e5a0` (`0x07F4`) -> `FUN_140541130(cast, ...)` -> **`FUN_140546060(cast, 0)`** -> `FUN_1405458e0(cast, scm_row)` when `modelEventIdDelayedBy == 0` (or via `FUN_140546360` when the caster's animation fires `modelEventIdDelayedBy`, or per `0x07F4.missiles[]` `SpellMissileInfo` in `FUN_1405450f0`) `[code]`.

3. **Origin & Target Unit Resolution (`FUN_1405458e0` & `FUN_140545760`):**
   - **`originUnitEnum` (`row + 0x0c`):** `0` = origin is `cast->caster_unit_id` (`cast + 0x154`) at `modelAttachmentIdCaster`; `1` = origin is `cast->target_unit_id` (`cast + 0x158`) `[code][table]`.
   - **`targetFlags` (`row + 0x10`):**
     - `0x01`: target is `cast->caster_unit_id` (self-bone-to-bone beam) `[code]`.
     - **`0x02`: target is `cast->target_unit_id` (`0x07FF.target_unit_id` at `cast + 0x158`)** at `modelAttachmentIdTarget` `[code][table]`.
     - `0x04`: spawns one beam to every unit node in `cast + 0x48` (`0x07F4.targets[]` / `0x0818`) other than the origin unit `[code]`.

4. **Lifetime & Teardown (`duration`, `flags & 0x08`, `0x07FE`):**
   - `duration > 0`: beam lives for `duration` ms (or until `0x07FE` arrives if `(flags & 0x08) != 0` cast-bound) `[code][table]`.
   - `duration == -1` (or `duration` exceeding the channel): beam persists indefinitely until **[0x07FE SpellFinish](../protocol/0x07FE-SpellFinish.md)** (`FUN_14053e1b0`) calls **`FUN_1406008c0(missile_mgr, casting_id)`**, which immediately destroys every active `CSpellMissile` belonging to `casting_id` `[code]`.

5. **Mandatory AOI & Late-Viewer Ordering Rules for Beams (`[code]`):**
   - **Send `0x0262` for BOTH `caster_unit_id` and `target_unit_id` before sending the beam's `0x07FF`:** `FUN_1405458e0` calls `FUN_1403d90d0(world, caster_unit_id)` and `FUN_1403d90d0(world, target_unit_id)` **synchronously** when `0x07FF` / `0x07F4` arrives; if either unit is not yet registered in `world`, the beam is silently dropped `[code]`. (Once both `CUnit`s are registered, async `.m3` loading is safe: `CUnit::Update` calls `FUN_140601260(mgr, unit_id)` once `unit + 0x16e8 != NULL` to bind pending missile attachments `[code]`.)
   - **Late viewers & `castStage == 1` beams:** `0x0262.entries_c8` (`FUN_140458fe0`) never calls `FUN_140540c10` (`FUN_140546060(cast, 1)`), so a `castStage == 1` beam will **not** spawn from `entries_c8`. For late viewers entering AOI during an active beam channel, send `0x0262` for the boss and channelers first, then send `0x07FF` (`and 0x07F4` if `castStage == 0`) `[code]`.

---

### 3.3 Exhaustive Table & Retail-Log Audit of STL / Pell Beam Spells `[table][retail-log]`

- **What retail STL combat logs record (`[retail-log][table]`):** Across all 7 public retail Base-Veteran Stormtalon's Lair WildStar Logs (`encounterID 4050`), combat-log events record `Static Barrier` (`26613`), `Sonic Barrier` (`36601`), `Thunder Cross` (`38786`), `Lightning Strike` (`38768`), `Electrostatic Pulse` (`38820`), `Jolt` (`39916..39934`), and `Shock` (`40599`). No `[STL] e312`-prefixed row in `Spell4.tbl` has a `Spell4ClientMissile` Channeler-to-Invoker beam (`SCM 2307` and `SCM 6904` — infinite `duration = -1` `Shock_ElectroStaticCharge_BLU.m3` Pell beams — exist in `Spell4ClientMissile.tbl` as unreferenced rows with no owning `Spell4` row) `[table][retail-log]`. Which spell ID (if any) retail Ravel cast for a fluff beam between `17173` and `17160` without generating a combat-log hit is therefore `[unproven]` from logs alone.
- **Verified Build 16042 `Spell4.tbl` Beam Candidates (`[table]`):**

| `Spell4` ID | Name & Description (`Spell4.tbl`) | Cast / Target Mechanics | `Spell4ClientMissile` & Beam Asset (`[table]`) | Trigger & Maintenance Contract (`[code]`) |
|---|---|---|---|---|
| **`39988`** *(Recommended STL Pell Electric Channel)* | ***Conduction*** — `[STL] Trash - Conduction - Base n - Tier 1` (`Spell4Base 19184`) | `castMethod = 1` (`Channeled`), `mech = 3` (`tt = 1`), `chDelay = 1000 ms`, `chMax = 5900 ms`, `chPulse = 1000 ms`, `uiFlags = 4` (hidden buff), `SVG 7603` (plays Pell 2H-staff channel anim `VE 18248` `seq 3220/1197` + `Shock_Pulse_BLU.m3` on hand `2`!) | **`SCM 5062`**: `missileType = 2`, **`castStage = 1`**, **`targetFlags = 2`**, `clientDelay = 1000 ms`, **`beamPath = "Art\\FX\\Model\\Channels\\Pell\\Shock_ElectroStaticCharge\\Shock_ElectroStaticCharge_BLU.m3"`**, `casterAtt = 2` (`LeftHand`), `targetAtt = 46` (`Chest`/`Hit`). | **Shows on `0x07FF` alone!** Send `0x07FF` (`caster = channeler_id`, `target = invoker_id`; no `0x07F4` damage needed). Re-cast (`0x07FE` + new `0x07FF`) every `5900 ms` while channeling; send `0x07FE` on death/interrupt. |
| **`69068`** *(Zero-Recast Persistent Pell Electric Tether)* | *Storm Tether* — `Tether Spell - Storm Tether - BEAX - Tier 1` | `castMethod = 0`, `castTime = 0`, `spellDuration = 0`, `uiFlags = 4`, `SVG 7744` | **`SCM 9801`**: `missileType = 2`, **`castStage = 0`**, **`targetFlags = 2`**, **`flags = 8` (cast-bound)**, `duration = 0` (persists until `0x07FE`), **`beamPath = "Art\\FX\\Model\\Channels\\Pell\\Shock_ElectroStaticCharge\\Shock_ElectroStaticCharge_BLU.m3"`**, `casterAtt = 46`, `targetAtt = 46`. | Send **`0x07FF` + `0x07F4`** (`caster = channeler_id`, `target = invoker_id`, `targets = []`) once at 60%; beam stays up continuously until **`0x07FE`** on Channeler death! (Pair with `39988` or `0x093C` if staff channel pose is desired.) |
| **`69618`** *(Continuous Scaled Blue Lightning Beam)* | `Beam Holder Spell - Used to hold beams - CM1 - Tier 1` | `castMethod = 1`, `chMax = 11000 ms`, `SVG 0` | **`SCM 10049`**: `missileType = 1`, **`castStage = 0`**, **`targetFlags = 2`**, **`duration = 99999999` (~27.7 h)**, **`modelPath = beamPath = "Art\\FX\\Model\\Channels\\Shock_Beam_BLE\\Shock_Beam_BLE.m3"`**, `casterAtt = 9`, `targetAtt = 9` (+ thin core `SCM 10021`, `duration = -1`). | Send **`0x07FF` + `0x07F4`** (`caster = channeler_id`, `target = invoker_id`, `targets = []`) once; continuous beam persists until **`0x07FE`**. |
| **`39951` / `80172`** | ***Rejuvenate*** — `[STL] Trash - Thundercall Shaman - Rejuvenate - Tier 1 / 2` | `castMethod = 1`, `mech = 5` (friendly single-target), `chMax = 7000 ms`, `SVG 7578` (Pell staff channel) | **`SCM 5050`**: `missileType = 2`, **`castStage = 1`**, **`targetFlags = 2`**, `flags = 8`, `beamPath = "...\\Heal_GlowShimmer_Sm_YLW.m3"`, `casterAtt = 2`, `targetAtt = 46`. | Shows on **`0x07FF`** (`caster = channeler_id`, `target = invoker_id`); yellow heal beam rather than blue lightning. |

### 3.4 Exact Wire Sequence for the 60% Channeler -> Blade-Wind Beam (`Spell4 39988`) `[code][table]`

1. Ensure both `17160` (Blade-Wind) and each `17173` (Thundercall Channeler) have already been created via `0x0262` on the viewer's client (orient each Channeler toward Blade-Wind via `SetRotationUnit` `EntityCommand` type `18` `{ target_unit_id = invoker_id, blend = 1 }` or `SetRotation` type `14`) `[code]`.
2. Send **`0x07FF SpellStart`**:
   - `casting_id = B` (fresh cast ID, distinct from the Channeler's *Static Barrier* `casting_id`!),
   - `spell4_id = 39988`, `root_spell4_id = 0`, `parent_spell4_id = 0`,
   - **`caster_unit_id = channeler_id`**, `unknown_14 = 0`, **`target_unit_id = invoker_id`**,
   - `position = channeler_pos`, `yaw = yaw_to_invoker`, `position_a_count = 0`, `position_b_count = 0`, `unknown_48 = 0`, `use_target_cast_info = 0` `[code][table]`.
   - Client immediately plays the Pell 2H-staff channel animation (`VE 18248`) + hand spark (`Shock_Pulse_BLU.m3`), and at `t = +1000 ms` (`SCM[5062].clientDelay`) draws `Shock_ElectroStaticCharge_BLU.m3` from the Channeler's left hand (`att 2`) to Blade-Wind's chest (`att 46`) `[code][table]`.
3. Every `5900 ms` while the Channeler remains alive in the phase, send **`0x07FE SpellFinish`** (`casting_id = B`, `interrupted = 0`) followed by a fresh **`0x07FF SpellStart`** (`casting_id = B_next`, `spell4_id = 39988`, `caster_unit_id = channeler_id`, `target_unit_id = invoker_id`). When the Channeler is interrupted or dies, send **`0x07FE SpellFinish`** (`casting_id = B_cur`, `interrupted = 1`), calling `FUN_1406008c0` to sever the beam immediately `[code]`.

---

## 4. Static Wisps (`Creature2 36598` / `67379`) — `InvisibleMan.m3` Pivot & Floating Orb Visuals `[code][table][retail-log]`

### 4.1 `Creature2 36598` (Normal) & `67379` (Veteran) Table Audit `[table]`

| Column (`Creature2.tbl` / `Creature2DisplayInfo.tbl`) | Normal `36598` (`[STL] e312 - Invoker - Static Wisp`) | Veteran `67379` (`... Static Wisp Veteran`) | Client Meaning (`[code][table]`) |
|---|---|---|---|
| `CreationTypeEnum` (`unit_kind`) | **`0`** (`NonPlayer`) | **`0`** (`NonPlayer`) | Uses Kind `0` body `{ 18b creature_record_id, i8 quest_objective_bit_index = -1 }` in `0x0262` `[code][table]`. |
| `factionId` / `minLevel..maxLevel` | `586` / `20..20` | `586` / `50..50` | Hostile Stormtalon faction (`586`) `[table]`. |
| `modelScale` / `creature2AoiSizeEnum` | **`1.0`** / **`2`** | **`1.0`** / **`2`** | Base scale `1.0`; AOI draw fade $32 \cdot 2^2 = 128\text{ m}$ (`FUN_140459330`) `[code][table]`. |
| `flags` / `uiFlags` | `0x1056011` / **`47` (`0x2f`)** | `0x1056091` / **`47` (`0x2f`)** | `uiFlags = 0x2f` hides vitals (`0x01`), focus (`0x02`), level (`0x04`), bars (`0x08`), and **nameplate (`0x20`)**; untargetable/unselectable hazard proxy `[code][table]`. |
| `spell4VisualGroupIdAttached` | **`0`** | **`0`** | **No innate creature visual group** — spawning `36598` with no active spell renders nothing `[table]`. |
| `creature2DisplayGroupId` -> `DGE` -> **`Creature2DisplayInfo`** | `25483` -> `DGE 22909` -> **`CDI 22896`** | `25483` -> `DGE 22909` -> **`CDI 22896`** | **`CDI[22896].assetPath = "Art\\NPC\\InvisibleMan\\InvisibleMan.m3"`** (`scale = 1.0`, `hitRadius = 0.0`, `walkLand = 3.0`, `runLand = 10.0`) `[table]`. |

### 4.2 Why `display_info_id = 22896` and Clear Visibility Flags Are Mandatory `[code][table]`

`Static Wisp` is **not** a visible creature mesh on its own — `InvisibleMan.m3` (`CDI 22896`) has zero visible geometry, `uiFlags = 47` suppresses its nameplate, and `spell4VisualGroupIdAttached = 0` attaches no passive VFX `[table]`. **However, `0x0262` MUST still send `display_info_id = 22896` and `unit_flags_80 = 0x00` (`0x10` Stealth = `0`, `0x20` Hidden = `0`):**
1. If `display_info_id == 0`, `unit + 0xd08` (`Creature2DisplayInfo*`) is `NULL`, `FUN_1404674c0` constructs no `IModel*` (`unit + 0x16e8 == NULL`), and **every unit-attached `Spell4Visual` (`unit + 0x5b8` / `unit + 0x16d8`) waits forever without spawning** `[code]`.
2. When `display_info_id = 22896` is sent, `InvisibleMan.m3` loads into `unit + 0x16e8` and provides **`ModelAttachment 1` (`NAME`)** and **`ModelAttachment 9` (`CHEST`/`ROOT`)** onto which the electric orb `Spell4Visual`s attach `[code][table]`.
3. Setting `unit_flags_80 & 0x20` (`unit + 0x214`, same as `0x08AC`) forces scene-object opacity `fVar30 = 0.0` in `FUN_140459330`; keep both `0x10` and `0x20` **clear (`0`)** `[code]`.

---

### 4.3 Retail Orb Architecture: *Jolt - Proxy* (`Spell4 39916`, `39932`, `39933`, `39934`) vs. Individual-Orb Alternative (`63358`) `[retail-log][table][code]`

Retail Stormtalon's Lair WildStar Logs (`encounterID 4050`) prove that **`Static Wisp` (`36598` / `67379`) casts `Spell4 39916`, `39932`, `39933`, and `39934`** (*Jolt*, `[STL] e312 - Invoker - Jolt - Proxy - Tier 1..4`, triggering `39946` *Grounded* on player contact) `[retail-log][table]`:

- **Shared `Spell4` / `Spell4Base` Mechanics (`39916, 39932, 39933, 39934`):**
  - `castMethod = 10` (persistent proxy/aura), **`spellDuration = -1` (infinite)**, `uiFlags = 4` (hidden buff) `[table]`.
  - `spell4TargetMechanicId = 6` -> **`Spell4TargetMechanics[6].targetType = 2` (`PBAE`)**! Because `((0x85 >> 2) & 1) == 1`, `FUN_140541130` attaches all `targetTypeFlags = 2` (`Bucket 1`) visuals **directly to `caster_unit_id` (`Static Wisp`) even when `target_unit_id == 0` and `targets[]` is empty** `[code][table]`!
- **Exact Visual & Telegraph Ring Offsets (`SVG 7569..7572` & `Spell4Telegraph` -> `TelegraphDamage`, `[table]`):**
  Every orb in `SVG 7569..7572` attaches **`VE 36390`** (`Art\FX\Model\Missiles\Shock_Ball_BLE\Shock_Ball_BLE.m3`, `visualType = 5`, `modelAttachmentId = 1` `NAME`, **`modelScale = 3.0`**, **`flags = 4` persistent**) + **`VE 18191`** (`Art\FX\Model\Impacts\Shock_Cloud_BLU\Shock_Cloud_BLU.m3`, `modelAttachmentId = 1`, `modelScale = 3.0`, `flags = 4`) + **`VE 38185`** (3D loop sound `59106` / stop `59107`) at `modelOffsetY = +3.0 m`, paired 1-for-1 with `3.5 m`-radius circular `TelegraphDamage` zones (`param00 = 3.5`, `telegraphSubtypeEnum = 2`, `displayFlags = 12`):

  | Ring Tier | Ramp-In Cast (`1500 ms` `0x07FF`) | Persistent Orb Aura (`dur = -1`) | `SVG` | Orb Count & Local `(X, Y, Z)` Offsets on `Static Wisp` (`[table]`) | Matching `TelegraphDamage` Circles (`r = 3.5 m`) |
  |---|---|---|---|---|---|
  | **Tier 1 (`R = 35 m`)** | `39915` (`SVG 0`, `TD 2320, 2345, 2347, 2349`) | **`39916`** | `7569` | **4 orbs:** `(0, +3, +35)`, `(0, +3, -35)`, `(+35, +3, 0)`, `(-35, +3, 0)` (`SV 15218..15219, 15254..15259`) | `TD 2321` `(z=+35)`, `2346` `(z=-35)`, `2348` `(x=+35)`, `2350` `(x=-35)` |
  | **Tier 2 (`R = 25 m`)** | `39929` (`SVG 0`, `TD 2324, 2351`) | **`39932`** | `7570` | **2 orbs:** `(0, +3, +25)`, `(0, +3, -25)` (`SV 15241..15242, 15260..15261`) | `TD 2325` `(z=+25)`, `2352` `(z=-25)` |
  | **Tier 3 (`R = 15 m`)** | `39930` (`SVG 0`, `TD 2326`) | **`39933`** | `7571` | **1 orb:** `(0, +3, +15)` (`SV 15244..15245`) | `TD 2327` `(z=+15)` |
  | **Tier 4 (`R = 5 m`)** | `39931` (`SVG 0`, `TD 2328`) | **`39934`** | `7572` | **1 orb:** `(0, +3, +5)` (`SV 15246..15247`) | `TD 2329` `(z=+5)` |

- **Two Supported Server Implementations (`creature/36598.luau` / `encounter/17160.luau`):**
  1. **Authentic Retail Concentric Pivot Model (`39916, 39932, 39933, 39934`) `[retail-log][table]`:**
     Spawn **4 `Static Wisp` (`36598`) pivot units at the center of Blade-Wind's arena** (one per tier `39916, 39932, 39933, 39934`). Because both `Spell4Visual` (`modelOffsetX/Z`) and `TelegraphDamage` (`xPositionOffset`/`zPositionOffset`, `Mode 1` unit-following in `FUN_140549b90`) are evaluated in the `Static Wisp`'s **local facing frame**, rotating each central `Static Wisp` in place via [0x0638 UnitCommands](../protocol/0x0638-UnitCommands.md) (`SetRotationTimed` `type 20` or periodic `SetRotation` `type 14` with alternating CW/CCW angular velocities; exact retail `deg/s` is `[unproven]`) sweeps all 8 floating `3.0x` `Shock_Ball_BLE.m3` orbs **and** their `3.5 m` ground telegraphs smoothly around the room!
  2. **Individual Moving Wisp Units Model (`Spell4 63358`, if moving 1 unit per orb along a path) `[table][code]`:**
     If the server instead spawns one `36598` unit at each orb's actual `(x, y, z)` world coordinate and moves it with `SetPositionPath` (`type 4`), do **not** use `39916..39934` (which would offset the visual `5..35 m` away from `unit.position`). Instead, put **`Spell4 63358`** (`[SK] e324 - Mordechai - Plasma Ball - Aura - Tier 1`, `spellDuration = -1`, `SVG 13961` -> `SV 30645` `stageType = 2`, `targetTypeFlags = 1` Caster, `offset = (0.0, +1.25, 0.0)`, `VE 31833` = **`Art\FX\Model\Missiles\Shock_Ball_BLE\Shock_Ball_BLE.m3` at `modelScale = 3.0`, `flags = 4`**, `att = 9`, plus `TD 9500` centered `3.0 m` circle) on each moving `36598` unit `[table][code]`.

### 4.4 Exact `0x0262` Wire Recipe for `Creature2 36598` (*Static Wisp*) `[code][table]`

Send [0x0262 RegisterWorldUnit](../protocol/0x0262-RegisterWorldUnit.md) with:
- `unit_id`: fresh non-zero world unit ID `W`
- `unit_kind`: **`0`** (`6` bits)
- `kind_body_08` (`FUN_140095fb0`): `creature_record_id = 36598` (`18` bits; `67379` on Veteran), `quest_objective_bit_index = -1` (`0xff`, `8` bits)
- `unit_flags_80`: **`0x00`** (`8` bits — bits `0x10` Stealth and `0x20` Hidden **must** be `0`)
- `entries_88` (`count_81 = 2`):
  - Stat `0` (`Health`), tag `0`, `u32 = 100` (must be `> 0` so `0x140457bc5` does not enter the dead-corpse branch!)
  - Stat `10` (`Level`), tag `0`, `u32 = 20` (`50` on Veteran)
- `spawn_server_time_ms`: current server ms clock `T`
- `entries_98` (`count_94`): `SetTime(T)` (`type 0`), `SetPosition(arena_center_or_orb_pos, blend = 0)` (`type 2`), `SetRotation({yaw, 0, 0}, blend = 0)` (`type 14`), plus `SetVelocityDefaults(0)` (`10`), `SetMoveDefaults(0)` (`13`), `SetStateDefault(0)` (`26`) if moving
- `count_a0 = 0`, `count_b0 = 0`
- **`entries_c8` (`count_c0 = 1`) — Attaches the Floating Orb(s) to Both Initial & Late Viewers:**
  - `caster_unit_id = W`, `target_unit_id = W`, `casting_id = C_wisp` (`!= 0`),
  - `spell4_id = 39916` (or `39932` / `39933` / `39934` per ring; or `63358` for a zero-offset single orb),
  - `is_casting = 0`, `target_count = 0`, `position_a_count = 0`, `position_b_count = 0`
  *(Note: if spawning live with `count_c0 = 0` and following immediately with `0x07FF` + `0x07F4`, that also works **and** draws the `3.5 m` ground `TelegraphDamage` circles because `FUN_14053e5a0` invokes `FUN_140546c40 -> FUN_140546e60`, whereas `FUN_140458fe0` replays `FUN_140541130` 3D orb visuals without `FUN_140546e60`; withhold `0x07FE` until despawn via `0x0355`!)* `[code][table]`
- `active_casting_id`: `0`
- `faction_id = 586`, `initial_faction_id = 586`, `tagger_unit_id = 0`, `tagger_group_id = 0`
- `variant_e8 = (0, 0)`, `variant_f0 = (0, 0)`, `variant_108 = (0, 0)`, `minimap_marker_id = 0`
- **`display_info_id`: `22896`** (`17` bits — **mandatory** so `InvisibleMan.m3` loads into `unit + 0x16e8`), `outfit_info_id = 0` `[code][table]`.

---

## 5. Proven vs. Server-Only (`[unproven]`) Summary

| Topic | Proven from Client & Retail Logs (`[code]` / `[table]` / `[retail-log]`) | Unproven / Server-Only (`[unproven]`) |
|---|---|---|
| **Aura `Spell4Visual` Attachment** | `FUN_140562560` `target_bucket 0..7` indexing; `0x0818` Bucket-`2`-only (`targetTypeFlags & 0x04` + `flags & 0x04`); `0x07F4` Bucket-`1` (`& 0x02`) requiring `0x07FF.target_unit_id == targets[i].unit_id` when `targetType` not in `{0, 2, 7}`; `VE.flags & 0x04` cast-bound lifetime (`cast + 0x218` destroyed by `0x07FE` or repeat `0x07F4`); `0x0262.entries_c8` (`UnitActiveSpell`) -> `unit + 0x16d8` deferred `SpellGo` replay (`FUN_140459330`). | Retail absorb HP value of Normal-mode L20 *Static Barrier* (`26613`) if scaled outside Veteran logs. |
| **60% Channel Beams** | All 3D beams require `Spell4ClientMissile.tbl` (`CSpellMissile` `FUN_14061a840`); `45481` and `0x08CF` have zero beam; `castStage == 1` spawns on `0x07FF` (`targetFlags & 0x02` -> `0x07FF.target_unit_id`, requiring both `0x0262`s in `world` first; not replayed by `0x0262.entries_c8`); `0x07FE` (`FUN_1406008c0`) destroys active beams; `39988` (*Conduction*, `SCM 5062`), `69068` (`SCM 9801`), and `69618` (`SCM 10049`) verified in `Spell4.tbl`; Blade-Wind casts `36601` (*Sonic Barrier*, `phase = 0`) `[retail-log]`. | Whether retail Ravel cast `39988`, another unlogged fluff spell, or no beam between `17173` and `17160` during `36601`. |
| **Static Wisps (`36598` / `67379`)** | `CDI 22896` = `InvisibleMan.m3` (`uiFlags = 47`, `svgAtt = 0`); `display_info_id = 22896` + clear `0x10`/`0x20` flags required for `unit + 0x16e8`; retail `Static Wisp` casts *Jolt - Proxy* `39916/39932/39933/39934` (`r = 35/25/15/5 m` `3.0x` `Shock_Ball_BLE.m3` + `3.5 m` `TelegraphDamage` circles) `[retail-log][table]`; `63358` provides a `(0, +1.25, 0)` `3.0x` `Shock_Ball_BLE.m3` orb if moving 1 unit per orb. | Exact retail angular rotation speeds (`deg/s`) and CW/CCW directions of the 4 concentric `Static Wisp` rings. |
