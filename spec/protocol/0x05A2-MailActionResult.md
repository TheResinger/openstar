---
opcode: 0x05A2
name: MailActionResult
direction: S2C
client_functions:
  read: FUN_14008e820
  dispatch: 0x1403ef18f (in FUN_1403ec6a0)
  handler: FUN_14062a230 (calls FUN_140430a40)
status: derived
date: 2026-11-18
---

# 0x05A2 MailActionResult (S2C)

Reports the outcome of a mail action—either surfacing a `GameLib.CodeEnumGenericError` modal via `"MailResult"` when `result != 0`, or confirming that a message's gift money or CoD fee has been settled (`action` `2` or `3` with `result == 0`).

**Where in the flow:** sent in reply to a failed mail C2S request ([0x0168](0x0168-MailSendRequest.md), [0x011E](0x011E-MailDeleteRequest.md), [0x0122](0x0122-MailMarkReadRequest.md), [0x0123](0x0123-MailPayCoDRequest.md), [0x0124](0x0124-MailReturnRequest.md), [0x0125](0x0125-MailTakeAllRequest.md), [0x0127](0x0127-MailTakeMoneyRequest.md)), and on successful [0x0127 MailTakeMoneyRequest](0x0127-MailTakeMoneyRequest.md), [0x0123 MailPayCoDRequest](0x0123-MailPayCoDRequest.md), or the money portion of [0x0125 MailTakeAllRequest](0x0125-MailTakeAllRequest.md). See [_MAIL.md](_MAIL.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `action` | mail operation code (`+0x00`): values **`2`** and **`3`** (`*msg - 2U < 2`) settle `monGift` / `monCod` when `result == 0`; all other values (`0, 1, 4, ...`) are ignored when `result == 0` |
| 1 | 64 | u64 | `mail_id` | target mail ID (`+0x08`; `0` for `0x0168` send errors where no inbox message exists) |
| 2 | 8 | u8 | `result` | `GameLib.CodeEnumGenericError` (`+0x10`): `0` = `Ok` (success); nonzero fires Apollo `"MailResult"(result)` |

Types: `u32` / `u64` / `u8` = 32/64/8-bit unsigned integers, LSB first in the stream. Total payload size is **104 bits** (`32 + 64 + 8`, struct size `0x18` bytes).

## Behaviour

- **Error branch (`result != 0`, `FUN_14062a230` at `0x14062a237..0x14062a256`):**
  - Regardless of `action` or `mail_id`, fires Apollo event **`"MailResult"(result)`** (`format "i"`).
  - `Mail:OnMailResult(eResult)` (`Mail.lua:458-510`) maps `21` `GameLib.CodeEnumGenericError` codes to localized error strings and opens the modal `ErrorMessage` window:
    - `27` `Item_InventoryFull`
    - `53` `Mail_CannotFindPlayer`
    - `54` `Mail_FailedToCreate`
    - `63` `Player_CannotWhileInCombat`
    - `64` `Mail_Busy`
    - `65` `Mail_MailBoxOutOfRange`
    - `66` `Mail_NoAttachment`
    - `67` `Mail_InsufficientFunds`
    - `68` `Mail_InvalidInventorySlot`
    - `69` `Mail_UniqueExists`
    - `70` `Mail_CannotDelete`
    - `71` `Mail_DoesNotExist`
    - `91` `Mail_CannotTransferItem`
    - `92` `Mail_InvalidText`
    - `93` `Mail_CanNotHaveCoDAndGift`
    - `119` `Mail_CannotReturn`
    - `120` `Mail_CannotMailSelf`
    - `126` `MissingEntitlement` (`GenericError_Mail_GuestAccount`)
    - `134` `Mail_Squelched`
    - `158` `Mail_CannotSendAttachments`
    - `161` `Mail_LevelRequirement`
    *(Codes outside `tMailResultError`, such as `101 Mail_InvalidDeliverySpeed`, `125 Mail_CannotMailTrialAccount`, or `159 ExceedsMoneyTradeLimit`, are silently ignored by `Mail:OnMailResult`—send [0x0106 GenericError](0x0106-GenericError.md) if HUD float-text is desired for those.)*
- **Success branch (`result == 0`, `FUN_14062a230` at `0x14062a257..0x14062a2a3`):**
  - Checks `*msg - 2U < 2` (`action == 2 || action == 3`):
    - Looks up `mail_id` in `CMailSystem` (`world + 0x6bc8`) via `FUN_140629af0`.
    - Sets `mail->flags |= 0x0A` (`0x02` `bIsRead` | `0x08` `!bIsReturnable`).
    - Clears **both** `mail->cod_amount` (`mail + 0x40 = 0`) and `mail->gift_amount` (`mail + 0x38 = 0`). *(Because a valid mail never has both `cod_amount > 0` and `gift_amount > 0`—code `93 Mail_CanNotHaveCoDAndGift`—zeroing both fields safely handles both `TakeMoney` and `PayCoD`.)*
    - Calls `FUN_140430a40(*(world + 0x7340), mail->mail_id)` to fire Apollo **`"RefreshMail"(strMailId)`**, updating the inbox row, hiding `CODFrame` if CoD was just paid, hiding `ReceiveTakeCashBtn` if gift cash was just taken, and clearing `Mail.strPendingCOD`.
  - Does **not** alter player wallet currency—always pair with the S2C player currency update packet!

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `Mail.lua`):** opcode `0x05A2` registration (`0x14007280f..0x14007283e`), 104-bit `{u32 action, u64 mail_id, u8 result}` layout (`FUN_14008e820`), handler `FUN_14062a230` (`result != 0` -> `"MailResult"`, `result == 0 && action in {2, 3}` -> `flags |= 0x0A`, `cod_amount = 0`, `gift_amount = 0`, `"RefreshMail"`), and the complete `Mail:OnMailResult` error table.
- **Unproven from client binary alone:** exact retail numbering of `action` values (`0, 1, 2, 3, ...`), including which of `2` vs `3` was `TakeMoney` (`0x0127`) vs `PayCoD` (`0x0123`), because `FUN_14062a230` branches solely on `*msg - 2U < 2` and executes identical logic for `2` and `3`.

## Evidence

- Registry entry: opcode 1442 (`0x14007280f..0x14007283e`).
- Dispatch entry: world dispatcher case 1442 (`0x1403ef18f` -> `FUN_14062a230`).
- Capture verification is pending.
