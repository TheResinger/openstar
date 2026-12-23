---
opcode: 0x0106
name: GenericError
direction: S2C
client_functions:
  read: FUN_14008d560
  dispatcher: 0x1403ef16f
  handler: FUN_1403cc530
  uses: FUN_1403a6770 (the item operations' texts)
status: verified
date: 2026-11-19
---

# 0x0106 GenericError (S2C)

Displays one of the client's localized `EGenericError` messages by 8-bit code — used for refused vendor, inventory, mail, auction, instance, and general world requests `[code][lua]`.

**Where in the flow:** in world — server refusal of a player request `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | bits | `error` | `GameLib.CodeEnumGenericError` (`+0x00`, mapped to localized text IDs in `FUN_1403cc530`, e.g. `11` `Vendor_StackSize`, `13` `Vendor_SoldOut`, `14..25` `Vendor_*`, `26..30` `Item_*`, `55..59` `Vendor_*`, `76` `Faction_NotEnoughRep`, `84` `Item_NeedsRepair`; the whole switch is in "Texts" below) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403cc530` resolves `error` to its localized string (falling back to `"(Unlocalized) Unhandled EGenericError Code (n)"` for unmapped codes) and fires Apollo event `GenericError(eError, strMessage)` (`"iS"`) `[code]`.
- `FloatText` shows `strMessage` as a center-screen error floater except for vendor error codes (`5, 6, 11, 13..25, 55, 56, 58..62`), which the `Vendor` addon displays in its alert bar `[lua]`.

## Texts (`FUN_1403cc530`) `[code]`

`error` to the `LocalizedText` id of `strMessage`, with the names of `GameLib.CodeEnumGenericError` `[lua]`. A code outside
the table (so also 0) gives `(Unlocalized) Unhandled EGenericError Code (%d)`; the enum's names without a text are
0 `Ok`, 7 `Reserved02`, 8 `Reserved03`, 9 `Reserved04`, 55 `Vendor_CuratorOnlyBuysRelics`, 56 `Vendor_CannotBuyRelics`, 58 `Vendor_NoBuyer`, 59 `Vendor_NoVendor`, 60 `Vendor_Buyer_NoActionCC`, 61 `Vendor_Vendor_NoActionCC`, 62 `Vendor_Vendor_Disposition`, 73 `Conversion_BadConversionRec`, 74 `Conversion_CannotRemoveSource`, 75 `Conversion_CannotAddTarget`, 81 `UnlockItemFailed`, 83 `DisEmbark_PlayerNotInWorld`, 86 `Item_SlotDisabled`, 89 `Auction_NotReady`, 90 `Auction_CannotFillOrder`, 94 `Auction_TooManyOrders`, 95 `Auction_OrderTooBig`, 96 `Auction_NotFound`, 97 `Auction_BidTooLow`, 98 `Auction_OwnItem`, 99 `Auction_BidTooHigh`, 100 `Auction_AlreadyHasBid`, 101 `Mail_InvalidDeliverySpeed`, 113 `UNUSED113`, 119 `Mail_CannotReturn`, 120 `Mail_CannotMailSelf`, 123 `Auction_ItemAuctionDisabled`, 124 `Auction_CommodityDisabled`, 125 `Mail_CannotMailTrialAccount`, 126 `MissingEntitlement`, 134 `Mail_Squelched`, 146 `Auction_TooManyBids`, 147 `AccountItem_MaxEntitlementCount`, 155 `RewardTrack_Locked`, 161 `Mail_LevelRequirement`, 162 `Path_AlreadyUnlocked`, 163 `Path_InsufficientFunds`, 164 `PathChange_InsufficientFunds`, 165 `PathChange_NotUnlocked`, 166 `PathChange_OnCooldown`, 167 `PathChange_Requested`, 168 `PathUnlock_Requested`, 172 `InvalidGenericUnlock`, 173 `GenericUnlock_AlreadyUnlocked`.

| Code | Name | Text id |
|---|---|---|
| 1 | `Params` | 73727 |
| 2 | `PlayerBusy` | 73730 |
| 3 | `UnknownTargetUnit` | 73732 |
| 4 | `TargetFaction` | 73735 |
| 5 | `DbFailure` | 73736 |
| 6 | `Item_BadId` | 73737 |
| 11 | `Vendor_StackSize` | 73739 |
| 13 | `Vendor_SoldOut` | 73744 |
| 14 | `Vendor_UnknownItem` | none (empty) |
| 15 | `Vendor_FailedPreReq` | 73746 |
| 16 | `Vendor_NotAVendor` | 73747 |
| 17 | `Vendor_TooFar` | 73748 |
| 18 | `Vendor_BadItemRec` | 73749 |
| 19 | `Vendor_NotEnoughToFillQuantity` | 73750 |
| 20 | `Vendor_NotEnoughCash` | 73752 |
| 21 | `Vendor_UniqueConstraint` | 73753 |
| 22 | `Vendor_ItemLocked` | 73754 |
| 23 | `Vendor_IWontBuyThat` | 73755 |
| 24 | `Vendor_NoQuantity` | 73756 |
| 25 | `Vendor_BagIsNotEmpty` | 73800 |
| 26 | `Item_OverFlowChestCreated` | 73757 |
| 27 | `Item_InventoryFull` | 73760 |
| 28 | `Item_UnknownItem` | 73761 |
| 29 | `Item_QuestViolation` | 73763 |
| 30 | `Item_Unique` | 73767 |
| 31 | `Item_NotValidforSlot` | 73769 |
| 32 | `Item_Locked` | 73801 |
| 33 | `Item_AlreadyEquipped` | 73770 |
| 34 | `Item_NotEquipped` | 73771 |
| 35 | `Item_BagMustBeEmpty` | 73772 |
| 36 | `Item_CannotFindBag` | 73773 |
| 37 | `Item_BagToSmall` | 73774 |
| 38 | `Item_CantPutBagInItself` | 73775 |
| 39 | `Item_WrongRace` | 73778 |
| 40 | `Item_WrongClass` | 73779 |
| 41 | `Item_FailedProficiency` | 73780 |
| 42 | `Item_LevelToLow` | 73781 |
| 43 | `Embark_PlayerAlreadyinSeat` | 73804 |
| 44 | `Embark_PlayerUnableToEmbark` | 73805 |
| 45 | `Embark_InvalidVehicleUnit` | 73806 |
| 46 | `Embark_NoSplineForTaxi` | 73807 |
| 47 | `Embark_VehicleIsBroken` | 73808 |
| 48 | `Embark_InvalidSeat` | 73809 |
| 49 | `Embark_SeatTaken` | 73810 |
| 50 | `Embark_SeatEmpty` | 73811 |
| 51 | `Embark_NotInRange` | 73916 |
| 52 | `Embark_CannotDoWhileOnTaxi` | 73922 |
| 53 | `Mail_CannotFindPlayer` | 87983 |
| 54 | `Mail_FailedToCreate` | 87984 |
| 57 | `Player_CantDoWhileDead` | 520696 |
| 63 | `Player_CannotWhileInCombat` | 128963 |
| 64 | `Mail_Busy` | 178071 |
| 65 | `Mail_MailBoxOutOfRange` | 178067 |
| 66 | `Mail_NoAttachment` | 178070 |
| 67 | `Mail_InsufficientFunds` | 178065 |
| 68 | `Mail_InvalidInventorySlot` | 178074 |
| 69 | `Mail_UniqueExists` | 178069 |
| 70 | `Mail_CannotDelete` | 178073 |
| 71 | `Mail_DoesNotExist` | 178072 |
| 72 | `Item_CannotBeSalvaged` | 188102 |
| 76 | `Faction_NotEnoughRep` | 196206 |
| 77 | `Item_NoItems` | 408250 |
| 78 | `Craft_TierTooLow` | 708880 |
| 79 | `Craft_MissingMaterials` | 256617 |
| 80 | `Craft_IncompleteCircuit` | 708885 |
| 82 | `Craft_DuplicateChip` | 238300 |
| 84 | `Item_NeedsRepair` | 622329 |
| 85 | `Craft_TooManyAdditives` | 276783 |
| 87 | `Matching_NoRoleSelected` | 307716 |
| 88 | `Instance_NotFound` | 341308 |
| 91 | `Mail_CannotTransferItem` | 362049 |
| 92 | `Mail_InvalidText` | 362054 |
| 93 | `Mail_CanNotHaveCoDAndGift` | 362055 |
| 103 | `Housing_InvalidDecorPlacement` | 437058 |
| 110 | `Instance_LimitExceeded` | 455876 |
| 111 | `Craft_UnknownSchematic` | 708880 |
| 112 | `Craft_MicrochipInvalidSocket` | 708883 |
| 114 | `Craft_FailChanceTooHigh` | 708881 |
| 115 | `Instance_EncounterInProgress` | 501654 |
| 116 | `Instance_Full` | 501879 |
| 117 | `Housing_CrateFull` | 510893 |
| 118 | `TargetBusy` | 522087 |
| 121 | `Faction_AtMax` | 543521 |
| 122 | `Housing_MaxDecor` | 568247 |
| 127 | `Instance_TransferPending` | 584735 |
| 128 | `Instance_InvalidDestination` | 584737 |
| 129 | `Instance_NotInGroup` | 584738 |
| 130 | `Instance_DifferentSavedInstance` | 584740 |
| 131 | `Instance_InstanceInUse` | 584950 |
| 132 | `Item_WrongFaction` | 588745 |
| 133 | `Instance_WrongLevel` | 78723 |
| 135 | `LootForge_QualityMismatch` | 657175 |
| 136 | `LootForge_InvalidItem` | 657176 |
| 137 | `LootForge_CountMismatch` | 657177 |
| 138 | `LootForge_Invalid` | 657179 |
| 139 | `RewardTrack_CannotClaim` | 656690 |
| 140 | `RewardTrack_InvalidRewardChoice` | 659175 |
| 141 | `RewardTrack_InvalidTrackChoice` | 659183 |
| 142 | `RewardTrack_TrackNotActive` | 663181 |
| 143 | `RewardTrack_TrackAlreadyActive` | 659184 |
| 144 | `Item_EquipPrereqFailed` | 676466 |
| 145 | `Instance_PenaltyMap` | 682757 |
| 148 | `Item_BadParams` | 73737 |
| 149 | `Item_BadStaticData` | 73737 |
| 150 | `Craft_TooFar` | 73748 |
| 151 | `Craft_InvalidTier` | 73737 |
| 152 | `Craft_BadId` | 73737 |
| 153 | `Craft_BadParams` | 73737 |
| 154 | `Craft_InvalidPowerCore` | 708884 |
| 156 | `Item_CannotBeDeleted` | 731743 |
| 157 | `MTXChest_AlreadyOpened` | 733070 |
| 158 | `Mail_CannotSendAttachments` | none (empty) |
| 159 | `ExceedsMoneyTradeLimit` | 741974 |
| 174 | `Housing_CommunityMaxDecor` | 770463 |

**`FUN_1403a6770` has texts of its own.** The client's refused item moves (`FUN_1403c17d0`) and
[0x056A](0x056A-ItemOperationError.md) raise the same event through it: 27 gives 525407, 31 4005, 35 580431, 39 4001,
40 4002, 42 4003, 63 128963, 72 188102, 132 588746, 156 731743, and any other code 4000.

Openstar: `crates/lua/src/generic_error.rs`.

## Evidence

- Registry entry: opcode 262 (`struct_size = 4`, `read = FUN_14008d560`), from `FUN_14006c290` at `0x1400718d3` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400718d3`, `FUN_14008d560`, `FUN_1403ec6a0` at `0x1403ef16f`, `FUN_1403cc530`) matched the 8-bit `error` layout and `GenericError(eError, strMessage)` dispatch field-for-field. Promoted `status` from `derived` to `verified`.
