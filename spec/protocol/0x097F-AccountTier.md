---
opcode: 0x097F
name: AccountTier
direction: S2C
client_functions:
  read: FUN_140080920
  handler: FUN_140003fb0
  uses: FUN_140014f10, FUN_140003970, FUN_140003bd0, FUN_14000b690, FUN_140436310, FUN_1404367e0, FUN_1404369d0, FUN_140436aa0, FUN_140436ec0, FUN_1404e7af0, FUN_1404e7b30, FUN_1404e7b90, FUN_1404e7bd0, FUN_1404e7650, FUN_1404e7f60, FUN_140662110
status: derived
date: 2026-11-18
---

# 0x097F AccountTier (S2C)

Sets the account's active premium tier (`AccountItemLib.GetPremiumTier()`) in the persistent `AccountItemMgr` (`*(DAT_140c635f0 + 0x15d0) + 0x208`), synchronizes `DAT_140c658d0 + 0x08` (`FUN_1404369d0`), updates the local player unit's cached tier (`*(local_player + 0x1b2)`, `Unit:GetPremiumTier()`), and (in world) fires the Apollo `"PremiumTierChanged"` event.

**Where in the flow:** realm handshake / character select (pregame, **before** [0x0117 CharacterList](0x0117-CharacterList.md)), and live in world whenever the account's Signature / VIP tier changes. Routed at the top level of `FUN_140014f10` (`0x1400155a0`) before pregame/world state dispatchers, so it works identically in pregame and in world.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 5 | bits | `tier` | Unsigned 5-bit premium tier (`0..31` at `+0x00`); under NA/EU `Hybrid` (`CodeEnumPremiumSystem.Hybrid = 1`), `0` = Free and `1` = Signature (`GetPremiumTierMax() == 1`); under China `VIP` (`2`), `0..10` (`GetPremiumTierMax() == 10`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream.

## Behaviour

### 1. `PremiumSystem` (startup `-gmode`, local-only) vs `PremiumTier` (S2C `0x097F`)

- **`AccountItemLib.GetPremiumSystem()` (`FUN_1404e7af0`) is NOT set by any S2C message.**
  - In `FUN_14000b690` stage 1 (`0x14000b960..0x14000b98b`), client startup parses command-line switch `-gmode` via `FUN_1401a4720(client + 0x120, L"gmode", 2)`: if `< 2`, stores `0` or `1` at `*(int *)(DAT_140c635f0 + 0x1708)`, defaulting to **`0`** when `-gmode` is omitted (also echoed to the auth server in [0x0592 LoginRequest](0x0592-LoginRequest.md) `unknown_230` at `+0x230`).
  - In `FUN_14000b690` stage 3 (`0x14000d49c`), `FUN_1404367e0()` allocates `DAT_140c658c8` (`0x88` bytes) and calls `FUN_140436310(DAT_140c658c8, *(int *)(DAT_140c635f0 + 0x1708))`, populating `AccountItemLib.CodeEnumPremiumSystem` (`0x140c34c10`: `None = 0`, `Hybrid = 1`, `VIP = 2`):
    - **`gmode == 0` (standard NA/EU client):** `*DAT_140c658c8 = 1` (`Hybrid`), `*(int *)(DAT_140c658c8 + 0x04) = 1` (`GetPremiumTierMax() == 1`), `*(int *)(DAT_140c658c8 + 0x08) = 11` (`GetPremiumCurrency() == 11`).
    - **`gmode == 1` (China client):** `*DAT_140c658c8 = 2` (`VIP`), `*(int *)(DAT_140c658c8 + 0x04) = 10` (`GetPremiumTierMax() == 10`), `*(int *)(DAT_140c658c8 + 0x08) = 19` (`GetPremiumCurrency() == 19`).
  - No S2C handler in `WildStar64.exe` ever modifies `client + 0x1708` or `*DAT_140c658c8`. Although several stock UI addons (`Mail.lua:896`, `trading.lua:91`, `MarketplaceCommodity.lua:83`, `MarketplaceAuction.lua:238`) register `Apollo.RegisterEventHandler("PremiumSystemUpdate", ...)`, the string `"PremiumSystemUpdate"` does not exist anywhere in `WildStar64.exe`.
- **`AccountItemLib.GetPremiumTier()` (`FUN_1404e7b30` -> `FUN_140436ec0`) IS set by S2C `0x097F`:**
  - `FUN_140003fb0` case `0x097F` (`0x1400043b6..0x1400043cb`) writes `*(uint8_t *)(accountItemMgr + 0x208) = msg->tier` and calls `(*DAT_140c658d0)->vtable[0]()` (`FUN_1404369d0`).
  - Whenever `*(uint8_t *)(accountItemMgr + 0x208) != *(uint8_t *)(DAT_140c658d0 + 0x08)`, `FUN_1404369d0` copies the byte into `DAT_140c658d0 + 0x08` and, if `CWorld` (`DAT_140c65898`) is active:
    1. Writes `*(uint8_t *)(local_player + 0x1b2) = tier` when `*(world + 0x78) != 0` (`Unit:GetPremiumTier()`, `FUN_140662110`).
    2. Fires `PremiumTierChanged(ePremiumSystem, nTier)` on standard world addons (`*(world + 0x7340)`) and protected addons (`*(world + 0x7fe0)`).

### 2. Uninitialized `0xFF` (`255`) quirk before `0x097F` or `0x0968`

- `AccountItemMgr`'s constructor (`FUN_140003970` -> `FUN_140003bd0`) zeroes `*(uint8_t *)(mgr + 0x208) = 0`, **but** `FUN_1404367e0` initializes `*(uint8_t *)(DAT_140c658d0 + 0x08) = 0xFF` (`255`).
- `AccountItemLib.GetPremiumTier()` (`FUN_140436ec0`, `MOVZX EAX, byte ptr [RCX + 0x8]`) therefore returns **`255`** until `FUN_1404369d0` runs!
- `FUN_1404369d0` is invoked only by:
  1. **S2C `0x097F` (`AccountTier`)**,
  2. **S2C [0x0968 AccountEntitlements](0x0968-AccountEntitlements.md)** (which calls `(*DAT_140c658d0)->vtable[0]()` after loading entries—synchronizing `DAT_140c658d0 + 0x08` to `mgr + 0x208` even if `0x097F` was omitted, leaving `tier = 0`), or
  3. **`FUN_140436aa0` (`vtable+0x08`)** in world when `Entitlement` `22` (`Signature` under `Hybrid`) or `48` (`VIP Tier` under `VIP`) updates via `0x0968` / `0x0973` / `0x0918` (note: `FUN_140436aa0` only calls `FUN_1404369d0`, which still reads `mgr + 0x208`, so upgrading a live account from Free `0` to Signature `1` requires sending **`0x097F {tier = 1}`** alongside `{22, 1}`, not `{22, 1}` alone!).
- If neither `0x097F` nor `0x0968` has arrived when `CharacterSelect.lua` or world addons query `AccountItemLib.GetPremiumTier()`, `nTier == 255` causes `nTier == 0` checks (`CharacterSelect.lua:102` `bIsFreeTier`) to be `false` and `nTier > 0` checks (Signature UI badges/callouts) to be `true`. Always send `0x097F` (and `0x0968`) before `0x0117` at pregame.

### 3. Does `0x097F` populate live `RewardProperties`? — **No (`0x092C` is still required!)**

- `DAT_140c658c8` holds only the **static** per-tier reference tables (`AccountItemLib.GetStaticRewardPropertyForTier`, `FUN_1404e7650`, used for pregame character-slot math and Signature upsell comparison tooltips).
- Live gameplay gates in `CWorld` (`Item:IsAlwaysTradeable`, `SendMail` attachments, `BagWindow` right-click, `P2PTrading`, `GetNumBankBagSlots`, `GetNumInventoryBagSlots`, etc.) read **exclusively** from `world + 0x1c00`, populated only by S2C [0x092C RewardProperties](0x092C-RewardProperties.md). Changing `0x097F` never auto-populates `world + 0x1c00`; the server must send [0x092C RewardProperties](0x092C-RewardProperties.md) on every world entry (and whenever `tier` changes live).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `RewardPropertyPremiumModifier.tbl`, and stock UI Lua):** S2C registration (`0x14006dfc3..0x14006dfef`), 5-bit wire layout (`FUN_140080920`), top-level pregame+world dispatch (`FUN_140014f10` -> `FUN_140003fb0`), `DAT_140c658d0 + 0x08` `0xFF` initialization (`FUN_1404367e0`) and sync (`FUN_1404369d0`), `-gmode` startup `PremiumSystem` selection (`FUN_14000b690` -> `FUN_140436310`), and absence of `"PremiumSystemUpdate"` in `WildStar64.exe`.
- **Unproven from client binary alone:** none for `0x097F` itself (capture verification pending).

## Evidence

- Registry entry: opcode 2431 (`0x14006dfc3..0x14006dfef`).
- Capture verification is pending.
