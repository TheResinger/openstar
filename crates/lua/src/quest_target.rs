//! Which units the player's quests and public events are after (`spec/rules/quests.md` §2.4, `public-events.md` §5):
//! the activation rows ([`crate::activation`]) that mark them on the maps, and the ones that let the player talk to them
//! or use them.
//!
//! - `FUN_1405a92c0`: 95 `QuestKill` and 96 `QuestTarget`, for an objective with flag 0x80 only. The others show by
//!   where they are (`MiniMapWindow:AddQuestIndicator`, `Quest:GetMapRegions`).
//! - `FUN_1405fc800`: 37 `TalkTo`, for an objective to talk to the unit. Nothing else but a public event turns that row
//!   on: a creature with a gossip set or a greeting alone has nothing to say.
//! - `FUN_1405fc900`: 39 `Interact`, for an objective to bring something to the unit.
//! - `FUN_1405f5860`: 25, 37, 97 `PublicEventKill` and 98 `PublicEventTarget`, for the objectives of the joined events.
//!
//! **PROVISIONAL**: of the public events' objectives, the types 7 InteractDepot, 26 GatherResource, 27 CapturePointDefend,
//! 28 and 30 CapturePoint do not turn row 25 on. An event that has ended marks nothing.

use crate::public_event::{PublicEventObjective, PublicEventObjectiveRow};
use crate::quest_log::QuestObjectiveRow;
use crate::unit::{UnitState, Units};

/// `Quest2.flags` 0x80000: a contract.
const QUEST_CONTRACT: u32 = 0x8_0000;
/// `QuestObjective.flags` 0x80: its units are marked.
const OBJECTIVE_MARKS: u32 = 0x80;

/// `PublicEventObjective.publicEventObjectiveFlags`: 0x400 shown on the minimap, 0x1000 its own units are targets.
const EVENT_ON_MINIMAP: u32 = 0x400;
const EVENT_MARKS_UNITS: u32 = 0x1000;
/// `PublicEventStatus` 1.
const EVENT_ACTIVE: u32 = 1;

/// How deep `TargetGroup` rows of other groups may nest; the client has no bound.
const MAX_GROUP_DEPTH: usize = 16;

/// A `TargetGroup.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TargetGroupRow {
    /// `type` (`+0x08`).
    pub kind: u32,
    /// `data0..6` (`+0x0c`), 0 for none.
    pub data: [u32; 7],
}

/// What the public events make of a unit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct EventMarks {
    /// 25 `Public Event`: something to use.
    pub use_it: bool,
    /// 37 `TalkTo`.
    pub talk: bool,
    /// 97 `PublicEventKill`.
    pub kill: bool,
    /// 98 `PublicEventTarget`.
    pub target: bool,
}

/// An objective of the player's active quests with what the tests of a unit need of it.
struct OpenObjective {
    quest: u32,
    index: u32,
    row: QuestObjectiveRow,
    counter: u32,
    contract: bool,
}

/// The open objectives of the active quests, in the quests' order.
pub(crate) struct OpenObjectives(Vec<OpenObjective>);

impl Units {
    /// `FUN_1403b4a20`: whether `unit` is in the `TargetGroup` row `group`; not without the row.
    pub fn in_target_group(&self, unit: u32, group: u32) -> bool {
        self.get(unit).is_some_and(|u| self.group_holds(&u, group, 0))
    }

    /// By the row's type: the creatures (1, 2), factions (3, 4), races (5, 6), classes (7, 8), clusters' groups (9) or
    /// `UnitRace` rows (12, 13) of its list, the even ones and 13 for a unit that is none of them; all (10) or any (11)
    /// of the groups in it, the row itself left out.
    fn group_holds(&self, u: &UnitState, group: u32, depth: usize) -> bool {
        let Some(row) = self.quest_data.target_groups.get(&group).filter(|_| depth < MAX_GROUP_DEPTH) else { return false };
        let lists = |value: u32| row.data.iter().any(|&d| d != 0 && d == value);
        let unit_race = || self.activation_tables.unit_races.get(&u.creature_id).copied().unwrap_or(0);
        let mut groups = row.data.iter().filter(|&&g| g != 0 && g != group);
        match row.kind {
            1 => lists(u.creature_id),
            2 => !lists(u.creature_id),
            3 => lists(u.faction),
            4 => !lists(u.faction),
            5 => lists(u.race),
            6 => !lists(u.race),
            7 => lists(u.class_id),
            8 => !lists(u.class_id),
            9 => lists(u.cluster_group),
            10 => groups.all(|&g| self.group_holds(u, g, depth + 1)),
            11 => groups.any(|&g| self.group_holds(u, g, depth + 1)),
            12 => lists(unit_race()),
            13 => !lists(unit_race()),
            _ => false,
        }
    }

    /// What the quests want done now. In a raid group only what the quests that a raid may work on do.
    pub(crate) fn quest_wants(&self) -> OpenObjectives {
        let log = self.quest_log.borrow();
        let mut out = Vec::new();
        for (&quest, entry) in &log.active {
            if !self.quest_goes_on(quest) {
                continue;
            }
            let flags = self.quest_data.quests.get(&quest).map_or(0, |r| r.flags);
            out.extend(self.open_quest_objectives(&log, quest).into_iter().map(|(idx, row)| OpenObjective {
                quest,
                index: idx as u32,
                row,
                counter: entry.objective_counts.get(idx).copied().unwrap_or(0),
                contract: flags & QUEST_CONTRACT != 0,
            }));
        }
        OpenObjectives(out)
    }

    /// `FUN_140550c50`: whether the objective is after the unit, and then whether to kill it.
    fn objective_wants(&self, o: &OpenObjective, unit: u32, u: &UnitState) -> Option<bool> {
        if u.creature_id == 0 {
            return None;
        }
        let row = &o.row;
        let creature = || u.creature_id == row.data;
        let group = || row.data != 0 && self.group_holds(u, row.data, 0);
        let kill = match row.kind {
            2 => creature(),
            8 | 16 => group(),
            15 => u.cluster == u64::from(row.data),
            46 => {
                let difficulty = self.creatures.as_ref().map_or(0, |c| c.difficulty(u.creature_id));
                row.data <= difficulty && self.player().is_some_and(|p| self.disposition(p, unit) == 0)
            }
            _ => false,
        };
        let target = match row.kind {
            3 | 9 | 12 | 21 => creature(),
            23 => group(),
            // The unit's bit is taken modulo 32, that of a unit without one too.
            _ => self.is_checklist(row) && group() && o.counter >> (u.checklist_index & 0x1f) & 1 == 0,
        };
        let marked = || row.marked_group != 0 && self.group_holds(u, row.marked_group, 0);
        (kill || target || marked()).then_some(kill)
    }

    /// `FUN_1405a92c0`: whether a quest marks the unit, and then whether to kill it: the first of the open objectives
    /// with flag 0x80 that is after it. Contracts do not.
    pub(crate) fn quest_mark(&self, wants: &OpenObjectives, unit: u32) -> Option<bool> {
        let u = self.get(unit)?;
        let marking = |o: &&OpenObjective| !o.contract && o.row.flags & OBJECTIVE_MARKS != 0;
        wants
            .0
            .iter()
            .filter(marking)
            .find_map(|o| self.objective_wants(o, unit, &u))
    }

    /// The open objectives after the unit, as (quest, objective slot), in the quests' order: the quests `Unit:GetRewardInfo`
    /// (`FUN_140655100`) lists, contracts and objectives without flag 0x80 too.
    pub(crate) fn quests_after(&self, unit: u32) -> Vec<(u32, u32)> {
        let Some(u) = self.get(unit) else { return Vec::new() };
        let wants = self.quest_wants();
        wants.0.iter().filter(|o| self.objective_wants(o, unit, &u).is_some()).map(|o| (o.quest, o.index)).collect()
    }

    /// `FUN_1405fc800`: whether a quest wants the player to talk to the unit: one of type 3 to its creature, one of type 18
    /// to the units of a group (any without one) that have a bit of their own, for one whose bit is clear.
    pub(crate) fn quest_talks_to(&self, wants: &OpenObjectives, unit: u32) -> bool {
        let Some(u) = self.get(unit) else { return false };
        wants.0.iter().any(|o| match o.row.kind {
            3 => o.row.data == u.creature_id,
            18 => {
                (o.row.data == 0 || self.group_holds(&u, o.row.data, 0))
                    && u.checklist_index >= 0
                    && o.counter.checked_shr(u.checklist_index as u32).unwrap_or(0) & 1 == 0
            }
            _ => false,
        })
    }

    /// `FUN_1405fc900`: whether a quest wants something brought to the unit (type 9).
    pub(crate) fn quest_delivers_to(&self, wants: &OpenObjectives, unit: u32) -> bool {
        let creature = self.get(unit).map_or(0, |u| u.creature_id);
        creature != 0 && wants.0.iter().any(|o| o.row.kind == 9 && o.row.data == creature)
    }

    /// `FUN_1405f5860`: what the joined events the player's level is enough for make of the unit, by their objectives
    /// that are active and not paused.
    pub(crate) fn event_marks(&self, unit: u32) -> EventMarks {
        let mut out = EventMarks::default();
        let Some(u) = self.get(unit).filter(|u| u.creature_id != 0) else { return out };
        let level = self.player().and_then(|p| self.get(p)).map_or(0, |p| if p.scaled_level != 0 { p.scaled_level } else { p.level });
        let tables = &self.public_event_tables;
        for (&id, event) in self.public_events().iter() {
            if event.paused || event.result.is_some() || tables.min_levels.get(&id).is_some_and(|&min| level < min) {
                continue;
            }
            for (&objective, state) in &event.objectives {
                let Some(row) = tables.objectives.get(&objective) else { continue };
                if state.status == EVENT_ACTIVE && !state.busy {
                    self.event_objective_marks(&u, (id, event.team), (objective, row, state), &mut out);
                }
            }
        }
        out
    }

    fn event_objective_marks(
        &self,
        u: &UnitState,
        (event, team): (u32, u32),
        (id, row, state): (u32, &PublicEventObjectiveRow, &PublicEventObjective),
        out: &mut EventMarks,
    ) {
        let own = u.event_objectives.contains(&id);
        out.target |= own && row.flags & EVENT_MARKS_UNITS != 0;
        // FUN_1405f7bb0: the player's team, or none asked for.
        if row.team != 0 && team != 0 && row.team != team {
            return;
        }
        let shown = row.flags & EVENT_ON_MINIMAP != 0;
        let group = || row.object == 0 || self.group_holds(u, row.object, 0);
        let bit_clear = || u.checklist_index != -1 && state.count >> (u.checklist_index & 0x1f) & 1 == 0;
        match row.kind {
            0 | 14 => out.kill |= shown && group(),
            1 | 15 => out.kill |= shown && u.events.contains(&event),
            3 => out.use_it |= group(),
            4 => out.use_it |= group() && bit_clear(),
            8 | 16 | 20 => out.kill |= shown && own,
            17 => out.talk |= group(),
            18 => out.talk |= group() && bit_clear(),
            _ => {}
        }
        out.target |= shown && row.marked_group != 0 && self.group_holds(u, row.marked_group, 0);
    }
}
