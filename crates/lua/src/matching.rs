//! The client's match state (`CMatchingManager`, `DAT_140c65b98`, `spec/rules/group-finder.md` §1.1) and the
//! `MatchingGameLib` getters that read it.
//!
//! Kept here: the current match's `MatchingGameMap` row (`+0x108`), its `MatchType` (`+0x10c`, 16 for none), the
//! role-check match type and flag (`+0x110`, `+0xa4`), and the in-instance and finished flags (`+0x150`, `+0x154`),
//! from 0x05C6 MatchJoined, 0x05BF MatchEntered, 0x05C0 MatchExited, 0x05BE MatchFinished, 0x05DC MatchLeft and
//! 0x05E3 QueueState; and the queue entries (`+0x40`, a map by `MatchType` whose header is `+0x48`) that 0x05E3's
//! queued bits create and remove and 0x05DF QueueJoined fills, with `MatchingJoinQueue` / `MatchingLeaveQueue`, and
//! `MatchMakingLib.IsQueuedForMatching` / `IsQueuedAsGroupForMatching` over them; and the pending game (`+0xa8..+0xb8`
//! and its ready timer `+0xc0`) from 0x05CA MatchReady, 0x05C4 MatchReadyInProgress, 0x05CC PendingMemberUpdate,
//! 0x05BC MatchReadyCancel, 0x05C6 and 0x05E1 QueueResult, with `MatchingGameLib.IsPendingGame`.
//!
//! `MatchingGameLib.IsInPvpGame` reads the current match's game type, and `MatchMakingLib.GetQueuedEntries` lists
//! the queue entries as `Game.MatchMakingEntry` objects.
//!
//! The surrender vote: the vote-running flag (`+0x148`) from 0x0621 MatchVoteSurrenderBegin and 0x061F
//! MatchVoteSurrenderEnd, the cooldown 0x0623 MatchVoteSurrenderResult caches (`+0x128..+0x130`), and
//! `MatchingGameLib.InitiateVoteToSurrender`, which sends 0x05D3; `MatchingGameLib.LeaveGame` sends 0x05DA. The
//! player's own penalties (`+0x60..+0x9c`) come from 0x05D9 MatchingPenaltyUpdate, and
//! `MatchMakingLib.GetPenalizedPartyMembers` reads them with the group members' (`group`, 0x0436).
//!
//! Not yet: entries for the current match (the `Game.MatchMakingEntry` object, `FUN_14073a540`, and
//! its rows are in `content_finder`, built so far for `ContentFinderLib.GetSuggestedContent` and `MatchMakingLib.GetMatchMakingEntries`), `GetPendingInfo` and
//! the ready response, the PvP match state, vote kicks, surrender ballots, replacements, and the other requests `MatchingGameLib` / `MatchMakingLib` send. The chat lines of 0x05DF (text 0x57e58),
//! 0x05BC (0x57e59), 0x05E1 (`FUN_1405c42c0`), 0x0621 (0x6be7b / 0x79241), 0x061F (0x6bd48 / 0x79242) and 0x0623
//! (`FUN_1405c1fc0`), posted through `FUN_140003890`, the flag at `world + 0x558` they
//! set, and 0x05DF's unit check against `GameFormula` 0x346 (`FUN_14039cce0`) are not done.

use std::collections::BTreeMap;

use mlua::{Lua, Table, Value};
use openstar_wire::{
    LeaveGame, MatchEntered, MatchJoined, MatchReady, MatchReadyInProgress, MatchVoteSurrenderInitiate,
    MatchVoteSurrenderResult, MatchingPenaltyUpdate, PendingMemberUpdate, QueueJoined, QueueResult, QueueState,
};

use crate::content_finder::{is_pvp_type, MatchEntry};
use crate::ui_event::EventArg;

use crate::module::ApiModule;
use crate::unit::{units, ClientRequest, Units};

/// `MatchType` 16: no match.
pub const NO_MATCH_TYPE: u32 = 16;

/// `LocalizedText` 0x6c, the name `GetPenalizedPartyMembers` gives a member the name cache lacks.
const UNKNOWN_NAME_TEXT: u32 = 0x6c;

/// What `MatchMakingLib.GetPenalizedPartyMembers` reports ([`Units::penalized_party_members`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PenalizedParty {
    /// `bSelfPenalized`.
    pub self_penalized: bool,
    /// `arPenalized`.
    pub names: Vec<String>,
    /// The longest penalty in ms (`fPenaltyDuration` is this * 0.001).
    pub max_ms: u32,
}

/// `GameFormula.tbl` row whose `dataint0` is the ready timer in ms (`FUN_140200220(0x26a)`).
const READY_FORMULA: u32 = 618;

/// `GameFormula.tbl` row the PvP season values come from (`FUN_140200220(0x4ba)`).
const PVP_SEASON_FORMULA: u32 = 0x4ba;

/// The `MatchType`s a surrender (or disband) vote may be started in: 1 Dungeon, 2 Adventure, 4 Warplot and 8
/// (the mask 0x116 `FUN_1405c1480` and `FUN_1407694b0` test).
const SURRENDER_TYPES: u32 = 0x116;

/// The `MatchQueueResult` codes of 0x0623 that carry the surrender cooldown (`FUN_1405c1fc0`).
const SURRENDER_COOLDOWN_RESULTS: [u32; 2] = [30, 31];

/// The surrender cooldown 0x0623 caches (`mgr + 0x128..+0x130`, `match + 0x20..+0x28` from `mgr + 0x108`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SurrenderCooldown {
    /// `+0x128`: the `MatchQueueResult` it came with (30 or 31).
    pub result: u32,
    /// `+0x12c`: the client clock when it was stored.
    pub start: u32,
    /// `+0x130`: its length in ms.
    pub ms: u32,
}

impl SurrenderCooldown {
    /// The ms left at `clock`, when it still runs (`tick - +0x24 < +0x28`, unsigned).
    pub fn remaining(&self, clock: u32) -> Option<u32> {
        let elapsed = clock.wrapping_sub(self.start);
        (elapsed < self.ms).then(|| self.ms - elapsed)
    }
}

/// The pending game (`+0xa8..+0xb8`).
#[derive(Debug, Clone, PartialEq)]
pub struct PendingGame {
    /// `+0xa8`: its `MatchType`, 16 for none.
    pub match_type: u32,
    /// `+0xac` / `+0xb0`: allies still to accept and accepted.
    pub waiting_allies: u32,
    pub accepted_allies: u32,
    /// `+0xb4` / `+0xb8`: enemies still to accept and accepted.
    pub waiting_enemies: u32,
    pub accepted_enemies: u32,
}

impl Default for PendingGame {
    fn default() -> PendingGame {
        PendingGame {
            match_type: NO_MATCH_TYPE,
            waiting_allies: 0,
            accepted_allies: 0,
            waiting_enemies: 0,
            accepted_enemies: 0,
        }
    }
}

/// `QueueEntry::options` bit 2: queued as a group (`FUN_1405bed30`).
pub const QUEUED_AS_GROUP: u32 = 4;

/// One queue entry (`mgr + 0x40`, by `MatchType`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueueEntry {
    /// `+0x28`: the queued `MatchingGameMap.tbl` rows.
    pub game_map_ids: Vec<u32>,
    /// `+0x38`: the `MatchingGameType.tbl` row.
    pub game_type_id: u32,
    /// `+0x3c`: this is the current match's entry, not a queue.
    pub current: bool,
    /// `+0x40`: the option mask; [`QUEUED_AS_GROUP`].
    pub options: u32,
    /// `+0x44`: the client clock when the queue began.
    pub queued_at: u32,
    /// `+0x48`: the average wait in ms.
    pub average_wait_ms: u32,
    /// `+0x4c`: the queued roles (bit 0 Tank, 1 Healer, 2 DPS).
    pub roles: u32,
}

/// The match manager's fields that are kept.
#[derive(Debug, Clone, PartialEq)]
pub struct Matching {
    /// `+0x108`: the current match's `MatchingGameMap.tbl` row, 0 for none.
    pub game_map_id: u32,
    /// `+0x10c`: the current match's `MatchType`.
    pub match_type: u32,
    /// `+0x110`: the role check's `MatchType`.
    pub role_check_type: u32,
    /// `+0xa4`.
    pub role_check_active: bool,
    /// `+0x150`.
    pub in_instance: bool,
    /// `+0x154`.
    pub finished: bool,
    /// `+0x40`: the queue entries by `MatchType`.
    pub queues: BTreeMap<u32, QueueEntry>,
    /// `+0xa8..+0xb8`.
    pub pending: PendingGame,
    /// `+0xc0`: the ready timer, `(start, ms)` on the client clock while it runs (`+0xd0` set).
    pub ready_timer: Option<(u32, u32)>,
    /// `+0x148`: a surrender vote runs.
    pub vote_surrender_active: bool,
    /// `+0x128..+0x130`.
    pub surrender_cooldown: SurrenderCooldown,
    /// `+0x60..+0x9c`: the player's penalty per `MatchType` in ms, as 0x05D9 sent it (no client countdown).
    pub penalties_ms: [u32; 16],
}

impl Default for Matching {
    fn default() -> Matching {
        Matching {
            game_map_id: 0,
            match_type: NO_MATCH_TYPE,
            role_check_type: NO_MATCH_TYPE,
            role_check_active: false,
            in_instance: false,
            finished: false,
            queues: BTreeMap::new(),
            pending: PendingGame::default(),
            ready_timer: None,
            vote_surrender_active: false,
            surrender_cooldown: SurrenderCooldown::default(),
            penalties_ms: [0; 16],
        }
    }
}

impl Matching {
    /// `FUN_1405c1850`: forgets the match (`+0x108` .. `+0x154`), keeping the role check, queues and pending game.
    /// That range holds the surrender vote flag (`+0x148`, which spec/rules/group-finder.md §1.1 names 0x05DC as
    /// clearing) and the surrender cooldown (`+0x128..+0x130`). PROVISIONAL: that the cooldown is reset with the
    /// rest rests on the spec's "resets `+0x108..+0x154`" (§9), not on a field-by-field reading.
    fn leave(&mut self) {
        let d = Matching::default();
        self.game_map_id = d.game_map_id;
        self.match_type = d.match_type;
        self.role_check_type = d.role_check_type;
        self.in_instance = d.in_instance;
        self.finished = d.finished;
        self.vote_surrender_active = d.vote_surrender_active;
        self.surrender_cooldown = d.surrender_cooldown;
    }

    /// `FUN_1405c4260` and its inline copies: ends the role check and the pending game (`+0xa4..+0xb8`) and stops
    /// the ready timer.
    fn cancel_pending(&mut self) {
        self.role_check_active = false;
        self.pending = PendingGame::default();
        self.ready_timer = None;
    }

    /// `0x14076a870`: the ready timer runs or someone is still to accept.
    pub fn is_pending_game(&self) -> bool {
        self.ready_timer.is_some() || self.pending.waiting_allies != 0 || self.pending.waiting_enemies != 0
    }

    /// `FUN_1405bfa40`: an entry that is not the current match's.
    pub fn is_queued(&self) -> bool {
        self.queues.values().any(|e| !e.current)
    }

    /// `FUN_1405bfac0`: such an entry queued as a group.
    pub fn is_queued_as_group(&self) -> bool {
        self.queues.values().any(|e| !e.current && e.options & QUEUED_AS_GROUP != 0)
    }
}

impl Units {
    /// The match state.
    pub fn matching(&self) -> std::cell::Ref<'_, Matching> {
        self.matching.borrow()
    }

    /// `MatchingGameLib.IsInPvpGame` (`FUN_14076a8c0`): the current match's `MatchingGameMap` row (`+0x108`,
    /// `FUN_140215240`) has a `MatchingGameType` row (`FUN_140214e00`) whose `MatchType` is PvP (0 or 3..7).
    pub fn is_in_pvp_game(&self) -> bool {
        let id = self.matching.borrow().game_map_id;
        let data = &self.content_finder;
        let Some(map) = data.maps.iter().find(|m| m.id == id) else { return false };
        data.types.get(&map.game_type_id).is_some_and(|t| is_pvp_type(t.match_type))
    }

    /// `MatchMakingLib.GetQueuedEntries([eMatchType])` (`FUN_14076c380`): empty unless queued
    /// ([`Matching::is_queued`]). Else for that `MatchType`, or every one from 0 to 15 when it is missing or 16, its
    /// queue entry unless it is the current match's: first, when it has a `MatchingGameType` row id (`+0x38`), an
    /// entry for that game type (`FUN_14073a490`), then one per queued `MatchingGameMap` row (`FUN_14073a540(L, row,
    /// 0)`). A row the tables lack gives `None`, which the client still stores at its index (`FUN_1400fb470`), so
    /// the list has a hole there.
    pub fn queued_entries(&self, only: Option<u32>) -> Vec<Option<MatchEntry>> {
        let s = self.matching.borrow();
        let mut out = Vec::new();
        if !s.is_queued() {
            return out;
        }
        let data = &self.content_finder;
        let types: Vec<u32> = match only {
            Some(t) if t != NO_MATCH_TYPE => vec![t],
            _ => (0..NO_MATCH_TYPE).collect(),
        };
        for t in types {
            let Some(e) = s.queues.get(&t).filter(|e| !e.current) else { continue };
            if e.game_type_id != 0 {
                out.push(data.types.get(&e.game_type_id).map(|g| MatchEntry {
                    match_type: g.match_type,
                    veteran: 0,
                    max_prime_level: 0,
                    map: None,
                    game_type: Some(g.clone()),
                }));
            }
            for id in &e.game_map_ids {
                let map = data.maps.iter().find(|m| m.id == *id);
                out.push(map.and_then(|m| MatchEntry::from_map(m, &data.types, 0)));
            }
        }
        out
    }

    /// 0x05C6 (`FUN_1405c4140`): the match's map; clears the role check and pending game, `MatchJoined`.
    pub(crate) fn match_joined(&self, m: &MatchJoined) {
        {
            let mut s = self.matching.borrow_mut();
            s.game_map_id = m.game_map_id.into();
            s.cancel_pending();
        }
        self.fire("MatchJoined", Vec::new());
    }

    /// 0x05BF (inline at `0x1403ef8fc`): the map, and the player is in the instance; `MatchEntered`.
    pub(crate) fn match_entered(&self, m: &MatchEntered) {
        {
            let mut s = self.matching.borrow_mut();
            s.game_map_id = m.game_map_id;
            s.in_instance = true;
        }
        self.fire("MatchEntered", Vec::new());
    }

    /// 0x05C0 (inline at `0x1403ef94c`): out of the instance, still in the match; `MatchExited`.
    pub(crate) fn match_exited(&self) {
        self.matching.borrow_mut().in_instance = false;
        self.fire("MatchExited", Vec::new());
    }

    /// 0x05BE (inline at `0x1403ef928`): `MatchFinished`.
    pub(crate) fn match_finished(&self) {
        self.matching.borrow_mut().finished = true;
        self.fire("MatchFinished", Vec::new());
    }

    /// 0x05DC (`FUN_1405c1850`): `MatchLeft`.
    pub(crate) fn match_left(&self) {
        self.matching.borrow_mut().leave();
        self.fire("MatchLeft", Vec::new());
    }

    /// 0x05E3 (`FUN_1405c3e40`, `FUN_1405c0760`): each of the 16 queued bits creates (clock at `+0x44`) or keeps the
    /// entry, marking it current when it is `current_match_type`, or removes it; then the update code's resets (1, 6:
    /// end the role check; 0, 10..15: leave the match, `MatchLeft`, and end the role check), `MatchingRoleCheckCanceled`
    /// when a role check ended, and `MatchingLeaveQueue` with the removed types; then a change away from the current
    /// match leaves it; then the match and role-check types.
    pub(crate) fn queue_state(&self, m: &QueueState) {
        let mut events: Vec<(&'static str, Vec<EventArg>)> = Vec::new();
        let now = self.clock();
        {
            let mut s = self.matching.borrow_mut();
            let current = u32::from(m.current_match_type);
            let mut left = Vec::new();
            for (slot, &queued) in (0u32..).zip(m.queued.iter()) {
                if queued == 0 {
                    if s.queues.remove(&slot).is_some() {
                        left.push(EventArg::Int(slot.into()));
                    }
                } else {
                    let e = s.queues.entry(slot).or_insert_with(|| QueueEntry { queued_at: now, ..Default::default() });
                    e.current = current == slot;
                }
            }
            update_code_resets(&mut s, m.update_code, &mut events);
            if !left.is_empty() {
                events.push(("MatchingLeaveQueue", vec![EventArg::List(left)]));
            }
            if s.match_type != NO_MATCH_TYPE && current != s.match_type {
                s.leave();
                events.push(("MatchLeft", Vec::new()));
            }
            s.match_type = current;
            s.role_check_type = m.role_check_type.into();
        }
        for (name, args) in events {
            self.fire(name, args);
        }
    }

    /// 0x05E1 (`FUN_1405c3d30`): the update code's resets (`FUN_1405c0760` with no queued bits), then result 15
    /// (`RemovedByServer`) fires `MatchLeft`, 22 (`NotConfirmingRole`) ends the role check, and 23
    /// (`NotWaitingToAccept`) ends the pending game.
    pub(crate) fn queue_result(&self, m: &QueueResult) {
        let mut events: Vec<(&'static str, Vec<EventArg>)> = Vec::new();
        {
            let mut s = self.matching.borrow_mut();
            update_code_resets(&mut s, m.update_code, &mut events);
            match m.result {
                15 => events.push(("MatchLeft", Vec::new())),
                22 => {
                    s.role_check_active = false;
                    events.push(("MatchingRoleCheckCanceled", Vec::new()));
                }
                23 => {
                    s.cancel_pending();
                    events.push(("MatchingCancelPendingGame", Vec::new()));
                }
                _ => {}
            }
        }
        for (name, args) in events {
            self.fire(name, args);
        }
    }

    /// 0x05CA (`FUN_1405c39f0`): (re)starts the ready timer (`GameFormula` 618, 0 ms without the row), the pending
    /// game's type and waiting counts, accepted counts zeroed; `MatchingGameReady(false)`.
    pub(crate) fn match_ready(&self, m: &MatchReady) {
        let ms = self.formulas().int(READY_FORMULA, 0, 0);
        {
            let mut s = self.matching.borrow_mut();
            s.ready_timer = Some((self.clock(), ms));
            s.pending = PendingGame {
                match_type: m.match_type.into(),
                waiting_allies: m.allies_pending,
                accepted_allies: 0,
                waiting_enemies: m.enemies_pending,
                accepted_enemies: 0,
            };
        }
        self.fire("MatchingGameReady", vec![EventArg::Bool(false)]);
    }

    /// 0x05C4 (`FUN_1405c3af0`): as 0x05CA (30000 ms without the row) with ally counts only; outside the instance
    /// `MatchingGameReady(true)`, inside it `MatchingGamePendingUpdate(no ally waiting)`.
    pub(crate) fn match_ready_in_progress(&self, m: &MatchReadyInProgress) {
        let ms = self.formulas().int(READY_FORMULA, 0, 30_000);
        let in_instance = {
            let mut s = self.matching.borrow_mut();
            s.ready_timer = Some((self.clock(), ms));
            s.pending = PendingGame {
                match_type: m.match_type.into(),
                waiting_allies: m.allies_pending,
                accepted_allies: m.allies_accepted,
                waiting_enemies: 0,
                accepted_enemies: 0,
            };
            s.in_instance
        };
        if in_instance {
            self.fire("MatchingGamePendingUpdate", vec![EventArg::Bool(m.allies_pending == 0)]);
        } else {
            self.fire("MatchingGameReady", vec![EventArg::Bool(true)]);
        }
    }

    /// 0x05CC (`FUN_1405c3c00`): one more ally or enemy accepted; `MatchingGamePendingUpdate(no one waiting)`.
    pub(crate) fn pending_member_update(&self, m: &PendingMemberUpdate) {
        let all = {
            let mut s = self.matching.borrow_mut();
            let p = &mut s.pending;
            let (waiting, accepted) = if m.is_ally {
                (&mut p.waiting_allies, &mut p.accepted_allies)
            } else {
                (&mut p.waiting_enemies, &mut p.accepted_enemies)
            };
            *accepted = accepted.wrapping_add(1);
            *waiting = waiting.saturating_sub(1);
            p.waiting_allies == 0 && p.waiting_enemies == 0
        };
        self.fire("MatchingGamePendingUpdate", vec![EventArg::Bool(all)]);
    }

    /// 0x05BC (`FUN_1405c3c90`): ends the pending game; `MatchingCancelPendingGame`.
    pub(crate) fn match_ready_cancel(&self) {
        self.matching.borrow_mut().cancel_pending();
        self.fire("MatchingCancelPendingGame", Vec::new());
    }

    /// The ready timer's end (`FUN_1405c4260`): ends the pending game; `MatchingCancelPendingGame`.
    pub(crate) fn expire_pending_game(&self) {
        let clock = self.clock();
        let expired = {
            let mut s = self.matching.borrow_mut();
            let done = s.ready_timer.is_some_and(|(start, ms)| clock.wrapping_sub(start) >= ms);
            if done {
                s.cancel_pending();
            }
            done
        };
        if expired {
            self.fire("MatchingCancelPendingGame", Vec::new());
        }
    }

    /// 0x0621 (`FUN_1405c21d0`): a surrender vote runs (`+0x148`); `MatchVoteSurrenderBegin`. Its chat line
    /// (0x6be7b, or 0x79241 for a PvE match) is not posted.
    pub(crate) fn vote_surrender_begin(&self) {
        self.matching.borrow_mut().vote_surrender_active = true;
        self.fire("MatchVoteSurrenderBegin", Vec::new());
    }

    /// 0x061F (`FUN_1405c2310`): the vote failed (`+0x148` cleared); `MatchVoteSurrenderEnd`. Its chat line
    /// (0x6bd48, or 0x79242 for a PvE match) is not posted.
    pub(crate) fn vote_surrender_end(&self) {
        self.matching.borrow_mut().vote_surrender_active = false;
        self.fire("MatchVoteSurrenderEnd", Vec::new());
    }

    /// 0x0623 (`FUN_1405c1fc0`).
    pub(crate) fn vote_surrender_result(&self, m: &MatchVoteSurrenderResult) {
        self.surrender_result(m.result_code.into(), m.cooldown_ms);
    }

    /// `FUN_1405c1fc0(match, {result, ms})`, for 0x0623 and for `InitiateVoteToSurrender` during the cooldown:
    /// results 30 and 31 store the cooldown (`+0x20` result, `+0x24` client clock, `+0x28` ms) and format `ms`
    /// into the line; the others take their line from `FUN_1405c42c0`. The line goes to the system chat channel
    /// (2) through `FUN_140003890`; no Apollo event is fired. PROVISIONAL: no chat log is kept and the lines'
    /// text ids are not known here, so the line is only logged.
    fn surrender_result(&self, result: u32, ms: u32) {
        if SURRENDER_COOLDOWN_RESULTS.contains(&result) {
            self.matching.borrow_mut().surrender_cooldown = SurrenderCooldown { result, start: self.clock(), ms };
        }
        log::info!("system chat: surrender vote result {result} ({ms} ms)");
    }

    /// `MatchingGameLib.InitiateVoteToSurrender` (`FUN_14076a7a0` -> `FUN_1405c1480(mgr + 0x108)`): only with no
    /// vote running (`+0x148`) and a current match whose type is 1, 2, 4 or 8 (`+0x10c`, mask 0x116). While the
    /// cooldown runs it replays the cached result with the ms left (`FUN_1405c1fc0`), else it sends 0x05D3.
    pub fn initiate_vote_to_surrender(&self) {
        let clock = self.clock();
        let (allowed, cooldown) = {
            let s = self.matching.borrow();
            let allowed = !s.vote_surrender_active && s.match_type < 32 && SURRENDER_TYPES >> s.match_type & 1 != 0;
            (allowed, s.surrender_cooldown)
        };
        if !allowed {
            return;
        }
        match cooldown.remaining(clock) {
            Some(left) => self.surrender_result(cooldown.result, left),
            None => self.push_request(ClientRequest::MatchVoteSurrenderInitiate(MatchVoteSurrenderInitiate {})),
        }
    }

    /// `MatchingGameLib.LeaveGame` (`FUN_14076a9f0`): sends 0x05DA unless there is no current match (`+0x10c` 16).
    pub fn leave_game(&self) {
        if self.matching.borrow().match_type != NO_MATCH_TYPE {
            self.push_request(ClientRequest::LeaveGame(LeaveGame {}));
        }
    }

    /// 0x05D9 (`FUN_1405c0ad0`): the player's penalties, copied as sent (`+0x60..+0x9c`); `MatchingPenaltyUpdated`.
    pub(crate) fn matching_penalty_update(&self, m: &MatchingPenaltyUpdate) {
        self.matching.borrow_mut().penalties_ms = m.penalty_durations_ms;
        self.fire("MatchingPenaltyUpdated", Vec::new());
    }

    /// `MatchMakingLib.GetPenalizedPartyMembers(eMatchType)` (`FUN_14076bd30`) for a type below 16: whether the
    /// player is penalized (`+0x60 + type * 4`), the penalized names (the player's, `world + 0x88`, first, then
    /// the members' of the open-world group: the primary when its flags have 0x1, else the secondary when its
    /// have), and the longest penalty in ms. A member's penalty is `member + 0x134 + type * 4` (0x0436). The
    /// client names members through the name cache (`FUN_1403f82f0(world, 10, member + 0x10)`), else text 0x6c;
    /// PROVISIONAL: that cache is not kept, so the member's name from the group messages stands in for it, and
    /// text 0x6c for an empty one.
    pub fn penalized_party_members(&self, kind: usize, player_name: &str) -> Option<PenalizedParty> {
        if kind >= 16 {
            return None;
        }
        let own = self.matching.borrow().penalties_ms[kind];
        let mut out = PenalizedParty { self_penalized: own != 0, names: Vec::new(), max_ms: own };
        if own != 0 {
            out.names.push(player_name.to_owned());
        }
        let groups = self.groups();
        let open = |g: &&crate::group::Group| g.flags & crate::group::FLAG_OPEN_WORLD != 0;
        let group = groups.primary.as_ref().filter(open).or_else(|| groups.secondary.as_ref().filter(open));
        for m in group.into_iter().flat_map(|g| &g.members) {
            let ms = m.penalties_ms[kind];
            if ms == 0 {
                continue;
            }
            out.max_ms = out.max_ms.max(ms);
            out.names.push(if m.name.is_empty() {
                self.ui_texts.get(&UNKNOWN_NAME_TEXT).cloned().unwrap_or_default()
            } else {
                m.name.clone()
            });
        }
        Some(out)
    }

    /// 0x05DF (`FUN_1405c0b80`): creates or refreshes the entry for `match_type`; unless it is the current match's,
    /// ends the role check, marks a group queue and fires `MatchingJoinQueue(eMatchType)`.
    pub(crate) fn queue_joined(&self, m: &QueueJoined) {
        let now = self.clock();
        let key = u32::from(m.match_type);
        {
            let mut s = self.matching.borrow_mut();
            let e = s.queues.entry(key).or_insert_with(|| QueueEntry { queued_at: now, ..Default::default() });
            e.game_map_ids = m.game_map_ids.clone();
            e.game_type_id = m.unknown_14.into();
            e.options = m.options;
            e.queued_at = now.wrapping_sub(m.queued_ms_ago);
            e.average_wait_ms = m.unknown_24;
            e.roles = m.unknown_28;
            if e.current {
                return;
            }
            if m.as_group {
                e.options |= QUEUED_AS_GROUP;
            }
            s.role_check_active = false;
        }
        self.fire("MatchingJoinQueue", vec![EventArg::Int(key.into())]);
    }
}

/// `FUN_1405c0760`'s update-code resets: 1 and 6 end the role check; 0 and 10..15 leave the match (`MatchLeft`)
/// and end the role check; `MatchingRoleCheckCanceled` when one was active.
fn update_code_resets(s: &mut Matching, code: u8, events: &mut Vec<(&'static str, Vec<EventArg>)>) {
    let role_check_ended = match code {
        2..=5 | 7..=9 => false,
        1 | 6 => std::mem::take(&mut s.role_check_active),
        _ => {
            if s.match_type != NO_MATCH_TYPE {
                s.leave();
                events.push(("MatchLeft", Vec::new()));
            }
            std::mem::take(&mut s.role_check_active)
        }
    };
    if role_check_ended {
        events.push(("MatchingRoleCheckCanceled", Vec::new()));
    }
}

/// `MatchingGameLib` (preloaded, `FUN_140768e00`). Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct MatchingGameLib;

fn with_matching<R>(lua: &Lua, f: impl FnOnce(&Matching) -> R) -> R {
    match units(lua) {
        Some(u) => f(&u.matching()),
        None => f(&Matching::default()),
    }
}

/// `GetQueueEntry` / `GetPvpMatchState` with no current match give nil, as the client's row lookup
/// (`FUN_140215240`) fails for row 0; with one they need the `MatchingGameMap` row and the entry object.
fn no_match_or_unbuilt(lua: &Lua, name: &str) -> mlua::Result<Value> {
    if with_matching(lua, |s| s.game_map_id) == 0 {
        Ok(Value::Nil)
    } else {
        Err(mlua::Error::runtime(format!(
            "MatchingGameLib.{name} is not implemented for a current match (Game.MatchMakingEntry)"
        )))
    }
}

impl ApiModule for MatchingGameLib {
    fn name(&self) -> &'static str {
        "MatchingGameLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // `FUN_14076a080`: the current match's entry (`FUN_14073a540`), nil without a `MatchingGameMap` row.
        t.set("GetQueueEntry", lua.create_function(|lua, ()| no_match_or_unbuilt(lua, "GetQueueEntry"))?)?;
        // `FUN_140769a00`: the PvP match state table, nil without a row.
        t.set("GetPvpMatchState", lua.create_function(|lua, ()| no_match_or_unbuilt(lua, "GetPvpMatchState"))?)?;
        // 0x14076a800 / 0x14076a7c0: `+0x150` / `+0x154` (false outside a world).
        t.set("IsInGameInstance", lua.create_function(|lua, ()| Ok(with_matching(lua, |s| s.in_instance)))?)?;
        t.set("IsFinished", lua.create_function(|lua, ()| Ok(with_matching(lua, |s| s.finished)))?)?;
        // 0x14076a870: the ready timer runs or someone is still to accept.
        t.set("IsPendingGame", lua.create_function(|lua, ()| Ok(with_matching(lua, Matching::is_pending_game)))?)?;
        // 0x14076a950: `+0xa4`.
        t.set("IsRoleCheckActive", lua.create_function(|lua, ()| Ok(with_matching(lua, |s| s.role_check_active)))?)?;
        // FUN_14076a8c0: the current match is a PvP game; false outside a world.
        t.set("IsInPvpGame", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.is_in_pvp_game())))?)?;
        // 0x14076a9c0: `+0x148`.
        t.set(
            "IsVoteSurrenderActive",
            lua.create_function(|lua, ()| Ok(with_matching(lua, |s| s.vote_surrender_active)))?,
        )?;
        // FUN_14076a9f0: 0x05DA with a current match; returns nothing.
        t.set(
            "LeaveGame",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.leave_game();
                }
                Ok(())
            })?,
        )?;
        // FUN_14076a7a0 -> FUN_1405c1480: 0x05D3, or the cooldown's chat line; returns nothing.
        t.set(
            "InitiateVoteToSurrender",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.initiate_vote_to_surrender();
                }
                Ok(())
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "MatchingGameLib")?;
        Ok(t)
    }
}

/// `MatchMakingLib` (preloaded, `FUN_14076acb0`). Natives not built here raise the catalogue's errors.
#[derive(Default)]
pub struct MatchMakingLib;

impl ApiModule for MatchMakingLib {
    fn name(&self) -> &'static str {
        "MatchMakingLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x14076c300 / 0x14076c340: `FUN_1405bfa40` / `FUN_1405bfac0` on the manager.
        t.set("IsQueuedForMatching", lua.create_function(|lua, ()| Ok(with_matching(lua, Matching::is_queued)))?)?;
        // FUN_14076c380: the queued entries, optionally of one `MatchType` (`luaL_checkinteger` when the argument is
        // given and not nil).
        t.set(
            "GetQueuedEntries",
            lua.create_function(|lua, only: Option<f64>| {
                let t = lua.create_table()?;
                if let Some(u) = units(lua) {
                    let only = only.map(|n| n as i64 as u32);
                    for (i, e) in u.queued_entries(only).into_iter().enumerate() {
                        t.raw_set(i + 1, e)?;
                    }
                }
                Ok(t)
            })?,
        )?;
        t.set(
            "IsQueuedAsGroupForMatching",
            lua.create_function(|lua, ()| Ok(with_matching(lua, Matching::is_queued_as_group)))?,
        )?;
        // 0x14076c1e0: the PvP season slot `n` (argument 1, 3 when it is missing or nil) of five the client caches
        // from `GameFormula.tbl` row 0x4ba on first use: `dataint0` for slots 0-3 (all four read `+0x04`) and
        // `dataint01` for slot 4 (`+0x08`), 0 without the row; nil for a slot past 4 (or negative).
        t.set(
            "GetPvpSeason",
            lua.create_function(|lua, slot: Option<f64>| {
                let slot = slot.map_or(3, |s| s as i64);
                let Ok(slot @ 0..=4) = usize::try_from(slot) else { return Ok(None) };
                let column = if slot == 4 { 1 } else { 0 };
                Ok(Some(units(lua).map_or(0, |u| u.formulas().int(PVP_SEASON_FORMULA, column, 0))))
            })?,
        )?;
        // FUN_14076b940: a list of `Game.MatchMakingEntry`s, nil for a `MatchType` past 15. Arguments 2 and 3
        // (veteran, every level) are true unless nil or false.
        t.set(
            "GetMatchMakingEntries",
            lua.create_function(|lua, (kind, veteran, all): (Option<f64>, Value, Value)| {
                let kind = kind.map_or(0, |k| k as i64);
                if kind > 15 {
                    return Ok(None);
                }
                let truthy = |v: &Value| !matches!(v, Value::Nil | Value::Boolean(false));
                let list = lua.create_table()?;
                if let (Ok(kind), Some(u)) = (u32::try_from(kind), units(lua)) {
                    for e in u.match_making_entries(kind, truthy(&veteran), truthy(&all)) {
                        list.raw_push(lua.create_userdata(e)?)?;
                    }
                }
                Ok(Some(list))
            })?,
        )?;
        // FUN_14076bd30: `{ bSelfPenalized, arPenalized, fPenaltyDuration }` for `eMatchType` (argument 1,
        // `luaL_checkinteger`). `bSelfPenalized` is set only when the player is penalized. PROVISIONAL: a type
        // past 15 (or negative) gives nothing, as does a call outside a world.
        t.set(
            "GetPenalizedPartyMembers",
            lua.create_function(|lua, kind: i64| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let Ok(kind) = usize::try_from(kind) else { return Ok(Value::Nil) };
                let name =
                    crate::gamelib::game_info(lua).map(|i| i.character_name.borrow().clone()).unwrap_or_default();
                let Some(p) = u.penalized_party_members(kind, &name) else { return Ok(Value::Nil) };
                let t = lua.create_table()?;
                if p.self_penalized {
                    t.set("bSelfPenalized", true)?;
                }
                t.set("arPenalized", lua.create_sequence_from(p.names)?)?;
                t.set("fPenaltyDuration", f64::from(p.max_ms as f32 * 0.001))?;
                Ok(Value::Table(t))
            })?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "MatchMakingLib")?;
        Ok(t)
    }
}
