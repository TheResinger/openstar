//! `DialogSys` (preloaded, `FUN_14050f270`): the one dialog the client keeps at `DAT_140c7dc60` for NPC TalkTo and
//! communicator calls alike, its state machine, and the `Game.DialogResponse` / `Game.CommDialog` objects the
//! Dialog, CommDisplay and Datachron addons read it through.
//!
//! ## The dialog object
//!
//! [`DialogTracker`] mirrors `DAT_140c7dc60`: the state (`+0x00`, the `DialogState_*` enum and the service states
//! 9 / 10), the NPC unit (`+0x04`) or the communicator creature (`+0x08`, `isComm = +0x08 != 0`), the quest filter
//! (`+0x14`), the more-info index (`+0x18`), the NPC text id (`+0x38`), the text whose VO is used (`+0x3c`), the VO
//! id (`+0x40`), the response text (`+0x50`), the cached "return" line (`+0x68`) and the 11 response lists
//! (`+0x70`, one per state). Responses are numbered from `DAT_140c8af10`.
//!
//! ## Opening
//!
//! - A communicator call (`FUN_140554580`, from `CallContact`'s `FUN_14043c700`): ends any open dialog, sets the
//!   creature and the filter, builds. Nothing is sent. When it opened, the client plays `GameFormula` 562's visual
//!   effect on the player (logged here).
//! - S2C 0x0357 DialogStart (`FUN_140554510`): the NPC unit, no filter, then the same build.
//! - The build (`FUN_1405546b0`): fill the lists (`FUN_140555040` -> `FUN_140555350`); with more than the Goodbye in
//!   the TopicChoice list, an NPC dialog sends C2S 0x0356 DialogOpened (a communicator one sets up its VO object,
//!   logged) and enters TopicChoice; otherwise the dialog closes (`Dialog_Close`).
//!
//! ## The responses (`FUN_140555350`)
//!
//! From the creature's `Creature2.questIdGiven*` / `questIdReceive*` quests, each skipped when the filter is set and
//! differs: (a) receiver quests that can be turned in (`FUN_140553030`, [`Units::can_turn_in`]), (b) giver quests
//! to offer, (c) giver quests in progress, (d) receiver quests in progress, each with the NPC and communicator rules
//! of the notes; then a Goodbye after a non-empty TopicChoice list. Each response's text is `FUN_1405582b0`'s
//! ([`Units::response_text`]).
//!
//! ## NPC text and VO
//!
//! `FUN_1405581c0` ([`Units::set_npc_text`]) keeps the primary text, or the alternative when the primary's text is
//! empty, and the VO (`LocalizedText.soundEventId`, `+0x04`) of the one kept, falling back to the alternative's.
//! A quest line (`FUN_140557fd0`) is the `Quest2` column of `FUN_14077ca60` for the `questVOTextType`
//! `FUN_14077c8b0` picks ([`Units::vo_text_kind`]), with a `Quest2RandomTextLineJoin` line as the alternative. The
//! TopicChoice greeting is `FUN_140557470` then `FUN_140557e50` ([`Units::pick_greeting`]).
//!
//! ## States and selection
//!
//! `FUN_140558930` ([`Units::enter_dialog_state`]) sets the state and fires `Dialog_ShowState(state[, Game.Quest])`;
//! `FUN_1405588b0` maps a topic's type to its state; `DialogResponse:Select` (`FUN_140556780`) fires
//! `Dialog_ResponseText(text)` and then accepts (`FUN_140556b20`: 0x035B QuestAccept, or 0x0365 QuestRetry for a
//! Botched quest), completes (`FUN_140557000`: 0x035D QuestComplete with `by_communicator`), shows more info
//! (`FUN_140557340`) or declines (`FUN_140556de0`).
//!
//! What an answer makes the NPC say (its accept, decline or complete line) is the NPC text until the dialog shows another
//! state. After each `Dialog_ShowState` the NPC text is cleared (`0x140558b7c`).
//!
//! ## After an answer: 0x035C QuestState
//!
//! The client does nothing on its own when a quest is accepted or turned in: the server's 0x035C moves an open dialog on
//! (`FUN_140554970(quest, state)`, [`Units::dialog_quest_changed`]). In each case only when the dialog lists the quest:
//! - Accepted (1, `FUN_1405549f0`) with the quest among the offers, and Completed (3, `FUN_140554c30`) with it among the
//!   ones to turn in: the lists are built again, and with an offer or a turn-in left the topics are shown, the NPC text
//!   as it is; else the dialog closes. So a quest in progress alone does not keep it open.
//! - Achieved (2, `FUN_140554b30`) with it among those in progress, and any other state (`FUN_140554dd0`) with it in any
//!   list: built again, and with a topic left the topics are shown with a new greeting; else it closes.
//!
//! ## Closing
//!
//! Every way to close says goodbye first (`FUN_140557c30`, [`Units::say_farewell`]), once for each opening (`+0x28`): the
//! NPC text if there is one, such as the line for an accepted quest, else one of the creature's
//! `randomTextLineIdGoodbye00..09`. An NPC says it on the `NPCSay` channel (20) with a speech bubble (`FUN_1403e0020`), a
//! communicator's creature sends it as a message without a quest (`FUN_14043ba60`). The player's target is dropped when
//! it is the NPC. Then `Dialog_Close` fires, and the interaction ends with 0x07EA `{0, 0x65}`.
//!
//! The events fire in order with the client's: the natives that change the dialog (`Select`, `End`, and
//! `CommunicatorLib.CallContact` / `CallbackLastContact` / `Close`) fire what they queued before they return
//! ([`crate::ui_event::fire_now`]); a message's events wait for the host, as every other message's do.
//!
//! **PROVISIONAL / not built:**
//! - The NPC range check of `FUN_140554470` is not made (only that the NPC and the player are known and alive). The
//!   NPC is not turned and no talk emote plays.
//! - The service topics (types 0..5, states 5..10) stand after the quests, for each of their activation rows the NPC
//!   has on ([`SERVICE_ROWS`]); the client reads the unit's flags (`FUN_140555040`). Choosing one opens that interaction ([`crate::interaction`]), which ends the
//!   dialog.
//! - Ending an open dialog before a communicator one opens (`FUN_1405548f0`) fires nothing here.
//! - A creature's quests are listed in quest id order (the client walks its `Creature2` columns); the TopicChoice
//!   list keeps that order (the client sorts it, `LAB_140555320`: by the response's `+0x68`, not known here).
//! - `FUN_140552550` is [`Units::quest_accept_check`], built in part (`crate::communicator`); the quest object's
//!   byte `+0x6d` that lets a completed quest be offered again is not known and reads 0.
//! - Every choice reward is listed for the turn-in: the item class / race checks of `FUN_140551ac0` need the item
//!   tables, which the unit store does not have.
//! - Texts are formatted with `target` bound to the player's name and `quest` to the quest's title; the NPC token
//!   and `objective%d` are not bound.
//! - A random line (`FUN_14077cb20`) is the first line of its list, its text the `RandomTextLine`'s own
//!   `localizedTextId` (`FUN_140612e30`'s choice by race, sex and class is not read). The cached return line is the
//!   creature's first non-zero `randomTextLineIdReturn*`. The creature columns behind `creatureInfo + 0xe4 / 0xe8 /
//!   0xec / 0x128` are taken to be `localizedTextIdDefaultGreeting`, `randomTextLineIdIntro`,
//!   `localizedTextIdReturnGreeting` and `randomTextLineIdReturn00..09`.
//! - The VO is always `soundEventId`: the `soundEventIdFemale` alternative (`+0x08`), which a client set so takes when the language has
//!   it (`soundAvailabilityFlagFemale`), is not chosen. A NPC speaks its lines itself ([`Units::speak`]), those of a
//!   communicator dialog come from the communicator.
//! - The TopicChoice greeting re-pick follows `FUN_140558930`'s fourth argument, taken to mean "pick the greeting".
//! - The TradeskillTier refusal of `FUN_140557000` (`GenericError` when a type-4 reward needs a profession the
//!   player lacks) is not made.
//! - The NPC text is cleared once the queued `Dialog_ShowState` has fired, so that its handlers still read it.
//! - The goodbye and hello lines are picked by the clock (`FUN_140612f70` picks one other than the last, by the player's race, sex and
//!   class). Its speech bubble is not shown: the client draws those itself, and nothing here does yet.
//! - `IsItemQuestGiver` reads false (the unit flag at `+0x28` is not kept).

use std::collections::HashMap;

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{DialogOpened, DialogStart, ItemLocation, QuestAccept, QuestComplete, QuestRetry};

use crate::activation::rows;
use crate::module::ApiModule;
use crate::sound::Speaker;
use crate::tutorial::raised;
use crate::ui_event::{fire_now, EventArg};
use crate::unit::{units, ClientRequest, LuaUnit, Units};

/// The `DialogState_*` constants `FUN_14050f270` sets on `DialogSys` (directly, not in a sub-table), and the two
/// service states past them.
pub mod dialog_state {
    pub const INACTIVE: u32 = 0;
    pub const TOPIC_CHOICE: u32 = 1;
    pub const QUEST_ACCEPT: u32 = 2;
    pub const QUEST_COMPLETE: u32 = 3;
    pub const QUEST_INCOMPLETE: u32 = 4;
    pub const VENDING: u32 = 5;
    pub const TRAINING: u32 = 6;
    pub const TRADESKILL_TRAINING: u32 = 7;
    pub const CRAFTING_STATION: u32 = 8;
    /// The states of topics 4 and 5 (`FUN_1405588b0`); the Lua library names neither. PROVISIONAL names, after the
    /// topics (`DialogResponseType_ViewGuildRegistrar` / `ViewWarPartyRegistrar`).
    pub const GUILD_REGISTRAR: u32 = 9;
    pub const WAR_PARTY_REGISTRAR: u32 = 10;
    /// How many states have a response list (`+0x70`).
    pub const COUNT: usize = 11;
}

/// The `DialogResponse.DialogResponseType_*` values (`FUN_14072ee90`), and text kind 14 (`FUN_1405582b0`).
pub mod response_type {
    pub const VIEW_VENDING: u32 = 0;
    pub const VIEW_TRAINING: u32 = 1;
    pub const VIEW_QUEST_ACCEPT: u32 = 6;
    pub const VIEW_QUEST_COMPLETE: u32 = 7;
    pub const VIEW_QUEST_INCOMPLETE: u32 = 8;
    pub const GOODBYE: u32 = 9;
    pub const QUEST_COMPLETE: u32 = 10;
    pub const QUEST_ACCEPT: u32 = 11;
    pub const QUEST_INCOMPLETE: u32 = 12;
    pub const QUEST_MORE_INFO: u32 = 13;
    /// Not a response type: the text the decline response of an offered quest shows.
    pub const TEXT_DECLINE: u32 = 14;
}

use response_type as rt;

/// The quest response types `GetViewableQuest` and the offer loop test (mask `0x2dc0`: 6, 7, 8, 10, 11, 13).
const QUEST_TYPES: u32 = 0x2dc0;

/// `Quest2.flags` the dialog reads.
const QUEST_TURN_IN: u32 = 0x1;
const QUEST_OFFER: u32 = 0x4;
const QUEST_COMM_RECEIVED: u32 = 0x8;
const QUEST_REPEATABLE: u32 = 0x20;
const QUEST_COMM_RECEIVED_FROM_REC: u32 = 0x1_0000;
/// More info jumps to the chosen line instead of stepping through them.
const QUEST_MORE_INFO_ANY: u32 = 0x2_0000;

/// `Quest2Reward.flags` 0x1: a choice.
const REWARD_CHOICE: u32 = 0x1;

/// The masks the dialog passes `FUN_140552550`.
const NPC_CHECK_MASK: u32 = !0x2000;
const COMM_CHECK_MASK: u32 = !0x200;

/// Texts `FUN_1405582b0` falls back on, and the accept refusals of `FUN_140556b20`.
const TEXT_GOODBYE: u32 = 0x50c7;
const TEXT_TRAINING: u32 = 0x50d1;
const TEXT_VENDING: u32 = 0x50d2;
/// The topics of the tradeskill trainer, the crafting station and the guild's and war party's registrar.
const TEXT_TRADESKILL_TRAINER: u32 = 0x38ca7;
const TEXT_CRAFTING_STATION: u32 = 0x3968c;
const TEXT_GUILD_REGISTRAR: u32 = 0x45de8;
const TEXT_WAR_PARTY_REGISTRAR: u32 = 0x45de9;
const TEXT_COMPLETE: u32 = 0x50ce;
const TEXT_ACCEPT: u32 = 0x50cf;
const TEXT_MORE_INFO: u32 = 0x2ee4b;
const TEXT_DECLINE: u32 = 0x5d9e;
const TEXT_REFUSE_LEVEL: u32 = 0x1860c;
const TEXT_REFUSE_CAP: u32 = 0x54007;
const TEXT_REFUSE: u32 = 0x1860d;

/// The activation row of each service topic, by its response type 0..5: vendor, trainer, tradeskill trainer, crafting
/// station, guild registrar and war party registrar.
const SERVICE_ROWS: [u32; 6] = [
    rows::VENDOR,
    rows::TRAINER,
    rows::TRADESKILL_TRAINER,
    rows::CRAFTING_STATION,
    rows::GUILD_REGISTRAR,
    rows::WAR_PARTY_REGISTRAR,
];

/// `GameFormula` row of the visual effect a communicator dialog plays when it opens.
const OPEN_EFFECT_FORMULA: u32 = 562;

/// The `SoundContext` rows of accepting, declining and turning in.
const SOUND_ACCEPT: u32 = 0x17;
const SOUND_DECLINE: u32 = 0x15;
const SOUND_COMPLETE: u32 = 0x12;

/// `ChatChannel` 20, `NPCSay`.
const NPC_SAY: u32 = 20;

/// The `Quest2.tbl` text columns the dialog reads, as `LocalizedText` ids.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QuestDialogText {
    /// `localizedTextIdTitle` (`+0x04`).
    pub title: u32,
    /// `localizedTextIdAcceptResponse` (`+0xe0`).
    pub accept_response: u32,
    /// `localizedTextIdCompleteResponse` (`+0xe4`).
    pub complete_response: u32,
    /// `localizedTextIdGiverIncompleteResponse` (`+0x114`).
    pub giver_incomplete_response: u32,
    /// `localizedTextIdReceiverIncompleteResponse` (`+0x118`).
    pub receiver_incomplete_response: u32,
    /// `localizedTextIdMoreInfoSay00..04` (`+0x138..`).
    pub more_info_say: [u32; 5],
    /// The columns of `FUN_14077ca60` by `questVOTextType`: 0 `GiverTextUnknown` (`+0x90`), 1 `GiverSayAccepted`
    /// (`+0xa0`), 2 `GiverTextAccepted` (`+0x94`), 3 `GiverSayDecline` (`+0x1a8`), 4 `ReceiverTextAccepted`
    /// (`+0x98`), 5 `ReceiverTextAchieved` (`+0x9c`), 6 `ReceiverSayCompleted` (`+0xa4`), 7 none, 8..12
    /// `MoreInfoText00..04` (`+0x14c..`).
    pub vo_texts: [u32; 13],
}

/// The `Creature2.tbl` greeting columns (module docs: the mapping from `creatureInfo` is PROVISIONAL).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CreatureDialogText {
    /// `localizedTextIdDefaultGreeting` (`creatureInfo + 0xe4`).
    pub default_greeting: u32,
    /// `randomTextLineIdIntro` (`+0xe8`).
    pub intro_line: u32,
    /// `localizedTextIdReturnGreeting` (`+0xec`).
    pub return_greeting: u32,
    /// `randomTextLineIdReturn00..09` (`+0x128`).
    pub return_lines: [u32; 10],
    /// `randomTextLineIdCompleted` (`+0xf0`) and `localizedTextIdCompletedGreeting` (`+0xf4`).
    pub completed_line: u32,
    pub completed_greeting: u32,
    /// `randomTextLineIdGoodbye00..09` (`+0x128`'s list at `+0x10`).
    pub goodbye_lines: [u32; 10],
    /// `randomTextLineIdHello00..09` (`+0x20`).
    pub hello_lines: [u32; 10],
}

/// The quests each creature gives and receives, by `Creature2` id.
pub(crate) type CreatureQuests = HashMap<u32, (Vec<u32>, Vec<u32>)>;

/// The dialog's static data.
#[derive(Clone, Default)]
pub struct DialogData {
    /// `Quest2.tbl` text columns by `ID`.
    pub quests: HashMap<u32, QuestDialogText>,
    /// `DAT_140c7dc90`: `Quest2RandomTextLineJoin.tbl` as `(quest2Id, questVOTextType)` -> `randomTextLineId`s, in
    /// table order.
    pub random_lines: HashMap<(u32, u32), Vec<u32>>,
    /// `RandomTextLine.tbl` `localizedTextId` by `ID`.
    pub line_texts: HashMap<u32, u32>,
    /// `Creature2.tbl` greetings by `ID`.
    pub creatures: HashMap<u32, CreatureDialogText>,
    /// `LocalizedText.tbl` `soundEventId` (`+0x04`) by `ID`, the rows with one.
    pub vo: HashMap<u32, u32>,
    /// `LocalizedText` by id; `None` leaves every text empty.
    pub text: Option<crate::communicator::TextLookup>,
}

/// A response (`FUN_1405564f0`, 0x48 bytes).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DialogResponse {
    /// `+0x10`.
    pub unique_id: u32,
    /// `+0x20`.
    pub text: String,
    /// `+0x38`: a [`response_type`].
    pub kind: u32,
    /// `+0x3c`.
    pub quest: u32,
    /// `+0x40`: the `Quest2Reward` id.
    pub reward: u32,
    /// `+0x44`: the more-info line.
    pub more_info: u32,
}

/// The open dialog (`DAT_140c7dc60`).
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct DialogTracker {
    /// `+0x00`: a [`dialog_state`].
    pub state: u32,
    /// `+0x04` (`DAT_140c7dc64`): the NPC's unit, 0 for none.
    pub npc_unit: u32,
    /// `+0x08` (`DAT_140c7dc68`): the communicator's creature, 0 for none.
    pub comm_creature: u32,
    /// `+0x14`: only this quest's responses are built when not 0.
    pub quest_filter: u32,
    /// `+0x18`: the next more-info line.
    pub more_info: u32,
    /// `+0x38`: the NPC text, 0 for none.
    pub npc_text: u32,
    /// `+0x3c`: the text whose VO is used.
    pub vo_text: u32,
    /// `+0x40`: the VO, 0 for none.
    pub vo: u32,
    /// `+0x50` (`DAT_140c7dcb0`): the response text. `None` until the client first allocates it; ending a dialog
    /// empties it without freeing it.
    pub response_text: Option<String>,
    /// `+0x68`: the cached return line.
    pub return_line: u32,
    /// `+0x70`: the responses of each state.
    pub lists: [Vec<DialogResponse>; dialog_state::COUNT],
    /// `DAT_140c8af10`: the last response id.
    pub last_response: u32,
    /// The clear of the NPC text, made once the `Dialog_ShowState` before it has fired (module docs).
    pub clear_text_pending: bool,
    /// `+0x28`: the goodbye was said.
    pub farewell_said: bool,
}

impl DialogTracker {
    /// Whether a response of the quest with a type in `mask` is in any list.
    fn lists_quest(&self, quest: u32, mask: u32) -> bool {
        self.lists.iter().flatten().any(|r| r.quest == quest && r.kind < 32 && mask & (1 << r.kind) != 0)
    }
}

/// `FUN_1405588b0`: the state a TopicChoice response's type leads to.
pub fn topic_state(kind: u32) -> u32 {
    match kind {
        0..=5 => kind + 5,
        6 => dialog_state::QUEST_ACCEPT,
        7 => dialog_state::QUEST_COMPLETE,
        8 => dialog_state::QUEST_INCOMPLETE,
        _ => dialog_state::INACTIVE,
    }
}

impl Units {
    /// The same store with the dialog's static data.
    pub fn with_dialog_data(mut self, data: DialogData) -> Units {
        self.dialog_data = data;
        self
    }

    /// The open dialog's [`dialog_state`] (`DialogSys.GetState`).
    pub fn dialog_state(&self) -> u32 {
        self.dialog.borrow().state
    }

    /// The communicator creature of the open dialog, 0 for none (`DialogSys.GetCommCreatureId`).
    pub fn dialog_comm_creature(&self) -> u32 {
        self.dialog.borrow().comm_creature
    }

    /// The NPC unit of the open dialog, 0 for none.
    pub fn dialog_npc(&self) -> u32 {
        self.dialog.borrow().npc_unit
    }

    /// The response list of a state.
    pub fn dialog_list(&self, state: u32) -> Vec<DialogResponse> {
        self.dialog.borrow().lists.get(state as usize).cloned().unwrap_or_default()
    }

    /// `FUN_14050f770` / `FUN_140554ea0` without the event: empties the response text, sets the state to `Inactive`
    /// and forgets the NPC, the creature, the filter, the NPC text and the responses. With the dialog's NPC still
    /// known, the client also turns it back (`unit + 0xef0 = 3`, not done) and, if the player's interaction
    /// (`world + 0x6644`) is `0x25` TalkTo, ends it with 0x07EA `{0, 0x65}`.
    pub(crate) fn end_dialog(&self) {
        let npc = self.dialog.borrow().npc_unit;
        self.reset_dialog();
        if npc != 0 && self.interaction().1 == rows::TALK_TO {
            self.interaction_dropped();
        }
    }

    /// [`Self::end_dialog`] leaving the interaction.
    fn reset_dialog(&self) {
        let mut d = self.dialog.borrow_mut();
        if let Some(text) = d.response_text.as_mut() {
            text.clear();
        }
        d.state = dialog_state::INACTIVE;
        d.npc_unit = 0;
        d.comm_creature = 0;
        d.quest_filter = 0;
        d.more_info = 0;
        d.npc_text = 0;
        d.vo_text = 0;
        d.vo = 0;
        d.clear_text_pending = false;
        d.farewell_said = false;
        d.lists.iter_mut().for_each(Vec::clear);
    }

    /// `FUN_1405548f0`: says goodbye, queues `Dialog_Close` and ends the dialog.
    pub fn close_dialog(&self) {
        self.say_farewell();
        self.fire("Dialog_Close", Vec::new());
        self.end_dialog();
    }

    /// `FUN_140557c30`: the last words of the open dialog, and its NPC is no longer the player's target (module docs).
    fn say_farewell(&self) {
        let (npc, comm, said, text, vo) = {
            let mut d = self.dialog.borrow_mut();
            // A text that was shown is gone in the client.
            let text = if std::mem::take(&mut d.clear_text_pending) { 0 } else { d.npc_text };
            (d.npc_unit, d.comm_creature, d.farewell_said, text, d.vo)
        };
        if !said && (npc != 0 || comm != 0) {
            let (text, vo) = if text != 0 {
                (text, vo)
            } else {
                let lines = self.dialog_data.creatures.get(&self.dialog_creature()).map_or([0; 10], |c| c.goodbye_lines);
                let text = self.pick_line(&lines);
                (text, self.text_vo(text))
            };
            if text != 0 {
                self.dialog.borrow_mut().farewell_said = true;
                let line = self.format_dialog_text(text, 0);
                if comm != 0 {
                    let record = crate::communicator::CallRecord { creature: comm, text: line, vo, priority: true, ..Default::default() };
                    self.show_call(record);
                } else if let Some(u) = self.get(npc) {
                    self.system_line(NPC_SAY, 0, line.encode_utf16().collect(), u.name.clone());
                    self.speak(Speaker::Unit(npc), vo);
                }
            }
        }
        if npc != 0 && self.player_target() == npc {
            self.target_unit(0);
        }
        let mut d = self.dialog.borrow_mut();
        d.npc_text = 0;
        d.vo = 0;
    }

    /// The text of one of a creature's lines, 0 without any.
    fn pick_line(&self, lines: &[u32]) -> u32 {
        let lines: Vec<u32> = lines.iter().map(|&l| self.line_text(l)).filter(|&t| t != 0).collect();
        if lines.is_empty() { 0 } else { lines[self.clock() as usize % lines.len()] }
    }

    /// `FUN_1403dd1c0`: what a unit says when it is used for a service, a vendor's hello. By its creature's quests
    /// (`FUN_1405fbc40` for those it receives and gives; one that is not completed goes before one that is):
    /// - none started: a hello line, in its speech bubble alone;
    /// - the only ones started completed: its completed greeting, or that line;
    /// - else its return greeting, or a return line.
    ///
    /// A line of the last two is said on the `NPCSay` channel too. The voice is that of the greeting, else the line's.
    /// **PROVISIONAL**: the speech bubble and the gesture that goes with it are not shown.
    pub fn greet(&self, unit: u32) {
        let Some(u) = self.get(unit) else { return };
        let Some(info) = self.dialog_data.creatures.get(&u.creature_id).copied() else { return };
        let (gives, receives) = self.creature_quests(u.creature_id);
        let mut state = 0;
        for &q in receives.iter().chain(gives.iter().filter(|q| !receives.contains(q))) {
            let s = self.quest_state(q);
            if state == 0 || (state == 3 && s != 0) {
                state = s;
            }
        }
        let (greeting, line) = match state {
            0 => (self.pick_line(&info.hello_lines), 0),
            3 => (info.completed_greeting, self.line_text(info.completed_line)),
            _ => (info.return_greeting, self.pick_line(&info.return_lines)),
        };
        if line != 0 {
            let said = Some(self.format_dialog_text(greeting, 0)).filter(|t| !t.is_empty());
            let said = said.unwrap_or_else(|| self.format_dialog_text(line, 0));
            if !said.is_empty() {
                self.system_line(NPC_SAY, 0, said.encode_utf16().collect(), u.name.clone());
            }
        }
        let vo = Some(self.text_vo(greeting)).filter(|&v| v != 0).unwrap_or_else(|| self.text_vo(line));
        self.speak(Speaker::Unit(unit), vo);
    }

    /// 0x0358 DialogEnd (`0x1403eecd1` → `FUN_14050f770`): ends the dialog and queues `Dialog_Close`. The
    /// message's one field is not read.
    pub(crate) fn dialog_ended(&self) {
        self.close_dialog();
    }

    /// A `LocalizedText`'s text, "" for none.
    pub(crate) fn dialog_text(&self, id: u32) -> String {
        if id == 0 {
            return String::new();
        }
        self.dialog_data.text.as_ref().and_then(|t| t(id)).unwrap_or_default()
    }

    /// The text formatted for the quest (module docs: `target` and `quest` only).
    fn format_dialog_text(&self, id: u32, quest: u32) -> String {
        let text = self.dialog_text(id);
        if !text.contains('$') {
            return text;
        }
        let title = self.dialog_data.quests.get(&quest).map_or(String::new(), |q| self.dialog_text(q.title));
        self.format_text(&text, &[("target", self.player_name()), ("quest", title)])
    }

    /// The text's VO (`FUN_140211280(text) + 4`), 0 for none.
    pub(crate) fn text_vo(&self, id: u32) -> u32 {
        self.dialog_data.vo.get(&id).copied().unwrap_or(0)
    }

    /// The creature the dialog is with: the communicator's, or the NPC unit's.
    fn dialog_creature(&self) -> u32 {
        let (comm, npc) = {
            let d = self.dialog.borrow();
            (d.comm_creature, d.npc_unit)
        };
        if comm != 0 {
            return comm;
        }
        self.get(npc).map_or(0, |u| u.creature_id)
    }

    /// The quests a creature gives (`creatureInfo + 0x58`) and receives (`+ 0x60`), in quest id order (module
    /// docs).
    pub(crate) fn creature_quests(&self, creature: u32) -> (Vec<u32>, Vec<u32>) {
        let index = self.creature_quests.get_or_init(|| {
            let data = &self.communicator_data;
            let mut by_creature: HashMap<u32, (Vec<u32>, Vec<u32>)> = HashMap::new();
            for (&quest, creatures) in &data.givers {
                creatures.iter().for_each(|&c| by_creature.entry(c).or_default().0.push(quest));
            }
            for (&quest, creatures) in &data.receivers {
                creatures.iter().for_each(|&c| by_creature.entry(c).or_default().1.push(quest));
            }
            for (gives, receives) in by_creature.values_mut() {
                gives.sort_unstable();
                gives.dedup();
                receives.sort_unstable();
                receives.dedup();
            }
            by_creature
        });
        index.get(&creature).filter(|_| creature != 0).cloned().unwrap_or_default()
    }

    pub(crate) fn quest_flags(&self, quest: u32) -> u32 {
        self.quest_data.quests.get(&quest).map_or(0, |r| r.flags)
    }

    /// `FUN_1405582b0(type, quest, flag, idx)`: a response's text, formatted for the quest.
    pub fn response_text(&self, kind: u32, quest: u32, giver: bool, idx: u32) -> String {
        let q = self.dialog_data.quests.get(&quest).copied().unwrap_or_default();
        let or = |id: u32, fallback: u32| if id != 0 { id } else { fallback };
        let id = match kind {
            rt::VIEW_QUEST_ACCEPT | rt::VIEW_QUEST_COMPLETE | rt::VIEW_QUEST_INCOMPLETE => q.title,
            rt::GOODBYE => TEXT_GOODBYE,
            rt::VIEW_VENDING => TEXT_VENDING,
            rt::VIEW_TRAINING => TEXT_TRAINING,
            2 => TEXT_TRADESKILL_TRAINER,
            3 => TEXT_CRAFTING_STATION,
            4 => TEXT_GUILD_REGISTRAR,
            5 => TEXT_WAR_PARTY_REGISTRAR,
            rt::QUEST_COMPLETE => or(q.complete_response, TEXT_COMPLETE),
            rt::QUEST_ACCEPT => or(q.accept_response, TEXT_ACCEPT),
            rt::QUEST_INCOMPLETE => {
                or(if giver { q.giver_incomplete_response } else { q.receiver_incomplete_response }, TEXT_COMPLETE)
            }
            rt::QUEST_MORE_INFO => or(q.more_info_say.get(idx as usize).copied().unwrap_or(0), TEXT_MORE_INFO),
            rt::TEXT_DECLINE => TEXT_DECLINE,
            _ => 0,
        };
        self.format_dialog_text(id, quest)
    }

    /// `FUN_1405564f0`: appends a response to a state's list, its text the `text_kind` text (`giver` choosing the
    /// QuestIncomplete one).
    fn add_response(&self, (state, text_kind, giver): (u32, u32, bool), kind: u32, quest: u32, reward: u32, idx: u32) {
        let text = self.response_text(text_kind, quest, giver, idx);
        let mut d = self.dialog.borrow_mut();
        d.last_response = d.last_response.wrapping_add(1);
        let unique_id = d.last_response;
        d.lists[state as usize].push(DialogResponse { unique_id, text, kind, quest, reward, more_info: idx });
    }

    /// `FUN_14043d1f0` as the dialog calls it: a client row (flag 1 clear) delivering the quest whose conditions
    /// hold.
    fn quest_has_client_delivery_row(&self, quest: u32) -> bool {
        let data = &self.communicator_data;
        data.by_delivered
            .get(&quest)
            .into_iter()
            .flatten()
            .filter_map(|id| data.rows.get(id))
            .any(|r| r.flags & crate::communicator::FLAG_SERVER_ONLY == 0 && self.row_conditions_hold(r))
    }

    /// `FUN_140553030(quest, isComm)`: whether the quest can be turned in to this dialog.
    pub fn can_turn_in(&self, quest: u32, comm: bool) -> bool {
        let flags = self.quest_flags(quest);
        let state = self.quest_state(quest);
        if !comm {
            return state == 2 || (flags & QUEST_TURN_IN != 0 && self.quest_accept_check(quest, NPC_CHECK_MASK) == 0);
        }
        if flags & QUEST_COMM_RECEIVED_FROM_REC != 0 {
            let has_receiver = self.communicator_data.receivers.get(&quest).is_some_and(|r| !r.is_empty());
            return has_receiver && self.quest_has_client_delivery_row(quest);
        }
        if flags & QUEST_COMM_RECEIVED == 0 {
            return false;
        }
        state == 2
            || (flags & QUEST_TURN_IN != 0
                && flags & QUEST_OFFER != 0
                && self.quest_accept_check(quest, COMM_CHECK_MASK) == 0)
    }

    /// Whether the quest is in the inactive tree with a state other than Ignored (7).
    fn inactive_not_ignored(&self, quest: u32) -> bool {
        self.quest_inactive_state(quest).is_some_and(|s| s != 7)
    }

    /// `FUN_140555350`: fills the response lists (module docs).
    fn build_responses(&self) {
        let (comm, filter) = {
            let mut d = self.dialog.borrow_mut();
            d.lists.iter_mut().for_each(Vec::clear);
            (d.comm_creature != 0, d.quest_filter)
        };
        let creature = self.dialog_creature();
        let (gives, receives) = self.creature_quests(creature);
        let wanted = |q: &u32| filter == 0 || *q == filter;
        let listed = |q: u32| self.dialog.borrow().lists_quest(q, QUEST_TYPES);
        use dialog_state as st;
        // (a) receiver quests that can be turned in.
        let mut turned_in = Vec::new();
        for &q in receives.iter().filter(|q| wanted(q)) {
            if !self.can_turn_in(q, comm) {
                continue;
            }
            turned_in.push(q);
            self.add_response((st::TOPIC_CHOICE, rt::VIEW_QUEST_COMPLETE, false), rt::VIEW_QUEST_COMPLETE, q, 0, 0);
            let rewards = self.quest_data.rewards.get(&q).cloned().unwrap_or_default();
            let choices: Vec<u32> = rewards.iter().filter(|r| r.flags & REWARD_CHOICE != 0).map(|r| r.id).collect();
            if choices.is_empty() {
                self.add_response((st::QUEST_COMPLETE, rt::QUEST_COMPLETE, false), rt::QUEST_COMPLETE, q, 0, 0);
            }
            for reward in choices {
                self.add_response((st::QUEST_COMPLETE, rt::QUEST_COMPLETE, false), rt::QUEST_COMPLETE, q, reward, 0);
            }
            self.add_response((st::QUEST_COMPLETE, rt::GOODBYE, false), rt::GOODBYE, q, 0, 0);
        }
        // (b) giver quests to offer.
        for &q in gives.iter().filter(|q| wanted(q)) {
            if listed(q) {
                continue;
            }
            let flags = self.quest_flags(q);
            let offer = if comm {
                let state = self.quest_state(q);
                // PROVISIONAL: the quest object's byte +0x6d reads 0.
                let again = state == 3 && flags & QUEST_REPEATABLE != 0;
                flags & QUEST_OFFER != 0
                    && (self.quest_inactive_state(q).is_some() || again)
                    && self.quest_accept_check(q, COMM_CHECK_MASK) == 0
            } else {
                self.quest_accept_check(q, NPC_CHECK_MASK) == 0
            };
            if !offer {
                continue;
            }
            self.add_response((st::TOPIC_CHOICE, rt::VIEW_QUEST_ACCEPT, true), rt::VIEW_QUEST_ACCEPT, q, 0, 0);
            self.add_response((st::QUEST_ACCEPT, rt::QUEST_ACCEPT, true), rt::QUEST_ACCEPT, q, 0, 0);
            self.add_more_info(st::QUEST_ACCEPT, q);
            self.add_response((st::QUEST_ACCEPT, rt::TEXT_DECLINE, true), rt::GOODBYE, q, 0, 0);
            self.show_tutorial(raised::DIALOG_TOPIC);
        }
        // (c) giver quests in progress.
        for &q in gives.iter().filter(|q| wanted(q)) {
            if listed(q) {
                continue;
            }
            let state = self.quest_state(q);
            let receiver = receives.contains(&q);
            if !(state == 1 || (state == 2 && !receiver)) {
                continue;
            }
            if comm && !(self.quest_flags(q) & QUEST_OFFER != 0 && self.inactive_not_ignored(q)) {
                continue;
            }
            self.add_response((st::TOPIC_CHOICE, rt::VIEW_QUEST_INCOMPLETE, true), rt::VIEW_QUEST_INCOMPLETE, q, 0, 0);
            self.add_more_info(st::QUEST_INCOMPLETE, q);
            self.add_response((st::QUEST_INCOMPLETE, rt::QUEST_INCOMPLETE, true), rt::GOODBYE, q, 0, 0);
        }
        // (d) receiver quests in progress.
        for &q in receives.iter().filter(|q| wanted(q)) {
            if turned_in.contains(&q) || listed(q) || gives.contains(&q) || self.quest_state(q) != 1 {
                continue;
            }
            let flags = self.quest_flags(q);
            if comm
                && !(flags & QUEST_COMM_RECEIVED != 0
                    && flags & QUEST_COMM_RECEIVED_FROM_REC != 0
                    && self.inactive_not_ignored(q))
            {
                continue;
            }
            self.add_response((st::TOPIC_CHOICE, rt::VIEW_QUEST_INCOMPLETE, false), rt::VIEW_QUEST_INCOMPLETE, q, 0, 0);
            self.add_response((st::QUEST_INCOMPLETE, rt::QUEST_INCOMPLETE, false), rt::GOODBYE, q, 0, 0);
        }
        // The NPC's services (module docs).
        let npc = self.dialog.borrow().npc_unit;
        if !comm && filter == 0 {
            for (kind, &row) in (rt::VIEW_VENDING..).zip(&SERVICE_ROWS) {
                if self.activation_on(npc, row) {
                    self.add_response((st::TOPIC_CHOICE, kind, false), kind, 0, 0, 0);
                }
            }
        }
        if !self.dialog.borrow().lists[st::TOPIC_CHOICE as usize].is_empty() {
            self.add_response((st::TOPIC_CHOICE, rt::GOODBYE, false), rt::GOODBYE, 0, 0, 0);
        }
    }

    /// The quest's more-info responses: one for each `localizedTextIdMoreInfoText00..04`, up to the first that is 0 or
    /// whose text is empty (`0x140555840`, `0x140555a80`).
    fn add_more_info(&self, state: u32, quest: u32) {
        let texts = self.dialog_data.quests.get(&quest).map(|q| q.vo_texts).unwrap_or_default();
        for idx in 0..5u32 {
            if self.dialog_text(texts[8 + idx as usize]).is_empty() {
                break;
            }
            self.add_response((state, rt::QUEST_MORE_INFO, true), rt::QUEST_MORE_INFO, quest, 0, idx);
        }
    }

    /// `FUN_140554580(creature, quest)`: opens the communicator dialog. Returns whether it opened.
    pub fn open_comm_dialog(&self, creature: u32, quest: u32) -> bool {
        self.end_dialog();
        {
            let mut d = self.dialog.borrow_mut();
            d.npc_unit = 0;
            d.comm_creature = creature;
            d.quest_filter = quest;
        }
        let opened = self.build_dialog(false, false);
        if opened {
            log::debug!(target: "lua", "dialog: visual effect of GameFormula {OPEN_EFFECT_FORMULA} on the player");
        }
        opened
    }

    /// S2C 0x0357 DialogStart (`FUN_140554510`).
    pub(crate) fn dialog_start(&self, m: &DialogStart) {
        // FUN_140554470, PROVISIONAL: the NPC and the player known and alive; the range is not checked.
        let alive = |id: u32| self.get(id).is_some_and(|u| !u.dead);
        if !alive(m.unit_id) || !self.player().is_some_and(alive) {
            return;
        }
        self.reset_dialog();
        {
            let mut d = self.dialog.borrow_mut();
            d.npc_unit = m.unit_id;
            d.comm_creature = 0;
            d.quest_filter = 0;
        }
        self.build_dialog(false, false);
    }

    /// `FUN_1405546b0(keep, reshow)`: builds the responses and enters TopicChoice, or closes. Returns whether it
    /// opened.
    fn build_dialog(&self, keep: bool, reshow: bool) -> bool {
        if !keep {
            let mut d = self.dialog.borrow_mut();
            d.npc_text = 0;
            d.vo_text = 0;
            d.vo = 0;
        }
        self.build_responses();
        let (topics, comm) = {
            let d = self.dialog.borrow();
            (d.lists[dialog_state::TOPIC_CHOICE as usize].len(), d.comm_creature != 0)
        };
        if topics <= 1 {
            self.close_dialog();
            return false;
        }
        if comm {
            log::debug!(target: "lua", "dialog: communicator VO object set up (FUN_14043cb30)");
        } else {
            self.push_request(ClientRequest::DialogOpened(DialogOpened {}));
        }
        self.enter_dialog_state(dialog_state::TOPIC_CHOICE, 0, !reshow);
        true
    }

    /// `FUN_1405581c0(primary, alt, useVO)`: the NPC text and its VO.
    fn set_npc_text(&self, primary: u32, alt: u32) {
        let text = if !self.dialog_text(primary).is_empty() { primary } else { alt };
        let mut vo_text = text;
        let mut vo = self.text_vo(text);
        if vo == 0 && alt != 0 {
            vo_text = alt;
            vo = self.text_vo(alt);
        }
        let mut d = self.dialog.borrow_mut();
        d.npc_text = text;
        // The clear that is still to come was the text's before.
        d.clear_text_pending = false;
        d.vo_text = vo_text;
        d.vo = vo;
    }

    /// `FUN_14077c8b0(creature, mode, quest, idx)`: the `questVOTextType` of a quest line. Modes: 0 viewing the quest,
    /// 1 accept, 2 decline, 3 complete, 5 more info.
    pub fn vo_text_kind(&self, creature: u32, mode: u32, quest: u32, idx: u32) -> u32 {
        match mode {
            1 => 1,
            2 => 3,
            3 => 6,
            5 => {
                if idx < 5 {
                    8 + idx
                } else {
                    0xe
                }
            }
            0 => {
                let state = self.quest_state(quest);
                let data = &self.communicator_data;
                let has = |m: &HashMap<u32, Vec<u32>>| m.get(&quest).is_some_and(|l| l.contains(&creature));
                if creature != 0 && has(&data.receivers) {
                    match state {
                        1 | 4 => return 4,
                        2 => return 5,
                        _ => {}
                    }
                }
                if creature != 0 && has(&data.givers) && matches!(state, 1 | 2) {
                    return 2;
                }
                if creature == 0 {
                    match state {
                        1 => return 1,
                        2 => return 5,
                        _ => {}
                    }
                }
                0
            }
            _ => 0,
        }
    }

    /// A random line's text (`FUN_14077cc50` -> `FUN_140612e30`; module docs: its own text).
    fn line_text(&self, line: u32) -> u32 {
        self.dialog_data.line_texts.get(&line).copied().unwrap_or(0)
    }

    /// `FUN_140557fd0(quest, mode)`: the NPC text of a quest line, with a random line as the alternative.
    fn set_quest_npc_text(&self, quest: u32, mode: u32, idx: u32) {
        let creature = self.dialog_creature();
        let kind = self.vo_text_kind(creature, mode, quest, idx);
        let primary =
            self.dialog_data.quests.get(&quest).and_then(|q| q.vo_texts.get(kind as usize).copied()).unwrap_or(0);
        // FUN_14077cb20, PROVISIONAL: the first line.
        let line = self.dialog_data.random_lines.get(&(quest, kind)).and_then(|l| l.first().copied()).unwrap_or(0);
        self.set_npc_text(primary, self.line_text(line));
        // Viewing a quest and its more info go without a voice (`DAT_140c4d0d0` and `DAT_140c4d190`, off; those of the
        // greeting, the goodbye and the other answers are on).
        if matches!(mode, 0 | 5) {
            let mut d = self.dialog.borrow_mut();
            (d.vo_text, d.vo) = (0, 0);
        }
    }

    /// The text id of the `CommunicatorMessages` row behind the quest: `FUN_14043d050` for an Achieved quest, else
    /// `FUN_14043cff0` (the pending call's row). 0 for none.
    fn comm_row_text(&self, quest: u32) -> u32 {
        let row = if self.quest_state(quest) == 2 {
            self.achieved_layout_row(quest).map(|r| r.id)
        } else {
            self.communicator.borrow().pending.iter().find(|e| e.quest == quest && e.row != 0).map(|e| e.row)
        };
        row.and_then(|id| self.communicator_data.rows.get(&id)).map_or(0, |r| r.text_id)
    }

    /// `FUN_140557470` then `FUN_140557e50`: the TopicChoice greeting.
    pub(crate) fn pick_greeting(&self) {
        let (comm, filter) = {
            let d = self.dialog.borrow();
            (d.comm_creature != 0, d.quest_filter)
        };
        let creature = self.dialog_creature();
        let info = self.dialog_data.creatures.get(&creature).copied().unwrap_or_default();
        let (gives, receives) = self.creature_quests(creature);
        let wanted = |q: &u32| filter == 0 || *q == filter;
        let in_progress = gives.iter().copied().filter(wanted).find(|&q| matches!(self.quest_state(q), 1 | 2));
        match in_progress {
            Some(q) => {
                let row_text = if comm { self.comm_row_text(q) } else { 0 };
                if row_text != 0 && !self.dialog_text(row_text).is_empty() {
                    self.set_npc_text(row_text, 0);
                } else {
                    let line = {
                        let mut d = self.dialog.borrow_mut();
                        if d.return_line == 0 {
                            // PROVISIONAL: the first return line, not a random one.
                            d.return_line = info.return_lines.iter().copied().find(|&l| l != 0).unwrap_or(0);
                        }
                        d.return_line
                    };
                    self.set_npc_text(info.return_greeting, self.line_text(line));
                }
            }
            None => self.set_npc_text(info.default_greeting, self.line_text(info.intro_line)),
        }
        if !comm {
            log::debug!(target: "lua", "dialog: the NPC plays its talk emote");
            return;
        }
        if self.dialog.borrow().npc_text != 0 {
            return;
        }
        // FUN_140557e50: a giver quest in the inactive tree with a pending row, or an Achieved receiver quest with a
        // row.
        let pending = gives.iter().copied().filter(wanted).filter(|&q| self.quest_inactive_state(q).is_some());
        let achieved = receives.iter().copied().filter(wanted).filter(|&q| self.quest_state(q) == 2);
        if let Some(text) = pending.chain(achieved).map(|q| self.comm_row_text(q)).find(|&t| t != 0) {
            self.set_npc_text(text, 0);
        }
    }

    /// Queues `Dialog_ShowState(state[, Game.Quest])` (`FUN_140426120`).
    fn fire_show_state(&self, state: u32, quest: u32) {
        let mut args = vec![EventArg::Int(state.into())];
        if quest != 0 && self.quest_known(quest) {
            args.push(EventArg::Quest(quest));
        }
        self.fire("Dialog_ShowState", args);
    }

    /// `FUN_140558930(state, quest, flag)`: enters a state (module docs).
    pub(crate) fn enter_dialog_state(&self, state: u32, quest: u32, flag: bool) {
        {
            let mut d = self.dialog.borrow_mut();
            d.state = state;
            d.more_info = 0;
            // The text of the state before went with it.
            if std::mem::take(&mut d.clear_text_pending) {
                d.npc_text = 0;
                d.vo = 0;
            }
        }
        use dialog_state as st;
        match state {
            st::INACTIVE => self.close_dialog(),
            st::TOPIC_CHOICE => {
                let silent_call = {
                    let d = self.dialog.borrow();
                    d.comm_creature != 0 && d.npc_text == 0
                };
                if flag || silent_call {
                    self.pick_greeting();
                }
                self.fire_show_state(state, quest);
            }
            st::QUEST_ACCEPT => {
                self.set_quest_npc_text(quest, 0, 0);
                self.fire_show_state(state, quest);
                self.show_tutorial(raised::DIALOG_OFFER);
            }
            st::QUEST_COMPLETE => {
                self.set_quest_npc_text(quest, 0, 0);
                let text = self.response_text(rt::QUEST_COMPLETE, quest, false, 0);
                self.dialog.borrow_mut().response_text = Some(text);
                self.fire_show_state(state, quest);
            }
            st::QUEST_INCOMPLETE => {
                self.set_quest_npc_text(quest, 0, 0);
                self.fire_show_state(state, quest);
            }
            _ => {
                // States 5..10 hand off to the NPC's service (0x07EA), which takes the dialog's place.
                let npc = self.dialog.borrow().npc_unit;
                let row = SERVICE_ROWS.get(state.wrapping_sub(st::VENDING) as usize).copied();
                if !row.is_some_and(|r| self.open_interaction(npc, r)) || self.dialog.borrow().npc_unit != 0 {
                    self.close_dialog();
                }
            }
        }
        if (st::TOPIC_CHOICE..=st::QUEST_INCOMPLETE).contains(&state) {
            self.dialog.borrow_mut().clear_text_pending = true;
        }
    }

    /// Back to TopicChoice when it has more than one topic besides the Goodbye, else close (`0x140556ea7`,
    /// `0x140556938`). What the NPC just said stays.
    fn back_or_close(&self) {
        let (topics, filter) = {
            let d = self.dialog.borrow();
            (d.lists[dialog_state::TOPIC_CHOICE as usize].len(), d.quest_filter)
        };
        if topics > 2 {
            let greet = self.dialog.borrow().comm_creature != 0 && self.dialog.borrow().npc_text == 0;
            self.enter_dialog_state(dialog_state::TOPIC_CHOICE, filter, greet);
        } else {
            self.close_dialog();
        }
    }

    /// `DialogResponse:Select` (`FUN_140556780`): the response must be in the current state's list.
    pub fn dialog_select(&self, unique_id: u32) {
        let (state, response) = {
            let d = self.dialog.borrow();
            let list = d.lists.get(d.state as usize);
            (d.state, list.and_then(|l| l.iter().find(|r| r.unique_id == unique_id).cloned()))
        };
        let Some(r) = response else { return };
        self.fire("Dialog_ResponseText", vec![EventArg::Str(r.text.clone())]);
        use dialog_state as st;
        match (state, r.kind) {
            (st::TOPIC_CHOICE, kind) => self.enter_dialog_state(topic_state(kind), r.quest, true),
            (st::QUEST_ACCEPT, rt::QUEST_ACCEPT) => self.dialog_accept(r.quest),
            (st::QUEST_ACCEPT, rt::QUEST_MORE_INFO) => self.dialog_more_info(r.quest, r.more_info),
            (st::QUEST_ACCEPT, _) => self.dialog_decline(r.quest),
            (st::QUEST_COMPLETE, rt::QUEST_COMPLETE) => self.dialog_complete(r.quest, r.reward),
            (st::QUEST_COMPLETE | st::QUEST_INCOMPLETE, _) => self.back_or_close(),
            _ => {}
        }
    }

    /// `FUN_140556b20(quest)`: accepts the quest, or refuses with a floater.
    fn dialog_accept(&self, quest: u32) {
        let code = self.quest_accept_check(quest, !0);
        if code != 0 {
            let text = match code {
                3 => TEXT_REFUSE_LEVEL,
                0xf => TEXT_REFUSE_CAP,
                _ => TEXT_REFUSE,
            };
            if let Some(p) = self.player() {
                self.fire("GenericFloater", vec![self.unit_arg(p), EventArg::Str(self.dialog_text(text))]);
            }
            return;
        }
        {
            let mut d = self.dialog.borrow_mut();
            if d.quest_filter == quest {
                d.quest_filter = 0;
            }
        }
        if self.quest_state(quest) == 4 {
            self.push_request(ClientRequest::QuestRetry(QuestRetry { quest_id: quest as u16 }));
        } else {
            let giver_item = ItemLocation { location: 300, slot: 0xFFFF_FFFF };
            self.push_request(ClientRequest::QuestAccept(QuestAccept { giver_item, quest_id: quest as u16 }));
        }
        self.set_quest_npc_text(quest, 1, 0);
        self.play_context_sound(SOUND_ACCEPT);
    }

    /// `FUN_140557000(quest, reward)`: turns the quest in (module docs: the TradeskillTier refusal is not made).
    fn dialog_complete(&self, quest: u32, reward: u32) {
        self.set_quest_npc_text(quest, 3, 0);
        let by_communicator = self.dialog.borrow().comm_creature != 0;
        let m = QuestComplete { quest_id: quest as u16, reward_id: reward as u16, by_communicator };
        self.push_request(ClientRequest::QuestComplete(m));
    }

    /// `FUN_140557340(quest, idx)`: the next (or, with `Quest2.flags` 0x20000, the chosen) more-info line.
    fn dialog_more_info(&self, quest: u32, idx: u32) {
        let jump = self.quest_flags(quest) & QUEST_MORE_INFO_ANY != 0;
        let line = {
            let mut d = self.dialog.borrow_mut();
            if jump {
                d.more_info = idx;
            }
            d.more_info
        };
        self.set_quest_npc_text(quest, 5, line);
        if !jump {
            let mut d = self.dialog.borrow_mut();
            d.more_info += 1;
        }
        self.fire_show_state(dialog_state::QUEST_ACCEPT, quest);
        self.dialog.borrow_mut().clear_text_pending = true;
    }

    /// `FUN_140556de0(quest)`: declines the offer.
    fn dialog_decline(&self, quest: u32) {
        self.play_context_sound(SOUND_DECLINE);
        self.set_quest_npc_text(quest, 2, 0);
        if self.dialog.borrow().comm_creature != 0 {
            self.show_tutorial(raised::COMM_DECLINED);
        }
        self.back_or_close();
    }

    /// The clear of the NPC text (`+0x38`, `+0x40`), once its `Dialog_ShowState` has fired.
    pub(crate) fn dialog_after_events(&self) {
        let mut d = self.dialog.borrow_mut();
        if std::mem::take(&mut d.clear_text_pending) {
            d.npc_text = 0;
            d.vo = 0;
        }
    }

    /// 0x035C QuestState with a dialog open (`FUN_140554970`, module docs): `quest` is now in `state`.
    pub(crate) fn dialog_quest_changed(&self, quest: u32, state: u32) {
        use dialog_state as st;
        let lists = |list: u32| {
            let d = self.dialog.borrow();
            d.lists[list as usize].iter().any(|r| r.quest == quest && QUEST_TYPES >> r.kind & 1 != 0)
        };
        let listed = match state {
            1 => lists(st::QUEST_ACCEPT),
            2 => lists(st::QUEST_INCOMPLETE),
            3 => lists(st::QUEST_COMPLETE),
            _ => self.dialog.borrow().lists_quest(quest, QUEST_TYPES),
        };
        if self.dialog.borrow().state == st::INACTIVE || !listed {
            return;
        }
        self.build_responses();
        let (topics, more) = {
            let d = self.dialog.borrow();
            let some = |list: u32| !d.lists[list as usize].is_empty();
            (d.lists[st::TOPIC_CHOICE as usize].len(), some(st::QUEST_ACCEPT) || some(st::QUEST_COMPLETE))
        };
        let (stays, greet) = if matches!(state, 1 | 3) { (more, false) } else { (topics >= 2, true) };
        if stays {
            self.enter_dialog_state(st::TOPIC_CHOICE, 0, greet);
        } else {
            self.close_dialog();
        }
        if state == 3 {
            self.play_context_sound(SOUND_COMPLETE);
        }
    }

    /// `FUN_140556670(quest)`: the TopicChoice list in TopicChoice, else the current state's responses for the
    /// quest, leaving out the more-info lines other than the next one unless the quest lets any be chosen.
    pub fn dialog_responses(&self, quest: u32) -> Vec<DialogResponse> {
        let d = self.dialog.borrow();
        let Some(list) = d.lists.get(d.state as usize) else { return Vec::new() };
        if d.state == dialog_state::TOPIC_CHOICE {
            return list.clone();
        }
        let any = self.quest_flags(quest) & QUEST_MORE_INFO_ANY != 0;
        list.iter()
            .filter(|r| r.quest == quest)
            .filter(|r| r.kind != rt::QUEST_MORE_INFO || any || r.more_info == d.more_info)
            .cloned()
            .collect()
    }

    /// `GetViewableQuest(id)`: whether a quest response (mask `0x2dc0`) for the quest is in any list.
    pub fn dialog_viewable_quest(&self, quest: u32) -> bool {
        self.dialog.borrow().lists_quest(quest, QUEST_TYPES)
    }

    /// `GetNPCText([quest])`: the NPC text formatted for the quest and its VO, `None` without one.
    pub fn dialog_npc_text(&self, quest: u32) -> Option<(String, u32)> {
        let (text, vo_text) = {
            let d = self.dialog.borrow();
            (d.npc_text, d.vo_text)
        };
        if text == 0 {
            return None;
        }
        // FUN_1406132e0: the VO of `+0x3c`.
        Some((self.format_dialog_text(text, quest), self.text_vo(vo_text)))
    }
}

/// A `Game.DialogResponse` (`FUN_14072f540`): the client pushes the refcounted response; here, a copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaDialogResponse(pub DialogResponse);

impl UserData for LuaDialogResponse {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_meta_method("__eq", |_, a, b: Value| {
            let b = b.as_userdata().and_then(|u| u.borrow::<LuaDialogResponse>().ok().map(|r| r.0.unique_id));
            Ok(b == Some(a.0.unique_id))
        });
        m.add_method("GetText", |_, r, ()| Ok(r.0.text.clone()));
        m.add_method("GetType", |_, r, ()| Ok(r.0.kind));
        // 0x14072fa10.
        m.add_method("GetQuestId", |_, r, ()| Ok(r.0.quest));
        m.add_method("GetRewardId", |_, r, ()| Ok(r.0.reward));
        // 0x14072f9c0.
        m.add_method("GetUniqueId", |_, r, ()| Ok(r.0.unique_id));
        // FUN_140556780.
        m.add_method("Select", |lua, r, ()| {
            if let Some(u) = units(lua) {
                fire_now(lua, &u, || u.dialog_select(r.0.unique_id));
                u.dialog_after_events();
            }
            Ok(())
        });
    }
}

/// A `Game.CommDialog` (`FUN_1407421d0`): the formatted NPC text and its VO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaCommDialog {
    pub text: String,
    pub vo: u32,
}

impl UserData for LuaCommDialog {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // 0x1407422b0.
        m.add_method("GetText", |_, c, ()| Ok(c.text.clone()));
        // 0x140742350.
        m.add_method("HasVO", |_, c, ()| Ok(c.vo != 0));
        // 0x1407423c0: plays the VO through `DAT_140c7dc80`, the open dialog's, returns whether there is one.
        m.add_method("PlayVO", |lua, c, ()| {
            if let Some(u) = units(lua) {
                let (npc, comm) = (u.dialog.borrow().npc_unit, u.dialog.borrow().comm_creature);
                if npc != 0 {
                    u.speak(Speaker::Unit(npc), c.vo);
                } else if comm != 0 {
                    u.speak(Speaker::Communicator { spam: false }, c.vo);
                }
            }
            Ok(c.vo != 0)
        });
    }
}

/// An integer argument, 0 for anything else.
fn int_arg(v: &Value) -> u32 {
    match v {
        Value::Integer(i) => *i as u32,
        Value::Number(n) => *n as i64 as u32,
        _ => 0,
    }
}

/// `DialogSys`. Reads the dialog of the attached [`Units`].
#[derive(Default)]
pub struct DialogSysLib;

impl ApiModule for DialogSysLib {
    fn name(&self) -> &'static str {
        "DialogSys"
    }

    /// `DialogSys` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x14050f600: the state as a number.
        t.set(
            "GetState",
            lua.create_function(|lua, ()| Ok(units(lua).map_or(0, |u| u.dialog_state())))?,
        )?;
        // FUN_14050f630: `GetResponses(idQuest)`, a list of `DialogResponse`s (`FUN_140556670`), nothing when empty.
        t.set(
            "GetResponses",
            lua.create_function(|lua, v: Value| {
                let list = units(lua).map(|u| u.dialog_responses(int_arg(&v))).unwrap_or_default();
                if list.is_empty() {
                    return Ok(MultiValue::new());
                }
                let out = lua.create_table()?;
                for r in list {
                    out.raw_push(LuaDialogResponse(r))?;
                }
                Ok(MultiValue::from_vec(vec![Value::Table(out)]))
            })?,
        )?;
        // FUN_14050f770: ends the dialog and fires `Dialog_Close`. Returns nothing.
        t.set(
            "End",
            lua.create_function(|lua, _: MultiValue| {
                match units(lua) {
                    Some(u) => fire_now(lua, &u, || u.close_dialog()),
                    None => {
                        crate::host::host(lua).fire(lua, "Dialog_Close", &MultiValue::new());
                    }
                }
                Ok(())
            })?,
        )?;
        // FUN_14050f800: `GetViewableQuest(idQuest)`, the `Quest` of a quest response (types 6, 7, 8, 10, 11 or
        // 13) for that quest in any state's list, or nothing.
        t.set(
            "GetViewableQuest",
            lua.create_function(|lua, v: Value| {
                let quest = int_arg(&v);
                let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
                if quest == 0 || !u.dialog_viewable_quest(quest) || !u.quest_known(quest) {
                    return Ok(MultiValue::new());
                }
                Ok(MultiValue::from_vec(vec![EventArg::Quest(quest).into_value(lua)?]))
            })?,
        )?;
        // 0x14050f8a0: the communicator creature, nothing when 0.
        t.set(
            "GetCommCreatureId",
            lua.create_function(|lua, ()| {
                let id = units(lua).map_or(0, |u| u.dialog_comm_creature());
                Ok(if id == 0 { MultiValue::new() } else { MultiValue::from_vec(vec![Value::Integer(id.into())]) })
            })?,
        )?;
        // 0x14050f8d0 → FUN_140649870: nothing without an NPC, nil for an NPC the client no longer has, else its
        // `Unit`.
        t.set(
            "GetNPC",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
                let id = u.dialog_npc();
                if id == 0 {
                    return Ok(MultiValue::new());
                }
                let v = match u.get(id) {
                    Some(_) => Value::UserData(lua.create_userdata(LuaUnit(id))?),
                    None => Value::Nil,
                };
                Ok(MultiValue::from_vec(vec![v]))
            })?,
        )?;
        // FUN_14050f8f0: `GetNPCText([idQuest])`, a `CommDialog` of the NPC text formatted for the quest, nil
        // without one.
        t.set(
            "GetNPCText",
            lua.create_function(|lua, v: Value| {
                let text = units(lua).and_then(|u| u.dialog_npc_text(int_arg(&v)));
                Ok(text.map(|(text, vo)| LuaCommDialog { text, vo }))
            })?,
        )?;
        // FUN_14050fa10: the response text, nil before the client first allocates it.
        t.set(
            "GetResponseText",
            lua.create_function(|lua, ()| Ok(units(lua).and_then(|u| u.dialog.borrow().response_text.clone())))?,
        )?;
        // FUN_14050fa60: with an NPC the client has, bit 9 of its flags (`unit + 0x28`); otherwise nothing.
        // **PROVISIONAL**: that flag is not kept on the units yet, so it reads false.
        t.set(
            "IsItemQuestGiver",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(MultiValue::new()) };
                let id = u.dialog_npc();
                Ok(if id != 0 && u.get(id).is_some() {
                    MultiValue::from_vec(vec![Value::Boolean(false)])
                } else {
                    MultiValue::new()
                })
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "DialogSys")?;
        Ok(t)
    }
}
