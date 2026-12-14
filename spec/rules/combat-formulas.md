---
title: Combat Formulas, Stat Ratings, Diminishing Returns, Mitigation, Tooltips, and PvP
status: derived
date: 2026-11-19
client_functions:
  - FUN_14034bdd0
  - FUN_1403b5030
  - FUN_1403c2300
  - FUN_140453b60
  - FUN_140453c50
  - FUN_140456960
  - FUN_1404584b0
  - FUN_1404585c0
  - FUN_140460670
  - FUN_140460a30
  - FUN_140460df0
  - FUN_1404611b0
  - FUN_1404615f0
  - FUN_140461a30
  - FUN_140461df0
  - FUN_1404621b0
  - FUN_140462570
  - FUN_140462930
  - FUN_140462980
  - FUN_1404629d0
  - FUN_140462af0
  - FUN_140462ef0
  - FUN_140463340
  - FUN_140463700
  - FUN_140463ac0
  - FUN_140463e80
  - FUN_140464240
  - FUN_140464600
  - FUN_140464750
  - FUN_140464930
  - FUN_140464a80
  - FUN_140464de0
  - FUN_140465160
  - FUN_140465500
  - FUN_1404658a0
  - FUN_140465c40
  - FUN_140466000
  - FUN_140466a70
  - FUN_1404de840
  - FUN_1404de8d0
  - FUN_1404df2c0
  - FUN_1405654a0
  - FUN_140565600
  - FUN_140565aa0
  - FUN_140566ad0
  - FUN_140566d40
  - FUN_1405eaec0
  - FUN_140649e20
  - FUN_14064cb40
  - FUN_14064eb20
  - FUN_140651400
  - FUN_140758b00
  - FUN_140758ce0
  - FUN_1408fc7f0
  - FUN_1408fc950
tables:
  - GameFormula.tbl
  - UnitProperty2.tbl
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4Effects.tbl
  - Spell4SpellTypes.tbl
  - Spell4GroupList.tbl
  - Class.tbl
  - ClassSecondaryStatBonus.tbl
  - AttributeMilestoneGroup.tbl
  - AttributeMiniMilestoneGroup.tbl
  - EldanAugmentation.tbl
  - PrimalMatrixNode.tbl
  - PrimalMatrixReward.tbl
  - Item2.tbl
  - ItemStat.tbl
  - ItemBudget.tbl
  - ItemRandomStat.tbl
  - ItemSetBonus.tbl
  - ItemSpecial.tbl
  - XpPerLevel.tbl
  - CreatureLevel.tbl
  - Creature2ArcheType.tbl
  - Creature2Difficulty.tbl
  - Creature2Tier.tbl
  - Creature2OverrideProperties.tbl
  - CCStateDiminishingReturns.tbl
---

# Combat Formulas, Stat Ratings, Diminishing Returns, Mitigation, Tooltips, and PvP

This document specifies every combat stat conversion, diminishing-returns curve, mitigation equation, PvP multiplier, and spell-tooltip damage/healing formula executed by `WildStar64.exe` (Build 16042), along with the exact boundary of server-only combat resolution rules (`[unproven]`).

Wire and cast-model cross-references:
- [_COMBAT.md](../protocol/_COMBAT.md) and [0x07F8-SpellEffectDamageList.md](../protocol/0x07F8-SpellEffectDamageList.md) — combat log / floater result delivery.

---

## 1. Universal Rating-to-Percent & Cosine Diminishing Returns `[code][table]`

Every secondary combat rating, Armor/Resist mitigation, Focus recovery rating, PvP rating, and Prime stat on `CUnit` converts rating points into a fractional stat via `FUN_140453b60` / `FUN_140453c50` (calling `FUN_1408fc950 = cosf`).

### 1.1 Exact Equation (`FUN_140453b60`, `FUN_140453c50`) `[code]`

Given a `GameFormula.tbl` row $F$:
- `minPct` $= F.\text{dataint0}$ (`+0x04`, integer percentage baseline; `0` for most stats, `100` for Vigor)
- `hardCap` $= F.\text{dataint01}$ (`+0x08`, maximum total percentage)
- $f_0 = F.\text{datafloat0}$ (`+0x18`, reference level — `50.0` for PvE stats, `1.0` for PvP ratings)
- $f_1 = F.\text{datafloat01}$ (`+0x1c`, percentage gained per rating point at level $f_0$)
- `softCap` $= F.\text{datafloat02}$ (`+0x20`, percentage from rating at which cosine DR begins)
- `drScale` $= F.\text{datafloat03}$ (`+0x24`, rating scale constant inside the cosine argument)

and given unit effective level $L = \text{effLevel}$, effective rating $R = \text{prop}[\text{ratingId}].fValue$, and flat base fraction $B = \text{prop}[\text{baseId}].fValue$:

1. **Per-PointSlope & Softcap Rating Threshold**:
   $$\text{pctPerRating}(L) = \frac{f_0}{L} \cdot f_1, \qquad R_{\text{soft}}(L) = \frac{\text{softCap} - \text{minPct}}{\text{pctPerRating}(L)}$$
   *(Note: for PvP Offense/Defense `GF 1238/1239`, $f_0 = 1.0, f_1 = 0.8$, so at $L = 50$, $\text{pctPerRating} = \frac{1.0}{50} \cdot 0.8 = 0.016\%/\text{pt}$.)*

2. **Piecewise Linear + Cosine Diminishing Returns**:
   - **Below softcap** ($R \le R_{\text{soft}}$):
     $$\text{pctFromRating} = \text{minPct} + R \cdot \text{pctPerRating}(L)$$
   - **Above softcap** ($R > R_{\text{soft}}$, let $\Delta R = R - R_{\text{soft}}$):
     $$\text{pctFromRating} = \text{softCap} + \Delta R \cdot \text{pctPerRating}(L) \cdot \cos\!\left(\frac{\Delta R}{\Delta R + \text{drScale}} \cdot \frac{\pi}{2}\right)$$
     *(As $\Delta R \to \infty$, the argument approaches $\pi/2$ and $\cos(\cdot) \to 0$; note that $\Delta R \cdot \cos(\frac{\Delta R}{\Delta R + K}\frac{\pi}{2}) \to K \cdot \frac{\pi}{2}$ asymptotically, bounded further by `hardCap`.)*

3. **Combine Base Fraction & Clamp to Hardcap**:
   $$\text{totalFraction} = \min\!\left(B + 0.01 \times \text{pctFromRating},\; 0.01 \times \text{hardCap}\right)$$
   (`FUN_140453b60` returns `totalFraction`; the Lua getters multiply by `100`.)

### 1.2 Diminishing-Returns State (`FUN_140453c50`) `[code]`

The `eDRState` the Lua `Unit` getters return (`Unit.CodeEnumDiminishingReturnState`: `Linear=0`, `SoftCap=1`, `HardCap=2`) comes from `FUN_140453c50`, which takes the same arguments as `FUN_140453b60` but uses its own threshold:

- $T = (\text{softCap} - \text{minPct} - 100B) / \text{pctPerRating}(L)$ (the base counts, unlike $R_{\text{soft}}$).
- $R < T$: `Linear`.
- $R \ge T$: $x = \text{softCap} + (R - T) \cdot \text{pctPerRating}(L) \cdot \cos(\frac{R - T}{R - T + \text{drScale}} \frac{\pi}{2})$; `HardCap` if $\text{hardCap} < x$ (the rating's percentage alone, without $B$), else `SoftCap`.

Near the caps the state can therefore disagree with the value. Each stat has its own DR helper reading the same `GF` row and slots as its value helper (checked for `FUN_140460850`, `FUN_1404613d0`, `FUN_140463120`, `FUN_1404638e0`, `FUN_140465330`, `FUN_140462cf0`), except: mitigation's (`FUN_140464430`) passes base `0`; the PvP ratings' (`FUN_140464de0`) pass `prop[166]` / `prop[167]` as base while their values use `0`.

---

## 2. Complete Secondary & Prime Stat Conversion Table `[code][table][lua]`

Every row below is verified directly against `WildStar64.exe` (`FUN_140460670`..`FUN_140466000`), `UnitProperty2.tbl`, `GameFormula.tbl` (Build 16042), and `Character.lua`:

| Stat Name (`Character.lua`) | Client Helper | Rating `propId` (`CUnit` Off) | Base `propId` (`CUnit` Off, Default) | `GF` ID | `min` / `hardCap` (%) | `f0` / `f1` | `softCap` (%) / `drScale` | `% / pt` @ L50 | $R_{\text{soft}}$ @ L50 | Total @ `1000` / `5000` R (L50) |
|---|---|---|---|---:|---|---:|---|---:|---:|---:|
| **Strikethrough** | `FUN_140462ef0` | `32` (`+0x6c4`) | `104` (`+0x904`, `0.0`) | `1230` | `0` / `100` | `50` / `0.0030` | `30` / `5000` | `0.00300%` | `10,000` | `3.00%` / `15.00%` |
| **Crit Chance** | `FUN_140463700` | `34` (`+0x6d4`) | `102` (`+0x8f4`, `0.0`*) | `1231` | `0` / `100` | `50` / `0.0025` | `30` / `7000` | `0.00250%` | `12,000` | `2.50%` / `12.50%`* |
| **Crit Severity** | `FUN_140463e80` | `47` (`+0x73c`) | `127` (`+0x9bc`, **`1.5`**) | `1232` | `0` / `300` | `50` / `0.0100` | `250` / `5500` | `0.01000%` | `25,000` | `160.00%` / `200.00%` |
| **Lifesteal** | `FUN_140465c40` | `25` (`+0x68c`) | `137` (`+0xa0c`, `0.0`) | `1233` | `0` / `30` | `50` / `0.0021` | `10` / `6200` | `0.00210%` | `4,761.9` | `2.10%` / `10.50%` |
| **Physical Mitigation** | `FUN_140464240` | `42 + 26` | `103 + 144` (`0.0`) | `1234` | `0` / `75` | `50` / `0.0080` | **`0`** / `7250` | `0.00800%` | **`0`** | `7.86%` / `32.06%` |
| **Tech Mitigation** | `FUN_140464240` | `42 + 27` | `103 + 145` (`0.0`) | `1234` | `0` / `75` | `50` / `0.0080` | **`0`** / `7250` | `0.00800%` | **`0`** | `7.86%` / `32.06%` |
| **Magic Mitigation** | `FUN_140464240` | `42 + 28` | `103 + 146` (`0.0`) | `1234` | `0` / `75` | `50` / `0.0080` | **`0`** / `7250` | `0.00800%` | **`0`** | `7.86%` / `32.06%` |
| **Deflect Chance** | `FUN_140463340` | `33` (`+0x6cc`) | `101` (`+0x8ec`, `0.0`*) | `1235` | `0` / `100` | `50` / `0.0015` | `30` / `7000` | `0.00150%` | `20,000` | `1.50%` / `7.50%`* |
| **Deflect Crit Chance** | `FUN_140463ac0` | `43` (`+0x71c`) | `105` (`+0x90c`, `0.0`) | `1236` | `0` / `100` | `50` / `0.0025` | `100` / `778` | `0.00250%` | `40,000` | `2.50%` / `12.50%` |
| **Focus Recovery** (see notes) | `FUN_1404602f0` | `6` (`+0x5f4`) | `107` (`+0x91c`, `0.011`) | `1237` | `f04` / `100` | `50` / `0.0002` | `1.5` / `2000` | `0.00020%` | `7,500` | `1.30%` / `2.10%` |
| **PvP Offense Rating** | `FUN_140464a80` | `48` (`+0x744`) | *(see §5: `166`)* | `1238` | `0` / `100` | `1` / `0.8000` | `100` / `500` | `0.01600%` | `6,250` | `16.00%` / `80.00%` |
| **PvP Defense Rating** | `FUN_140464a80` | `49` (`+0x74c`) | *(see §5: `167`)* | `1239` | `0` / `100` | `1` / `0.8000` | `100` / `500` | `0.01600%` | `6,250` | `16.00%` / `80.00%` |
| **Multi-Hit Chance** | `FUN_140460670` | `29` (`+0x6ac`) | `154` (`+0xa94`, `0.0`*) | `1240` | `0` / `100` | `50` / `0.0060` | `60` / `5000` | `0.00600%` | `10,000` | `6.00%` / `30.00%`* |
| **Reflect Chance** | `FUN_140462570` | `63` (`+0x7bc`) | `156` (`+0xaa4`, `0.0`) | `1241` | `0` / `100` | `50` / `0.0050` | `100` / `3000` | `0.00500%` | `20,000` | `5.00%` / `25.00%` |
| **Crit Mitigation** | `FUN_140460df0` | `37` (`+0x6ec`) | `157` (`+0xaac`, `0.0`) | `1242` | `0` / `200` | `50` / `0.0150` | `150` / `2750` | `0.01500%` | `10,000` | `15.00%` / `75.00%` |
| **Intensity** | `FUN_140462af0` | `56` (`+0x784`) | `158` (`+0xab4`, `0.0`) | `1243` | `0` / `500` | `50` / `0.0028` | `30` / `5000` | `0.00280%` | `10,714.3` | `2.80%` / `14.00%` |
| **Vigor** | `FUN_1404611b0` | `57` (`+0x78c`) | `196` (`+0xbe4`, `0.0`) | `1244` | **`100`** / `600` | `50` / `0.0028` | `130` / `5000` | `0.00280%` | `10,714.3` | `102.80%` / `114.00%` |
| **Glance Chance** | `FUN_140461a30` | `58` (`+0x794`) | `164` (`+0xae4`, `0.0`) | `1245` | `0` / `100` | `50` / `0.005792` | `60` / `4000` | `0.00579%` | `10,359.1` | `5.79%` / `28.96%` |
| **Armor Pierce** | `FUN_140461df0` | `59` (`+0x79c`) | `122` (`+0x994`, `0.0`) | `1269` | `0` / `100` | `50` / `0.00325` | `100` / `3000` | `0.00325%` | `30,769.2` | `3.25%` / `16.25%` |
| **Multi-Hit Severity** | `FUN_140460a30` | `60` (`+0x7a4`) | `112` (`+0x944`, `0.0`*) | `1270` | `0` / `100` | `50` / `0.0040` | `100` / `3000` | `0.00400%` | `25,000` | `4.00%` / `20.00%`* |
| **Glance Mitigation** | `FUN_1404615f0` | `61` (`+0x7ac`) | `195` (`+0xbdc`, `0.0`*) | `1271` | `0` / `100` | `50` / `0.0055` | `75` / `4000` | `0.00550%` | `13,636.4` | `5.50%` / `27.50%`* |
| **Reflect Amount** | `FUN_1404621b0` | `62` (`+0x7b4`) | `155` (`+0xa9c`, `0.0`) | `1272` | `0` / `500` | `50` / `0.0025` | `100` / `3000` | `0.00250%` | `40,000` | `2.50%` / `12.50%` |
| **CC Resilience** (see notes) | `FUN_140466000` | `64` (`+0x7c4`) | none; subtracted from `prop[165]` | `1274` | `0` / `40` | `50` / `0.0050` | `25` / `3500` | `0.00500%` | `5,000` | `5.00%` / `25.00%` |
| **Tenacity (Prime)** | `FUN_140465160` | `168` (`+0xb04`) | `147` (`+0xa5c`, `0.0`) | `2378` | `0` / `600` | `50` / `0.0028` | `30` / `5000` | `0.00280%` | `10,714.3` | `2.80%` / `14.00%` |
| **Hope (Prime)** | `FUN_140465500` | `169` (`+0xb0c`) | `148` (`+0xa64`, `0.0`) | `2379` | `0` / `500` | `50` / `0.0050` | `100` / `4000` | `0.00500%` | `20,000` | `5.00%` / `25.00%` |
| **Toughness (Prime)** | `FUN_1404658a0` | `170` (`+0xb14`) | `149` (`+0xa6c`, `0.0`) | `2380` | `0` / `75` | `50` / `0.0100` | **`0`** / `5000` | `0.01000%` | **`0`** | `9.66%` / `35.36%` |

*\*Innate Player Baselines*: Players receive innate baseline passives (e.g., `5%` Base Crit, `5%` Base Deflect, `5%` Base Strikethrough, `5%` Base Multi-Hit, `60%` Base Multi-Hit Severity, `30%` Base Glance Mitigation) from server-applied class/character passive spells (`Class.spell4IdInnateAbilityPassive*`) modifying `prop[101, 102, 104, 112, 154, 195]`; `UnitProperty2.defaultValue` itself is `0.0` (`1.5` on `prop[127]` Crit Severity).

**Special Notes `[code][lua]`**:
- **Armor + Resist Mitigation (`GF 1234`) & Toughness (`GF 2380`)**: Because `softCap = 0.0`, $R_{\text{soft}} = 0$, so **cosine diminishing returns apply starting at the very first point of Armor/Toughness**.
- **Vigor (`GF 1244`)**: `minPct = 100` (`1.00x` outgoing damage multiplier at full health), displayed in `Character.lua` as bonus `%` (`VigorPct - 100`, e.g., `+2.80%` at `1000` rating). Note `GF[1244].datafloat04 = 0.05` (`[table][candidate]`: health-floor Curve parameter on the server).
- **CC Resilience (`FUN_140466000`, read from its assembly)**: the helper returns the effective CC duration modifier $\text{clamp}(\text{prop}[165] - 0.01 \cdot \min(\text{pct}, \text{hardCap}), 0, 2)$, where pct is the §1.1 percentage of `prop[64]` over `GF 1274` with no base (so at most `40%` off). `prop[165]` (`CCDurationModifier`) defaults to `1.0`. Its state (`FUN_140466260`) is `HardCap` when the result is $\le 1 - 0.01 \cdot \text{hardCap}$, `SoftCap` when $\le 1 - 0.01 \cdot \text{softCap}$, else `Linear` (against a literal `1.0`). Lua `Unit:GetCCResilience` (`0x14064c900`) returns raw `prop[165]`; the curve is only reached through `Unit:GetCCDurationModifier`.
- **Focus Recovery (`FUN_1404602f0`, read from its assembly)**: returns focus per tick $\text{GF}[88].\text{dataint0} \times 0.001 \times (\text{prop}[5] \times F)$, where $F$ is the §1.1 fraction over `GF 1237` (`FUN_1404539a0`) of rating `prop[6]` and base `prop[107]` with **minPct taken from `datafloat04`** (fallback `0.5`), not `dataint0`. `prop[5]` is `BaseFocusPool`.
- **Clamps and special cases `[code]`**: Strikethrough (`FUN_140462ef0`) and mitigation (`FUN_140464240`) are clamped at `>= 0`. Intensity (`FUN_140462af0`, `FUN_140462cf0`) returns `0` / `Linear` outright when both `prop[56]` and `prop[158]` are `0`. The Prime helpers (`FUN_140465160`, `FUN_140465500`, `FUN_1404658a0`) fall back to `f0 0.5, f1 1.0, softCap 100, drScale 0, minPct 0, hardCap 1` when their `GF` row is missing; the other helpers to `0.5` for every float and `1` for both ints.

### 2.1 Lua `Unit` Stat Getters `[code]`

Each stat has three getters (`0x14064a8b0..0x14064f980`), all returning `nil` for a unit that no longer exists:

- `GetX` → `{ nAmount = value × 100, eDRState = §1.2 state }`. `GetVigor`'s `nAmount` is `value × 100 − 100`.
- `GetXRating` → one property, which for most stats is the curve's **base** slot, not the rating slot: Multi-Hit `154`, Multi-Hit Severity `112`, Vigor `196`, Glance Mitigation `195`, Glance `164`, Armor Pierce `122`, Reflect Amount `155`, Reflect Chance `156`, Strikethrough `104`, Crit `102`, Crit Severity `127`, Deflect Crit `105`, Lifesteal `137`. Deflect (`33`), Crit Mitigation (`37`), Intensity (`56`), the mitigations (Resist `26`/`27`/`28`) and PvP (`48`/`49`) return the rating slot.
- `GetXRatingPercent` → `(value − base) × 100`; the mitigations subtract the type's base and `prop[103]`.

Others: `GetFocusRegenInCombat` → `{ (focus/tick × ⌊1000 / GF[88].dataint0⌋ / prop[5]) × 100 }` (`0` when `prop[5] <= 0`); `GetFocusRegenNonCombat` → `prop[108] × prop[5]`; `GetCooldownReductionModifier` → `(1 − prop[136]) × 100`; `GetFocusCostModifier` → `(Intensity × GF[1267].datafloat01 + prop[135]) × 100 − 100`; `GetShieldRegenPct` / `GetShieldMitigationPct` → `prop[176]` / `prop[175]` × 100; `GetShieldTickTime` / `GetShieldRebootTime` → `prop[177]` / `prop[178]` × 0.001; `GetHeroism` / `GetMenace` → `prop[153]` / `prop[173]`; `GetCCDurationModifier` → `{ CC modifier × 100, state }`, `GetCCDurationRatingPercent` → `(modifier − prop[165]) × 100`. `GetPvPOffenseRatingPercent` (`0x14064e410`) subtracts `prop[166]` from the **defense** fraction, an apparent client bug.

---

## 3. Assault Power, Support Power, & Exponential Softcap DR `[code][table]`

### 3.1 Rating-to-Power Conversion (`FUN_140462930`, `FUN_140462980`, `GF[1266]`) `[code][table]`

- **Assault Power (AP)**:
  $$\text{AP} = \text{prop}[35]\text{ (`AssaultRating`)} \times \text{GameFormula}[1266].\text{datafloat0} \quad (\times\, 0.25)$$
- **Support Power (SP)**:
  $$\text{SP} = \text{prop}[36]\text{ (`SupportRating`)} \times \text{GameFormula}[1266].\text{datafloat01} \quad (\times\, 0.25)$$

### 3.2 Legacy AP / SP Softcap & Unit-Kind Exemptions (`FUN_140565600`, `FUN_140565aa0`, `GF[712]`) `[code][table][retail-log]`

`GameFormula[712]` (`0x2c8`) holds `datafloat0 = 70.0`, `datafloat01 = 100.0`, `datafloat02 = 1.0`, `datafloat03 = 1.0`:

1. **Level-Based Power Softcap Constant (`FUN_1404629d0` -> Lua `Unit:GetPlayerPowerSoftcap`, `FUN_14064cb40`) `[code][lua]`**:
   $$P_{\text{soft}}(L) = L \times 70.0 + 100.0 \qquad (\text{at } L = 50:\; P_{\text{soft}} = \mathbf{3,600})$$
   *(Note: Although `Unit:GetPlayerPowerSoftcap` remains registered on `CUnit`, it is **never called** anywhere in Build 16042 `Character.lua` or other stock Carbine UI addons `[lua]`.)*

2. **Unit-Kind Exemption in Client Code vs. Retail Server Resolution `[code][retail-log]`**:
   - In both `FUN_140565600` (`0x1405657ac..0x1405657be`) and `FUN_140565aa0` (`0x140565b4a..0x140565b56`), `WildStar64.exe` tests `caster->unit_kind` (`*(int *)(caster + 0x80)`, mapped in [creature-presentation.md](creature-presentation.md) §1.3 via `FUN_140456960` and `FUN_140649e20` `Unit:GetType()`):
     - **`unit_kind == 20` (`0x14`, `"Player"`) and `unit_kind == 23` (`0x17`, `"Ghost"`) jump directly past the `GF[712]` softcap block** (`JZ 0x140565987` / `JZ 0x140565d17`), leaving `effectivePowerTerm = X` **completely un-softcapped** in Build 16042 `[code]`.
   - **Creatures (`unit_kind == 0`, `"NonPlayer"`) on the Server `[retail-log]`**:
     - Inside the client-only tooltip evaluator `FUN_140565600`, non-`20/23` `unit_kind`s (such as `3` `"Vehicle"` when hovering a vehicle-bar ability via `FUN_1403c2300`, or `0` `"NonPlayer"`) still fall into the `GF[712]` curve below `[code]`.
     - **On the retail server, creatures (`unit_kind == 0`) are NOT subject to `GF[712]`** `[retail-log]`: in unscaled Base-Veteran Stormtalon's Lair combat logs (`public Stormtalon's Lair retail combat logs`, boss `assaultPower = 4,605 > P_soft(50) = 3,600`), `FUN_140565600`'s `/ k` divisor (`0x1405657de: DIVSS XMM8, XMM0`) would give two-parameter spells ($k = 2$, e.g. *Arcane Bolt* `70285`: `1.75 Str + 1.75 AP`, $X = 16,119$) a softcap threshold of $S = 3,600 \times 1.75 = 6,300$, compressing raw damage to `11,274` (`0.70x`) and forcing logged median non-crit hits (`10,703`) to land at an impossible **`95%` of raw damage after player armor**, whereas single-parameter *Thunder Call* (`39633`: `4.0 AP`, $k = 1$, $S = 14,400$, $X = 18,422 \to 17,909$) lands at **`55%`**. Without `GF[712]`, all Base-Veteran boss abilities (`k = 1` and `k = 2` alike) land at a uniform **`53%–66%`** post-mitigation ratio `[retail-log]`.
     - Whether the retail server still applied `GF[712]` to `Vehicle` (`unit_kind == 3`) or `Pet` (`24`/`25`) spells above $P_{\text{soft}}(L)$ is **`[unproven]`**.

3. **Legacy Exponential Softcap Equation Executed by `FUN_140565600` / `FUN_140565aa0` When `unit_kind` $\notin \{20, 23\}$ `[code][table]`**:
   Suppose a spell effect has $k \ge 1$ Group A inputs (`parameterType` in `{1..5, 11, 12, 13}`, see §4.1) with scalar sum $\Sigma s = \sum_{j=1}^k s_j$ and rounded Group A contribution $X$. Define:
   $$S = P_{\text{soft}}(L) \times \left|\frac{\Sigma s}{k}\right|$$
   Then with $f_2 = \text{GF}[712].\text{datafloat02} = 1.0$ and $f_3 = \text{GF}[712].\text{datafloat03} = 1.0$ (`FUN_1408fc7f0 = expf`):
   $$\text{effectivePowerTerm} = \begin{cases} \dfrac{X}{f_3} & \text{if } X \le S \\[8pt] \left(1.0 + \left(1.0 - e^{-(X - S)/S}\right) \cdot f_2\right) \cdot \dfrac{S}{f_3} & \text{if } X > S \end{cases}$$

---

## 4. `Spell4Effects` Raw Damage & Healing Formula: Client Tooltips and Server Stat Term `[code][table][lua][retail-log]`

When `ToolTips.lua` calls `splSource:GetTooltips()` (`FUN_1405eaec0`), the Weasel string engine (`vtable 0x140b69230`) evaluates embedded `$...` tokens for `Spell4` (`vt+0x50` `FUN_1404df2c0`) and `Spell4Effects` (`vt+0x48` `FUN_1404de8d0` -> `FUN_1405654a0` -> `FUN_140565600`). On the server, the **same Group A + Group B `Spell4Effects` parameter sum** defines the pre-mitigation raw magnitude of damage (`8`, `12`, `33`, `138`, `5`), heal (`10`, `118`), and absorb (`29`, `144`) effects `[code][table][retail-log]`.

### 4.1 Complete `Spell4Effects` `parameterType` Enum (`0..26`) — Creatures and Players `[code][table]`

Each `Spell4Effects.tbl` row defines four `(parameterType00..03, parameterValue00..03)` pairs (`+0x80..+0x8c` and `+0x90..+0x9c` in `Spell4Effects.tbl`; `+0x88..+0x94` and `+0x98..+0xa4` in the runtime `CSpellEffectDef` struct). In verbose tooltip mode (`FUN_1404de8d0` at `0x1404dec50`), the client formats `[%.*f%% %s]` by indexing the 27-entry `localizedTextId` array at **`0x140b0b580`** (`FUN_14034bdd0` into `en-US.bin`) `[code][table]`.

**Crucial Unified `CUnit` Rule `[code]`**: Inside `FUN_140566d40` (`0x140566d40..0x140566e76`), `parameterType` `1..5` and `11` all call `FUN_140466a70(caster, propId)` (`0x140466a70`), which bounds-checks `propId < 0xc5` (`197`) and reads **`*(float *)(caster + 0x5c4 + propId * 8)` (`fValue`)**. There is **no virtual dispatch or player-vs-creature branch** inside `FUN_140566d40` or `FUN_140466a70`: **creatures and players read the exact same `UnitProperty2` slot IDs**; only how those slots are populated at unit initialization (`FUN_1404584b0`) differs `[code]`:

**Group A — Primary-Stat, Grit, & Assault/Support Power Inputs (`FUN_140566d40`, summed across the 4 slots) `[code][table]`**:

| `parameterType` | Tooltip Label (`0x140b0b580` `sid`) | Client Reader (`FUN_140566d40`) | `UnitProperty2.tbl` `ID` (`enumName`) | `CUnit` `fValue` Off | Creature Stat Source (`FUN_1404584b0` -> `FUN_1404585c0`) | Player Stat Source (`FUN_1404584b0`, Build 16042) | `Spell4Effects` Non-Zero Slots |
|---:|---|---|---|---|---|---|---:|
| `1` (`0x01`) | `"Brutality"` (`0x000042`) | `FUN_140466a70(caster, 0)` | **`0` (`Strength`)** | `unit + 0x5c4` | 4-step synthesis ([creature-stats.md](creature-stats.md) §1) + wire `0x0262`/`0x093A` | `defaultValue = 1.0` (`0.0` from gear/levels; see §6.3) + wire `0x0262`/`0x093A` | `4,286` |
| `2` (`0x02`) | `"Finesse"` (`0x028886`) | `FUN_140466a70(caster, 1)` | **`1` (`Dexterity`)** | `unit + 0x5cc` | 4-step synthesis + wire `0x0262`/`0x093A` | `defaultValue = 1.0` (`0.0` from gear/levels; see §6.3) + wire `0x0262`/`0x093A` | `1,093` |
| `3` (`0x03`) | `"Tech"` (`0x028887`) | `FUN_140466a70(caster, 2)` | **`2` (`Technology`)** | `unit + 0x5d4` | 4-step synthesis + wire `0x0262`/`0x093A` | `defaultValue = 1.0` (`0.0` from gear/levels; see §6.3) + wire `0x0262`/`0x093A` | `1,816` |
| `4` (`0x04`) | `"Moxie"` (`0x02d08c`) | `FUN_140466a70(caster, 3)` | **`3` (`Magic`)** | `unit + 0x5dc` | 4-step synthesis + wire `0x0262`/`0x093A` | `defaultValue = 1.0` (`0.0` from gear/levels; see §6.3) + wire `0x0262`/`0x093A` | `2,222` |
| `5` (`0x05`) | `"Insight"` (`0x028888`) | `FUN_140466a70(caster, 4)` | **`4` (`Wisdom`)** | `unit + 0x5e4` | 4-step synthesis + wire `0x0262`/`0x093A` | `defaultValue = 1.0` (`0.0` from gear/levels; see §6.3) + wire `0x0262`/`0x093A` | `80` |
| `11` (`0x0b`) | `"Grit"` (`0x035f5f`) | `FUN_140466a70(caster, 40)` | **`40` (`Stamina`)** | `unit + 0x704` | 4-step synthesis + wire `0x0262`/`0x093A` | `defaultValue = 1.0` (`0.0` from gear/levels; see §6.3) + wire `0x0262`/`0x093A` | `77` |
| `12` (`0x0c`) | `"Assault Power"` (`0x04c9c6`) | `FUN_140462930(caster)` | **`35` (`AssaultRating`)** $\times 0.25$ | `unit + 0x6dc` ($\times 0.25$) | 4-step synthesis ($\times \text{GF}[1266].f_0$) + wire `0x0262`/`0x093A` | `defaultValue = 0.0` + weapon/gear/buffs via wire `0x0262`/`0x093A` | `12,239` |
| `13` (`0x0d`) | `"Support Power"` (`0x04c9c7`) | `FUN_140462980(caster)` | **`36` (`SupportRating`)** $\times 0.25$ | `unit + 0x6e4` ($\times 0.25$) | 4-step synthesis ($\times \text{GF}[1266].f_1$) + wire `0x0262`/`0x093A` | `defaultValue = 0.0` + weapon/gear/buffs via wire `0x0262`/`0x093A` | `2,635` |

**Group B — Dynamic Vital, Per-Level, & Item-Budget Inputs (`FUN_140566ad0`, summed as `float` $Y$) `[code][table]`**:

| `parameterType` | Tooltip Label (`0x140b0b580` `sid`) | Source Value in `FUN_140566ad0` (`0x140566ad0..0x140566ce8`) | `Spell4Effects` Non-Zero Slots |
|---:|---|---|---:|
| `7` / `8` | `"Target Max Health"` (`0x02d08e`) / `"Caster Max Health"` (`0x03315e`) | `target` (`7`) / `caster` (`8`) `GetMaxHealth()` (`vtable + 0x48`) | `1,698` / `217` |
| **`10` (`0x0a`)** | **`"Per Level"` (`0x033160`)** | **Caster Effective Level (`FUN_1403b5030`: `*(int *)(caster + 0x3c)` if $\neq 0$ else `*(int *)(caster + 0x38)`)** | **`3,594`** |
| `14` / `15` | `"Caster Shield Capacity"` (`0x04dc2a`) / `"Target Shield Capacity"` (`0x04dc6d`) | `caster` (`14`) / `target` (`15`) `GetShieldCapacity()` (`vtable + 0x70`, current shield) | `17` / `40` |
| `16` / `17` | `"Caster Max Shield Capacity"` (`0x0a6702`) / `"Target Max Shield Capacity"` (`0x0a6704`) | `caster` (`16`) / `target` (`17`) `GetShieldCapacityMax()` (`vtable + 0x78`) | `7` / `7` |
| `18` (`0x12`) | `"Item Budget"` (`0x0a99b2`) | `FUN_1404de840(ilvlOrEffLevel, effect)`: `StatBudgetCurve0(ilvl)` ($\times \text{UnitProperty2}[\text{db0}].\text{valuePerPoint}$ when `effectType == 11`) | `346` |
| `19` / `23` | `"Target Current Health"` (`0x0b650d`) / `"Caster Current Health"` (`0x0b6511`) | `target` (`19`) / `caster` (`23`) `GetHealth()` (`vtable + 0x40`) | `1` / `1` |
| `21` / `25` | `"Target Missing Health"` (`0x0b650e`) / `"Caster Missing Health"` (`0x0b6512`) | `target` (`21`) / `caster` (`25`) `GetMaxHealth() - GetHealth()` | `4` / `0` |
| `22` / `26` | `"Target Missing Shields"` (`0x0b650f`) / `"Caster Missing Shields"` (`0x0b6513`) | `target` (`22`) / `caster` (`26`) `GetShieldCapacityMax() - GetShieldCapacity()` | `10` / `5` |

**Retired / No-Op `parameterType` Values (`0.0` in Both Evaluators) `[code][table]`**:
- `0` (`"None"`, `0x020e02`), `6` (`"Weapon"`, `0x02d08d`, `354` legacy slots), `9` (`"Weapon DPS"`, `0x03315f`, `153` legacy slots), `20` (`"Target Shield Capacity"`, `0` slots), and `24` (`"Caster Shield Capacity"`, `0` slots) take the `default` jump in both `FUN_140566d40` and `FUN_140566ad0` and add `0.0`.

### 4.2 Client Tooltip Assembly & Client-Only `int16` Truncation (`FUN_140565600`) `[code][retail-log]`

1. **Flat Base & Effect Scalar (`0x140565735..0x140565782`) `[code]`**:
   - For `effectType == 5` (`Transference`): $M_{\text{eff}} = \text{f32}(\text{dataBits02})$ (`+0x48`), $F_{\text{flat}} = \text{u32}(\text{dataBits03})$ (`+0x4c`).
   - For `effectType` in `{8, 10, 12, 33, 118, 138}` (`Damage`, `Heal`, `DistanceDependentDamage`, `DistributedDamage`, `HealShields`, `DamageShields`): $M_{\text{eff}} = \text{f32}(\text{dataBits00})$ (`+0x40`), $F_{\text{flat}} = \text{u32}(\text{dataBits01})$ (`+0x44`).
   - For all other `effectType`s: $M_{\text{eff}} = 1.0$, $F_{\text{flat}} = 0$.
   - Combine with Group B dynamic sum $Y$ (divided by $f_3 = \text{GF}[712].\text{datafloat03} = 1.0$ if `GF[712]` ran):
     $$\text{nonSoftTerm} = (F_{\text{flat}} + Y) \cdot M_{\text{eff}}$$
2. **Client-Only `int16` Truncation on Group A (`0x14056578e`) `[code][retail-log]`**:
   - `FUN_140566d40` rounds the Group A float sum to nearest integer (`+0.5f` if $\ge 0$, `-0.5f` if $< 0$, `CVTTSS2SI EAX, XMM6` at `0x140566e4b..0x140566e67`) and returns a 32-bit `int` in `EAX`.
   - However, `FUN_140565600` sign-extends the low 16 bits (`MOVSX EAX, R10W` at `0x14056578e`) before converting back to `float`! On the client tooltip only, Group A sums exceeding `32,767` wrap negative.
   - **Server Requirement `[retail-log]`**: **Never truncate Group A to `int16` on the server.** In Base-Veteran retail logs, Veteran Aethros's *Torrent* (`36042`: `5.0 Magic + 5.0 AP = 46,055 > 32,767`) lands for **`+25,055` positive post-mitigation damage** (`0.54x` of `46,055`), proving the server keeps full `float` / `int32` range.
3. **Outgoing `DamageDealtMultiplier` (`0x14056599b..0x1405659f5`) `[code]`**:
   - Read `caster->prop[140 + damageType]` (`damageType`: `0 -> prop[140]` `Spell`, `1 -> prop[141]` `Physical`, `2 -> prop[142]` `Tech`, `3 -> prop[143]` `Magic`), floored at `0.0` for `effectType` in `{5, 8, 138}` and at `1.0` for all other effect types (`MAXSS` at `0x1405659e3`), and multiply by $(\text{effectivePowerTerm} + \text{nonSoftTerm})$.
   - `FUN_1404de8d0` rounds the final tooltip display value to nearest integer (`+0.5f`).

### 4.3 Mandatory Server Raw Damage & Healing Stat Term (`Stat * coeff + AP/SP * coeff`) `[code][table][retail-log]`

On the server, every damage/healing/shield/absorb `Spell4Effects` evaluation **must sum all four `(parameterType, parameterValue)` slots**, adding primary-stat terms (`parameterType` `1..5` -> `caster.prop[0..4]`) and Grit (`11` -> `caster.prop[40]`) directly alongside Assault/Support Power (`12`/`13`) and Group B inputs (`7..10, 14..26`):

$$\text{rawEffectBase} = \left(\sum_{j:\,\text{pt}_j \in \{1..5, 11, 12, 13\}} \text{Stat}(\text{pt}_j) \cdot \text{pv}_j\right) + \left(F_{\text{flat}} + \sum_{j:\,\text{pt}_j \in \text{Group B}} \text{Dyn}(\text{pt}_j) \cdot \text{pv}_j\right) \cdot M_{\text{eff}}$$

Three independent sources prove that retail servers summed `Stat * c_stat + AP * c_ap` on creature spells:

1. **Client Evaluator (`FUN_140566d40`) `[code]`**: Sums `prop[0..4] * pv` (`cases 1..5`), `prop[40] * pv` (`case 11`), `AP * pv` (`case 12`), and `SP * pv` (`case 13`) in a single accumulator `XMM6`.
2. **Build 16042 `Spell4Effects.tbl` Authoring Census `[table]`**:
   - Across `Damage` (`8`) and `Heal` (`10`) rows whose `Spell4Base.classIdPlayer` is outside the 6 player classes (`{1, 2, 3, 4, 5, 7}`):
     - **`7,530` rows** (`7,443` `Damage` + `87` `Heal`; `7,507` / `7,391` excluding `[TEST]`/`[DEPRECATED]`) carry **both** a primary-stat parameter (`1..5`: `3,700` `Strength`, `728` `Dexterity`, `1,453` `Technology`, `1,630` `Magic`, `22` `Wisdom`) **and** `AP`/`SP` (`12`/`13`).
     - Among the `7,443` two-parameter `Damage` rows, **`7,426` (`99.8%`, `7,374` excluding `[TEST]`/`[DEPRECATED]`)** carry **identical coefficients** ($c_{\text{stat}} = c_{\text{ap}}$). Another `1,676` rows carry `AP`/`SP` alone, and `729` carry `1..5` alone.
   - Sibling tiers and Normal/Veteran pairs in Stormtalon's Lair are consistent **only** when `Stat + AP` are summed:
     - Stormtalon's *Lightning Strikes* Tier 1 (`39596`) is authored as **`3.0 AP`** (Normal) / **`4.0 AP`** (Veteran), while Tiers 2–5 (`63252`, `63257..63259`) are re-authored as **`1.5 Magic + 1.5 AP`** (Normal) / **`2.0 Magic + 2.0 AP`** (Veteran) — matching Tier 1's `3.0x` / `4.0x` total only if `Magic` counts.
     - Stormtalon's *Thunder Call* lightning bolt is **`4.4 AP`** on Normal (`39641`) vs **`2.0 Magic + 2.0 AP`** on Veteran (`39639`); dropping `Magic` would make Veteran have less than half of Normal's coefficient.
3. **Retail WildStar Logs Calibration (`public Stormtalon's Lair retail combat logs`) `[retail-log]`**:
   - Checked against unscaled Base-Veteran Stormtalon's Lair kills (boss `assaultPower = 4,605` matching synthesized `4,605.49` on `33405`, `32703`, `33406`; non-crit, non-glance, non-overkill hits on `~52k–62k` HP players):

   | Boss & Ability (`Spell4` ID) | Veteran Parameters (`Spell4Effects.tbl`) | Caster `Stat` / `AP` | Median Hit | `Hit / (AP-Only Raw)` | `Hit / (Stat + AP Raw)` |
   |---|---|---|---|---:|---:|
   | Stormtalon *Thunder Call* (`39633`) | `4.0 AP` | `—` / `4,605.49` | `9,884` | `0.54` | **`0.54`** |
   | Blade-Wind *Arcane Bolt* (`70285`) | `1.75 Strength + 1.75 AP` | `4,605.49` / `4,605.49` | `10,703` | **`1.33`** *(impossible)* | **`0.66`** |
   | Aethros *Torrent* (`36042`) | `5.0 Magic + 5.0 AP` | `4,605.49` / `4,605.49` | `25,055` | **`1.09`** *(impossible)* | **`0.54`** |
   | Aethros *Thunderbolt* (`39662`) | `3.5 Magic + 3.5 AP` | `4,605.49` / `4,605.49` | `19,074` | **`1.18`** *(impossible)* | **`0.59`** |
   | Blade-Wind *Lightning Strike* (`39935`) | `3.0 Magic + 3.0 AP` | `2,000.00`* / `4,605.49` | `14,652` | **`1.06`** *(impossible)* | **`0.74`** (`0.53` un-overridden) |
   | Blade-Wind *Thunder Cross* (`63231`) | `3.75 Magic + 3.75 AP` | `2,000.00`* / `4,605.49` | `11,888` (`8,901` pull tank) | `0.69` | **`0.48`** (`0.34` if `Magic=4,605`) |

   *\*Important Implementation Rule — Read `caster.prop[pt - 1]`, Never Hardcode `2 * c * AP` `[code][table][retail-log]`*: Although standard non-overridden creatures synthesize `prop[0..4] == AP` ([creature-stats.md](creature-stats.md) §4), `Creature2OverrideProperties.tbl` overrides individual primary stats on hundreds of creatures — including Veteran Blade-Wind (`33405`, row `ID 6046`: `Magic = 2,000.0` while `Strength` and `AP` remain `4,605.49`, which directly accounts for why *Thunder Cross* `63231` hit for less than `3.75 * 9,211` at pull!) and `Creature2ArcheType[3]` zeroes `AP` while keeping `prop[0..4]` non-zero. The server must always read the caster's actual `prop[0..4]` and `prop[40]`.

---

## 5. PvP Offense & Defense Equations `[code][table][lua]`

- **Heroism unlocked (`Unit:IsHeroismUnlocked`, `0x14064eb20`) `[code]`**:
  `*(uint32 *)(unit + 0x38) > 49`: the base level, not the scaled level, `>= 50`. (Earlier revisions of this spec named this binding `ShouldDisplayPvPStats`; the Lua catalogue names it `IsHeroismUnlocked`.)
- **Rating Fractions (`FUN_140464a80`, `GF[1238]` & `GF[1239]`) `[code][table]`**:
  Let $r_{\text{off}} \in [0, 1]$ be the converted fraction from `prop[48]` (`PvPOffensiveRating`, `GF 1238`: `0.016%/pt` at L50, `R_soft = 6,250`, `drScale = 500`) and $r_{\text{def}} \in [0, 1]$ from `prop[49]` (`PvPDefensiveRating`, `GF 1239`: identical curve).
- **World PvP vs. Instanced PvP Multipliers (`FUN_140464600`, `FUN_140464750`, `FUN_140464930`, `GF[1146..1148]`) `[code][table]`**:
  The helpers take a flag that selects `GF[1146]` (`0`) or `GF[1147]` (`1`). The labels below call `0` open-world and `1` instanced, but the Lua getters pass `1` from `GetPvPDamageO` / `GetPvPHealingO` / `GetPvPDefenseO` and `0` from the `...I` getters, so which flag is instanced is **`[unproven]`**. The `GetPvPDefense*` getters return `(1 − damage taken) × 100`.
  Using Build 16042 constants (`GF[1146] = {0.35, 0.25, 0.10}`, `GF[1147] = {0.50, 0.15, 0.00}`, `GF[1148] = {1.10, 1.45, 0.75, 1.00}`):

| Multiplier | Open-World PvP (`isInstanced == 0`) | Instanced PvP (`Battleground / Arena / Warplot`) |
|---|---|---|
| **PvP Outgoing Damage** (`FUN_140464600`) | $0.75 + 0.35 \cdot r_{\text{off}} + \text{prop}[166]$ (`75%`..`110%`) | $0.95 + 0.50 \cdot r_{\text{off}} + \text{prop}[166]$ (`95%`..`145%`) |
| **PvP Outgoing Healing** (`FUN_140464750`) | $0.475 + 0.25 \cdot r_{\text{off}} + \text{prop}[166]$ (`47.5%`..`72.5%`) | $0.85 + 0.15 \cdot r_{\text{off}} + \text{prop}[166]$ (`85%`..`100%`) |
| **PvP Damage Taken** (`FUN_140464930`) | $0.75 - 0.35 \cdot r_{\text{def}} - \text{prop}[167]$ (`75%`..`40%` taken) | $0.95 - 0.50 \cdot r_{\text{def}} - \text{prop}[167]$ (`95%`..`45%` taken) |

---

## 6. Veteran Prime Stats, Legacy Milestones, & Player Primary Stats in Build 16042 `[code][table][lua]`

### 6.1 Veteran Prime Dungeon Stats (`Heroism` vs. `Menace`, `Tenacity`, `Hope`, `Toughness`) `[code][table]`
- Primal Matrix / Prime content introduces `prop[153]` (`Heroism` on players) vs. `prop[173]` (`Menace` on Prime creatures), plus rating-converted Prime stats **Tenacity** (`prop[168]`/`147`, `GF 2378`), **Hope** (`prop[169]`/`148`, `GF 2379`), and **Toughness** (`prop[170]`/`149`, `GF 2380`).
- Exact server-side `Heroism - Menace` damage/mitigation scaling curve per Prime level is **server-only (`[unproven]`)**.

### 6.2 Legacy Primary Attribute Milestones (`FUN_140758b00`, `FUN_140758ce0`) `[code][table]`
- `WildStar64.exe` retains the pre-Drop 6 milestone functions (`FUN_140758b00`, `FUN_140758ce0`) which read `Class.tbl` (`classSecondaryStatBonusId00..05` -> `ClassSecondaryStatBonus.tbl`, `attributeMilestoneGroupId00..05` -> `AttributeMilestoneGroup.tbl`, and `attributeMiniMilestoneGroupId00..05` -> `AttributeMiniMilestoneGroup.tbl`).
- **Crucial Build 16042 Fact `[table]`**: In Build 16042 `Class.tbl`, all six player classes (`Warrior=1, Engineer=2, ESPer=3, Medic=4, Stalker=5, Spellslinger=7`) set `classSecondaryStatBonusId00..05 = 0`, `attributeMilestoneGroupId00..05 = 0`, `attributeMiniMilestoneGroupId00..05 = 0`, and `attributeMilestoneMaxTiers00..05 = 0`. Player gear in Build 16042 grants `AssaultRating`, `SupportRating`, `BaseHealth`, and Secondary Ratings directly; **a Build 16042 server must NOT apply `ClassSecondaryStatBonus.tbl` (`5..40`) to players unless `Class.tbl` is non-zero**.

### 6.3 Are Player Primary Stats (`prop[0..4]` and `prop[40]`) Zero in Build 16042? `[code][table][lua]`

An exhaustive audit of `WildStar64.exe` and all Build 16042 `.tbl` files proves that **players gain `0` primary-stat points (`prop[0..4]` `Strength..Wisdom` and `prop[40]` `Stamina`/`Grit`) from levels, classes, gear, runes, AMPs, and the Primal Matrix**, and **zero live player class/AMP/Primal-Matrix/pet/gadget/rune spells reference `parameterType` `1..5` or `11`**:

1. **Client `CUnit` Initialization Baseline (`FUN_1404584b0`, `UnitProperty2.tbl`) `[code][table]`**:
   - In `UnitProperty2.tbl`, `prop[0..4]` (`Strength`, `Dexterity`, `Technology`, `Magic`, `Wisdom`) and `prop[40]` (`Stamina`) have **`defaultValue = 1.0`** and `valuePerPoint = 0.0` (whereas `prop[35, 36]` `AssaultRating`/`SupportRating` have `defaultValue = 0.0` and `valuePerPoint = 10.0`).
   - When `FUN_1404584b0` (`0x1404584b0..0x1404585b5`) initializes a unit with no `Creature2` definition (`Player` `unit_kind == 20`, `Ghost` `unit_kind == 23`) or `unit_kind == 24` (`"Pet"`), it initializes `fBase = fValue = UnitProperty2[propId].defaultValue` (`1.0` on `prop[0..4, 40]`), then overwrites any properties sent in `0x0262` / `0x093A`.
   - Whether the retail server explicitly sent `0.0` for `prop[0..4, 40]` on player spawn or left `UnitProperty2.defaultValue = 1.0` is **`[unproven]`**; `Character.lua` never displays `prop[0..4]` or `prop[40]` anywhere `[lua]`.
2. **Zero Progression, Equipment, Set-Bonus, Rune, AMP, or Primal Matrix Grants `[table]`**:
   - **Levels & Races**: `XpPerLevel.tbl` sets `attributePointsPerLevel = 0` across all playable levels `1..50` (`GF[145]` level cap = `50`; only unused rows `51..201` are non-zero). `Race.tbl` has no stat columns.
   - **Items, Random Stats, Set Bonuses, & Runes**: Across all `454` `ItemStat.tbl` rows, the lone slot referencing `propId = 0` (`ItemStat[54]` slot 1) is paired exclusively with `ItemBudget[3]` where `budget01 = 0.0` (`0` points granted). Across all `52` `ItemRandomStat.tbl` rows, **`0`** reference `prop[0..4, 40]`. Across all `749` `ItemSetBonus.tbl` rows, **`0`** modify `prop[0..4, 40]` (the `108` rows with `unitProperty2Id = 0` are spell-granting set bonuses with identity `scalar = 1.0, offset = 0.0` and `spell4Id != 0`). Across all `Econ - Rune Set` (`Spell4SpellTypes` `34`) and `Econ - Gadget` (`24`) spells, **`0`** touch `prop[0..4, 40]`.
   - **AMPs & Primal Matrix**: All `19` `EldanAugmentation.tbl` rows whose spell carries `UnitPropertyModifier` (`11`) on `prop[0, 2, 3, 40]` have **`classId = 0` and empty `localizedTextIdTitle`/`Tooltip`** (disabled pre-Drop-6 remnants); **`0`** class-assignable AMPs (`classId in {1..5, 7}`) modify `prop[0..4, 40]`. All `74` `PrimalMatrixReward.tbl` rows grant only `prop[7, 29, 33..37, 47, 56..58, 60..61, 153, 168..170]` — **`0`** primary stats.
3. **Zero Live Player Class / AMP / Primal-Matrix / Pet / Gadget / Rune Spells Use `parameterType` `1..5` or `11` `[table]`**:
   - Across all `1,200` transitive spells reachable from the 6 classes' LAS (`Class.spell4GroupId` -> `Spell4GroupList.tbl`), `Class.tbl` innate/primary/unarmed spells (`26434/26435`, `40595/40596`, etc.), live AMPs (`classId in {1..5, 7}`), Primal Matrix unlocked abilities (`primalMatrixRewardTypeEnum == 4`), `Class - Player Pet` (`Spell4SpellTypes` `27`), `Econ - Gadget` (`24`), and `Econ - Rune Set` (`34`), **`0` `Spell4Effects` rows** carry `parameterType` `1..5` or `11`.
   - Consequently, **enabling `parameterType` `1..5` and `11` in the server's effect formula does not alter any live Build 16042 class/AMP/Primal-Matrix/pet/gadget/rune damage or healing** (even if player `prop[0..4, 40]` is `0.0` vs `1.0`).
   - *Table Remnants Note `[table]`*: The `346` `Damage`/`Heal` rows (`412` total across all effect types) on `Spell4Base` rows with `classIdPlayer in {1..5, 7}` that still carry `parameterType` `1..5` or `11` belong entirely to retired/non-player categories (`Class - Ability - Deprecated` `8`: `223`; `Class - Ability - Test Spell` `9`: `115`; `Class - Milestone - Deprecated` `21`: `55`; `Class - Talent - Deprecated` `23`: `3`; `Creature - Deprecated` `11`: `1`; `Creature` `1` & `Adventure - Combat` NPCs `37`: `15`). Outside `classIdPlayer`, only unreferenced legacy unarmed `6969`/`6972`, Scientist `Link Beam MASTER` (`79010`, `0.1 Strength`), Settler buff `43113`, and legacy schematic heal `32400` (`Item2 15403`) carry `pt 1..5`, while legacy `[DEPRECATE]` consumables/stimpacks (`Spell4SpellTypes` `17, 22, 29, 40`) and Grimvault console buff `72165` carry `Effect 11` on `prop[0..4, 40]`. Adding aura/gear values on `prop[0..4, 40]` (`0.0` base) handles any such legacy spell cleanly.

---

## 7. Server-Only Combat Resolution Rules & Remaining Estimates (`[unproven]` / `[estimate]`)

The client receives resolved per-hit outcomes (`damageAmount`, `shieldAbsorbed`, `periodicAbsorbed`, `combatResultEnum`, `isMultiHit`, `isGlancing`, `isReflect`, etc.) in [0x07F4-SpellGo.md](../protocol/0x07F4-SpellGo.md) and [0x07F8-SpellEffectDamageList.md](../protocol/0x07F8-SpellEffectDamageList.md). The following server-side combat resolution rules and cross-mode normalizations are **not** proven from client code and stay **`[unproven]`** or **`[estimate]`**:

1. **Exact Server Floating-Point Rounding Order on Group A + Group B + Mitigation (`[unproven]`)**:
   - Client tooltips (`FUN_140566d40` -> `FUN_140565600`) round Group A to nearest integer (`+0.5f`) before adding Group B and multiplying by `prop[140 + damageType]`, and have a client-only `int16` cast (`MOVSX EAX, R10W`). Retail logs prove the server does **not** have the `int16` truncation (§4.2), but whether the server rounds Group A before mitigation or keeps `float` precision until final integer damage clamping (`<= 0.5` raw difference) is **`[unproven]`**.
2. **Innate Player `prop[0..4, 40]` Wire Baseline (`0.0` vs. `UnitProperty2.defaultValue = 1.0`) & Vehicle `GF[712]` Softcap (`[unproven]`)**:
   - Whether retail initialized player `prop[0..4, 40]` to `0.0` or left `defaultValue = 1.0` is **`[unproven]`** (zero impact on all live Build 16042 player kits; see §6.3). Whether `GF[712]` (`0x2c8`) remained active on `Vehicle` (`unit_kind == 3`) or `Pet` (`24`/`25`) spells above $P_{\text{soft}}(L)$ on the server (while proven exempt on `Player`/`Ghost` `20`/`23` `[code]` and absent on `NonPlayer` `0` creatures `[retail-log]`) is **`[unproven]`**.
3. **Normal-Mode Level-20 Dungeon `% HP` Calibration (`[estimate]`)**:
   - No retail Normal-mode Stormtalon's Lair combat logs survive; Normal-mode per-hit `% HP` targets derived from Base-Veteran Level-50 logs (`STL-DAMAGE.md` §5) rely on comparable tank/party mitigation (`~45%–55%` vs `~34%–47%`) and `~19.6k` Level-20 quest-geared player HP, and remain **`[estimate]`**.
4. **Hit-Table Roll Order (Single-Roll vs. Two-Roll) (`[unproven]`)**:
   - Effective Deflect chance is bounded by `max(0, DefenderDeflect - AttackerStrikethrough)` (`[candidate]`, standard WildStar tooltip description), and effective Crit chance by `max(0, AttackerCrit - DefenderDeflectCrit)` (`[candidate]`), while Crit damage multiplier is reduced by `DefenderCritMitigation` (`max(1.0, AttackerCritSeverity - DefenderCritMitigation)` `[candidate]`), Glance reduces hit damage by `1 - GlanceMitigation` (default `~30%+`), and Multi-Hit triggers an independent secondary hit dealing `MultiHitSeverity` (base `60%` + rating) which can itself crit (`[candidate]` from retail mechanics, **`[unproven]`** in client binary).
5. **Armor Pierce vs. Defender Armor Formula (`[unproven]`)**:
   - Whether attacker `ArmorPierce` (`GF 1269`) reduces defender `Armor` (`prop[42] * (1 - ArmorPierce)`) *before* evaluating `GF 1234` cosine DR, or multiplies the post-DR mitigation percentage, is **server-only (`[unproven]`)**.
6. **Vigor Health-Scaling Curve (`[unproven]`)**:
   - At `100%` HP, Vigor grants `VigorMultiplier` (`GF 1244`, e.g., `1.14x` at `5000` rating). How Vigor interpolates down toward `1.0x` as `CurrentHP / MaxHP` drops (potentially bounded by `GF[1244].datafloat04 = 0.05` `[candidate]`) is **server-only (`[unproven]`)**.
7. **Level-Differential Combat Modifiers (`[unproven]`)**:
   - `FUN_1404cd230` clamps unit-vs-unit combat level difference + `CreatureRank` to `[-7, +7]` (`GF[780..781]`), but per-level deflect/glance/damage adjustments on the server are **`[unproven]`**.
8. **Crowd Control Diminishing Returns Window & Step Multipliers (`[unproven]`)**:
   - `CCStateDiminishingReturns.tbl` (`ID 3..7`) groups CC states by DR category, and `prop[64]`/`prop[165]` (`GF 1274`) gives passive CC Resilience (`<= 40%`), but the server's DR reset timer and step multipliers (e.g., `100% -> 50% -> 25% -> immune`) are **`[unproven]`**.
9. **AI Threat Formula (`[unproven]`)**:
   - Client tooltips display `Spell4.threat` (`spellBase + 0x160`), `Spell4Effects.threatMultiplier` (`+0x64`), and `UnitProperty2[132]` (`ThreatMultiplier`), while the server's exact damage-to-threat / healing-to-threat ratio and aggro-pull threshold (`110%` / `130%`) are **`[unproven]`** (delivered via `0x0908` / `0x090A`; see `../protocol/0x0908-*.md`).
