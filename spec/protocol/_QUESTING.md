# Questing: what a level 1-20 player's client needs, message by message

Derived 2026-11-13 from the client binary (world dispatcher cases, their handlers, the
senders behind the UI's Lua functions, the activation type table), the client tables (`Quest2`, `QuestObjective`, `Quest2Reward`, `Creature2`,
`CommunicatorMessages`, `LuaEvent`, `Episode`, `EpisodeQuest`) and the client UI Lua (QuestLog, QuestTracker, Dialog, Datachron,
Vendor, Inventory, ChatLog). Capture verification is pending for all of it.

Status marks: **derived** = read from the client code path named in the spec; **candidate** = inferred (the client handles the
message this way, but that the server sends it at this point is our reading); **unknown** = not traced.

## The model the client runs

- **The client owns the quest content.** Titles, texts, objectives, rewards, prerequisites, who gives and who takes a quest are all
  client table data. The server sends ids and numbers only: a quest's state, an objective's counter, a unit to talk to.
- **Quest state** is one of `Quest.QuestState_*`: 0 Unknown, 1 Accepted, 2 Achieved, 3 Completed, 4 Botched, 5 Mentioned, 6 Abandoned,
  7 Ignored. The quest manager (`DAT_140c65b80`) keeps an active map (the log: states 1 and 2, with counters, flags and timers), a
  completed set and an inactive map (states 4 to 7). [0x035F](0x035F-QuestInit.md) fills all three at entry;
  [0x035C](0x035C-QuestState.md) changes one quest.
- **Achieved is computed.** An Accepted quest reads as Achieved once every objective without flag 0x20 (optional) has its completion
  bit; the bits follow the counters that [0x0361](0x0361-QuestObjectiveProgress.md) sets. The server may also send state 2.
- **The NPC dialog is client-driven.** [0x0357](0x0357-DialogStart.md) names a unit; the client lists the quests that unit gives and
  takes from `Creature2.tbl` (`questIdGiven00..24`, `questIdReceive00..24`), filters them with its own prerequisite check and the
  quest log, adds a topic per service of the unit, and runs the whole conversation locally. Only the commitments go to the server:
  accept, complete.
- **Episodes and zone stories have no message.** Every quest state change recomputes the episodes that contain the quest
  (`Episode.tbl`, `EpisodeQuest.tbl`) and fires `EpisodeStateChanged`.
- **Tracked quests** are a client toggle the server stores: C2S [0x0364](0x0364-QuestTrack.md), returned as bit 1 of the entry flags
  in 0x035F.
- **The communicator is mostly client-driven too.** On each quest state or objective change the client scans
  `CommunicatorMessages.tbl` for rows whose conditions (quest and state, level, zone, faction, prerequisite) now hold and rings by
  itself. The server can force a row with [0x0757](0x0757-CommunicatorMessage.md).

## (a) Take a quest from an NPC, kill N creatures, turn in with a reward

| # | dir | message | status | what happens |
|---|---|---|---|---|
| 0 | S2C | [0x035F](0x035F-QuestInit.md) QuestInit | derived | once at world entry: the log, the completed set, inactive states. Needed before step 3, or the client offers quests the character already did |
| 1 | C2S | [0x07EA](0x07EA-SetInteraction.md) SetInteraction {unit_id, interaction_type 0x25 TalkTo} | derived | the player right-clicks the quest giver. **Not 0x0097**: a unit whose current activation entry is TalkTo or one of the quest types (0x0B, 0x0D to 0x17, 0x33 to 0x3F) runs the dialog handler FUN_14039d5d0, which always sends type 0x25. Nothing opens locally yet |
| 2 | S2C | [0x0357](0x0357-DialogStart.md) DialogStart {unit_id} | handler derived; that it answers step 1 is a candidate (it is the only code path that opens a unit dialog) | the client checks range and state, builds the topic list from its tables |
| 3 | C2S | [0x0356](0x0356-DialogOpened.md) DialogOpened {} | derived | sent when the window opens (at least one topic besides Goodbye). `Dialog_ShowState(TopicChoice)` |
| 4 | - | the player picks the quest topic | derived | local: state `QuestAccept`, `Dialog_ShowState(2, quest)`, texts from `Quest2.tbl`. More Info and Decline stay local |
| 5 | C2S | [0x035B](0x035B-QuestAccept.md) QuestAccept {giver_item = (300, 0xFFFFFFFF), quest_id} | derived | Accept pressed, after the client's own prerequisite check. The NPC is not named. A botched quest sends [0x0365](0x0365-QuestRetry.md) instead |
| 6 | S2C | [0x035C](0x035C-QuestState.md) QuestState {quest_id, state 1, dynamic_objective_id 0} | handler derived; as the reply, candidate | the quest enters the log, accept sound, `QuestStateChanged`; the open dialog moves on and closes or returns to the topics |
| 7 | S2C | [0x0176](0x0176-ContextSpellShortcut.md) ContextSpellShortcut | derived | optional: only for quests or objectives with a special ability button |
| 8 | - | the fight | derived (`_COMBAT.md`) | each kill is an ordinary fight ending in 0x088C / 0x0355 for the creature |
| 9 | S2C | [0x0361](0x0361-QuestObjectiveProgress.md) QuestObjectiveProgress {quest_id, objective_index, count} | derived | after each counted kill: the absolute new count. Floater "<objective> (n/m)", tracker line, `QuestObjectiveUpdated`. At n = m the completion bit is set and the quest reads as Achieved |
| 10 | S2C | 0x035C {quest_id, state 2} | derived, optional | not required for a quest whose objectives the client can count (see above); required for quests achieved by a server rule |
| 11 | C2S / S2C | 0x07EA {receiver, 0x25}, then 0x0357, 0x0356 | as steps 1 to 3 | back at the receiver NPC: the topic is now `ViewQuestComplete` |
| 12 | C2S | [0x035D](0x035D-QuestComplete.md) QuestComplete {quest_id, reward_id, by_communicator 0} | derived | the player picks a reward: `reward_id` is the `Quest2Reward.tbl` row, 0 when there is no choice |
| 13 | S2C | 0x035C {quest_id, state 3} | handler derived; as the reply, candidate | the quest leaves the log into the completed set; episode progress recomputed |
| 14 | S2C | experience [0x01AC](0x01AC-ExperienceGained.md); reputation [0x01A5](0x01A5-ReputationChange.md); item and money messages (see the inventory section) | derived per message; the set a server sends is its own choice | the reward arrives as ordinary gains: there is no "quest reward" message |
| 15 | C2S / S2C | dialog close: C2S 0x07EA {0, 0x65 None} when the player closes or walks away; [0x0358](0x0358-DialogEnd.md) or [0x0237](0x0237-InteractionClose.md) from the server | derived | `Dialog_Close` |

Abandon: C2S [0x035A](0x035A-QuestAbandon.md), answered by 0x035C (state 6 or 0; candidate). Ignore: [0x035E](0x035E-QuestIgnore.md).
Share: C2S [0x045F](0x045F-QuestShare.md); the other players get [0x0363](0x0363-QuestShareOffer.md) and answer with
[0x045E](0x045E-QuestShareResponse.md); result lines come as [0x0461](0x0461-QuestShareResult.md). Daily reset:
[0x0362](0x0362-QuestPeriodicReset.md).

## (b) A communicator-given quest

| # | dir | message | status | what happens |
|---|---|---|---|---|
| 1 | - or S2C | the client finds a `CommunicatorMessages.tbl` row whose conditions hold after a quest state or objective change; or the server sends [0x0757](0x0757-CommunicatorMessage.md) {communicator_message_id, skip_if_shown} | derived | the row names the quest, the calling creature and the text |
| 2 | C2S | [0x0360](0x0360-QuestMentioned.md) QuestMentioned {quest_id, 1} | derived | only when the quest's state was Unknown: the client sets it to Mentioned itself and reports it |
| 3 | - | `Communicator_ShowQuestMsg(idMsg, idCreature, queSource, strText)` | derived | the Datachron addon shows the incoming call (`DatachronCallIncoming`, a Lua-only event; a 60 s timer turns it into a missed call the player can return later) |
| 4 | - | the player answers: `CommunicatorLib.CallContact(que)` | derived | **no message.** The client opens the quest dialog locally with the communicator creature in place of a unit (state `QuestAccept`, or `QuestComplete` for a quest that is handed in by call) |
| 5 | C2S | [0x035B](0x035B-QuestAccept.md) {giver_item = (300, 0xFFFFFFFF), quest_id} | derived | identical to an NPC accept: the server must check itself that this quest may be taken by call |
| 6 | S2C | [0x035C](0x035C-QuestState.md) {quest_id, state 1} | handler derived; as the reply, candidate | as in flow (a) |
| 7 | C2S | turn-in by call: [0x035D](0x035D-QuestComplete.md) {quest_id, reward_id, by_communicator 1} | derived | `CallContact` on an Achieved quest with quest flag 8 or 0x10000 opens the complete dialog with one of the quest's communicator receiver creatures |
| 8 | S2C | 0x035C {quest_id, state 3} and the reward gains | as flow (a) | |

A communicator line that is not a table row is S2C [0x073A](0x073A-CommunicatorText.md) (a LocalizedMessage with the caller's creature id).

## Objective types

The wire never carries an objective's type: 0x0361 names (quest, index) and the client looks the rest up in `QuestObjective.tbl`
(`type`, `flags`, `data`, `count`, `localizedTextIdFull`, four `worldLocationsIdIndicator`, `maxTimeAllowedMS`), after optional
slot replacement via `dynamic_objective_id` in [0x035C](0x035C-QuestState.md) / [0x035F](0x035F-QuestInit.md) when `Quest2.tbl`
contains a **type 31 (`0x1f`)** dynamic placeholder (`quest + 0x98`, set by `FUN_14054f290`). Exhaustive `Xr` on `FUN_14079d700`
and vtable `0x140b6f9d0` proves the client **never** counts any quest objective locally: `0x035F` and `0x0361` are the sole writers
of active objective counters. The client has no names for the types. What its code distinguishes (**derived**):
- **Percentage vs discrete `(n/m)` display (`FUN_140553750`, `FUN_1405519f0`, `FUN_1406652e0`):** every objective with `needed > 1`
  displays as `0..100%` (progress bar) **unless** `flags & 0x400` is set, which forces discrete `(n/m)` counts (used on all 2,520
  type 38 work-order rows). Separately, types 2, 8, 15, 16, 46 (`0x400000018104` mask) treat the raw counter itself as `0..100` in
  `FUN_140551840` / `FUN_1405515c0` when `count > 1` and flag `0x200` is clear.
- **Checklist popcount (`FUN_1405517a0`):** types 10, 13, 14, 18 (and 27, 28 when `PathSoldierActivate.soldierActivateModeEnum` is 1 or 2) read their
  counter through `vt + 0x48` (`FUN_140575a90`, 32-bit popcount).
- **Tradeskill & dynamic types (`31`, `33`, `38`):** type 31 (`0x1f`) marks `quest + 0x98` for replacement by `dynamic_objective_id`;
  type 33 (`0x21`) resolves `TradeskillSchematic2[data]->item2IdOutput` in `FUN_140551d40` / `FUN_1404dd4c0` / `FUN_1405e6da0`;
  type 38 (`0x26`) intercepts `Quest:ShowHintArrow` (`FUN_140553890`) while `state != 2` to fire `WorkOrderLocate(data)` (opening the
  Tradeskills UI to that schematic instead of spawning a 3D world hint arrow). Full capital tradeskill quest flows and pool mappings are
  in [_TRADESKILL-QUESTS.md](_TRADESKILL-QUESTS.md).
- **Sounds & other flags (`FUN_1405512f0`, `FUN_140553790`):** type 5 has its own completion sound (`0x1b` vs `0x1a`/`0x7a`); types 4,
  32, 34 (`0x500000010` mask) play progress sound `0x19` while `current < needed`. Flags: `0x20` optional (not needed for Achieved),
  `0x08` no floater, `0x400` force discrete `(n/m)` count when `needed > 1`, `0x01` / `0x02` visibility depends on earlier objectives
  (`FUN_140553790`).

What the rows of each type say (`31, 33, 38` **derived**; others **candidate** from the texts and `data` joins of the 10031 rows of
the client table):

| type | rows | `data` is | what the texts / code ask for |
|---|---|---|---|
| 2 | 598 | `Creature2` id | kill that creature |
| 3 | 350 | `Creature2` id | talk to that creature |
| 4 | 327 | `Item2` id | collect that item |
| 5 | 1556 | mostly 0 | script-counted steps (approach, repair, rescue, voucher vendor buy ...) |
| 8 | 498 | `TargetGroup` id | kill members of a creature group |
| 12 | 1187 | `Creature2` id | activate / use that object or creature |
| 14 | 426 | `TargetGroup` id | activate / destroy members of a group |
| 17 | 199 | location or trigger id | enter an area |
| 22 | 511 | location or trigger id | travel to / explore a place |
| 23 | 96 | `TargetGroup` id | use an ability on members of a group |
| 24 | 39 | `Quest2` id | complete another quest |
| 25 | 152 | event id | take part in a public event |
| 31 | 260 | server pool id (unread by client) | **derived:** dynamic objective placeholder (`quest+0x98`), replaced via `0x035C` / `0x035F` `dynamic_objective_id` ([_TRADESKILL-QUESTS.md](_TRADESKILL-QUESTS.md)) |
| 32 | 709 | `VirtualItem` id | collect virtual items |
| 33 | 215 | `TradeskillSchematic2` id | **derived:** craft a schematic (`FUN_140551d40`, `FUN_1404dd4c0`, `FUN_1405e6da0`; [_TRADESKILL-QUESTS.md](_TRADESKILL-QUESTS.md)) |
| 38 | 2520 | `TradeskillSchematic2` id | **derived:** obtain a schematic's output item for work orders (`flags = 0x400`, `WorkOrderLocate` in `FUN_140553890`; [_TRADESKILL-QUESTS.md](_TRADESKILL-QUESTS.md)) |
| 9, 10, 11, 13, 15, 16, 18, 19, 20, 21, 27 to 30, 34 to 37, 39 to 48 | under 300 each | mixed | rarer forms (use item on target, signals, checklists, timed defence ...) |

## (c) Buy from a vendor

| # | dir | message | status | what happens |
|---|---|---|---|---|
| 0 | S2C | 0x0262 for the NPC marks it a vendor (`unit_flags_80` bit 2 -> unit+0x36D4; an optional prerequisite at unit+0x36D0) | derived from the unit side; see [0x0262](0x0262-RegisterWorldUnit.md) | without the bit the client never offers Vendor on that unit |
| 1 | C2S | [0x07EA](0x07EA-SetInteraction.md) {unit_id, 0x31 Vendor} | derived | the click, when Vendor is the unit's top activation entry; **no 0x0097**. If the unit also talks, the dialog opens first (flow (a) steps 1 to 3) and the `ViewVending` topic sends this message |
| 2 | S2C | [0x090B](0x090B-VendorItems.md) VendorItems {unit_id, categories, items, buy and sell multipliers, open_window 1, full_list 1} | derived | `InvokeVendorWindow(unit)` and `VendorItemsUpdated`: the Vendor addon opens. Ignored unless `unit_id` is the unit of the client's open interaction |
| 3 | S2C | [0x00BC](0x00BC-BuybackItemList.md) BuybackItemList | layout derived; when it is sent is unknown | fills the Buyback tab |
| 4 | C2S | [0x00BE](0x00BE-VendorBuy.md) VendorBuy {item_index, count} | derived | the vendor is not named: the server uses the unit of step 1 |
| 5 | S2C | [0x0111](0x0111-ItemAdd.md) ItemAdd with reason 7 (Vendor), or [0x017F](0x017F-ItemStackCount.md) when it stacks | message derived; that the server sends it here is a candidate | `ItemAdded(item, nCount, eReason)`; the Vendor addon reads `eReason` |
| 6 | S2C | [0x0919](0x0919-PlayerCounterUpdate.md) {type 0, value = new total of Credits} | derived (the currency setter FUN_1403b5730; see the currency note below) | the money display follows |
| 7 | S2C | a one-item 0x090B (open_window 0, full_list 0) for limited stock; on refusal [0x0106](0x0106-GenericError.md) GenericError with a `Vendor_*` / `Item_*` code (20 `Vendor_NotEnoughCash`, 27 `Item_InventoryFull`, 13 `Vendor_SoldOut`) | derived | the Vendor addon shows these codes in its own window |
| 8 | C2S, S2C | sell: [0x0166](0x0166-VendorSell.md) {ItemLocation, count} or [0x0167](0x0167-VendorSellJunk.md); then 0x0148 / 0x017F (reason 7), 0x0919, [0x00BA](0x00BA-BuybackItemAdded.md) | requests derived; replies candidate | |
| 9 | C2S, S2C | buyback: [0x00BB](0x00BB-VendorBuyback.md) {buyback_id}; then [0x00BD](0x00BD-BuybackItemRemoved.md), 0x0111 (reason 16), 0x0919 | request derived; replies candidate | |
| 10 | C2S, S2C | repair: [0x014C](0x014C-VendorRepair.md) {item_guid or 0 = all, guild_id, available_funds}; then [0x01A7](0x01A7-ItemDurability.md), 0x0919 | request derived; replies candidate | |
| 11 | C2S | close: 0x07EA {0, 0x65 None} (close button, leaving 6 m, death); server-side close [0x0237](0x0237-InteractionClose.md) {unit_id} | derived | |

The same 0x07EA opens every service window (the type is the index into the client's activation table: 0x2A trainer, 0x2B tradeskill
trainer, 0x2D shuttle, 0x2E to 0x30 taxi, 0x42 bank, 0x44 mail, ...; full list in the 0x07EA spec). Only the vendor waits for a
server message; the others fire their open event locally. Taxi: unlocked nodes [0x0188](0x0188-TaxiNodeList.md) /
[0x0186](0x0186-TaxiNodeUnlocked.md), travel C2S [0x00FF](0x00FF-TaxiTravel.md); what starts the ride is **unknown**. Bind point: the
transmat click is C2S 0x0098 ActivateUnit (the purpose the earlier pass left open), answered by [0x016D](0x016D-BindPointSet.md) (candidate).

## (d) Loot a corpse

| # | dir | message | status | what happens |
|---|---|---|---|---|
| 1 | S2C | 0x088C UnitDeathState for the creature | derived | |
| 2 | S2C | [0x07F2](0x07F2-LootList.md) LootList {owner_unit_id, count, LootItem[]} | derived | **the client creates the loot units itself** (unit type 18), one per drop, with `LootItem.loot_id` as the unit id: the ids must come from the server's unit id space, and no 0x0262 is sent for loot |
| 3 | - | the client's tick finds a lootable drop in range | derived | `CanVacuumChange(true)`; HUDAlerts shows the vacuum prompt. No "loot window" exists and the client has no auto-loot option |
| 4 | C2S | [0x01AD](0x01AD-LootVacuumRequest.md) LootVacuumRequest {} (the vacuum key), or [0x014F](0x014F-LootRequest.md) LootRequest {owner, loot unit, confirmed 0} (a click) | derived | |
| 5 | S2C, C2S | optional: [0x011C](0x011C-LootBindCheck.md), then 0x014F with confirmed 1 | layouts derived; when the server asks is a candidate | bind-on-pickup prompt (`LootBindcheck`) |
| 6 | S2C | 0x08A5 per drop taken {owner, looter, the drop} | derived (layout from the 0x08A5 spec; the loot reading is this file's, see below) | removes the loot unit with the fly-to-looter effect, `LootTakenBy`. Puts nothing in the bag |
| 7 | S2C | [0x0111](0x0111-ItemAdd.md) with reason 15 (Loot), or [0x017F](0x017F-ItemStackCount.md) when it stacks; a tradeskill material goes to [0x0199](0x0199-SupplySatchelCount.md) | derived | `ItemAdded`; for reason 15 the client prints the "You receive" loot line itself |
| 8 | S2C | money: [0x0919](0x0919-PlayerCounterUpdate.md) {type 0, new total} and [0x00DD](0x00DD-LootCurrencyNotice.md) for the chat line | derived | |
| 9 | S2C | [0x08A6](0x08A6-LootItemNotice.md) to the others in the group | derived | another unit's loot line; ignored for the local player |

**Unknown:** the order of 6, 7 and 8 on a real server; whether [0x08A1](0x08A1-LootOwnerCleared.md) is sent when a corpse empties; for a
creature the fly-out waits on owner+0x364C, whose setter's callers were not traced.

**0x08A5:** its spec (`UnitDestroyedByEvent` / `DestroyEventInfo`) describes the same bytes as `LootItem`; the handler fires
`LootTakenBy` and is the loot pick-up message. The rename is a proposal only;
the existing names stay until it is confirmed.

## Inventory and items

- **At world entry** the item list is the first array of 0x025E (each element an [ItemRecord](_STRUCTS.md#itemrecord) plus a 6-bit
  reason, i.e. a 0x0111 body, applied without events); abilities are the elements with location 4, the remaining fixed blocks hold the supply satchel and 15 currency totals. See [0x025E](0x025E-CharacterInitialize.md).
- **Place of an item:** [ItemLocation](_STRUCTS.md#itemlocation) = 9-bit container + slot. 0 equipped (slots = `GameLib.CodeEnumEquippedItems`:
  0 Chest, 1 Legs, 2 Head, 3 Shoulder, 4 Feet, 5 Hands, 6 WeaponTool, ... 16 WeaponPrimary, 17 to 20 bags), 1 inventory, 4 ability list,
  2 bank (candidate), 300 with slot 0xFFFFFFFF = none.
- **Move, equip, unequip, swap:** C2S [0x0182](0x0182-ItemMoveRequest.md) {source, destination}; S2C [0x0569](0x0569-ItemMove.md) (free
  slot) or [0x0568](0x0568-ItemSwap.md) (occupied), [0x0567](0x0567-ItemFlags.md) when it binds. `PlayerEquippedItemChanged`.
- **Split:** C2S [0x017D](0x017D-ItemSplitRequest.md); **delete:** [0x0149](0x0149-ItemDeleteRequest.md) -> 0x0148 reason 21;
  **use:** C2S [0x0943](0x0943-ItemUseRequest.md), a cast request that names the item's location, answered like any cast (0x07FD / 0x07FC).
  A quest-starting item sends 0x035B with its location instead.
- **Reasons** (`CodeEnumItemUpdateReason`, in 0x0111 / 0x0148 / 0x017F): 0 StackSplit, 1 ConsumeCharge, 7 Vendor, 8 QuestReward, 15 Loot,
  16 Buyback, 21 delete, 24 sent to crate; the full list is in the 0x0111 spec.
- **Currency:** there is no money message of its own. 0x0919 with `type` 0..13 sets currency `type + 1` (0 = Credits) to `value`, a new
  total. The 0x0919 spec does not say this yet. The event after a balance write is a bound-event slot whose name was not
  resolved (`PlayerCurrencyChanged` is a candidate).

## Chat and messages to one player

- **Plain text in the System channel:** [0x01CA](0x01CA-ChatSystemText.md) {channel {2, 0}, sender_text_id 0, text}. The System channel
  exists from client start. [0x01C8](0x01C8-ChatMessage.md) with an empty sender does the same.
- **A localized string by id** (no arguments): [0x01C6](0x01C6-ChatSystemTextId.md) {channel {2, 0}, sender_text_id 0, text_id}.
- **A localized string with arguments in chat:** no message does it. Arguments exist only in [LocalizedMessage](_STRUCTS.md#localizedmessage):
  floater [0x0738](0x0738-LocalizedFloater.md), story panel [0x075B](0x075B-StoryPanelText.md), unit speech 0x0753 / 0x075C, communicator 0x073A.
- **Centre-screen alert with free text:** [0x03E1](0x03E1-RealmBroadcast.md) in world: tier 1 = a large centre line for about 5 s
  (`RealmBroadcastTierMedium`), tier 0 = a window with a close button; every tier also prints on the Realm channel (25). **This is the
  fit for "this area is not open yet".**
- **Fixed error texts:** [0x0106](0x0106-GenericError.md) (`CodeEnumGenericError`), [0x0642](0x0642-PrerequisiteFailure.md).
- **Say, zone, whisper:** C2S [0x01C3](0x01C3-ChatSend.md) / [0x01D4](0x01D4-ChatWhisperSend.md) (selector 11). The sender sees its own line
  only when the server answers [0x01C2](0x01C2-ChatMessageAccepted.md) (else the pending copy is dropped after 30 s); refusals are
  [0x01D3](0x01D3-ChatResult.md) / [0x01D9](0x01D9-ChatWhisperFailed.md); receivers get 0x01C8. Zone chat needs
  [0x01BC](0x01BC-ChatChannelJoined.md) first: the client never creates a joinable channel itself. Channel types are `ChatChannel.tbl`
  ids: 2 System, 4 Say, 5 Yell, 6 Whisper, 7 Party, 9 Zone, 20 NPCSay, 25 Realm, 26 Loot (full list under ChatChannelId in `_STRUCTS.md`).
- **NPC speech:** [0x0753](0x0753-UnitSay.md), [0x075C](0x075C-UnitYell.md), [0x037F](0x037F-UnitEmote.md); story panels
  [0x075A](0x075A-StoryPanelById.md) / 0x075B; any `LuaEvent.tbl` event with arguments: [0x0359](0x0359-ServerLuaEvent.md).

## Still unknown

1. Server-side pairings marked candidate above: that 0x0357 answers 0x07EA {unit, 0x25}; that 0x035C answers accept, complete, abandon
   and ignore; the item and money messages after a vendor action. They need a capture or a decision.
2. 0x035F: bit 0 of the active entry's flags; the exact meaning of `counts_for_period`; the unit of `periodic_reset_time`; which bit of
   0x0362 `periods` is which repeat period.
3. Objective type names (the client has none) and the rarer types' `data`; what a server must count for each type is content work.
4. 0x0755's flag (unit+0x1e4): other readers not traced. 0x0358's field is unread by the client.
5. 0x0461's three code-to-text maps; `LuaEventObject` (which manager resolves the 18-bit id).
6. Taxi: what starts the ride after 0x00FF; when 0x0188 and 0x00BC are sent. 0x014C `available_funds`.
7. ItemRecord: eight unnamed fields, and with them 0x056B / 0x056C / 0x056D; LootItem: five unnamed fields; names of containers 2, 5, 8, 9, 10.
8. What tells other clients about a player's changed equipment.
9. Chat: ChatFormat types 0, 3, 11; ChatFormatItem beyond guid and id; the C2S channel-management messages (0x01BA, 0x01BD, 0x01BE,
   0x01CD to 0x01D2) were not derived.
10. The name of the event fired after a currency write.
