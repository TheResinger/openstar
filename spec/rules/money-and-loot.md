---
title: Itemization Curves, Currencies, Quest Cash, Vendor Pricing, Durability, Salvage, and Loot
status: derived
date: 2026-11-19
client_functions:
  - FUN_1403b5360
  - FUN_1403b5400
  - FUN_1403b54a0
  - FUN_14040bfb0
  - FUN_14040d160
  - FUN_14040df10
  - FUN_14041bcc0
  - FUN_14041d200
  - FUN_14041d850
  - FUN_14041deb0
  - FUN_14041e450
  - FUN_14041e670
  - FUN_14041ec10
  - FUN_14041f1b0
  - FUN_1404422f0
  - FUN_1404de840
  - FUN_140500a10
  - FUN_140501a20
  - FUN_140501c00
  - FUN_1405022c0
  - FUN_140502a20
  - FUN_140502d90
  - FUN_140503100
  - FUN_140503600
  - FUN_140503ca0
  - FUN_140505290
  - FUN_140505590
  - FUN_1406f7b60
  - FUN_1405535d0
  - FUN_1405542b0
tables:
  - GameFormula.tbl
  - CurrencyType.tbl
  - AccountCurrencyType.tbl
  - Item2.tbl
  - ItemBudget.tbl
  - ItemStat.tbl
  - ItemSlot.tbl
  - ItemQuality.tbl
  - Item2Family.tbl
  - Item2Category.tbl
  - UnitProperty2.tbl
  - Quest2.tbl
  - Quest2Difficulty.tbl
  - LootPinataInfo.tbl
  - LootSpell.tbl
  - RewardProperty.tbl
  - RewardPropertyPremiumModifier.tbl
---

# Itemization Curves, Currencies, Quest Cash, Vendor Pricing, Durability, Salvage, and Loot

This document specifies every currency, itemization stat/armor/weapon/shield curve, quest cash reward, vendor buy/sell/repair formula, durability rule, salvage crit rate, loot pinata mapping, and premium reward modifier proven from `WildStar64.exe` (Build 16042) and its `.tbl` files, and clearly marks server-only loot/drop tables (`[unproven]`).

Wire cross-references:
- [_LOOT-ROLLS.md](../protocol/_LOOT-ROLLS.md) — Need/Greed/Master Loot rolls; the drops themselves are [0x07F2](../protocol/0x07F2-LootList.md).
- [0x092C-RewardProperties.md](../protocol/0x092C-RewardProperties.md) — active `RewardProperty` modifiers on the account/character.

---

## 1. Currencies & Credit Denominations `[code][table]`

### 1.1 Credit Denominations (`Money.CodeEnumCurrencyType.Credits == 1`) `[code]`

`FUN_140503600` (`param_2 == 1`) and `FUN_140503ca0` split raw integer `Credits` (stored and transmitted on the wire in **Copper**) into four base-100 denominations:

| Denomination | Sprite (`FUN_140503600`) | Copper Divisor | Display Range |
|---|---|---:|---|
| **Copper** | `sprCashCopper` | `1` | `0 .. 99` |
| **Silver** | `sprCashSilver` | `100` | `0 .. 99` (`100` Copper = `1` Silver) |
| **Gold** | `sprCashGold` | `10,000` | `0 .. 99` (`100` Silver = `1` Gold) |
| **Platinum** | `sprCashPlatinum` | `1,000,000` | `0 .. 2,147,483,647` (`100` Gold = `1` Platinum) |

### 1.2 Character Currencies (`CurrencyType.tbl`) `[table]`

| `ID` | Internal Description | `capAmount` (`+0x20`, `0` = uncapped) |
|---:|---|---:|
| `1` | Credits (Cash / Copper) | `0` |
| `2` | Renown (Group / Community currency) | `0` |
| `3` | Elder Gems | `0` *(earned at `75,000` EP/gem; see [experience.md](experience.md))* |
| `4` | Crafting Vouchers | `0` |
| `5` | Prestige (PvP currency) | **`12,000`** |
| `6` | Shade's Eve Holiday Currency | **`5,000`** |
| `7` | Glory (Dungeon / Raid currency) | `0` |
| `9` | Winterfest Holiday Currency | **`5,000`** |
| `10` | Triploons (Redmoon Terror Raid) | **`200`** |
| `11`..`14` | Primal Matrix Essences (Red, Blue, Green, Purple) | `0` |

### 1.3 The `Game.Money` value `[code][lua]`

`Money` (preload `FUN_140500a10`; `new` `0x1405012a0`, `is` `0x140503260`) makes 0x18-byte `Game.Money` userdata:

| Offset | Type | Field | Set by |
|---|---|---|---|
| `+0x00` | `i64` | amount | `SetAmount` |
| `+0x08` | `i32` | money type (`CodeEnumCurrencyType`; `new(eType)`, default `1`) | `SetMoneyType(t = 1)` zeroes `+0x0c..+0x17` |
| `+0x0c` | `i32` | alt type (`CodeEnumGroupCurrencyType`: `1` = War Coins) | `SetAltType(a = 1)`: type `15`, zeroes `+0x10`, `+0x14` |
| `+0x10` | `u32` | exchange item id | `SetExchangeItem(item)`: type `15`, alt `0`, `+0x14 = 0` |
| `+0x14` | `i32` | account currency (`AccountCurrencyType.tbl`) | `SetAccountCurrencyType(c = 0)`: type `15`, alt `0`, item `0` |

Type `15` (`GroupCurrency`) means one of the last three: `IsExchangeType` = item `!= 0`; `IsAltType` = no item and alt `!= 0`; `IsAccountCurrencyType` = no item, alt `0`, account currency `!= 0`. On a value that is not `Game.Money` the getters answer `0` (`GetAmount`), `0x7fffffff` (`GetMoneyType`, `GetAltType`, `GetAccountCurrencyType`) or `true` (`IsZero`); `__eq` (`0x1405033a0`) compares every field. `Multiply(n = 1)` (`0x140502c70`) returns a new value with amount `n * amount`.

**Denominations (`FUN_140503600(type, alt, item, account)`, 0x58 bytes each, smallest first; rate, text width, cap, sprite, name):**

- Credits (§1.1): rates `1 / 100 / 10000 / 1000000`, widths `3 / 3 / 3 / 4`, caps `99 / 99 / 99 / 0x7fffffff`, names `LocalizedText` `0x9aca8..0x9acab` ("Copper" .. "Platinum").
- Type `15`, alt `1`: one, `Icon_Windows_UI_CRB_Coin_War`, "War Coin" (`0x8054f`), cap `0x7fffffff`.
- Type `15` with an item: one, the `Item2` row's icon (`+0xc0`) and name (`+0xb0`) (`FUN_1402096e0`); none if the item is unknown.
- Type `15` with an account currency: one, `AccountCurrencyType.iconName` (`FUN_140505820`) and `localizedTextId` (`FUN_1405057d0`; currency `7` on a PTR realm uses `0xb3285`), cap `0x7fffffff`.
- Otherwise the `CurrencyType.tbl` row of the type (`FUN_1401fa4a0`): `iconName` (`+0x18`), `localizedTextId` (`+0x10`), cap `capAmount` (`+0x20`); none if there is no row.
- Every single denomination has rate `1` and text width `6`.

`FUN_140503ca0` splits the amount (read as `u64`) from the largest denomination down (`count = rest / rate`, `rest %= rate`); it asserts unless the smallest has rate `1` and each rate is above the one before.

**Lua methods over the denominations:**

- `GetDenomInfo` (`0x1405022c0`) and `GetDenomAmounts` (`0x140502a20`) list them largest first: `{ nAmount, nCapAmount, strName, nRate, nTextWidth, strSprite }` and the counts (as `int`).
- `SetAmount` (`0x140502d90`) sets the amount to `Σ arg[i+2] * rate[i]`, smallest denomination first (`SetAmount(nCopper, nSilver, nGold, nPlatinum)` for credits), stopping at the first nil or negative argument; each product is a 32-bit `int`.
- `GetMoneyString(bSkipZero = true)` (`0x140501a20` -> `FUN_140505290`) formats each denomination largest first with `0xa6d4f` "`$c(denomination) $(denomination.name)`", joined by `0xa6d50` "`, `"; with `bSkipZero` (anything but an explicit `false`) a zero count is left out, so `0` credits give `""`.
- `GetTypeString` (`0x140501c00`) is the currency's name (the denomination's), nil when there is none.

**`CanAfford` (`0x140503100`)** is `held >= amount` (signed). Held is:

| Case | Held |
|---|---|
| Types `1..14` | `world + 0x15f0 + type * 8` |
| Type `15` with an item | the item count in the inventory (`FUN_1403ac840`) |
| Type `15`, alt `1` | the war coins (`+0x1f8`) of the group entry of kind `3`; with no such entry the answer is `false` |
| Type `15`, account currency `1..18` | `mgr + 0xd0 + c * 8` |
| Anything else | `0` |

`GameLib.GetPlayerCurrency(eType = 1, eAltType = 0)` (`0x1406f7b60`) returns a new value of that type and alt type holding the same amount `CanAfford` would read: types `1..14` from the wallet, war coins from the group entry, otherwise `0`.

**The wallet:**

- The character's currencies come from 0x025E `currency_totals` (types `1..15` -> `world + 0x15f8..`) and 0x0919 types `0..13` (currency `type + 1`).
- The account's come from 0x0966 / 0x0967 (types `4..18`). Types `1..3` are counted from account items.

**Checked on the test server (2026-12-14, Openstar headless):**

- 0x025E gave 13395 copper and `GetMoneyString` "1 Gold, 33 Silver, 95 Copper".
- `!currency character add credits 12345` sent a 0x0919 type 0 with 25740.
- `CanAfford` held for 1 Gold and failed for 1000 Gold.
- The server sent no 0x0966 on entry.

### 1.4 What a CashWindow shows `[code]`

`FUN_140506750` measures one amount: its denominations (§1.3) largest first, each taking 2, its count's text width and the 16-pixel coin (`DAT_140c46108`). With the window's skip-zero flag (the forms' `SkipZeroes`) a denomination with none is left out, but the smallest is kept when nothing else was, so a zero amount of credits shows `0` and the copper coin. `GetDisplayWidth` (`FUN_140508000`) adds the second amount when it has one, and a spacer after each.

The paint function (`FUN_140506b20`, the window's vtable `+0xe8`, where an ordinary window's `FUN_1400ceb90` draws its text) draws the amounts through `FUN_140506750` and nothing of the window's text: the `CRB_Free` the Death window's two CashWindows carry as `TextId` never shows. Where `FUN_140506750` puts the parts is not read. From captures of the real client (bag bar counters and the Holo-Wardrobe's price buttons, a level 3 character with nothing, 2026-12-21):

- A zero amount is drawn in a `SkipZeroes` window: the count, then the coin.
- With `DT_RIGHT` the coin ends 2 pixels short of the window's right edge; with `DT_CENTER` the parts are centred together.
- They are centred vertically, with `DT_VCENTER` or without it (the coin's top is `(height - 16) / 2`, rounded down).

`[unproven]` The order of two amounts and the space between them on screen, where a left-aligned window puts the 2 pixels, and what a window no script has set shows.

---

## 2. Universal Item Power Curve & Equipment Stat Synthesis `[code][table]`

Every generated or scaled item in `WildStar64.exe` computes its armor, shield, weapon power, stat budget, and default price from its **effective item power level** $P$ (`itemLevel`) using a universal exponential-plus-power basis function:

$$C_F(P, x_0) = F.\text{datafloat0} \cdot e^{(P - x_0) \cdot F.\text{datafloat01}} + F.\text{datafloat02} \cdot (P - x_0)^{F.\text{datafloat03}}$$
*(where $e^0 = 1$ only contributes when $F.\text{datafloat0} \neq 0$, and $(P - x_0)^{f_3}$ contributes when $P > x_0$ and $F.\text{datafloat02} \neq 0$.)*

### 2.1 Piecewise Item Stat Budget Curves (`ItemBudget.tbl`, `ItemStat.tbl`, `UnitProperty2.valuePerPoint`) `[code][table]`

Three 3-piece continuous curves map item level $P$ to raw **stat budget points** $B(P)$:

| Budget Curve | Client Function | Piece 1 ($P \le x_1$) | Piece 2 ($x_1 < P \le x_2$) | Piece 3 ($P > x_2$) | Worked Budget @ `P = 10 / 50 / 100 / 130 / 150` |
|---|---|---|---|---|---|
| **Curve 0** (Runes / Base / Spell `paramType 18`) | `FUN_14041f1b0` | `GF 991` ($x_0=0$): $5.0 + 0.3 P$ | `GF 65` ($x_1=50$): $20.0 e^{0.01(P-50)}$ | `GF 253` ($x_2=130$): $47.2 e^{0.006(P-130)}$ | `8.00 / 20.00 / 32.97 / 44.51 / 53.22` |
| **Curve 1** (Standard Gear) | `FUN_14041e670` | `GF 1028` ($x_0=0$): $7.5 + 0.35 P$ | `GF 1027` ($x_1=50$): $25.0 e^{0.012(P-50)}$ | `GF 1255` ($x_2=130$): $125.35 e^{0.006(P-130)}$ | `11.00 / 25.00 / 45.55 / 65.29 / 141.33` |
| **Curve 2** (High-Budget / F2P Gear) | `FUN_14041ec10` | `GF 2387` ($x_0=0$): $7.5 + 0.91 P$ | `GF 2388` ($x_1=130$): $125.35 e^{0.006(P-130)}$ | `GF 2390` ($x_2=420$): $125.35 e^{0.006(P-420)}$ | `16.60 / 53.00 / 98.50 / 125.80 / 141.33` |

**Converting Budget Points to Item `UnitProperty2` Ratings**:
Each of the 5 stat slots (`00..04`) on `ItemBudget.tbl` (`budget00..04` weights, typically summing to `1.0`) and `ItemStat.tbl` (`itemStatTypeEnum`, `itemStatData = propId`) converts allocated budget points into stat rating by multiplying by **`ItemSlot.armorModifier`** and **`UnitProperty2[propId].valuePerPoint`** (`+0x20`):
- All secondary ratings (`Crit`, `Strikethrough`, `MultiHit`, `Vigor`, `Glance`, `Lifesteal`, `FocusRecovery`, `ArmorPierce`, `CCResilience`, `PvPOffense`, `PvPDefense`, `Tenacity`, `Toughness`, `AssaultRating`, `SupportRating`): **`valuePerPoint = 10.0`**.
- `BaseHealth` (`prop[7]`): **`valuePerPoint = 18.0`**.
- `Armor` (`prop[42]`): **`valuePerPoint = 5.0`**.
- `BaseFocusPool` (`prop[5]`): **`valuePerPoint = 1.5`**.
- `RatingHope` (`prop[169]`): **`valuePerPoint = 20.0`**.
- `ResourceMax_3` (Stalker Suit Power, `prop[12]`): **`valuePerPoint = 0.2`**.

### 2.2 Armor, Base Armor Health, Shield, & Weapon Power Curves `[code][table]`

1. **Armor on Equipment (`FUN_14041deb0`, 3-Piece Linear)** `[code][table]`:
   $$\text{baseArmor}(P) = \begin{cases} 20.0 \cdot P & P \le 50 \quad (\text{GF } 547) \\ 1000.0 + 6.8 \cdot (P - 50) & 50 < P \le 120 \quad (\text{GF } 1286) \\ 1476.0 + 4.0 \cdot (P - 120) & P > 120 \quad (\text{GF } 1287) \end{cases}$$
   Final slot armor:
   $$\text{itemArmor} = \text{baseArmor}(P) \times \text{ItemSlot}.\text{armorModifier} \times \text{Item2Category}.\text{armorModifier}$$
   - **`ItemSlot.armorModifier` (`+0x14`)**: Chest (`1`), Legs (`2`) = **`1.25`**; Head (`3`), Shoulder (`4`), Shield (`43`), Gadget (`46`), WeaponAttachment (`57`), System (`58`), Implant (`60`) = **`1.00`**; Feet (`5`), Hands (`6`), WeaponPrimary (`20`) = **`0.75`**.
   - **`Item2Category.armorModifier` (`+0x20`)**: Light Armor (`ID 1`) = **`0.75`**, Medium Armor (`ID 2`) = **`1.00`**, Heavy Armor (`ID 3`) = **`1.25`**.
   - *Worked Example (`P = 50` Heavy Chestpiece)*: `1000.0 * 1.25 * 1.25 = 1,562.5` Armor.

2. **Innate Base Health on Armor (`FUN_14041e450`, `GF[67]`)** `[code][table]`:
   $$\text{armorBaseHealth}(P) = 60.0 \cdot P \times \text{ItemSlot}.\text{armorModifier}$$

3. **Shield Capacity & Modifiers (`FUN_14041d850`, `GF[548]`, `GF[1260]`, `GF[1261]`)** `[code][table]`:
   $$\text{baseShieldCapacity}(P) = 225.0 \cdot P \qquad (\text{at } P = 50:\; \mathbf{11,250}\text{; at } P = 100:\; \mathbf{22,500})$$
   `GF[1260]` (`f0=0.75, f1=1.25, f2=0.05, f3=0.25`) and `GF[1261]` (`i0=10000` ms, `i1=250` ms, `f0=0.25, f1=1.0`) parameterize low-capacity/fast-reboot (`0.75x`) vs. high-capacity/slow-reboot (`1.25x`) shield item variants: `GF[1260]` `f0..f1` is the capacity range and `f2..f3` the regeneration's, `GF[1261]` `f0..f1` the mitigation's and `i0..i1` the reboot time's (ms).

4. **Weapon Power (`FUN_14040df10`, `GF[1288]`, `GF[549]`, `GF[1265]`)** `[code][table]`:
   - Weapons (family 2) use `GF[1288]`: $132.0 \cdot P$ times the slot's `armorModifier` (`FUN_14040df10` reads no `weaponPowerModifier`) (`6,600` Assault/Support Rating = **`1,650` AP/SP** at $P = 50$; `13,200` Rating = **`3,300` AP/SP** at $P = 100$).
   - Armor and the other slots use `GF[549]`: $3.6 \cdot P$; `GF[1265]` (`f0=0.25, f1=0.01, f2=25.0, f3=25.0`) governs AP/SP/PvP weapon split.

### 2.3 Player Effective Item Level (`ItemSlot.itemLevelModifier`) `[table]`

Across equipped gear slots in `ItemSlot.tbl`, `itemLevelModifier` (`+0x18`) weights are:
- `WeaponPrimary` (`ID 20`): **`3.0`**
- Ten `1.0`-weight slots (`ArmorChest=1, ArmorLegs=2, ArmorHead=3, ArmorShoulder=4, ArmorFeet=5, ArmorHands=6, ArmorShields=43, ArmorWeaponAttachment=57, ArmorSystem=58, ArmorImplant=60`), while `WeaponTool=7`, `ArmorGadget=46`, `Bag=47`, and `ArmorAugment=59` have `itemLevelModifier = 0.0`.
  $$\text{playerAvgItemLevel} = \frac{\sum_{s} P_s \cdot \text{ItemSlot}[s].\text{itemLevelModifier}}{\sum_{s} \text{ItemSlot}[s].\text{itemLevelModifier}} = \frac{3 P_{\text{weapon}} + \sum_{10\text{ slots}} P_s}{13.0}$$

### 2.4 Rune Slots & Quality Multipliers (`ItemQuality.tbl`) `[table]`

| `ID` | Quality Name | `defaultRunes` (`+0x24`) | `maxRunes` (`+0x28`) | `runeCostMultiplier` (`+0x0c`) | `salvageCritChance` (`+0x04`) | `turninMultiplier` (`+0x08`) |
|---:|---|---:|---:|---:|---:|---:|
| `1` | Inferior (Grey) | `0` | `0` | `0.55` | `0.00` (`0%`) | `1.0` |
| `2` | Average (White) | `0` | `1` | `0.55` | `0.00` (`0%`) | `1.0` |
| `3` | Good (Green) | `1` | `2` | `0.65` | **`0.05` (`5%`)** | `1.0` |
| `4` | Excellent (Blue) | `2` | `3` | `0.75` | **`0.05` (`5%`)** | `1.0` |
| `5` | Superb (Purple) | `3` | `4` | `0.85` | **`0.05` (`5%`)** | `1.0` |
| `6` | Legendary (Orange) | `4` | `5` | `1.00` | **`0.05` (`5%`)** | `1.0` |
| `7` | Artifact (Pink) | `5` | `6` | `1.25` | **`0.05` (`5%`)** | `1.0` |

*(Note: `ItemSlot.glyphSlotBonus` adds `+1` rune slot bonus on `ArmorChest` (`1`), `ArmorHead` (`3`), and `WeaponPrimary` (`20`) where applicable.)*

---

## 3. Quest Cash Reward Formula `[code][table]`

`FUN_1405535d0` (called by `Quest:GetRewardData` `FUN_1405542b0`) computes the Credits (in Copper) awarded on quest completion:

1. **Explicit Override**: If `Quest2.reward_cashOverride` (`+0x44`) `>= 1`, return `Quest2.reward_cashOverride` directly.
2. **Power-Law Formula (`GameFormula[530]`, `Quest2Difficulty.tbl`)**:
   With `GameFormula[530].datafloat0` (`0x212`, `+0x18`) = **`1.93`**:
   $$\text{questCashCopper} = \left\lfloor \left(\text{float}(\text{Quest2.conLevel})\right)^{1.93} \times \text{Quest2Difficulty}[\text{diffId}].\text{cashRewardMultiplier} + 0.5 \right\rfloor$$

| `conLevel` | Breadcrumb (`diff 1`, `x1.0`) | Light (`diff 2`, `x2.5`) | Standard Solo (`diff 3`, `x10.0`) | 2+ Group (`diff 4`, `x15.0`) | 5+ Group (`diff 5`, `x25.0`) |
|---:|---:|---:|---:|---:|---:|
| **1** | `1`c | `3`c | `10`c | `15`c | `25`c |
| **5** | `22`c | `56`c | `2`s `23`c (`223`c) | `3`s `35`c (`335`c) | `5`s `58`c (`558`c) |
| **10** | `85`c | `2`s `13`c | `8`s `51`c (`851`c) | `12`s `77`c (`1,277`c) | `21`s `28`c (`2,128`c) |
| **20** | `3`s `24`c | `8`s `11`c | `32`s `43`c (`3,243`c) | `48`s `65`c (`4,865`c) | `81`s `08`c (`8,108`c) |
| **30** | `7`s `09`c | `17`s `73`c | `70`s `93`c (`7,093`c) | `1`g `06`s `40`c (`10,640`c) | `1`g `77`s `33`c (`17,733`c) |
| **40** | `12`s `36`c | `30`s `90`c | `1`g `23`s `59`c (`12,359`c) | `1`g `85`s `38`c (`18,538`c) | `3`g `08`s `97`c (`30,897`c) |
| **50** | `19`s `01`c | `47`s `53`c | `1`g `90`s `11`c (`19,011`c) | `2`g `85`s `17`c (`28,517`c) | `4`g `75`s `28`c (`47,528`c) |

---

## 4. Item Pricing, Vendor Turn-In, Durability, & Repair Cost `[code][table]`

### 4.1 Default Buy Price & Repair Base Value (`FUN_14041d200`, `FUN_14040bee0`, `FUN_14040d160`, `GF[1078]`) `[code][table]`

Unless `Item2` specifies an explicit buy-price override (`currencyAmount0` / `currencyTypeId0`), `FUN_14041d200` / `FUN_14040bee0` evaluates `GameFormula[1078]` (`0x436`: `datafloat02 = 7.5`, `datafloat03 = 2.0`), giving quadratic base price $7.5 \cdot P^2$ Copper. `FUN_14040d160` multiplies all three item-table vendor multipliers (`lines 237–240`) and unconditionally computes `repairBaseValue` (`powerBlock + 0x88`, `line 263`) in Credits via `FUN_14040bee0` even when `Item2` overrides vendor buy currency/amount (see [death-and-resurrection.md](death-and-resurrection.md) §7.5):
$$M_{\text{vendor}} = \text{Item2Type}.\text{vendorMultiplier} \times \text{Item2Family}.\text{vendorMultiplier} \times \text{Item2Category}.\text{vendorMultiplier}$$
$$\text{defaultBuyPriceCopper} = \text{repairBaseValueCopper} = \max\!\left(1,\; \left\lfloor 7.5 \cdot P^2 \times \max(1, \text{itemQualityId}) \times M_{\text{vendor}} \right\rfloor\right)$$
*(Note: for durable Armor/Weapons, `Item2Family` and `Item2Category` multipliers are `1.0`, while `Item2Type.vendorMultiplier` is `1.4` Primary Weapon, `1.25` Chest, `1.125` Legs, `1.0` Head, `0.875` Shoulder/Feet, and `0.75` Hands; in `Item2Family.tbl`, `ID 27` Runes/Decor = `0.05` and `ID 33` = `0.20`.)*

### 4.2 Default Sell Price (`FUN_14040bfb0`, `GF[1026]`) `[code][table]`

Unless overridden on `Item2`, `GameFormula[1026].datafloat0` (`0x402`, `+0x18`) = **`0.15`** (`15%` of buy price):
$$\text{defaultSellPriceCopper} = \max\!\left(1,\; \left\lfloor \text{defaultBuyPriceCopper} \times 0.15 \right\rfloor\right)$$

### 4.3 Max Durability (`FUN_1403b5400`, `GF[559]`) `[code][table]`

For **Armor (`item2FamilyId == 1`)** and **Weapon (`item2FamilyId == 2`)** items ONLY (all other item families return `0` durability):
$$\text{maxDurability} = P + \text{GameFormula}[559].\text{dataint01} = \mathbf{\text{effectiveItemLevel} + 20}$$
*(Examples: ilvl 10 -> `30` durability; ilvl 50 -> `70` durability; ilvl 100 -> `120` durability.)*

### 4.4 Repair Cost & Net Damaged Vendor Price (`FUN_1403b54a0`, `FUN_14041bcc0`, `GF[559]`) `[code][table]`

1. **Repair Cost (`FUN_1403b54a0`)**:
   With `GameFormula[559].datafloat03` (`0x22f`, `+0x24`) = **`0.25`** (`25%` of `repairBaseValue` to repair from `0` to full):
   $$\text{repairCostCopper} = \begin{cases} 0 & \text{if } \text{curDur} == \text{maxDur} \text{ or } \text{maxDur} == 0 \\[6pt] \left\lfloor 0.25 \times \dfrac{\text{maxDur} - \text{curDur}}{\text{maxDur}} \times \text{repairBaseValue} + 0.5 \right\rfloor & \text{otherwise} \end{cases}$$
   *(Note: guild repair perks or vendor faction discounts on the server may scale final settlement, while `FUN_1403b54a0` is what the client previews on item tooltips.)*

2. **Damaged Item Vendor Sell Value (`FUN_14041bcc0`)**:
   When selling a damaged item to a vendor, the client deducts its current repair cost from its turn-in value:
   $$\text{netVendorSellCopper} = \max\!\left(0,\; \left\lfloor \text{sellPriceCopper} \times M_{\text{turnin}} \right\rfloor - \text{repairCostCopper}\right)$$
   where $M_{\text{turnin}} = \text{Item2Family.turninMultiplier} \times \text{ItemQuality.turninMultiplier} \times \text{Item2Category.turninMultiplier}$ (`1.0` in Build 16042).

---

## 5. Salvaging, Loot Pinatas, & Premium Reward Modifiers `[code][table][lua]`

- **Salvaging (`ImprovedSalvage.lua`, `ItemQuality.tbl`, `Item2Family.tbl`) `[code][table][lua]`**:
  - An item is salvageable when its `Item2` / `Item2Family` flags permit salvage and the item is in the player's inventory.
  - `ItemQuality.salvageCritChance` (`+0x04`) is `0%` for Inferior/Average (`ID 1..2`) and **`5%` (`0.05`)** for Good through Artifact (`ID 3..7`).
- **Visual Ground Loot (`LootPinataInfo.tbl` & `LootSpell.tbl`, `FUN_1404422f0`) `[code][table]`**:
  - When the server sends [0x07F2 LootList](../protocol/0x07F2-LootList.md), `FUN_1403da850` matches `(item2Id, item2TypeId, item2CategoryId, item2FamilyId, virtualItemId, accountCurrencyTypeId)` against `LootPinataInfo.tbl` (indexed by `FUN_1404422f0`) to pick the 3D drop creature (`creature2IdChest`); `ItemQuality.visualEffectIdLoot` (`13824..13828, 36451`) is the coloured effect it holds. The order of the match and the rest of the drop's life are in [creature-presentation.md](creature-presentation.md) §5.3.
- **Signature / VIP Account Reward Modifiers (`RewardProperty.tbl`, `RewardPropertyPremiumModifier.tbl`) `[table]`**:
  - Delivered via [0x092C-RewardProperties.md](../protocol/0x092C-RewardProperties.md). Key Build 16042 `RewardPropertyPremiumModifier.tbl` rows for `premiumSystemEnum = 1` (Hybrid F2P), `tier = 1` (Signature):
    - `rewardPropertyId = 2` (`Currency` bonus on `data = 1 Credits, 2 Renown, 4 Crafting Vouchers, 5 Prestige, 6 Holiday, 7 Glory`): **`+25%` (`0.25`)**.
    - `rewardPropertyId = 7, data = 1` (Character XP): **`+25%` (`0.25`)**.
    - `rewardPropertyId = 7, data = 7` (Path XP): **`+50%` (`0.50`)**.
    - `rewardPropertyId = 9` (`RestXpAccrual` bonus): **`+50%` (`0.50`)**.
    - `rewardPropertyId = 10` (OmniBit drop/earn rate multiplier): **`1.0x`** Signature vs **`0.5x`** free tier.
    - `rewardPropertyId = 27` (`WakeHereCooldown` multiplier, rows `112..114, 120`): **`0.50x`** Signature vs **`1.0x`** free tier (`'Reduces the cooldown for Wake Here by 50%.'`, see [death-and-resurrection.md](death-and-resurrection.md)).

---

## 6. Server-Only Money & Loot Rules (`[unproven]`)

The following economy and loot generation rules exist **only on the server** and are marked **`[unproven]`**:

1. **Creature & Container Loot Tables**: Which `Item2` IDs, quantities, and drop probabilities roll when a `Creature2` dies or a world chest opens, and whether world-drop gear rolls random `ItemBudget`/`ItemStat` variants.
2. **Creature Cash Drop Formula**: How much raw Copper a killed humanoid/creature drops in `0x07F2 LootList` by creature level and `Creature2Difficulty`.
3. **Salvage Output Tables**: Which crafting materials (`Power Core`, `Cloth`, `Leather`, `Metal`, `Runic Flux`, rune fragments) and stack counts a normal vs. `5%`-crit salvage roll produces for a given `(item2CategoryId, tradeSkillId, effectiveItemLevel, itemQualityId)`.
4. **Durability Decay on Combat & Death**: `GameFormula[559]` contains three floats unread by the client — `datafloat0 = 0.015`, `datafloat01 = 0.01`, `datafloat02 = 0.0362` (`[table][candidate]` — candidate per-death `10%` or per-hit durability loss probabilities/rates), alongside `dataint0 = 5000`; exact server durability loss triggers are **`[unproven]`**.
5. **Group Loot RNG**: Uniform roll generation (`1..100`) for Need/Greed (`_LOOT-ROLLS.md`).
