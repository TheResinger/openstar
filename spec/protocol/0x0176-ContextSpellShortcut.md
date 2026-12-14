---
opcode: 0x0176
name: ContextSpellShortcut
direction: S2C
client_functions:
  read: FUN_14008dd40
  dispatcher: 0x1403ef051
  handler: FUN_1403b9fb0
status: verified
date: 2026-11-19
---

# 0x0176 ContextSpellShortcut (S2C)

Adds or removes a temporary spell button (`shortcut_type = 9` in `world + 0x1478` / `+0x1480`) that belongs to a path mission, quest, quest objective, public event objective, or challenge (the special-action / quest-tool button shown in the tracker and on eligible target units).

**Where in the flow:** in world: a quest, objective, path mission, public event objective, or challenge that needs a special ability becomes active, or stops needing it. See [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#3-context-spell-shortcuts--pushed-virtual-items-0x0176---0x009d).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell4_id` | the spell of the button (`Spell4.tbl`); looked up among the player's spells, else through FUN_1407a0fd0 |
| 1 | 3 | bits | `owner_type` | `0` PathMission (`TSMBar`), `1` Quest (`TSQBar`), `2` QuestObjective (`TSQOBar`), `3` PublicEventObjective (`TSPEOBar`), `4` Challenge (`TSCBar`) (`5..7` unused) |
| 2 | 32 | u32 | `owner_id` | `PathMission.tbl` id (`0`), `Quest2.tbl` id (`1`), `QuestObjective.tbl` row id (`2`), `PublicEventObjective.tbl` id (`3`), or `Challenges.tbl` id (`4`) |
| 3 | 1 | bool | `add` | 1 = add the shortcut (ignored when the same (spell, type, id) exists), 0 = remove it |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Fires `AddSpellShortcut(splObject, eType, idOwner)` or `RemoveSpellShortcut(...)` when `spell4_id != 0` and the spell resolves, then refreshes the owner for `owner_type` `0..2`:
  - `0` (`PathMission`): fires `PlayerPathMissionUpdate` (`PathMission:GetSpell()` `FUN_140680ec0`; `ActionBarButton` `ContentType="TSMBar"`).
  - `1` (`Quest`): fires `ContractStateChanged` when `(Quest2.flags & 0x80000) != 0`, else `QuestStateChanged(idQuest, current state)` (`Quest:GetSpell()` `FUN_140668cc0` — note `FUN_140668cc0` hides quest-level spells while quest state is `2 Achieved` unless `(Quest2.flags & 0x2000) != 0`; `ContentType="TSQBar"`).
  - `2` (`QuestObjective`): fires `ContractObjectiveUpdated` when `(Quest2.flags & 0x80000) != 0`, else `QuestObjectiveUpdated(idQuest, index of that objective)` (`Quest:GetSpell(nObjective)` `FUN_140668cc0` — returns `nil` while quest state is `2 Achieved`; `ContentType="TSQOBar"`).
  - `3` (`PublicEventObjective`) & `4` (`Challenge`): no owner-refresh branch in `FUN_1403b9fb0` (`PublicEventTracker.lua:894` subscribes to `AddSpellShortcut` / `RemoveSpellShortcut` and queries `PublicEventObjective:GetSpell()` `FUN_14068dc10`, `ContentType="TSPEOBar"`; `ChallengeTracker.lua:476` binds `SetContentId(clgChallenge)` for `ChallengeType_Ability`, `ContentType="TSCBar"`).
- Adding with owner type 1 or 2 plays UI sound 0x7E.
- `CastObjectiveAbility` (`0x30`, default `'T'`, `FUN_14039b930(world, 0x1e)`) casts `owner_type` `1..4` in three priority passes: (1) valid unit-targeted spells (`(castMethod & ~4) != 0`), (2) self/reticle spells on `owner_type` `3..4` or **tracked** quests (`(active_quest + 0x6c) & 2 != 0`, `FUN_14054f480`), (3) untracked quest self/reticle spells. `PathAction` (`0x23`, `FUN_14056f9f0`) calls `FUN_14039b930(world, 0x01)` (`owner_type == 0` only).

## Sending the shortcut from the server

For a quest-wide tool send `{spell4_id, owner_type: 1, owner_id: quest_id, add: 1}`. For an objective button send `{spell4_id, owner_type: 2, owner_id: quest_objective_id, add: 1}`. The objective ID is the **QuestObjective row ID**, not the objective's index in the tracker. There is no separate quest ID in the objective form and no item ID, slot or extra flags on either form. Clear it by sending the same spell, owner type and owner ID with `add: 0`. The client reads the 18/3/32/1-bit fields at `0x14008dd65..0x14008ddb0`, accesses the same tree at world `+0x1480` at `0x1403b9fcf`, and applies the record through `0x1403d5c90` at `0x1403ba0ef`. This is the tree queried by `Quest:GetSpell` through `0x1403ba420`.

## Objective ability input

`QuestTracker.lua` checks `Quest:GetSpell(index)` then binds the native shortcut control through `SetContentId(quest, index)`; the quest-level button omits the index. Native quest and objective shortcut names `TSQBar` / `TSQOBar` reach action `0x30` at `0x1406c771f`. The keyboard action name `CastObjectiveAbility` also maps to `0x30` in the action registration table at `0x140c31ea0`. In the action dispatcher, that case resolves to `0x1404d8028` and calls `0x14039b930(world, 0x1e)`. This function filters the shortcut list at world `+0x1480` by owner type and attempts the stored spell through `0x14039b340` (e.g. `0x14039ba39`), which sends [0x009D CastSpell](0x009D-CastSpell.md) if local cast checks pass. The cast identifies the spell and target; it has no quest or objective ID field. [0x0099](0x0099-CastTableSpell.md) is a separate action path.

### Pushed virtual items and the tracker

The tracker and quest log use `Quest:GetSpell` for the visible special-action control; the Lua source has no separate pushed-virtual-item click handler. The native `Quest:GetSpell` binding at `0x140668cc0` takes either the objective row ID (`0x140668d5d..0x140668d6f`, owner type 2) or the quest ID (`0x140668da1..0x140668daa`, owner type 1). It calls the stored shortcut lookup `0x1403ba420`; it returns nil when no entry exists or its spell ID is zero. The objective row is a lookup **key**, not a source of a spell ID. An inferred authored tool spell from a reward-pane/effect join can guide a server's choice of 0x0176, but it is not the client's tracker algorithm.

The stock inventory offers a separate **display** for these items.
`InventoryBag.lua:492–519` builds each virtual inventory row from
`Item.GetVirtualItems()`, using its count, icon, name and flavor
text. It does not bind an action, a spell shortcut, or an item
userdata to that row. The native getter at `0x1404165e0` synthesizes virtual items locally (no S2C virtual-item packet exists) from four managers: Quest (`FUN_1405fcd70`, `queOwner`: `Quest2.virtualItemIdPushed00..03` gated by `virtualItemPushedObjectiveFlagsEnum00..03` bits `0..5` while `Accepted` and bit `6` (`0x40`) while `Achieved`, plus `QuestObjective.type == 32` counts), Path (`FUN_140570660`, `pmOwner`), Challenge (`FUN_14048d3d0`, `clgOwner`), and PublicEvent (`FUN_1405f6560`, `peoOwner`).
The stock virtual inventory view does not use those owner fields for casting.
This distinguishes a quest-owned inventory token from a tracker
spell control even when both belong to the same quest.

For 6672, the client tables give `Quest2.objective0 = 10392` and pushed item 942, count 1, flags `0xffffffff`. All nonzero fields of objective 10392 are ID 10392, type 10, flags 128, data 30840, count 3, full text 264174, short text 264175, indicator 23816, and reward pane group 3636. None names a spell or the item. The VirtualItem 942 row gives an icon and text IDs 499178/499179; its item type and quality are zero.

The above is the confirmed spell-shortcut route, not proof that every pushed virtual item gets a shortcut. The binary schema strings around `0x140aae508..0x140aae628` describe `VirtualItem` as display/item metadata, with no spell column. Quest2 has the four pushed virtual item ID, count and objective-flag fields but these do not directly give a spell. For quest 6672, the authored spell is identified below. A retail capture would be needed to confirm the original delivery and owner key.

## Evidence

- Registry entry: opcode 374.
- Capture verification is pending.

### Quest 6672: authored spell identified

The final client tables do contain a quest-specific spell, even though
there is no ID link from item 942 to it:

| Client row | Evidence |
| --- | --- |
| Quest2 6672, text 270643/270645; VirtualItem 942, text 499178/499179 | The quest giver explicitly instructs the player to use the Spirit Stone to summon a Greenbough Guardian near the catapults. The item tooltip describes the same action. |
| QuestObjective 10392, text 264174 | Call a Greenbough Guardian (Creature2 51696) at Point Firestorm to destroy the Firestorm Flingatron catapults (objective data Creature2 30840). |
| Spell4 34493 | Designer description explicitly names Q6672 and summoning the witchgiant. Action bar tooltip 474120 says it calls a Greenbough Guardian to destroy Dominion catapults. |
| Spell4Base 20463 | 34493's base spell; name text 264145 is “Call of the Guardian.” |
| Prerequisite 22289 | 34493's caster prerequisite: type 26, comparison 1, value 2840. Failure text 473451 says the player must be near a catapult in Point Firestorm. WorldZone 2840 is the Point Firestorm child zone of 1584, and the objective's indicator 23816 is tagged 2840. This is a lead for the cast boundary, not a decoded comparison. |
| Spell4Effects 68249 | 34493's sole effect, type 81, data words 1 / 10742 / 1. Type 81 is `RavelSignal`: the client registers the enum from 0x140c34140 at 0x1405e8499–0x1405e84b6, and pair 0x140c34640 maps 81 to UTF-16 `RavelSignal` at 0x140abbf20. |

This identifies the intended cast as **Spell4 34493**. For a server,
the objective-scoped implementation candidate is
`{spell4_id: 34493, owner_type: 2, owner_id: 10392, add: 1}`
while the objective is active. Remove the same tuple with `add: 0`
on completion or abandon. The stock `DrawObjective` binds that
scope to the visible objective through `SetContentId(queQuest,
tObjective.nIndex)`; progress code calls `DestroyObjective` at
the required count, dropping the cached objective button. This
gives the shortcut a direct UI lifetime. Scope 1 with owner 6672
instead goes through `DrawQuestSpell`, which also runs for
achieved quests and does not destroy its cached row on a nil
spell. Neither form has a direct dependency on the inventory token.

This recommendation uses demonstrated client support for the
0x0176 to 0x009D route. It does not establish the original
retail shortcut owner or the encounter's credit behavior.

The authored effect signals encounter logic. It is not a table
summon or a direct quest-credit effect. Do not interpret 10742
as a `Creature2` ID: that row is a Wounded Bloodfire Hunter,
whereas the objective names Greenbough Guardian 51696.
The receiver of the Ravel signal and the conditions for credit
are still unverified `[unproven]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140071caa`, `FUN_14008dd40`, `FUN_1403ec6a0` at `0x1403ef051`, `FUN_1403b9fb0`, `FUN_1403d5c90`, `FUN_140668cc0`, `FUN_140680ec0`, `FUN_14068dc10`) matched the 54-bit (`18 + 3 + 32 + 1`) wire layout and `world + 0x1480` context-shortcut tree / `AddSpellShortcut` / `RemoveSpellShortcut` handling field-for-field. Promoted `status` from `derived` to `verified`.
