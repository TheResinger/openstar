//! The communicator manager (`DAT_140c7cc70`) and `CommunicatorLib` (preloaded, opener `0x140757c50`): the Datachron
//! calls of `CommunicatorMessages.tbl` (`spec/rules/quests.md` §8), the server's 0x0757 / 0x073A calls and the
//! events the Datachron and CommDisplay addons build their call screens from.
//!
//! ## Static data
//!
//! [`CommunicatorData`] holds the `CommunicatorMessages.tbl` rows ([`CommRow`], columns verified against the table),
//! the quest -> rows index `DAT_140c7cd18` (each row under its `quest00..02`, used by `FUN_14043d050`) and the list
//! map `DAT_140c7cd38` that the world-ready scan (`FUN_14043aff0`) and `FUN_14043d1f0` walk. **PROVISIONAL:** the
//! key of `DAT_140c7cd38` is not read; `FUN_14043d1f0` looks it up by quest id, so it is taken to be the rows by
//! `questIdDelivered` (rows that deliver none are not listed).
//!
//! A quest's giver and receiver lists (`CQuest + 0x78` / `+ 0x88`) are kept here too. **PROVISIONAL:** they are
//! taken to be built from `Creature2.tbl` `questIdGiven00..24` / `questIdReceive00..24` (the columns the dialog and
//! the overhead quest icons read, `spec/protocol/_QUESTING.md`, `spec/rules/creature-presentation.md`), in table
//! order.
//!
//! ## The manager
//!
//! [`Communicator`] mirrors the manager's fields: the pending quest calls (`+0x08`), the spam shown this session
//! (`+0x18`), the spam seq -> path mission map (`+0x20`), the delayed calls (`DAT_140c7cd58`), the scan-enabled and
//! world-ready flags (`DAT_140c7cd60` / `DAT_140c7cd64`), the ring timer (`DAT_140c7cd6c`, seconds) and the
//! suppress-ring flag (`DAT_140c7cd70`), and the two seq counters (`DAT_140c658e0` spam, `DAT_140c658e4` quest
//! calls; pre-increment, so the first id is 1).
//!
//! ## Show (`FUN_14043bf30` / `FUN_14043c1a0`)
//!
//! [`Units::show_call`]: a record with empty text and no quest shows nothing. A spam record (no quest) drops when a
//! spam entry already has its row (unless the row is repeatable, flag 2, which replaces it), takes the next spam
//! seq, is listed and fires `Communicator_ShowSpamMsg(seq, creatureId, strText, bPriority)`. A quest call passes the
//! gates of `quests.md` §8.3 ([`Units::call_gates_pass`]), drops when a pending call has its quest, mentions an
//! `Unknown` quest (local state 5 and C2S 0x0360 `{quest, 1}`), takes the next quest seq, is listed and fires
//! `Communicator_UpdateCallback(1, bReceiver)`, then `Communicator_ShowQuestMsg(seq, creatureId, Game.Quest,
//! strText)`, and starts the 15 s ring unless the communicator dialog is open.
//!
//! ## Sources
//!
//! - S2C 0x0757 (`FUN_14043b7b0`): the row needs flag 1; a delayed row is scheduled, else with `skip_if_shown` a row
//!   whose conditions fail (`FUN_14043d3d0 != 0`) is dropped; else built (`FUN_14043cc10`) and shown.
//! - S2C 0x073A (`FUN_14043b880`): a rowless spam record from the `LocalizedMessage`.
//! - The auto scan (`FUN_14043b4e0`) on 0x035C quest state, 0x0361 objective progress, the player's zone
//!   (`FUN_14043b3f0`) and level (`FUN_14043b4a0`): client rows (flag 1 clear) whose conditions hold are scheduled or
//!   shown.
//! - The world-ready scan (`FUN_14043aff0`, [`Units::communicator_world_ready`]).
//! - Path missions (`FUN_14056f210` -> `FUN_14043bbc0`, [`Units::communicator_path_call`]).
//!
//! ## Condition evaluator (`FUN_14043d3d0`)
//!
//! [`Units::row_conditions_hold`]: `worldId`, `worldZoneId` (the current zone or one under it, `FUN_14043d7e0`),
//! `minLevel` / `maxLevel` against the player's level, `quest00..02` / `state00..02` (`FUN_14043d870`,
//! [`Units::quest_state_matches`]), `factionId` / `raceId` / `classId`, the reputation range and `prerequisiteId`.
//!
//! It then fails a delayed row delivering a quest that is already waiting (code 0xd), and ends with the delivery
//! check `FUN_14043d650(questIdDelivered, creatureId)` ([`Units::call_gates_pass`]). It does not test flag 1: the
//! scan indexes leave flag-1 rows out (`FUN_14043add0`), and 0x0757 accepts only flag-1 rows.
//!
//! **PROVISIONAL / not built:**
//! - Only pass / fail is kept, not the return codes (1..0x13).
//! - `factionId` is compared with the player's registered faction (`unit + 0x110`), 0 and 2 meaning any.
//! - A prerequisite with a condition `crate::prerequisite` does not build fails.
//! - No player unit fails every row that needs the player (level, faction, race, class, prerequisite).
//! - `FUN_140552550` (the accept checks the inactive-quest delivery check runs with mask `0xfffffdff`) is built for
//!   the player (code 1), a quest with flag 0x400 that is not in the inactive list (bit 9, code 11), already active /
//!   completed (bit 0, code 2), faction (bit 12, code 14), race and class (bits
//!   2 and 3, codes 4 and 5), `preq_level` and `preq_quest0..02` with `preq_flags` (bits 1 and 6, codes 3 and 8), the
//!   prerequisite (bit 10, code 12), the path (bit 11, code 13) and the active-quest cap (bit 13, `GameFormula` 655,
//!   code 15); its other checks (episode unlock, exclusions, reputation, housing, the daily and contract pools) pass.
//! - The scan indexes (`FUN_14043add0`, flag-1 rows left out): `worldZoneId` (`DAT_140c7ccb0`, the zone hook walks
//!   the zone and its parents), `minLevel` (`DAT_140c7ccd0`, the level hook looks up the new level),
//!   `factionIdReputation` (`DAT_140c7ccf0`, the reputation hook in 0x01A5's `FUN_1403cae70`,
//!   [`Units::communicator_reputation_changed`]) and `quest00..02` (`DAT_140c7cd10`). `questIdDelivered` (`DAT_140c7cd30`) lists every row.
//! - The level hook runs when an applied message changes the registered player's level; the zone hook from
//!   [`Units::set_player_zone`] when the zone changes.
//! - A row scheduled while it is already waiting is not scheduled again.
//! - The manager reset (`FUN_14043c620` from `FUN_14043af30`) is [`Units::communicator_reset`], which no host calls yet.
//! - The record text is the row's `localizedTextIdMessage` with the variable `target` bound to the player's name
//!   (as `PathMission:GetSummary` does); the second key (`DAT_140b0a7c8`, `self`) is not bound. A
//!   0x073A text is its `LocalizedMessage` formatted with each argument under `self` / `target`, its name and its
//!   index ([`Units::format_text`]); how the client builds those arguments (`FUN_1406416d0`) is not reproduced in
//!   full.
//! - The VO id (record `+0x38`) is the text's `soundEventId` ([`crate::dialog`] on the female one). `PlaySpamVO` is false
//!   where the host plays no voices; a 0x073A text's VO is not kept.
//! - Sounds (call 0x3e, ring 0x38, end 0x92, ignore 0xb1) are logged, not played.
//! - The ring timer counts down from the host clock ([`Units::set_clock`]): `dt` is the clock step in seconds. As in
//!   the client, a timer that lands on exactly 0 ends without `Communicator_EndIncoming`.
//! - `bPriority` is passed as a boolean (the event format `DAT_140b0087c` was not read).
//! - `CallContact` / `CallbackLastContact` pick the call as `FUN_14043c700` does and open the communicator dialog
//!   (`FUN_140554580`, [`crate::dialog`]); when it opens the ring stops (ring timer 0, `Communicator_EndIncoming`).
//!   `IsVisible` is whether that dialog is open (`DAT_140c7dc68 != 0`). `Close` (`FUN_140554ea0(dlg, 1)`) ends an
//!   open dialog and fires `Dialog_Close`; PROVISIONAL: the second argument is taken to be "fire the event", and
//!   with no dialog open nothing fires. The dialog's `FUN_14043d1f0` looks for a row that can play, server-only
//!   rows (flag 1) left out; `CallContact` has it only ask that a row delivers the quest and that the delivery is allowed.
//! - `QueueMessage` fires `Communicator_ShowQueuedMsg` at once when idle and queues it behind a running one
//!   otherwise; the notification queue's type timeout and gap (`DAT_140c65a28`) are not modelled.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::rc::Rc;

use mlua::{Lua, MultiValue, RegistryKey, Table, Value};
use openstar_wire::{
    AsciiString, AsciiStringBody, CommunicatorMessage, CommunicatorText, LocalizedArgBody, LocalizedMessage,
    QuestMentioned,
};

use crate::host::host;
use crate::module::ApiModule;
use crate::ui_event::{fire_now, EventArg};
use crate::unit::{units, ClientRequest, Units};

/// `InputAction.tbl` 6, `Communicator`: the world's listener takes the last call (`FUN_1404d7a10`, `0x1404d7b2a`:
/// [`Units::call_contact`] with no quest).
pub const ACTION_COMMUNICATOR: u32 = 6;
/// `CommunicatorMessages.flags` 0x1: server-triggered only.
pub const FLAG_SERVER_ONLY: u32 = 0x1;
/// `CommunicatorMessages.flags` 0x2: repeatable spam.
pub const FLAG_REPEATABLE: u32 = 0x2;

/// The ring time `FUN_14043bf30` stores (`0x41700000`), in seconds.
pub const RING_SECONDS: f32 = 15.0;
/// `GameFormula` row whose `dataint0` is a spam's display time when its row has none (`FUN_140757670`).
pub const SPAM_DURATION_FORMULA: u32 = 486;
/// `GameFormula` row of the active-quest cap (`FUN_140552550` bit 13), and the client's fallback.
const QUEST_CAP_FORMULA: u32 = 655;
const QUEST_CAP_DEFAULT: u32 = 40;
/// `GameFormula` rows 454..461: the default path contacts (`FUN_14056f210`, `spec/rules/paths.md` §1.3).
const PATH_CONTACT_FORMULA: u32 = 454;

/// `Quest2.flags` the delivery checks read (`quests.md` §3.3).
const QUEST_OFFER: u32 = 0x4;
const QUEST_COMM_RECEIVED: u32 = 0x8;
const QUEST_REPEATABLE: u32 = 0x20;
/// Offered only once the server has put it in the inactive list (quest manager `+0x28`).
const QUEST_WHEN_MENTIONED: u32 = 0x400;
const QUEST_COMM_RECEIVED_FROM_REC: u32 = 0x1_0000;
const QUEST_CONTRACT: u32 = 0x8_0000;
/// Either flag lets `FUN_14043c700` call an Achieved quest's receiver.
const REMOTE_TURN_IN: u32 = QUEST_COMM_RECEIVED | QUEST_COMM_RECEIVED_FROM_REC;

/// The mask `FUN_14043d650` passes `FUN_140552550` (all but bit 9).
const OFFER_CHECK_MASK: u32 = 0xffff_fdff;

/// `Faction2` ids of the two factions.
const FACTION_DOMINION: u32 = 166;
const FACTION_EXILE: u32 = 167;

/// The `SoundContext` row of a call's ringing (`0x14043b26b`).
const SOUND_RING: u32 = 0x38;
/// The tutorials (`crate::tutorial`) of a call that comes in, one whose ringing ended and one that was ignored.
const TUTORIAL_CALL: u32 = 0x3e;
const TUTORIAL_MISSED: u32 = 0x92;
const TUTORIAL_IGNORED: u32 = 0xb1;

/// A `CommunicatorMessages.tbl` row (`spec/rules/quests.md` §8.1, byte offsets in the row).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CommRow {
    /// `ID` (`+0x00`).
    pub id: u32,
    /// `localizedTextIdMessage` (`+0x04`), as text.
    pub text: String,
    /// `localizedTextIdMessage` (`+0x04`), the id the dialog's greeting takes (`FUN_140557470`).
    pub text_id: u32,
    /// `delay` (`+0x08`), ms.
    pub delay: u32,
    /// `flags` (`+0x0c`).
    pub flags: u32,
    /// `creatureId` (`+0x10`).
    pub creature: u32,
    /// `worldId` (`+0x14`).
    pub world: u32,
    /// `worldZoneId` (`+0x18`).
    pub zone: u32,
    /// `minLevel` / `maxLevel` (`+0x1c` / `+0x20`).
    pub min_level: u32,
    pub max_level: u32,
    /// `quest00..02` (`+0x24..+0x2c`).
    pub quests: [u32; 3],
    /// `state00..02` (`+0x30..+0x38`).
    pub states: [u32; 3],
    /// `factionId`, `raceId`, `classId` (`+0x3c..+0x44`).
    pub faction: u32,
    pub race: u32,
    pub class: u32,
    /// `factionIdReputation`, `reputationMin`, `reputationMax` (`+0x48..+0x50`).
    pub reputation_faction: u32,
    pub reputation_min: u32,
    pub reputation_max: u32,
    /// `questIdDelivered` (`+0x54`).
    pub quest_delivered: u32,
    /// `prerequisiteId` (`+0x58`).
    pub prerequisite: u32,
    /// `displayDuration` (`+0x5c`), ms.
    pub display_duration: u32,
    /// `communicatorMessagesIdNext` (`+0x60`).
    pub next: u32,
    /// `communicatorPortraitPlacementEnum` (`+0x64`).
    pub portrait: u32,
    /// `communicatorOverlayEnum` (`+0x68`).
    pub overlay: u32,
    /// `communicatorBackgroundEnum` (`+0x6c`).
    pub background: u32,
}

/// The communicator's static data.
#[derive(Clone, Default)]
pub struct CommunicatorData {
    /// `CommunicatorMessages.tbl` rows by `ID`.
    pub rows: BTreeMap<u32, CommRow>,
    /// `DAT_140c7cd18`: the rows naming each quest in `quest00..02`, in row order.
    pub by_quest: HashMap<u32, Vec<u32>>,
    /// `DAT_140c7cd38` (module docs): the rows by `questIdDelivered`, in row order.
    pub by_delivered: BTreeMap<u32, Vec<u32>>,
    /// `CQuest + 0x78`: each quest's givers (`Creature2` ids).
    pub givers: HashMap<u32, Vec<u32>>,
    /// `CQuest + 0x88`: each quest's receivers (`Creature2` ids).
    pub receivers: HashMap<u32, Vec<u32>>,
    /// `LocalizedText` by id, for the 0x073A texts; `None` leaves them empty.
    pub text: Option<TextLookup>,
}

/// `LocalizedText` by id, shared between the stores that read it (and with the thread that loads them).
pub type TextLookup = std::sync::Arc<dyn Fn(u32) -> Option<String> + Send + Sync>;

impl CommunicatorData {
    /// The data for these rows and quest contacts, with the two indexes built.
    pub fn new(
        rows: impl IntoIterator<Item = CommRow>,
        givers: HashMap<u32, Vec<u32>>,
        receivers: HashMap<u32, Vec<u32>>,
    ) -> CommunicatorData {
        let rows: BTreeMap<u32, CommRow> = rows.into_iter().map(|r| (r.id, r)).collect();
        let mut by_quest: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut by_delivered: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for row in rows.values() {
            for &q in row.quests.iter().filter(|&&q| q != 0) {
                let list = by_quest.entry(q).or_default();
                if !list.contains(&row.id) {
                    list.push(row.id);
                }
            }
            if row.quest_delivered != 0 {
                by_delivered.entry(row.quest_delivered).or_default().push(row.id);
            }
        }
        CommunicatorData { rows, by_quest, by_delivered, givers, receivers, text: None }
    }

    /// The same data reading 0x073A's texts through `text`.
    pub fn with_text(mut self, text: TextLookup) -> CommunicatorData {
        self.text = Some(text);
        self
    }
}

/// A call record (`0x58` bytes, `FUN_14043cc10` and the rowless builders).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CallRecord {
    /// `+0x00`: the seq id, 0 until shown.
    pub seq: u32,
    /// `+0x04`: the `CommunicatorMessages` row, 0 for none.
    pub row: u32,
    /// `+0x08`.
    pub creature: u32,
    /// `+0x10`.
    pub text: String,
    /// `+0x30`: the quest delivered, 0 for spam.
    pub quest: u32,
    /// `+0x34`: the path mission, 0 for none.
    pub mission: u32,
    /// `+0x38`: the VO sound event, 0 for none.
    pub vo: u32,
    /// `+0x3c`.
    pub priority: bool,
    /// `+0x40`: ms.
    pub duration: u32,
    /// `+0x44`.
    pub suppress_ring: bool,
    /// `+0x48`.
    pub background: u32,
    /// `+0x4c`.
    pub portrait: u32,
    /// `+0x50`.
    pub overlay: u32,
}

/// The communicator manager's live state.
#[derive(Debug, Clone, Default)]
pub struct Communicator {
    /// `+0x08`: the pending quest calls, oldest first.
    pub pending: Vec<CallRecord>,
    /// `+0x18`: the spam shown this session, oldest first.
    pub spam: Vec<CallRecord>,
    /// `+0x20`: spam seq -> path mission.
    pub missions: HashMap<u32, u32>,
    /// `DAT_140c658e0`: the last spam seq.
    pub spam_seq: u32,
    /// `DAT_140c658e4`: the last quest-call seq.
    pub quest_seq: u32,
    /// `DAT_140c7cd6c`: the ring timer, seconds.
    pub ring: f32,
    /// `DAT_140c7cd70`.
    pub suppress_ring: bool,
    /// `DAT_140c7cd58`: delayed rows as (due client ms, row), in scheduling order.
    pub delayed: Vec<(u32, u32)>,
    /// `DAT_140c7cd60`.
    pub scan_enabled: bool,
    /// `DAT_140c7cd64`.
    pub world_ready: bool,
    /// The current world's id (`world + 0x48`), which `worldId` is compared with.
    pub world: u32,
    /// The clock at the last tick, for the ring's `dt`.
    pub last_clock: Option<u32>,
}

/// An `AsciiString`'s characters.
fn ascii(s: &AsciiString) -> String {
    let chars = match &s.body {
        AsciiStringBody::Short(b) => &b.chars,
        AsciiStringBody::Long(b) => &b.chars,
    };
    String::from_utf8_lossy(chars).into_owned()
}

/// Whether the client clock `now` has reached `due`.
fn reached(now: u32, due: u32) -> bool {
    now.wrapping_sub(due) as i32 >= 0
}

impl Units {
    /// The same store with the communicator's static data.
    pub fn with_communicator(mut self, data: CommunicatorData) -> Units {
        self.communicator_data = data;
        self
    }

    /// The communicator's static data.
    pub fn communicator_data(&self) -> &CommunicatorData {
        &self.communicator_data
    }

    /// The communicator manager's state.
    pub fn communicator(&self) -> Communicator {
        self.communicator.borrow().clone()
    }

    /// Sets the current world's id, which the rows' `worldId` is compared with; the hosts call it on each world entry.
    pub fn set_current_world(&self, world: u32) {
        self.communicator.borrow_mut().world = world;
    }

    /// The `World.tbl` row the player is in (`world + 0x48`, vtable `+8`), 0 for none.
    pub(crate) fn current_world(&self) -> u32 {
        self.communicator.borrow().world
    }

    /// `FUN_14043c620`: clears both lists, the mission map and the delayed calls.
    pub fn communicator_reset(&self) {
        let mut c = self.communicator.borrow_mut();
        c.pending.clear();
        c.spam.clear();
        c.missions.clear();
        c.delayed.clear();
    }

    /// The player's unit state as (level, faction, race, class), `None` without one.
    fn player_traits(&self) -> Option<(u32, u32, u32, u32)> {
        let p = self.player()?;
        let u = self.get(p)?;
        Some((u.level, u.initial_faction, u.race, u.class_id))
    }

    /// `FUN_14043d870(quest, code)`: whether the quest's state matches the row's state code (`quests.md` §8.2).
    pub fn quest_state_matches(&self, quest: u32, code: u32) -> bool {
        let state = match self.quest_state(quest) {
            5..=7 => 0,
            s => s,
        };
        let active = self.quest_active(quest);
        match code {
            0..=4 => state == code,
            5..=10 => active && self.quest_objective_done(quest, (code - 5) as usize),
            11 => {
                let repeatable = self.quest_data.quests.get(&quest).is_some_and(|r| r.flags & QUEST_REPEATABLE != 0);
                matches!(state, 0 | 4) || (state == 3 && repeatable)
            }
            12 => matches!(state, 1 | 2),
            13 => matches!(state, 2 | 3),
            14..=19 => active && !self.quest_objective_done(quest, (code - 14) as usize),
            // PROVISIONAL: a code past 19 is taken to fail.
            _ => false,
        }
    }

    /// `FUN_14043d3d0` reading 0 (module docs): whether every condition of the row holds.
    pub fn row_conditions_hold(&self, row: &CommRow) -> bool {
        let world = self.communicator.borrow().world;
        if row.world != 0 && row.world != world {
            return false;
        }
        // FUN_14043d7e0: the current zone or one of its parents.
        if row.zone != 0 && !self.is_zone_in_zone(self.zone_state().current, row.zone) {
            return false;
        }
        let player = self.player_traits();
        if row.min_level != 0 || row.max_level != 0 {
            let Some((level, ..)) = player else { return false };
            if (row.min_level != 0 && level < row.min_level) || (row.max_level != 0 && level > row.max_level) {
                return false;
            }
        }
        for (&quest, &state) in row.quests.iter().zip(&row.states) {
            if quest != 0 && !self.quest_state_matches(quest, state) {
                return false;
            }
        }
        if !matches!(row.faction, 0 | 2) && player.is_none_or(|(_, f, ..)| f != row.faction) {
            return false;
        }
        if row.race != 0 && player.is_none_or(|(_, _, r, _)| r != row.race) {
            return false;
        }
        if row.class != 0 && player.is_none_or(|(.., c)| c != row.class) {
            return false;
        }
        // Code 8: the player's faction object's standing (vtable +0x20, `crate::reputation`) with
        // `factionIdReputation`, within `reputationMin` / `reputationMax` where they are not 0.
        if row.reputation_faction != 0 {
            let Some(own) = self.player_faction_object() else { return false };
            let v = self.player_standing(own, row.reputation_faction);
            if (row.reputation_min != 0 && v < row.reputation_min as f32)
                || (row.reputation_max != 0 && v > row.reputation_max as f32)
            {
                return false;
            }
        }
        if row.prerequisite != 0 {
            let Some(p) = self.player() else { return false };
            if self.check_prerequisite(p, row.prerequisite) != Some(true) {
                return false;
            }
        }
        // Code 0xd: a delayed row delivering a quest is already waiting in `DAT_140c7cd58`.
        if row.delay != 0 && row.quest_delivered != 0 && self.communicator.borrow().delayed.iter().any(|&(_, r)| r == row.id)
        {
            return false;
        }
        // The tail call `FUN_14043d650(mgr, questIdDelivered, creatureId, 0)`: a row delivering no quest passes.
        row.quest_delivered == 0 || self.call_gates_pass(row.creature, row.quest_delivered)
    }

    /// `FUN_140552550(quest, mask)`: 0 when the player may take the quest, else the first failing check's code
    /// (module docs: only part is built).
    pub fn quest_accept_check(&self, quest: u32, mask: u32) -> u32 {
        let Some((level, faction, race, class)) = self.player_traits() else { return 1 };
        let Some(row) = self.quest_data.quests.get(&quest).copied() else { return 1 };
        let state = self.quest_state(quest);
        // Bit 9: a quest the server has to bring up first, unless it was completed and comes again.
        let again = state == 3 && (row.flags & QUEST_REPEATABLE != 0 || row.repeat_period != 0);
        if mask & 0x200 != 0
            && row.flags & QUEST_WHEN_MENTIONED != 0
            && self.quest_inactive_state(quest).is_none()
            && !again
        {
            return 11;
        }
        // Bit 0 (FUN_140552490): already active, or completed and neither repeatable nor periodic.
        if mask & 0x1 != 0
            && (matches!(state, 1 | 2) || (state == 3 && row.flags & QUEST_REPEATABLE == 0 && row.repeat_period == 0))
        {
            return 2;
        }
        let gates = row.gates;
        // Bit 12 (FUN_1405529c0): the player's faction.
        let faction_ok = match gates.faction {
            0 => faction == FACTION_EXILE,
            1 => faction == FACTION_DOMINION,
            _ => true,
        };
        if mask & 0x1000 != 0 && !faction_ok {
            return 14;
        }
        // Bits 2 and 3: race and class.
        if mask & 0x4 != 0 && gates.race != 0 && race != gates.race {
            return 4;
        }
        if mask & 0x8 != 0 && gates.class != 0 && class != gates.class {
            return 5;
        }
        // Bits 1 and 6 (FUN_140552a70): the level and the quests to have done first, all of them or any with
        // `preq_flags` 0x1. With 0x2 either of the two checks is enough. Only a completed quest is done: one in the
        // active list fails even with its objectives met (`0x140552bca`..`0x140552c2e`).
        let mut needed = gates.quests.into_iter().filter(|&q| q != 0).peekable();
        let done = |q: u32| self.quest_state(q) == 3;
        let quests_ok =
            needed.peek().is_none() || if gates.flags & 0x1 != 0 { needed.any(done) } else { needed.all(done) };
        let level_ok = level >= row.min_level;
        let either = gates.flags & 0x2 != 0 && (level_ok || quests_ok);
        if mask & 0x2 != 0 && !level_ok && !either {
            return 3;
        }
        if mask & 0x40 != 0 && !quests_ok && !either {
            return 8;
        }
        // Bit 10: `Prerequisite.tbl`. PROVISIONAL: a condition the checker here cannot evaluate passes.
        if mask & 0x400 != 0 && gates.prerequisite != 0 {
            let met = self.player().and_then(|p| self.check_prerequisite(p, gates.prerequisite));
            if met == Some(false) {
                return 12;
            }
        }
        // Bit 11: the player's active path. PROVISIONAL: passes while the paths have not arrived.
        if mask & 0x800 != 0 && gates.path < 4 && self.paths.borrow().as_ref().is_some_and(|p| p.active != gates.path) {
            return 13;
        }
        // Bit 13: the non-contract cap (GameFormula 655).
        if mask & 0x2000 != 0 && row.flags & QUEST_CONTRACT == 0 {
            let cap = self.formulas().int(QUEST_CAP_FORMULA, 0, QUEST_CAP_DEFAULT);
            let log = self.quest_log.borrow();
            let count = log
                .active
                .keys()
                .filter(|q| self.quest_data.quests.get(q).is_some_and(|r| r.flags & QUEST_CONTRACT == 0))
                .count();
            if count as u32 >= cap {
                return 15;
            }
        }
        0
    }

    /// `FUN_14043d650(creature, quest)`: the delivery checks (`quests.md` §8.3).
    pub fn delivery_allowed(&self, creature: u32, quest: u32) -> bool {
        let Some(row) = self.quest_data.quests.get(&quest).copied() else { return false };
        let data = &self.communicator_data;
        let listed = |m: &HashMap<u32, Vec<u32>>| m.get(&quest).is_some_and(|l| l.contains(&creature));
        if self.quest_active(quest) {
            row.flags & QUEST_COMM_RECEIVED_FROM_REC != 0 && listed(&data.receivers) && self.quest_state(quest) != 1
        } else {
            listed(&data.givers)
                && row.flags & QUEST_OFFER != 0
                && self.quest_accept_check(quest, OFFER_CHECK_MASK) == 0
        }
    }

    /// `FUN_14043bf30`'s gates for a quest call: the quest object, the inactive tree against the world-ready flag,
    /// then [`Units::delivery_allowed`].
    fn call_gates_pass(&self, creature: u32, quest: u32) -> bool {
        // FUN_1405a8a40.
        if !self.quest_known(quest) {
            return false;
        }
        // FUN_140552fd0 at 0x14043bfd7; before the first world ready, FUN_14054f3a0 (not Ignored).
        if let Some(state) = self.quest_inactive_state(quest) {
            if self.communicator.borrow().world_ready || state == 7 {
                return false;
            }
        }
        self.delivery_allowed(creature, quest)
    }

    /// The player's name, which the row texts bind to `target`.
    pub(crate) fn player_name(&self) -> String {
        self.player().and_then(|p| self.get(p)).map(|u| u.name.clone()).unwrap_or_default()
    }

    /// `FUN_14043cc10`: the record of a row.
    fn record_of(&self, row: &CommRow) -> CallRecord {
        CallRecord {
            row: row.id,
            creature: row.creature,
            text: self.format_text(&row.text, &[("target", self.player_name())]),
            quest: row.quest_delivered,
            vo: self.text_vo(row.text_id),
            duration: row.display_duration,
            background: row.background,
            portrait: row.portrait,
            overlay: row.overlay,
            ..CallRecord::default()
        }
    }

    /// `FUN_14043bd20`: schedules the row after its delay (module docs: a waiting row is not scheduled twice).
    fn schedule(&self, row: &CommRow) {
        let due = self.clock().wrapping_add(row.delay);
        let mut c = self.communicator.borrow_mut();
        if !c.delayed.iter().any(|&(_, r)| r == row.id) {
            c.delayed.push((due, row.id));
        }
    }

    /// A row the scans accept: scheduled when it has a delay, else built and shown.
    fn offer_row(&self, row: &CommRow) {
        if row.delay != 0 {
            self.schedule(row);
        } else {
            self.show_call(self.record_of(row));
        }
    }

    /// `FUN_14043bf30`: shows a call (module docs). Returns whether it was shown.
    pub fn show_call(&self, record: CallRecord) -> bool {
        if record.quest == 0 {
            if record.text.is_empty() {
                return false;
            }
            return self.show_spam(record);
        }
        if !self.call_gates_pass(record.creature, record.quest) {
            return false;
        }
        let quest = record.quest;
        let creature = record.creature;
        let text = record.text.clone();
        let suppress = record.suppress_ring;
        let Some(seq) = self.add_quest_call(record) else { return false };
        self.show_tutorial(TUTORIAL_CALL);
        self.fire(
            "Communicator_ShowQuestMsg",
            vec![
                EventArg::Int(seq.into()),
                EventArg::Int(creature.into()),
                EventArg::Quest(quest),
                EventArg::Str(text),
            ],
        );
        // DAT_140c7dc68: the communicator dialog is open.
        if self.dialog.borrow().comm_creature == 0 {
            let mut c = self.communicator.borrow_mut();
            c.ring = RING_SECONDS;
            c.suppress_ring = suppress;
        }
        true
    }

    /// `FUN_14043c1a0` for spam: the repeat rule, the seq, the list and the mission map, then the event.
    fn show_spam(&self, mut record: CallRecord) -> bool {
        let (seq, creature, text, priority) = {
            let mut c = self.communicator.borrow_mut();
            if record.row != 0 {
                if let Some(pos) = c.spam.iter().position(|e| e.row == record.row) {
                    let repeatable =
                        self.communicator_data.rows.get(&record.row).is_some_and(|r| r.flags & FLAG_REPEATABLE != 0);
                    if !repeatable {
                        return false;
                    }
                    c.spam.remove(pos);
                }
            }
            c.spam_seq = c.spam_seq.wrapping_add(1);
            record.seq = c.spam_seq;
            if record.mission != 0 {
                c.missions.insert(record.seq, record.mission);
            }
            let out = (record.seq, record.creature, record.text.clone(), record.priority);
            c.spam.push(record);
            out
        };
        self.fire(
            "Communicator_ShowSpamMsg",
            vec![
                EventArg::Int(seq.into()),
                EventArg::Int(creature.into()),
                EventArg::Str(text),
                EventArg::Bool(priority),
            ],
        );
        true
    }

    /// `FUN_14043c1a0` for a quest call: drops a quest already pending, mentions an `Unknown` quest, numbers and
    /// lists the call and fires `Communicator_UpdateCallback`. Returns the seq.
    fn add_quest_call(&self, mut record: CallRecord) -> Option<u32> {
        let quest = record.quest;
        if self.communicator.borrow().pending.iter().any(|e| e.quest == quest) {
            return None;
        }
        if self.quest_state(quest) == 0 {
            // FUN_1405fbdc0(.., 5) and FUN_1405fca00.
            self.set_quest_state(quest, 5, 0);
            let mentioned = QuestMentioned { quest_id: quest as u16, mentioned: true };
            self.push_request(ClientRequest::QuestMentioned(mentioned));
        }
        let receiver = self.quest_state(quest) == 2
            && self.communicator_data.receivers.get(&quest).is_some_and(|l| l.contains(&record.creature));
        let seq = {
            let mut c = self.communicator.borrow_mut();
            c.quest_seq = c.quest_seq.wrapping_add(1);
            record.seq = c.quest_seq;
            c.pending.push(record);
            c.quest_seq
        };
        self.fire("Communicator_UpdateCallback", vec![EventArg::Int(1), EventArg::Bool(receiver)]);
        Some(seq)
    }

    /// S2C 0x0757 (`FUN_14043b7b0`).
    pub(crate) fn communicator_message(&self, m: &CommunicatorMessage) {
        let Some(row) = self.communicator_data.rows.get(&u32::from(m.communicator_message_id)) else { return };
        if row.flags & FLAG_SERVER_ONLY == 0 {
            return;
        }
        if row.delay != 0 {
            self.schedule(row);
        } else if !(m.skip_if_shown && !self.row_conditions_hold(row)) {
            self.show_call(self.record_of(row));
        }
    }

    /// The text of a `LocalizedMessage` (module docs: `FUN_1406416d0` in part).
    fn localized_text(&self, msg: &LocalizedMessage) -> String {
        let Some(lookup) = &self.communicator_data.text else { return String::new() };
        let Some(format) = lookup(msg.text_id) else { return String::new() };
        let creature = |id: u32| self.creature_names.get(&id).cloned().unwrap_or_default();
        let values: Vec<String> = msg
            .args
            .iter()
            .map(|a| match &a.body {
                LocalizedArgBody::Creature(c) => creature(c.creature_id),
                LocalizedArgBody::String(s) => s.text.to_string_lossy(),
                LocalizedArgBody::TextId(t) => lookup(t.text_id).unwrap_or_default(),
                LocalizedArgBody::Character(c) => c.name.to_string_lossy(),
                LocalizedArgBody::Unit(u) => match self.get(u.unit_id) {
                    Some(unit) => unit.name.clone(),
                    None => creature(u.creature_id),
                },
                LocalizedArgBody::LocalPlayer(_) => self.player_name(),
            })
            .collect();
        let names: Vec<String> = msg.args.iter().map(|a| ascii(&a.name)).collect();
        // Each argument at its position under its own name, then the first two as `self` and `target`.
        let named = names.iter().map(String::as_str).zip(values.iter().cloned());
        let aliases = ["self", "target"].into_iter().zip(values.iter().cloned());
        self.format_text(&format, &named.chain(aliases).collect::<Vec<_>>())
    }

    /// S2C 0x073A (`FUN_14043b880`): a rowless spam record.
    pub(crate) fn communicator_text(&self, m: &CommunicatorText) {
        let record = CallRecord {
            creature: m.creature_id,
            text: self.localized_text(&m.text),
            duration: m.display_duration,
            portrait: m.portrait_placement.into(),
            overlay: m.overlay.into(),
            background: m.background.into(),
            ..CallRecord::default()
        };
        self.show_call(record);
    }

    /// `FUN_14043b4e0`: while scanning is enabled (`DAT_140c7cd60`), the client rows among `candidates` whose
    /// conditions hold are scheduled or shown. Its filter (vtable `0x140b66f70`, slot 0 `FUN_14001d310`) passes every
    /// row; flag-1 rows are kept out of the scan indexes when `FUN_14043add0` builds them.
    fn auto_scan(&self, candidates: Vec<u32>) {
        if !self.communicator.borrow().scan_enabled {
            return;
        }
        for id in candidates {
            let Some(row) = self.communicator_data.rows.get(&id) else { continue };
            if row.flags & FLAG_SERVER_ONLY == 0 && self.row_conditions_hold(row) {
                self.offer_row(row);
            }
        }
    }

    /// `FUN_14043c490`, from 0x035C: takes the quest's pending call off the list and, with `forget_spam`, the spam of the
    /// rows under the quest off the session's, so that it may play again; then `Communicator_UpdateCallback(bPending,
    /// bReceiver = false)`.
    pub(crate) fn prune_calls(&self, quest: u32, forget_spam: bool) {
        let pending = {
            let mut c = self.communicator.borrow_mut();
            if let Some(i) = c.pending.iter().position(|e| e.quest == quest) {
                c.pending.remove(i);
            }
            if forget_spam {
                for row in self.communicator_data.by_quest.get(&quest).into_iter().flatten() {
                    if let Some(i) = c.spam.iter().position(|e| e.row == *row) {
                        c.spam.remove(i);
                    }
                }
            }
            !c.pending.is_empty()
        };
        self.fire("Communicator_UpdateCallback", vec![EventArg::Int(pending.into()), EventArg::Bool(false)]);
    }

    /// `FUN_1405fccb0`: tells the server (0x0360 with `mentioned` 0) of each callback that is not Ignored and that the
    /// player is not offered now, which makes it Mentioned here (`FUN_1405fca00`).
    pub(crate) fn withdraw_unoffered_callbacks(&self) {
        for quest in self.quest_callbacks() {
            if self.quest_accept_check(quest, OFFER_CHECK_MASK) != 0 && self.quest_inactive_state(quest) != Some(7) {
                self.set_quest_state(quest, 5, 0);
                let mentioned = QuestMentioned { quest_id: quest as u16, mentioned: false };
                self.push_request(ClientRequest::QuestMentioned(mentioned));
            }
        }
    }

    /// The quest hooks (0x035C `FUN_1405fb670`, 0x0361 `FUN_1405fb830`): the rows under the quest.
    pub(crate) fn communicator_quest_changed(&self, quest: u32) {
        let candidates = self.communicator_data.by_quest.get(&quest).cloned().unwrap_or_default();
        self.auto_scan(candidates);
    }

    /// The zone hook (`FUN_14043b3f0`): the rows of the zone and the zones above it.
    pub(crate) fn communicator_zone_changed(&self, zone: u32) {
        self.withdraw_unoffered_callbacks();
        let candidates = self
            .communicator_data
            .rows
            .values()
            .filter(|r| r.zone != 0 && self.is_zone_in_zone(zone, r.zone))
            .map(|r| r.id)
            .collect();
        self.auto_scan(candidates);
    }

    /// The reputation hook (0x01A5 `FUN_1403cae70` -> `FUN_14043b4e0` on `DAT_140c7ccf0`, keyed by
    /// `factionIdReputation`): the faction's rows whose `reputationMin` is above `old`, the reputation before the
    /// change (the filter `0x14043db00`).
    pub(crate) fn communicator_reputation_changed(&self, faction: u32, old: f32) {
        self.withdraw_unoffered_callbacks();
        let rows = self.communicator_data.rows.values();
        let candidates =
            rows.filter(|r| r.reputation_faction == faction && old < r.reputation_min as f32).map(|r| r.id).collect();
        self.auto_scan(candidates);
    }

    /// The level hook (`FUN_14045edd0` -> `FUN_14043b4e0` on `DAT_140c7ccd0`, keyed by `minLevel`): the rows whose
    /// `minLevel` is the player's new level (`unit + 0x38`).
    pub(crate) fn communicator_level_changed(&self) {
        self.withdraw_unoffered_callbacks();
        let Some(level) = self.communicator_player_level() else { return };
        let rows = self.communicator_data.rows.values();
        let candidates = rows.filter(|r| r.min_level == level).map(|r| r.id).collect();
        self.auto_scan(candidates);
    }

    /// The player's level (`unit + 0x38`), for the level hook.
    pub(crate) fn communicator_player_level(&self) -> Option<u32> {
        self.player().and_then(|p| self.get(p)).map(|u| u.level)
    }

    /// `FUN_14043aff0`, at world ready: sets the scan-enabled flag, offers the first passing client row of each
    /// `DAT_140c7cd38` list, then sets the world-ready flag.
    pub fn communicator_world_ready(&self) {
        self.communicator.borrow_mut().scan_enabled = true;
        let lists: Vec<Vec<u32>> = self.communicator_data.by_delivered.values().cloned().collect();
        for list in lists {
            let first = list.iter().filter_map(|id| self.communicator_data.rows.get(id)).find(|r| {
                r.flags & FLAG_SERVER_ONLY == 0 && self.row_conditions_hold(r)
            });
            if let Some(row) = first {
                self.offer_row(row);
            }
        }
        self.communicator.borrow_mut().world_ready = true;
    }

    /// `FUN_14056f210`'s default contact (`spec/rules/paths.md` §1.3): the override when set, else `GameFormula`
    /// 454..461 by path and faction (Exile 167 the even rows, Dominion 166 the odd ones); 0 for another faction.
    pub fn path_contact_creature(&self, path: u32, faction: u32, contact_override: u32) -> u32 {
        if contact_override != 0 {
            return contact_override;
        }
        let side = match faction {
            FACTION_EXILE => 0,
            FACTION_DOMINION => 1,
            _ => return 0,
        };
        self.formulas().int(PATH_CONTACT_FORMULA + path * 2 + side, 0, 0)
    }

    /// `FUN_14043bbc0`: a path mission's rowless spam call (mission unlock or completion, `FUN_14056f210`).
    pub fn communicator_path_call(&self, creature: u32, text: String, vo: u32, mission: u32) -> bool {
        self.show_call(CallRecord { creature, text, vo, mission, ..CallRecord::default() })
    }

    /// `FUN_14043b1b0` and the delayed calls (`FUN_14043c3f0`), from [`Units::set_clock`].
    pub(crate) fn communicator_tick(&self) {
        let now = self.clock();
        let (dt, due) = {
            let mut c = self.communicator.borrow_mut();
            let dt = c.last_clock.map_or(0.0, |last| now.wrapping_sub(last) as f32 * 0.001);
            c.last_clock = Some(now);
            let (due, waiting): (Vec<_>, Vec<_>) = c.delayed.iter().partition(|&&(at, _)| reached(now, at));
            c.delayed = waiting;
            (dt, due)
        };
        // FUN_14043c3f0: the conditions again, then build and show.
        for (_, id) in due {
            if let Some(row) = self.communicator_data.rows.get(&id) {
                if self.row_conditions_hold(row) {
                    self.show_call(self.record_of(row));
                }
            }
        }
        let ended = {
            let mut c = self.communicator.borrow_mut();
            if c.ring <= 0.0 {
                return;
            }
            let old = c.ring;
            c.ring -= dt;
            if c.ring < 0.0 {
                true
            } else {
                if (old as i32) % 5 < (c.ring as i32) % 5 && !c.suppress_ring {
                    self.play_context_sound(SOUND_RING);
                }
                false
            }
        };
        if ended {
            self.fire("Communicator_EndIncoming", Vec::new());
            self.show_tutorial(TUTORIAL_MISSED);
        }
    }

    /// The spam entry with that seq.
    fn spam_entry(&self, seq: u32) -> Option<CallRecord> {
        self.communicator.borrow().spam.iter().find(|e| e.seq == seq).cloned()
    }

    /// `IgnoreCallback` (`FUN_1407579d0`).
    pub fn ignore_callback(&self) {
        if !self.communicator.borrow().pending.is_empty() {
            self.show_tutorial(TUTORIAL_IGNORED);
        }
        self.communicator.borrow_mut().ring = 0.0;
        self.fire("Communicator_EndIncoming", Vec::new());
    }

    /// `QueueNextCall(seq)` (`FUN_1407579a0`): the spam entry's next row, when scanning is enabled and its
    /// conditions hold.
    pub fn queue_next_call(&self, seq: u32) {
        if seq == 0 {
            return;
        }
        // FUN_14043cf90: the entry with that seq and a row.
        let Some(entry) = self.spam_entry(seq).filter(|e| e.row != 0) else { return };
        let Some(next) = self.communicator_data.rows.get(&entry.row).map(|r| r.next) else { return };
        let Some(row) = self.communicator_data.rows.get(&next) else { return };
        if self.communicator.borrow().scan_enabled && self.row_conditions_hold(row) {
            self.offer_row(row);
        }
    }

    /// `FUN_14043d050(quest)`: the rows under the quest with it in state 2 and a passing prerequisite, preferring
    /// one that delivers the quest.
    pub(crate) fn achieved_layout_row(&self, quest: u32) -> Option<&CommRow> {
        let data = &self.communicator_data;
        let player = self.player();
        let rows: Vec<&CommRow> = data
            .by_quest
            .get(&quest)
            .into_iter()
            .flatten()
            .filter_map(|id| data.rows.get(id))
            .filter(|r| r.quests.iter().zip(&r.states).any(|(&q, &s)| q == quest && s == 2))
            .filter(|r| {
                r.prerequisite == 0
                    || player.is_some_and(|p| self.check_prerequisite(p, r.prerequisite) == Some(true))
            })
            .collect();
        rows.iter().find(|r| r.quest_delivered == quest).or(rows.first()).copied()
    }

    /// `GetMessageLayoutForQuest` (`FUN_1407575a0`): (portrait, overlay, background), `None` with no row.
    pub fn quest_layout(&self, quest: u32) -> Option<(u32, u32, u32)> {
        let row = if self.quest_state(quest) == 2 {
            self.achieved_layout_row(quest)
        } else {
            // FUN_14043cff0: the pending call for the quest with a row.
            let id = self.communicator.borrow().pending.iter().find(|e| e.quest == quest && e.row != 0).map(|e| e.row);
            id.and_then(|id| self.communicator_data.rows.get(&id))
        };
        row.map(|r| (r.portrait, r.overlay, r.background))
    }

    /// `GetMessageLayoutForSpam` (`FUN_140757670`): (fDuration, portrait, overlay, background).
    pub fn spam_layout(&self, seq: u32) -> (f64, u32, u32, u32) {
        let default_ms = self.formulas().int(SPAM_DURATION_FORMULA, 0, 0);
        let secs = |ms: u32| f64::from(ms as f32 * 0.001);
        match self.spam_entry(seq) {
            Some(e) => match self.communicator_data.rows.get(&e.row).filter(|_| e.row != 0) {
                Some(r) => {
                    let ms = if r.display_duration != 0 { r.display_duration } else { default_ms };
                    (secs(ms), r.portrait, r.overlay, r.background)
                }
                None => (secs(e.duration), e.portrait, e.overlay, e.background),
            },
            None => (secs(default_ms), 0, 0, 0),
        }
    }

    /// `FUN_14043c700(quest)`: the (creature, quest) the communicator dialog would open on, `None` when nothing
    /// qualifies or the player is dead.
    ///
    /// Without a quest it is the oldest pending call while one rings; else the first Achieved quest that is turned in by
    /// communicator; else the oldest pending call all the same. A quest is turned in to its first receiver the player's
    /// faction is not hostile to, and offered by its first such giver.
    pub fn call_contact_target(&self, quest: Option<u32>) -> Option<(u32, u32)> {
        self.player().and_then(|p| self.get(p)).filter(|p| !p.dead)?;
        let quest = match quest {
            Some(q) => q,
            None => {
                let (head, ring) = {
                    let c = self.communicator.borrow();
                    (c.pending.first().map(|e| (e.creature, e.quest)), c.ring)
                };
                if head.is_some() && ring > 0.0 {
                    return head;
                }
                // The active tree's order (`FUN_1405fc730`), by quest id.
                let ids: Vec<u32> = self.quest_log.borrow().active.keys().copied().collect();
                let turn_in = ids.into_iter().find(|&q| {
                    let remote = self.quest_data.quests.get(&q).is_some_and(|r| r.flags & REMOTE_TURN_IN != 0);
                    self.quest_state(q) == 2 && remote
                });
                match turn_in {
                    Some(q) => q,
                    None => return head,
                }
            }
        };
        let row = self.quest_data.quests.get(&quest).copied()?;
        let data = &self.communicator_data;
        // Without the faction tables the first contact is taken.
        let contact = |list: Option<&Vec<u32>>| match self.first_not_hostile(list) {
            Some(found) => found,
            None => list.and_then(|l| l.first().copied()),
        };
        if self.quest_state(quest) == 2 {
            if row.flags & REMOTE_TURN_IN == 0 {
                return None;
            }
            let creature = contact(data.receivers.get(&quest)).unwrap_or(0);
            // FUN_14043d1f0 with its last argument 0: a row that delivers the quest, then the delivery check.
            let delivered = || data.by_delivered.contains_key(&quest) && self.delivery_allowed(creature, quest);
            if row.flags & QUEST_COMM_RECEIVED_FROM_REC != 0 && !delivered() {
                return None;
            }
            Some((creature, quest))
        } else {
            // FUN_140552fd0: the inactive tree.
            self.quest_inactive_state(quest)?;
            let creature = contact(data.givers.get(&quest))?;
            self.delivery_allowed(creature, quest).then_some((creature, quest))
        }
    }

    /// `CallContact` / `CallbackLastContact` (`FUN_14043c700`): picks the call and, unless the dialog is already on
    /// that creature and quest, opens the communicator dialog (`FUN_140554580`); when it opened, the ring stops.
    pub fn call_contact(&self, quest: Option<u32>) {
        let Some((creature, quest)) = self.call_contact_target(quest) else { return };
        if creature == 0 && quest == 0 {
            return;
        }
        let open = {
            let d = self.dialog.borrow();
            d.comm_creature == creature && d.quest_filter == quest && d.state != 0
        };
        if open || !self.open_comm_dialog(creature, quest) {
            return;
        }
        self.communicator.borrow_mut().ring = 0.0;
        self.fire("Communicator_EndIncoming", Vec::new());
    }
}

/// `QueueMessage`'s queue: the tables waiting behind the one being shown.
#[derive(Default)]
struct MessageQueue {
    busy: bool,
    waiting: VecDeque<RegistryKey>,
}

type MessageQueueCell = Rc<RefCell<MessageQueue>>;

/// The integer of an argument (`FUN_140056d60`), 0 for anything else.
fn int_arg(v: &Value) -> u32 {
    match v {
        Value::Integer(i) => *i as u32,
        Value::Number(n) => *n as i64 as u32,
        _ => 0,
    }
}

/// The quest id of a `Game.Quest` argument.
fn quest_arg(v: &Value) -> Option<u32> {
    v.as_userdata().and_then(|u| u.borrow::<crate::quest::LuaQuest>().ok()).map(|q| q.0)
}

/// `CommunicatorLib`.
#[derive(Default)]
pub struct CommunicatorLib;

impl ApiModule for CommunicatorLib {
    fn name(&self) -> &'static str {
        "CommunicatorLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn attach(&self, lua: &Lua) -> mlua::Result<()> {
        lua.set_app_data::<MessageQueueCell>(Rc::default());
        Ok(())
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "CommunicatorLib")?;
        // 0x140757920: the communicator dialog is open (DAT_140c7dc68 != 0).
        t.set(
            "IsVisible",
            lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.dialog.borrow().comm_creature != 0)))?,
        )?;
        // FUN_140757aa0: FUN_140554ea0(&DAT_140c7dc60, 1) closes the dialog and fires `Dialog_Close` (module docs).
        t.set(
            "Close",
            lua.create_function(|lua, _: MultiValue| {
                if let Some(u) = units(lua) {
                    if u.dialog_state() != 0 || u.dialog_comm_creature() != 0 {
                        fire_now(lua, &u, || u.close_dialog());
                    }
                }
                Ok(())
            })?,
        )?;
        // FUN_1407579d0.
        t.set(
            "IgnoreCallback",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.ignore_callback();
                }
                Ok(())
            })?,
        )?;
        // FUN_140757a40 -> FUN_14043ca00: plays the spam entry's VO, false when it has none.
        t.set(
            "PlaySpamVO",
            lua.create_function(|lua, v: Value| {
                let Some(u) = units(lua).filter(|u| u.voices.get()) else { return Ok(false) };
                let vo = u.spam_entry(int_arg(&v)).map_or(0, |e| e.vo);
                u.speak(crate::sound::Speaker::Communicator { spam: true }, vo);
                Ok(vo != 0)
            })?,
        )?;
        // FUN_1407579a0.
        t.set(
            "QueueNextCall",
            lua.create_function(|lua, v: Value| {
                if let Some(u) = units(lua) {
                    u.queue_next_call(int_arg(&v));
                }
                Ok(())
            })?,
        )?;
        // FUN_140757850 -> FUN_140491c60: the path mission the spam seq delivered, nil for none.
        t.set(
            "GetPathMissionDelivered",
            lua.create_function(|lua, v: Value| {
                let seq = int_arg(&v);
                let Some(u) = units(lua).filter(|_| seq != 0) else { return Ok(Value::Nil) };
                let mission = u.communicator.borrow().missions.get(&seq).copied();
                match mission.filter(|&m| u.path_data().mission(m).is_some()) {
                    Some(m) => EventArg::PathMission(m).into_value(lua),
                    None => Ok(Value::Nil),
                }
            })?,
        )?;
        // FUN_1407575a0: `{ ePortraitPlacement, eOverlay, eBackground }`, nothing without a row.
        t.set(
            "GetMessageLayoutForQuest",
            lua.create_function(|lua, v: Value| {
                let layout = quest_arg(&v).and_then(|q| units(lua).and_then(|u| u.quest_layout(q)));
                let Some((portrait, overlay, background)) = layout else { return Ok(MultiValue::new()) };
                let r = lua.create_table()?;
                r.set("ePortraitPlacement", portrait)?;
                r.set("eOverlay", overlay)?;
                r.set("eBackground", background)?;
                Ok(MultiValue::from_vec(vec![Value::Table(r)]))
            })?,
        )?;
        // FUN_140757670: `{ fDuration, ePortraitPlacement, eOverlay, eBackground }`, nothing for seq 0.
        t.set(
            "GetMessageLayoutForSpam",
            lua.create_function(|lua, v: Value| {
                let seq = int_arg(&v);
                let Some(u) = units(lua).filter(|_| seq != 0) else { return Ok(MultiValue::new()) };
                let (duration, portrait, overlay, background) = u.spam_layout(seq);
                let r = lua.create_table()?;
                r.set("fDuration", duration)?;
                r.set("ePortraitPlacement", portrait)?;
                r.set("eOverlay", overlay)?;
                r.set("eBackground", background)?;
                Ok(MultiValue::from_vec(vec![Value::Table(r)]))
            })?,
        )?;
        // FUN_140757950 -> FUN_14043c700(quest).
        t.set(
            "CallContact",
            lua.create_function(|lua, v: Value| {
                if let Some(u) = units(lua) {
                    fire_now(lua, &u, || u.call_contact(quest_arg(&v)));
                }
                Ok(())
            })?,
        )?;
        // FUN_140757980 -> FUN_14043c700(nil).
        t.set(
            "CallbackLastContact",
            lua.create_function(|lua, _: MultiValue| {
                if let Some(u) = units(lua) {
                    fire_now(lua, &u, || u.call_contact(None));
                }
                Ok(())
            })?,
        )?;
        // FUN_140757b90: `Communicator_ShowQueuedMsg(tMsg)`, one at a time (module docs).
        t.set(
            "QueueMessage",
            lua.create_function(|lua, msg: Table| {
                let queue = lua.app_data_ref::<MessageQueueCell>().map(|q| Rc::clone(&q)).unwrap_or_default();
                queue.borrow_mut().waiting.push_back(lua.create_registry_value(msg)?);
                if std::mem::replace(&mut queue.borrow_mut().busy, true) {
                    return Ok(());
                }
                loop {
                    let Some(key) = queue.borrow_mut().waiting.pop_front() else { break };
                    let msg: Value = lua.registry_value(&key)?;
                    lua.remove_registry_value(key)?;
                    host(lua).fire(lua, "Communicator_ShowQueuedMsg", &MultiValue::from_vec(vec![msg]));
                }
                queue.borrow_mut().busy = false;
                Ok(())
            })?,
        )?;
        Ok(t)
    }
}
