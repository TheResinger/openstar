# Mail System

Derived 2026-11-18 from `WildStar64.exe` through the read-only Ghidra project, client `.tbl` tables (`Creature2.tbl`, `GameFormula.tbl`, `RewardProperty.tbl`, `RewardPropertyPremiumModifier.tbl`, `Item2.tbl`), and stock UI (`UI/Mail/Mail.lua`, `UI/MailForms/MailForms.xml`, `UI/InterfaceMenuList/InterfaceMenuList.lua`).

---

## 1. Message Map

Mail uses **13 dedicated world opcodes** (`8` C2S + `5` S2C), together with the shared world-unit, interaction, reward-property, inventory, currency, and character-identity messages:

| Opcode | Dir | Spec | Role in mail |
|---|---|---|---|
| `0x0262` | S2C | [0x0262-RegisterWorldUnit.md](0x0262-RegisterWorldUnit.md) | Spawns Mailbox props/units (`Creature2.CreationTypeEnum == 12`). |
| `0x092C` | S2C | [0x092C-RewardProperties.md](0x092C-RewardProperties.md) | **Required** on every world entry: sets `RewardProperty` `14` (`Trading = 1`, `object_id = 0`) and `12` (`TradeskillMatTrading = 1`, `object_id = 0`) in `world + 0x1c00`, checked by `Item:IsAlwaysTradeable` (`FUN_14056a2b0`), `BagWindow` right-click (`FUN_1406d34c0`), and `SendMail` (`FUN_14062a5f0`). |
| `0x07EA` | C2S | [0x07EA-SetInteraction.md](0x07EA-SetInteraction.md) | Clicking a Mailbox within `6.0` m sends `{unit_id, 0x44}` (fires `"MailBoxActivate"`, enables `BagWindow` right-click item attachment); closing via UI `X` / `Event_CancelMail` or walking `> 6.0` m sends `{0, 0x65}`. |
| `0x0237` | S2C | [0x0237-InteractionClose.md](0x0237-InteractionClose.md) | Server-forced interaction close (`{unit_id}`); fires `"MailBoxDeactivate"` without echoing `0x07EA`. |
| **`0x05A3`** | **S2C** | [0x05A3-MailMessages.md](0x05A3-MailMessages.md) | **Inbox sync & new-mail push** (`{bool is_new_mail, u32 count, MailHeaderRecord[count]}`); mail is **not** inside `0x025E`. |
| **`0x0168`** | **C2S** | [0x0168-MailSendRequest.md](0x0168-MailSendRequest.md) | **Send mail** (text, `monGift`, or `1..10` item attachments + `monGift`/`monCoD`, `2`-bit `delivery_speed`, `u32 mailbox_unit_id`, `u64[10] attachment_item_guids`). |
| **`0x0122`** | **C2S** | [0x0122-MailMarkReadRequest.md](0x0122-MailMarkReadRequest.md) | **Mark one or more messages read** (`{u32 count, u64[count] mail_ids}`); client sets `flags \|= 0x02` and fires `"MailRead"` locally before sending. |
| **`0x0126`** | **C2S** | [0x0126-MailTakeAttachmentRequest.md](0x0126-MailTakeAttachmentRequest.md) | **Take single item attachment** (`{u64 mail_id, u32 attachment_index (0..9), u32 mailbox_unit_id}`). |
| **`0x05A8`** | **S2C** | [0x05A8-MailTakeAttachmentResult.md](0x05A8-MailTakeAttachmentResult.md) | **Single-attachment removal result** (`{u64 mail_id, u8 result, u32 attachment_index}`); compacts `mail->attachments`, sets `flags \|= 0x0A`, and fires `"RefreshMail"` (or `"MailResult"` if `result != 0`). |
| **`0x0127`** | **C2S** | [0x0127-MailTakeMoneyRequest.md](0x0127-MailTakeMoneyRequest.md) | **Take gift currency** (`{u64 mail_id, u32 mailbox_unit_id}`). |
| **`0x0123`** | **C2S** | [0x0123-MailPayCoDRequest.md](0x0123-MailPayCoDRequest.md) | **Accept & pay CoD** (`{u64 mail_id, u32 mailbox_unit_id}`); unlocks CoD item attachments. |
| **`0x0125`** | **C2S** | [0x0125-MailTakeAllRequest.md](0x0125-MailTakeAllRequest.md) | **Take all attachments & gift cash** from one or more messages (`{u32 count, u64[count] mail_ids, u32 mailbox_unit_id}`). |
| **`0x05A2`** | **S2C** | [0x05A2-MailActionResult.md](0x05A2-MailActionResult.md) | **Mail error or money/CoD settlement** (`{u32 action, u64 mail_id, u8 result}`): `result != 0` fires `"MailResult"`; `result == 0 && action in {2, 3}` zeroes `monGift` & `monCod`, sets `flags \|= 0x0A`, and fires `"RefreshMail"`. |
| **`0x0124`** | **C2S** | [0x0124-MailReturnRequest.md](0x0124-MailReturnRequest.md) | **Return to sender / Reject CoD** (`{u64 mail_id}`); allowed anywhere when `(flags & 0x08) == 0`. |
| **`0x011E`** | **C2S** | [0x011E-MailDeleteRequest.md](0x011E-MailDeleteRequest.md) | **Delete one or more messages** (`{u32 count, u64[count] mail_ids}`); allowed anywhere when empty of items/money/CoD. |
| **`0x05A7`** | **S2C** | [0x05A7-MailUnavailable.md](0x05A7-MailUnavailable.md) | **Remove message from inbox** (`{u64 mail_id}`) after delete (`0x011E`), return (`0x0124`), or server-side expiry; fires `"UnavailableMail"`. |
| **`0x0566`** | **S2C** | [0x0566-MailItemDeprecationAlert.md](0x0566-MailItemDeprecationAlert.md) | **Item-deprecation mail alert** (`{u32 count, u64[count] mail_ids}`); fires `"ItemDeprecationAlert"`. |
| `0x0111` / `0x017F` | S2C | [0x0111-ItemAdd.md](0x0111-ItemAdd.md), [0x017F-ItemStackCount.md](0x017F-ItemStackCount.md) | Adds taken mail attachments into inventory (`location = 1`, `reason = 20` `Item.CodeEnumItemUpdateReason.Mail`). |
| `0x0148` | S2C | [0x0148-ItemRemove.md](0x0148-ItemRemove.md) | Removes mailed item attachments from the sender's inventory (`reason = 20` `Mail`). |

---

## 2. Mailbox Units, Proximity (`world + 0x6bc8`), & Interaction (`0x07EA` `0x44`)

### 2.1 How a world unit becomes a Mailbox (`Creature2.CreationTypeEnum == 12`)

Unlike Bankers (`0x42` / `0x43`, which test `Creature2.activationFlags` bits), Mailboxes are identified solely by **`Creature2.tbl` `CreationTypeEnum == 12` (`0x0C`)**:
- `*(int *)(creature2_row + 0x04) == 0x0c` (copied to `*(int *)(unit + 0x80)` on unit creation).
- Per-unit activation evaluator `FUN_140479560`:
  ```c
  if (*(int *)(unit->pCreature2 + 4) == 0xc) {
    *(uint8_t *)(unit + 0x2c34) = 1; // enables activation entry 0x44 ("Mail")
  }
  ```
- Verified across all **37** `CreationTypeEnum == 12` rows in `Creature2.tbl`, including `10956` (`Mailbox - Exile - Generic Global Mailbox`), `12889` (`Mailbox - Dominion - Generic Global Mailbox`), `40836` (`Mailbox - Neutral - Generic Global Mailbox`), `18829` / `59636..59639` (Settler Improvement Mailboxes), `35185` / `35188..35191` (Housing Active Prop Mailboxes), and zone tract mailboxes.
- Requires **no** `0x0262` extra flags; any alive, interactable, non-hostile (`FUN_14045a950 >= 1`: Neutral `1` or Friendly `2`) `0x0262` unit with `CreationTypeEnum == 12` gets overhead `UI\Interface\Overheads\UI_CRB_Overhead_A_Mailbox.M3` and activation `0x44`.

### 2.2 Two distinct client mailbox mechanisms (`6.0` m interaction vs `20.0` m proximity!)

A crucial distinction in `WildStar64.exe` that server builders must get right:

1. **Direct click / `0x07EA` interaction (`world + 0x6640`, `world + 0x6644 = 0x44`, `6.0` m):**
   - Activation entry `0x44` (`"Mail"`, `@0x140c49470`): flags `0x01010100` (`+0x09 = 1` auto-walk into range on click, `+0x0a = 0` disallow hostile, `+0x0b = 1` overhead model), range **`6.0` m** (`0x40c00000`), `LocalizedText` `0x40a48` (`264776`), handler `FUN_14039d5a0` -> `FUN_1403a71f0(world, unit_id, 0x44, 1)`.
   - Sends **C2S `0x07EA {unit_id, 0x44}`** and immediately fires `"MailBoxActivate"` locally (`Mail.lua:202` opens `MailForm` without waiting for any S2C reply).
   - **Idempotency quirk (`FUN_1403a71f0` & `Esc` close):** `case 0x44` is **omitted** from `FUN_1403a71f0`'s duplicate-pair suppression `switch` (`0x1403a72ab`), AND pressing `Esc` on `MailForm` (`Escapable="1"`) invokes `OnMainMailWindowClosed` (`Mail.lua:176`) without calling `Event_CancelMail()` (`FUN_14042f350`), leaving `(world + 0x6640, world + 0x6644) == (unit_id, 0x44)`. Clicking the same mailbox again re-sends `0x07EA {unit_id, 0x44}` and fires `"MailBoxActivate"`. **Server rule:** treat repeated `0x07EA {unit_id, 0x44}` idempotently!
   - **Closing `0x44`:** clicking `MailForm`'s `X` button (`ToggleWindow` -> `CloseMailWindow` -> `Event_CancelMail` `FUN_14042f350`), walking `> 6.0` m away (`FUN_1403e85d0`), or death sends `0x07EA {0, 0x65}` and fires `"MailBoxDeactivate"` (note: `"MailBoxDeactivate"` does **not** close `MailForm`—`Mail.lua:206` merely updates `ComposeMessage` controls so the player can keep reading text mail while walking away!).
   - **`BagWindow` right-click attachment (`FUN_1406d34c0` at `0x1406d3a1f..0x1406d3b20`):** right-clicking an inventory item emits `"MailAddAttachment"(packedLoc)` **only** while `*(world + 0x6644) == 0x44` AND `FUN_1403a6930(world) != 0` (`RewardProperty` `14` `Trading`).

2. **Per-tick nearest-mailbox proximity (`world + 0x6bc8`, `world + 0x6bcc`, `20.0` m):**
   - Users can open `MailForm` anywhere in the world via the HUD `InterfaceMenuList` button or keybind (`ToggleMailWindow`) **without ever clicking a mailbox or sending `0x07EA`**.
   - Every world tick in `FUN_1403e85d0` (`0x1403e8cfc..0x1403e8d03`), `CWorld` resets `*(uint32_t *)(world + 0x6bc8) = 0` and `*(float *)(world + 0x6bcc) = +inf` (`0x7f800000`).
   - During per-unit update `FUN_14045a640 -> FUN_14062a160`, every world unit with `*(int *)(unit + 0x80) == 0x0c` (`CreationTypeEnum == 12`) and non-hostile disposition (`FUN_14045a950(unit, player_id) > 0`) has its **bounding-radius-adjusted 3D distance** measured via `FUN_14062b670`:
     ```text
     edge_dist = max(0.0f, distance_3d(player, mailbox) - mailbox_radius - player_radius)
     ```
   - `FUN_14062a160`, `MailSystemLib.AtMailbox()` (`FUN_1406b4da0 -> FUN_1406b4cf0`), and `SendMail` (`FUN_14062a5f0`) all compare `edge_dist <= GameFormula[237].datafloat0`:
     - **`GameFormula.tbl` row `237` (`0xED`) has `datafloat0 = 20.0f` m**!
   - The closest qualifying mailbox within `20.0` m wins and is stored at `*(uint32_t *)(world + 0x6bc8)` (`mailbox_unit_id`) and `*(float *)(world + 0x6bcc)` (`edge_dist`).
   - **Critical server rule:** `0x0168` (`SendMail`), `0x0123` (`PayCoD`), `0x0125` (`TakeAll`), `0x0126` (`TakeAttachment`), and `0x0127` (`TakeMoney`) **never require an active `0x07EA` `0x44` interaction**! Validate mailbox proximity (`<= 20.0` m edge-to-edge against a spawned, non-hostile `CreationTypeEnum == 12` unit) directly when handling those messages!

---

## 3. `CMailSystem` Inbox Cache, World-Entry Sync, & Message Representation

### 3.1 `CMailSystem` memory layout (`world + 0x6bc8`)

Initialized in `CWorld::CWorld` (`FUN_1403e1400` at `0x1403e1c2a..0x1403e1c84`) and cleaned up in `FUN_140629a70`:

| Offset (`CMailSystem` / `CWorld`) | Type | Meaning |
|---|---|---|
| `+0x00` (`world + 0x6bc8`) | `u32` | Nearest in-range Mailbox `unit_id` this tick (`0` if none within `20.0` m). |
| `+0x04` (`world + 0x6bcc`) | `f32` | Edge-to-edge distance in meters to `*(world + 0x6bc8)` (`+inf` if none). |
| `+0x08` (`world + 0x6bd0`) | `u32` | Rate-limiter window start tick (`initialized to now - 51000`). |
| `+0x0c` (`world + 0x6bd4`) | `u32` | Rate-limiter burst counter (`0..51`). |
| `+0x10` (`world + 0x6bd8`) | `u32` | Rate-limiter full-reset window = `0xC738` (`51,000` ms). |
| `+0x14` (`world + 0x6bdc`) | `u32` | Rate-limiter max burst = `0x33` (`51` actions; overflow emits `"MailResult"` `64 Mail_Busy`). |
| `+0x18` (`world + 0x6be0`) | `u32` | Rate-limiter replenish step = `0x3E8` (`1,000` ms). |
| `+0x20` (`world + 0x6be8`) | `CMailMessage **` | Inbox array sorted in **descending** `u64 mail_id` order (`FUN_140629a50`, binary search `FUN_140629af0`). |
| `+0x28` (`world + 0x6bf0`) | `u64` | Current inbox message count (`GetInbox` `FUN_1406b45e0`, `IsThereUnreadMail` `FUN_1406b4c70`). |
| `+0x30` (`world + 0x6bf8`) | `u64` | Most recently inserted unread `mail_id` (used by `FUN_140430650` to fire `"AlertMailInfo"`). |
| `+0x38` (`world + 0x6c00`) | `u64 *` | Pending [0x0566](0x0566-MailItemDeprecationAlert.md) `mail_ids` awaiting `0x05A3` arrival (`count` at `+0x40`). |

### 3.2 World-entry load & new-mail delivery ([0x05A3 MailMessages](0x05A3-MailMessages.md))

- Mail is **not** carried in [0x025E CharacterInitialize](0x025E-CharacterInitialize.md), and there is **no** C2S "ListMail" request when clicking a mailbox—`Mail:PopulateList()` (`Mail.lua:265`) simply reads `MailSystemLib.GetInbox()` (`world + 0x6be8`) locally!
- **Server world-entry rule:** during world entry (if the character has `>= 1` inbox messages), send **S2C `0x05A3 {is_new_mail = false, count, messages}`** so the HUD unread badge (`InterfaceMenuList_AlertAddOn`) and remotely opened `MailForm` work immediately upon login.
- **Live delivery rule:** whenever a new mail arrives for an online character, send **S2C `0x05A3 {is_new_mail = true, count = 1, messages = [record]}`** (plays `PlayUINewMailReceivedSFX`, updates badge/list, and fires `"AlertMailInfo"`).
- **Insert-only cache rule:** `FUN_140629c20` skips any `MailHeaderRecord` whose `mail_id` already exists in `world + 0x6be8`. Never re-send `0x05A3` with an existing `mail_id` to mutate state; use `0x05A2`, `0x05A8`, or `0x05A7` instead.
- **`mail_id` convention:** nonzero `u64` (`0` is treated as null). `FUN_1404200d0` reveals retail's high-byte GUID tag for mail: `0x0500000000000000ULL | u32_id`.

### 3.3 `MailHeaderRecord` fields, `EmailType`, `flags`, & `expiration_days` (`FUN_1406b33f0`)

- **`sender_type` (`MailSystemLib.EmailType_*`, `FUN_1406b5f60`):**
  - `0` = `EmailType_Character` (player mail: PC icon, allows `Reply` and `ReportSpam` when `bIsReturnable`).
  - `1` = `EmailType_Creature` (NPC / quest / path / world system mail: NPC icon).
  - `2` = `EmailType_GMMail` (Customer Support / GM mail: GM icon, sorted above all non-GM mail in `Mail.SortMailItems`).
  - `4` = `EmailType_CommodityAuction` (Commodity Exchange mail; note `3` is unused).
  - `5` = `EmailType_ItemAuction` (Item Auction House mail).
- **`flags` (`u32` at `+0x44` -> `mail + 0x4c`):**
  - **`0x02` (`bIsRead`, bit 1):** `0` = unread (`IsThereUnreadMail` returns `true`), `1` = read.
  - **`0x04` (`bIsSaved`, bit 2):** exposed as `tMessageInfo.bIsSaved`.
  - **`0x08` (`NotReturnable`, bit 3 — INVERTED!):** `bIsReturnable = ~(flags >> 3) & 1` (`FUN_1406b33f0` line 2291).
    - **`0` (`flags & 0x08 == 0`):** returnable (fresh player-to-player mail).
    - **`1` (`flags & 0x08 != 0`):** **not** returnable (`ReturnToSender` `FUN_14062acc0` blocks with `119 Mail_CannotReturn`). **Must** be set (`0x08`) on all NPC (`1`), GM (`2`), Auction (`4`, `5`), Store-gift, **already-returned** player mails, and any player mail whose money/CoD/attachments have been touched (`0x05A2` and `0x05A8` both OR `0x0A` into `flags`!).
  - **`0x20` (`bNoExpiry`, bit 5):** `1` hides the expiration timer (`DateText = ""`).
  - **`0x40` (`bIsGift`, bit 6):** `1` displays `Icon_Windows_UI_NewGift` even after reading.
- **`expiration_days` (`f32` at `+0x40`):**
  - **IEEE 754 `float` days remaining** (e.g. `30.0f` for a fresh 30-day mail; `Mail.lua:637-656` colors `< 16.0` days yellow, `< 11.0` days red, `< 1.0` day in hours/minutes, `< 0.0` `"Expired"`).
  - Converted on receipt to a local Windows `FILETIME` deadline at `mail + 0x70` via `FUN_1401e82f0` (`now_filetime + days * 864,000,000,000`), and read back via `FUN_1401e83a0` so no server/client clock sync is needed.
- **Sender name & text resolution (`FUN_1406b33f0`, `FUN_1406b1300`, `FUN_14062a080`):**
  - If `sender_identity` (`14`-bit `realm_id`, `u64 character_id`) are both nonzero, `FUN_1406b33f0` queries `FUN_1403f82f0` with async callback `FUN_14062a080` (which fires `"RefreshMail"` once resolved). Otherwise, if `sender_creature_id != 0`, resolves `Creature2.localizedTextIdName`; else `LocalizedText` `108` (`"Unknown"`).
  - If `subject_text_id != 0`, `strSubject` comes from `LocalizedText.tbl`; else literal `subject`.
  - If `body_text_id != 0`, `FUN_1406b1300` formats `LocalizedText(body_text_id)` (plain if `body == ""`, or parameterized by `template_type` if `body != ""`) into both `strBody` and `strBodyAML`; else literal `body`.

---

## 4. Composing & Sending Mail ([0x0168 MailSendRequest](0x0168-MailSendRequest.md))

### 4.1 Limits & economy gates (Mail attachments & Player Trading)
- **Character limits (`MailSystemLib`):** `Name` = `32` (`FUN_1406b4e80`), `Realm` = `50` (`FUN_1406b4eb0`), `Subject` = `49` (`FUN_1406b4f10`), `Message` = `499` (`FUN_1406b4ee0`, clamped to `498` in `Mail.lua:1243`), `AttachmentMaxCount` = `10` (`FUN_1406b4f40`).
- **Why `Mail.lua:1483` (`GetPremiumSystem() == Hybrid`) passes locally while C++ still blocks attachments without `0x092C`:**
  - `AccountItemLib.GetPremiumSystem()` (`FUN_1404e7af0`) is **not** set by any S2C packet: `FUN_14000b690` -> `FUN_1404367e0` -> `FUN_140436310` sets `*DAT_140c658c8 = 1` (`CodeEnumPremiumSystem.Hybrid`) at client startup whenever CLI `-gmode` is omitted (`0`; `-gmode 1` selects China `VIP = 2`). Only `AccountItemLib.GetPremiumTier()` is network-driven via [0x097F AccountTier](0x097F-AccountTier.md) (`0` = Free, `1` = Signature).
  - Consequently, `Mail.lua:1483` (`self.bCanTrade = GetPremiumSystem() == Hybrid or GetPlayerRewardProperty(Trading).nValue ~= 0`) is already `true` on standard clients and hides `wndAttachmentBlocker` when at a mailbox (`<= 20.0` m).
  - **C++ ignores `GetPremiumSystem()`** and gates item attachment and trading strictly on `world + 0x1c00` ([0x092C RewardProperties](0x092C-RewardProperties.md), `value_type = 1` `Discrete`, `object_id = 0`):
    1. **`Item:IsAlwaysTradeable()` / `Item:IsTradeableTo(unit)` (`FUN_14056a2b0`):** returns `false` for **all** non-account-bound items unless **`RewardProperty` `14` (`Trading`) != `0`** (`FUN_1403a6930`, `RewardPropertyPremiumModifier.tbl` row `60` = `1`), AND for tradeskill crafting materials (`*(int *)(item2_row + 0x1c8) != 0`) also requires **`RewardProperty` `12` (`TradeskillMatTrading`) != `0`** (`FUN_1403a69b0`, row `24` = `1`). Without `{14, 0, 1, 1}` (and `{12, 0, 1, 1}` for mats), `Mail.lua:1034, 1054, 1103` drag-and-drop rejects items with `91 Mail_CannotTransferItem`!
    2. **`BagWindow` right-click (`FUN_1406d34c0` at `0x1406d3a2d`):** silently does nothing on right-click unless `*(world + 0x6644) == 0x44` AND `RewardProperty` `14` (`Trading`) != `0`.
    3. **`SendMail` with `>= 1` attachments (`FUN_14062a5f0` at `0x14062a6bb`):** aborts sending `0x0168` and fires `"MailResult"` `158` (`Mail_CannotSendAttachments`) unless `RewardProperty` `14` (`Trading`) != `0` (even for same-account `IsAccountTradeable()` items).
    4. **Player-to-Player Trading (`trading.lua:350` + `P2PTrading` `FUN_14074acc0` / `FUN_1403a6a40` / `FUN_14074ae30`):** requires **both** [0x0968 AccountEntitlements](0x0968-AccountEntitlements.md) **`{15, 1}` (`EconomyParticipation`)** in Lua and [0x092C RewardProperties](0x092C-RewardProperties.md) **`{14, 0, 1, 1}` (`Trading`)** in C++ (plus `{12, 0, 1, 1}` for crafting mats, and `RewardProperty` `20` `MoneyTradeLimit` **omitted or `0`** so cash trades are uncapped).
- **Soulbound vs Account-Bound items (`FUN_14062a5f0`):**
  - Soulbound items (`!IsAlwaysTradeable() && !IsAccountTradeable()`) cannot be attached (`91 Mail_CannotTransferItem`).
  - Account-bound items (`IsAccountTradeable()`) are allowed **only** when `recipient_name` belongs to another character on the **same account** (`DAT_140c635f0 + 0x1748` character list check -> `vtable + 0x68`; else `158 Mail_CannotSendAttachments`).

### 4.2 Postage & delivery speed table (`GameFormula.tbl` rows `860..863`, `FUN_1403e0370` + `FUN_1403e0630`)

| Case (`k` = item attachment count) | `delivery_speed` | `GameFormula` row | Postage in copper (`Money` type `1`) | Delivery delay (`datafloat0` days) |
|---|---|---|---|---|
| **`k == 0`** (text-only or gold-only) | any (`0..2`) | **`860` (`0x35C`)** | **`50`** (`50c`) | **`0.0` days (Instant)** |
| **`k >= 1`** | **`0` (`Instant`)** | **`861` (`0x35D`)** | **`1000 + sum_i int(float(item_i_credit_sell_price) * 0.0625f)`** (`10s` + 6.25% of each attached item's unit Credit vendor sell value) | **`0.0` days (Instant)** |
| **`k >= 1`** | **`1` (`Hour`)** | **`862` (`0x35E`)** | **`100 + 200 * k`** (`1s` + `2s` per item) | **`0.0416667` days (`1` hour)** |
| **`k >= 1`** | **`2` (`Day`)** | **`863` (`0x35F`)** | **`50 + 50 * k`** (`50c` + `50c` per item) | **`1.0` day (`24` hours)** |

### 4.3 Critical `mailbox_unit_id == 0` quirk on gold-only mail (`FUN_1406cc110` -> `FUN_14062a4c0`)
- `ActionConfirmButton` (`FUN_1406cc110` / `FUN_140517890`) branches on **`item_attachment_count == 0`**, calling `FUN_14062a4c0` whenever 0 items are attached—**even when `gift_amount > 0`**!
- Because `FUN_14062a4c0` zeroes `local_c8` and never writes `*(world + 0x6bc8)` into `+0x34`, **gold-only mails arrive on the wire with `mailbox_unit_id == 0`**.
- **Server rule:**
  - When `k == 0 && gift_amount == 0 && cod_amount == 0`: allow from anywhere in the world (no mailbox required).
  - When `k == 0 && gift_amount > 0`: check on the server that the player is within `20.0` m of **any** valid `CreationTypeEnum == 12` Mailbox unit on their map (do **not** require `msg.mailbox_unit_id != 0`!).
  - When `k >= 1`: verify `msg.mailbox_unit_id` is a valid non-hostile `CreationTypeEnum == 12` Mailbox within `20.0` m (`65 Mail_MailBoxOutOfRange`).

---

## 5. Inbox Operations & Expiry Lifecycle

1. **Read (`0x0122`):** client sets `flags |= 0x02` and emits `"MailRead"` locally before sending `0x0122`; server persists `flags |= 0x02` silently (no S2C needed).
2. **Take Gift Money (`0x0127`):** requires `<= 20.0` m mailbox proximity (`65` if away; note `Mail.lua:1670` leaves `ReceiveTakeCashBtn` clickable away from mailboxes!). Server grants `gift_amount` (currency update), zeroes `gift_amount`, sets `flags |= 0x0A`, and sends **`0x05A2 {action = 2 (or 3), mail_id, result = 0}`**.
3. **Pay CoD (`0x0123`) vs Reject CoD (`0x0124`):**
   - **Accept (`0x0123`):** requires `<= 20.0` m mailbox proximity and `>= cod_amount` Credits. Server deducts `cod_amount` (currency update), mails `cod_amount` to the seller (`flags |= 0x08` `NotReturnable`), zeroes `cod_amount` and sets `flags |= 0x0A` on the buyer's mail, and sends **`0x05A2 {action = 2 (or 3), mail_id, result = 0}`**, lifting `CODFrame` so the buyer can take the unlocked attachments.
   - **Reject (`0x0124`):** `OnRejectCODBtn` calls `ReturnToSender()` (`0x0124`), working from anywhere without a mailbox.
4. **Take Single Attachment (`0x0126`):** `attachment_index` is **0-based** (`0..9`). Requires `<= 20.0` m mailbox proximity, `cod_amount == 0`, and free inventory space (`27 Item_InventoryFull`). Server adds item to `location = 1` via **`0x0111` / `0x017F` (`reason = 20` `Mail`)**, compacts its attachment list, sets `flags |= 0x0A`, and sends **`0x05A8 {mail_id, result = 0, attachment_index}`**.
5. **Take All (`0x0125`):**
   - **Unpaid CoD guard:** `Mail.lua:545` enables bulk `TakeBtn` without filtering out `monCod > 0`; the server **must** skip/ignore unpaid CoD mails in `0x0125`!
   - Claims `monGift` (sending currency update + `0x05A2 {action = 2|3, mail_id, result = 0}`) and claims each item attachment (sending `0x0111`/`0x017F` + `0x05A8`).
   - **Compaction order:** because `FUN_14079fe80` erases `attachments[attachment_index]` and shifts subsequent elements down on every `0x05A8`, emit multi-item `0x05A8` indices in **descending** order (`n - 1 .. 0`) **or** repeated `0`!
6. **Return to Sender (`0x0124`):** allowed anywhere when `(flags & 0x08) == 0` (`EmailType_Character` un-touched mail). Server sends **`0x05A7 {mail_id}`** to the recipient and delivers the returned mail (`cod_amount = 0`, **`flags |= 0x08` `NotReturnable`**, `flags &= ~0x02` unread, fresh `30.0f`-day expiry) to the original sender (`0x05A3` `is_new_mail = true` if online).
7. **Delete (`0x011E`):** allowed anywhere when `attachment_count == 0 && gift_amount == 0 && cod_amount == 0` (else `0x05A2` `result = 70 Mail_CannotDelete`). Server deletes each message and sends **`0x05A7 {mail_id}`** per deleted message.
8. **Expiry:**
   - Standard player/NPC/auction mails start at `expiration_days = 30.0f` (`MailForms.xml:109` `CRB_30_Days`); permanent gift/promotional mails set `flags |= 0x20` (`bNoExpiry`).
   - Expiry is enforced asynchronously by the server: when an expiring message has `(flags & 0x20) == 0` and `(flags & 0x08) == 0` (returnable player mail, e.g. unclaimed gift/items or unpaid CoD), auto-return it to the sender with `flags |= 0x08` (`NotReturnable`) and a fresh `30.0f`-day window; when `(flags & 0x08) != 0` (NPC/auction/GM or already-returned mail), delete it permanently. If the current holder is online when expiry triggers, send **`0x05A7 {mail_id}`**.

---

## 6. `GameLib.CodeEnumGenericError` Mail Error Codes (`0x140c2d820` & `Mail.lua:459`)

| Code | Hex | Enum name | Handled by `Mail:OnMailResult` (`0x05A2` / `0x05A8`)? |
|---|---|---|---|
| `27` | `0x1B` | `Item_InventoryFull` | Yes (`GenericError_Item_InventoryFull`) |
| `53` | `0x35` | `Mail_CannotFindPlayer` | Yes |
| `54` | `0x36` | `Mail_FailedToCreate` | Yes |
| `63` | `0x3F` | `Player_CannotWhileInCombat` | Yes |
| `64` | `0x40` | `Mail_Busy` | Yes |
| `65` | `0x41` | `Mail_MailBoxOutOfRange` | Yes |
| `66` | `0x42` | `Mail_NoAttachment` | Yes |
| `67` | `0x43` | `Mail_InsufficientFunds` | Yes |
| `68` | `0x44` | `Mail_InvalidInventorySlot` | Yes |
| `69` | `0x45` | `Mail_UniqueExists` | Yes |
| `70` | `0x46` | `Mail_CannotDelete` | Yes |
| `71` | `0x47` | `Mail_DoesNotExist` | Yes |
| `91` | `0x5B` | `Mail_CannotTransferItem` | Yes |
| `92` | `0x5C` | `Mail_InvalidText` | Yes |
| `93` | `0x5D` | `Mail_CanNotHaveCoDAndGift` | Yes |
| `101` | `0x65` | `Mail_InvalidDeliverySpeed` | No (use `0x0106` if needed) |
| `119` | `0x77` | `Mail_CannotReturn` | Yes |
| `120` | `0x78` | `Mail_CannotMailSelf` | Yes |
| `125` | `0x7D` | `Mail_CannotMailTrialAccount` | No (use `126` or `0x0106`) |
| `126` | `0x7E` | `MissingEntitlement` | Yes (`GenericError_Mail_GuestAccount`) |
| `134` | `0x86` | `Mail_Squelched` | Yes |
| `158` | `0x9E` | `Mail_CannotSendAttachments` | Yes |
| `159` | `0x9F` | `ExceedsMoneyTradeLimit` | No (use `0x0106` if needed) |
| `161` | `0xA1` | `Mail_LevelRequirement` | Yes |

---

## 7. Confidence & Open Questions

- **High confidence (derived directly from `WildStar64.exe`, `.tbl` tables, and `Mail.lua`):**
  - All 13 dedicated mail opcodes (`0x011E`, `0x0122`, `0x0123`, `0x0124`, `0x0125`, `0x0126`, `0x0127`, `0x0168`, `0x0566`, `0x05A2`, `0x05A3`, `0x05A7`, `0x05A8`), their exact bit-level wire schemas, `CMailSystem` (`world + 0x6bc8`) state machine, `CreationTypeEnum == 12` mailbox detection, `6.0` m `0x07EA` click range vs `20.0` m `GameFormula[237]` `AtMailbox()` range, `mailbox_unit_id == 0` on 0-item `0x0168` sends, `GameFormula[860..863]` postage & delivery delays (`0` d / `1` h / `24` h), `f32` `expiration_days` -> `FILETIME` conversion, inverted `0x08` `NotReturnable` flag, and `0x05A8` vector-compaction ordering.
- **Unproven from client binary alone:**
  1. Exact retail numbering of `0x05A2` `action` values, specifically which of `2` vs `3` was `TakeMoney` (`0x0127`) vs `PayCoD` (`0x0123`) (`FUN_14062a230` executes identical logic for `2` and `3`).
  2. Whether retail delivered same-account alt item mails, CoD remittance mails, and returned mails instantly or with a 1-hour delay, and whether unpaid CoD mails had a shorter expiry than 30 days on retail (e.g. 3 days; note `GameFormula` `855` has `datafloat0 = 3.0`, a plausible server-only CoD expiry candidate, though unreferenced in `WildStar64.exe`).
  3. Meaning of `MailAttachmentRecord.unknown_08` (`32`-bit `i32`, unread by `FUN_1406b33f0`).
