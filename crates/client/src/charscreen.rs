//! The character screen: what the server told it, the actions of its character list, and the native libraries behind
//! the shipped `Character` and `CharacterSelection` addons (`spec/rules/character-creation.md`).
//!
//! [`CharScreen`] is the client's screen object (`DAT_140c66da8`): the roster and account state its messages fill
//! ([`CharScreen::apply`], `FUN_140020ea0`), and the one request that may be under way (`+0x170`). The addons reach it
//! through `CharacterScreenLib` (table 0x140c56330, 32 functions); a request goes out as a [`PreGameAction`], and the
//! answer comes back as an Apollo event ([`Event`]).
//!
//! Built here: `SelectCharacter`, `CreateCharacter`, `DeleteCharacter`, `RenameCharacter`, the creation data
//! (`GetCharacterCreation`, `...ById`, `...IdsByValues`, `IsCharacterCreationStartAllowed`, `GetRaceName`,
//! `GetClassName`, `GetPlayerPaths`), the name checks and what the server said of the account and the realm.
//! `ApplyCharacterToActor` dresses an actor of the 3D stage ([`openstar_lua::stage`]) as a roster character, and
//! `ApplyCharacterToCostumeWindow` a costume window.
//! Not built: `GetRealmTransferDestinations`, `RealmTransfer` and `InitiatePTRCharacterCopy` only log.
//!
//! `AccountItemLib` and `Money` are the in-game ones over the session's account state, as in the client.
//! `StorefrontLib` and `AlienFxLib` are stand-ins that report no store and no AlienFX lighting, so the addons take
//! their plain code paths. **PROVISIONAL**: the stand-ins' enum values are not recovered from the client (catalogue:
//! "values set in a loop") and are placeholders.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use openstar_lua::mlua::{self, Function, IntoLuaMulti, Lua, LuaString, MultiValue, Table, Value, Variadic};
use openstar_lua::openstar_rules::character_creation::{
    self as rules, check, free_level_50s, is_allowed, is_offered, matching, result, Account, ListRules, NameFragment,
};
use openstar_lua::openstar_rules::movies::story_intro;
use openstar_lua::costume_window::dress_window;
use openstar_lua::stage::{self, Stage};
use openstar_lua::user_text::{is_valid_text, CHARACTER_NAME, CHARACTER_NAME_PART};
use openstar_lua::{
    fire_event, stub_object, AccountItemLib, ActorLook, ActorLooks, ApiModule, LuaRuntime, Money, MoneyLib, SoundLib,
    Units,
};
use openstar_net::{Character, RealmInfo};
use openstar_protocol::wire::{AnyMessage, CharacterCreate, CharacterDelete, CharacterRename, CreateOption64, WString};
use openstar_tables::creation::{default_looks, CreationRow, CreationTable};
use openstar_tables::format::Tbl;
use openstar_vfs::FileSystem;

use crate::lua_host::PreGameAction;
use crate::stage::StageModels;
use crate::units::{columns, table};

/// `LocalizedText` ids of the names the natives give: the paths in `CodeEnumPlayerPathType` order (`FUN_140026250`)
/// and an unknown race and class (`FUN_140025fb0`, `FUN_140026100`).
const PATH_TEXTS: [u32; 4] = [0x1b150, 0x1b151, 0x1b152, 0x1b153];
const UNKNOWN_RACE_TEXT: u32 = 0x3cd02;
const UNKNOWN_CLASS_TEXT: u32 = 0x3cd01;
/// `RewardProperty.tbl` 29, `CharacterSlots` (`GetBaseCharacterSlots`, `FUN_140024fc0`).
const CHARACTER_SLOTS: u32 = 29;
/// The realm flag (0x03DB, 0x07A1) shown as `bFactionRestricted`, and 0x033D's as `bFreeRealmTransfer` (`FUN_140027900`).
const REALM_FACTION_RESTRICTED: u32 = 0x10;
const FREE_REALM_TRANSFER: u32 = 1;

/// The game data the screen reads.
#[derive(Default)]
pub struct CreationData {
    /// `CharacterCreation.tbl` and `XpPerLevel.tbl`.
    creations: Option<CreationTable>,
    /// `RandomPlayerName.tbl`.
    names: Rc<Vec<NameFragment>>,
    /// `Race.tbl` / `Class.tbl` by `ID`: `localizedTextId` and `localizedTextIdNameFemale`.
    races: HashMap<u32, [u32; 2]>,
    classes: HashMap<u32, [u32; 2]>,
    /// `CharacterCustomization.tbl` and `CharacterCustomizationLabel.tbl`.
    looks: Option<(Tbl, Tbl)>,
    texts: Option<openstar_vfs::ltex::LanguageFile>,
    /// `GameFormula` 0x91's highest level, and `Entitlement` 73's `maxCount`.
    max_level: usize,
    free_level_50s: u32,
}

impl CreationData {
    pub fn load(fs: Option<&FileSystem>) -> CreationData {
        let Some(fs) = fs else { return CreationData::default() };
        let db = |name: &str| table(fs, &format!("ClientData://DB/{name}.tbl"));
        let creations = db("CharacterCreation").zip(db("XpPerLevel")).and_then(|(t, xp)| {
            CreationTable::from_tables(&t, &xp).map_err(|e| log::warn!("CharacterCreation.tbl: {e}")).ok()
        });
        let names = |name: &str| -> HashMap<u32, [u32; 2]> {
            let Some(t) = db(name) else { return HashMap::new() };
            let Some([id, male, female]) = columns(&t, name, ["ID", "localizedTextId", "localizedTextIdNameFemale"])
            else {
                return HashMap::new();
            };
            (0..t.row_count).map(|r| (t.u32(r, id), [t.u32(r, male), t.u32(r, female)])).collect()
        };
        let cell = |name: &str, id: u32, column: &str| {
            let t = db(name)?;
            let row = t.row_of_id(id)?;
            Some(t.u32(row, t.column_index(column)?))
        };
        CreationData {
            creations,
            names: Rc::new(name_fragments(db("RandomPlayerName"))),
            races: names("Race"),
            classes: names("Class"),
            looks: db("CharacterCustomization").zip(db("CharacterCustomizationLabel")),
            texts: crate::units::language(fs).map_err(|e| log::warn!("character screen texts: {e}")).ok(),
            // FUN_140029820 takes 1 without the row.
            max_level: cell("GameFormula", rules::MAX_LEVEL_FORMULA, "dataint0").unwrap_or(1) as usize,
            free_level_50s: cell("Entitlement", rules::FREE_LEVEL_50_ENTITLEMENT, "maxCount").unwrap_or(0),
        }
    }

    /// `RandomPlayerName.tbl`, for `PreGameLib.GetRandomName`.
    pub fn names(&self) -> Rc<Vec<NameFragment>> {
        Rc::clone(&self.names)
    }

    fn rows(&self) -> &[CreationRow] {
        self.creations.as_ref().map_or(&[], CreationTable::rows)
    }

    fn row(&self, id: u32) -> Option<&CreationRow> {
        self.creations.as_ref()?.get(id)
    }

    /// The looks a new character of `row` starts from.
    pub fn default_look(&self, row: &CreationRow) -> ActorLook {
        let labels = self.looks.as_ref().and_then(|(looks, labels)| {
            default_looks(looks, labels, row.race, row.sex, row.faction).map_err(|e| log::warn!("{e}")).ok()
        });
        ActorLook { labels: labels.unwrap_or_default(), bones: Vec::new() }
    }

    fn text(&self, id: u32) -> String {
        self.texts.as_ref().and_then(|t| t.get(id)).unwrap_or_default()
    }

    /// `GetRaceName` / `GetClassName`: the row's female name for gender 1, else its first.
    fn name_of(&self, rows: &HashMap<u32, [u32; 2]>, id: u32, gender: i64, unknown: u32) -> String {
        self.text(rows.get(&id).map_or(unknown, |t| t[usize::from(gender == 1)]))
    }

    pub fn race_name(&self, race: u32, gender: i64) -> String {
        self.name_of(&self.races, race, gender, UNKNOWN_RACE_TEXT)
    }

    pub fn class_name(&self, class: u32, gender: i64) -> String {
        self.name_of(&self.classes, class, gender, UNKNOWN_CLASS_TEXT)
    }
}

fn name_fragments(t: Option<Tbl>) -> Vec<NameFragment> {
    let Some(t) = t else { return Vec::new() };
    let cols = ["nameFragment", "nameFragmentTypeEnum", "raceId", "gender", "faction2Id", "languageFlags"];
    let Some([text, kind, race, gender, faction, languages]) = columns(&t, "RandomPlayerName.tbl", cols) else {
        return Vec::new();
    };
    (0..t.row_count)
        .map(|r| NameFragment {
            text: t.str(r, text),
            kind: t.u32(r, kind),
            race: t.u32(r, race),
            gender: t.u32(r, gender),
            faction: t.u32(r, faction),
            languages: t.u32(r, languages),
        })
        .collect()
}

/// The request under way (`screen + 0x170`); the screen's natives do nothing while there is one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pending {
    #[default]
    None,
    Create,
    Delete,
    Rename,
    /// Entering the world, also with a character just created.
    Select,
}

/// An Apollo event of the screen, with the client's arguments.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// `CharacterList(nMaxNumCharacters, arCharacters, tCharacterInWorld, eFactionRestriction)` (`"iTTi"`).
    CharacterList,
    /// `CharacterCreateFailed(eResult)` -> whether an addon showed it (`"i>b"`).
    CreateFailed(u32),
    /// `CharacterDelete(eResult, nData)` (`"ii"`); `nData` is the number of guilds for a guild master.
    Delete(u32, u32),
    /// `CharacterRename(eResult, strName)` (`"iS"`).
    Rename(u32, String),
    /// `CharacterDisabled(nIndex, bDisabled)` (`"ib"`).
    Disabled(usize, bool),
    /// `CharacterSelectFail(eResult)` (`"i"`).
    SelectFail(u32),
    /// `MaxCharacterLevelAchieved(nLevel)` (`"i"`).
    MaxLevel(u32),
    /// `AccountEntitlementUpdate({ nEntitlementId, nCount }, "", bForLoad)`.
    Entitlement(u32, u32, bool),
    /// `RealmBroadcast(strMessage, nTier)` (`"Si"`).
    RealmBroadcast(String, u32),
    /// `QueueStatus(nPosition, nWaitSeconds, bIsGuest)` (`"iib"`).
    QueueStatus(u32, u32, bool),
    /// An event without arguments: `SubscriptionExpired`, `GameTimeHoursRemaining`, `RealmTransferFlags`,
    /// `QueueFinished`, `AccountCurrencyChanged`.
    Plain(&'static str),
}

#[derive(Default)]
struct State {
    /// `+0x108`: the characters in the server's order; the addons' `nIndex` is 1-based into it.
    roster: Vec<Character>,
    /// The character just created, until the list that has it.
    created: Option<Character>,
    /// Its `CharacterCreation` row.
    created_row: u32,
    /// `+0x168`: a 0x0117 arrived.
    received: bool,
    pending: Pending,
    /// `+0x1f8`: the index being deleted.
    deleting: Option<usize>,
    /// `+0xe0`, `+0xc8` and the path: what is being created.
    creating: Option<(u32, String, u8, ActorLook)>,
    rules: ListRules,
    /// `+0x23c`, `+0x218` and 0x0117's `+0x58`.
    faction_restriction: u32,
    reservations: u32,
    max_characters: u32,
    /// `+0x200`..`+0x210`: a character still in the world, by realm and character id, and the milliseconds it stays.
    in_world: (u16, u64, u32),
    /// `+0x118`: the deleted characters that can still be restored.
    deleted: Vec<CreateOption64>,
    /// `+0x214`, `+0x21c`, `+0x220` (0x033D).
    transfer_flags: u32,
    subscription_expired: bool,
    game_time_until: Option<Instant>,
    /// `client + 0x166c` (0x0591 bit 0).
    disconnected_for_lag: bool,
    /// The realm joined: `client + 0x1678` and `+0x1684` on.
    realm: (String, RealmInfo),
}

/// What the character screen knows and may ask; shared by the client and the screen's libraries.
pub struct CharScreen {
    data: Rc<CreationData>,
    /// The session's, whose account state (entitlements, currencies) the caller keeps.
    units: RefCell<Rc<Units>>,
    actions: RefCell<Vec<PreGameAction>>,
    st: RefCell<State>,
    /// A default look was sent for an actor that could not be read (logged once).
    warned: Cell<bool>,
}

/// The account's entitlements and currencies, from the session's account state.
struct Holdings<'a>(&'a Units);

impl Account for Holdings<'_> {
    fn entitlement(&self, id: u32) -> u32 {
        self.0.account_entitlement(id)
    }

    fn currency(&self, id: u32) -> u64 {
        self.0.wallet().account_currency(id as i32)
    }
}

impl CharScreen {
    /// A screen over the session's `units`, whose account state (entitlements, currencies) the caller keeps.
    pub fn new(data: Rc<CreationData>, units: Rc<Units>) -> CharScreen {
        CharScreen { data, units: RefCell::new(units), actions: RefCell::default(), st: RefCell::default(), warned: Cell::new(false) }
    }

    pub fn data(&self) -> &CreationData {
        &self.data
    }

    pub fn units(&self) -> Rc<Units> {
        Rc::clone(&self.units.borrow())
    }

    /// The session has a new store: the world it was made for keeps the account from here on.
    pub fn set_units(&self, units: Rc<Units>) {
        self.units.replace(units);
    }

    /// The realm we are sent to (0x03DB, 0x07A1), for `GetRealmInfo`.
    pub fn set_realm(&self, name: String, info: RealmInfo) {
        self.st.borrow_mut().realm = (name, info);
    }

    /// A new screen on the connection (`FUN_140020730`): what the character server says is still to come. The realm
    /// and the login's flag are the client's, not the screen's.
    pub fn restart(&self) {
        let st = &mut *self.st.borrow_mut();
        let (realm, disconnected_for_lag) = (std::mem::take(&mut st.realm), st.disconnected_for_lag);
        *st = State { realm, disconnected_for_lag, ..State::default() };
    }

    /// What the natives asked for since the last call.
    pub fn take_actions(&self) -> Vec<PreGameAction> {
        std::mem::take(&mut *self.actions.borrow_mut())
    }

    fn ask(&self, action: PreGameAction) {
        self.actions.borrow_mut().push(action);
    }

    pub fn roster(&self) -> Vec<Character> {
        self.st.borrow().roster.clone()
    }

    /// The character of the addons' `nIndex`.
    fn listed(&self, index: usize) -> Option<Character> {
        self.st.borrow().roster.get(index.checked_sub(1)?).cloned()
    }

    /// The character just created and its `CharacterCreation` row, until the list that has it.
    pub fn created(&self) -> Option<(Character, u32)> {
        let st = self.st.borrow();
        Some((st.created.clone()?, st.created_row))
    }

    /// What the server said of the list: the highest number of characters, and the `CharacterCreation` ids it
    /// enabled and disabled.
    pub fn list_rules(&self) -> (u32, ListRules) {
        let st = self.st.borrow();
        (st.max_characters, st.rules.clone())
    }

    /// Take the roster (0x0117's characters, or a sample one).
    pub fn set_roster(&self, roster: Vec<Character>) {
        let mut st = self.st.borrow_mut();
        st.received = true;
        st.roster = roster;
        st.created = None;
    }

    /// Takes a message of the login or the character screen (`FUN_140020ea0`; 0x0591 of the login screen),
    /// and returns the events it raises. 0x0117's characters come through [`CharScreen::set_roster`] too.
    pub fn apply(&self, msg: &AnyMessage) -> Vec<Event> {
        let mut st = self.st.borrow_mut();
        let st = &mut *st;
        match msg {
            AnyMessage::LoginFlag(m) => st.disconnected_for_lag = m.flags & 1 != 0,
            // FUN_140021540.
            AnyMessage::CharacterList(m) => {
                let sorted = |ids: &[u32]| {
                    let mut ids = ids.to_vec();
                    ids.sort_unstable();
                    ids
                };
                st.received = true;
                st.roster = m.characters.iter().map(Character::from).collect();
                st.created = None;
                st.rules.enabled = sorted(&m.list_b);
                st.rules.disabled = sorted(&m.list_c);
                st.rules.free_level_50s = m.unknown_64;
                st.in_world = (m.unknown_40, m.last_character_id, m.unknown_50);
                st.reservations = m.unknown_54;
                st.max_characters = m.unknown_58;
                st.faction_restriction = m.unknown_60.into();
                return vec![Event::CharacterList];
            }
            AnyMessage::MaxCharacterLevelAchieved(m) => {
                st.rules.max_level_achieved = m.level;
                return vec![Event::MaxLevel(m.level)];
            }
            AnyMessage::CreateOptionList(m) => st.deleted = m.entries.clone(),
            // FUN_140021fb0, only while a create is under way.
            AnyMessage::CharacterCreateResult(m) => {
                if st.pending != Pending::Create {
                    return Vec::new();
                }
                st.pending = Pending::None;
                let code = u32::from(m.result);
                if code != result::CREATE_OK {
                    return vec![Event::CreateFailed(code)];
                }
                // The client enters the world with it at once, after the story intro of its faction for the starts that
                // have one (`FUN_14001c590`, `spec/rules/movies.md` §5).
                let creating = st.creating.take();
                let row = |(id, name, path, look)| Some((self.data.row(id)?, name, path, look));
                if let Some((row, name, path, look)) = creating.and_then(row) {
                    let intro = rules::has_opening_cinematic(row.start).then(|| story_intro(row.faction)).flatten();
                    st.created = Some(created_character(m.character_id, row, name, path, look));
                    st.created_row = row.id;
                    st.pending = Pending::Select;
                    let character = m.character_id;
                    self.ask(match intro {
                        Some(movie) => PreGameAction::PlayIntro { movie, character },
                        None => PreGameAction::EnterWorld(character),
                    });
                }
            }
            AnyMessage::CharacterDeleteResult(m) => {
                if st.pending != Pending::Delete {
                    return Vec::new();
                }
                st.pending = Pending::None;
                let code = u32::from(m.result);
                if let Some(at) = st.deleting.take().filter(|&at| code == result::DELETE_OK && at < st.roster.len()) {
                    st.roster.remove(at);
                }
                if st.roster.is_empty() {
                    st.faction_restriction = 0;
                }
                return vec![Event::Delete(code, m.value)];
            }
            // FUN_140022190.
            AnyMessage::CharacterRenameResult(m) => {
                if st.pending != Pending::Rename {
                    return Vec::new();
                }
                st.pending = Pending::None;
                let (code, name) = (u32::from(m.result), m.new_name.to_string_lossy());
                if code == result::RENAME_OK {
                    if let Some(c) = st.roster.iter_mut().find(|c| c.id == m.character_id) {
                        c.name = name.clone();
                        c.requires_rename = false;
                    }
                }
                return vec![Event::Rename(code, name)];
            }
            AnyMessage::CharacterDisabled(m) => {
                let mut events = Vec::new();
                for (i, c) in st.roster.iter_mut().enumerate().filter(|(_, c)| c.id == m.character_id) {
                    c.is_locked = m.disabled;
                    events.push(Event::Disabled(i + 1, m.disabled));
                }
                return events;
            }
            AnyMessage::CharacterSelectFail(m) => {
                if st.pending != Pending::Select {
                    return Vec::new();
                }
                st.pending = Pending::None;
                return vec![Event::SelectFail(m.result.into())];
            }
            // FUN_1400225e0.
            AnyMessage::AccountStatus(m) => {
                st.subscription_expired = m.subscription_expired;
                let hours = m.game_time_hours_remaining.max(0.0);
                st.game_time_until =
                    Duration::try_from_secs_f32(hours * 3600.0).ok().and_then(|d| Instant::now().checked_add(d));
                st.transfer_flags = m.realm_transfer_flags;
                let expired = m.subscription_expired.then_some(Event::Plain("SubscriptionExpired"));
                let rest = ["GameTimeHoursRemaining", "RealmTransferFlags"].map(Event::Plain);
                return expired.into_iter().chain(rest).collect();
            }
            // FUN_1400062c0's events on this screen. PROVISIONAL: the client gives false for one not held before.
            AnyMessage::AccountEntitlements(m) => {
                return m.entries.iter().map(|e| Event::Entitlement(e.entitlement_id, e.count, true)).collect();
            }
            AnyMessage::AccountEntitlementUpdate(m) => {
                return vec![Event::Entitlement(m.entitlement_id, m.count, false)];
            }
            AnyMessage::AccountCurrencyUpdate(_) => return vec![Event::Plain("AccountCurrencyChanged")],
            AnyMessage::RealmBroadcast(m) => {
                return vec![Event::RealmBroadcast(m.text.to_string_lossy(), m.tier.into())];
            }
            AnyMessage::QueueStatus(m) => return vec![Event::QueueStatus(m.position_a, m.position_b, m.flag)],
            AnyMessage::QueueFinished(_) => return vec![Event::Plain("QueueFinished")],
            _ => {}
        }
        Vec::new()
    }

    /// Whether a request may start (`FUN_140023e90` and its neighbours): the subscription runs and none is under way.
    fn idle(&self) -> bool {
        let st = self.st.borrow();
        !st.subscription_expired && st.pending == Pending::None
    }

    fn free_level_50s(&self) -> u32 {
        free_level_50s(&self.st.borrow().rules, &Holdings(&self.units.borrow()), self.data.free_level_50s)
    }

    /// `CreateCharacter` (`FUN_140023e90`): the request, now under way, or the failure to report. `name_valid`: `name`
    /// passes `FUN_1403e1170` as a character name. `Ok(None)`: nothing may start now.
    ///
    /// The message carries the path unsigned in 3 bits; the client leaves a combination it is not offered, and a
    /// start level the account has not reached, to the server.
    pub fn create(
        &self,
        name: &str,
        name_valid: bool,
        creation: u32,
        look: impl FnOnce(&CreationRow) -> ActorLook,
        path: i32,
    ) -> Result<Option<CharacterCreate>, u32> {
        if !self.idle() {
            return Ok(None);
        }
        let row = self.data.row(creation);
        check(name_valid, row, path, &Holdings(&self.units.borrow()), self.free_level_50s())?;
        let look = look(row.expect("checked"));
        let path = path as u8 & 7;
        let mut st = self.st.borrow_mut();
        st.pending = Pending::Create;
        let request = CharacterCreate {
            creation_id: creation,
            name: WString::from(name),
            path,
            custom_labels: look.labels.iter().map(|l| l.0).collect(),
            custom_values: look.labels.iter().map(|l| l.1).collect(),
            bones: look.bones.iter().map(|b| b.to_bits()).collect(),
        };
        st.creating = Some((creation, name.to_owned(), path, look));
        Ok(Some(request))
    }

    /// The screen is entered (`FUN_140020bc0`): no request is under way. The headless client's `--roster` also calls it
    /// to stay on the list after creating a character, where the client always enters the world.
    pub fn enter(&self) {
        self.st.borrow_mut().pending = Pending::None;
        self.actions.borrow_mut().clear();
    }

    /// `DeleteCharacter(nIndex)` (`FUN_140024c10`) with a 0-based index: the request, now under way.
    pub fn delete(&self, index: usize) -> Option<CharacterDelete> {
        if !self.idle() {
            return None;
        }
        let mut st = self.st.borrow_mut();
        let id = st.roster.get(index)?.id;
        st.deleting = Some(index);
        st.pending = Pending::Delete;
        Some(CharacterDelete { character_id: id })
    }

    /// `RenameCharacter(nIndex, strName)` (`FUN_140024dd0`) with a 0-based index: the request, now under way, or the
    /// failure to report (a name that is not valid, sent with no name).
    pub fn rename(&self, index: usize, name: &str, name_valid: bool) -> Result<Option<CharacterRename>, Event> {
        if !self.idle() {
            return Ok(None);
        }
        let mut st = self.st.borrow_mut();
        let Some(id) = st.roster.get(index).map(|c| c.id) else { return Ok(None) };
        if !name_valid {
            return Err(Event::Rename(result::RENAME_FAILED_INVALID_NAME, String::new()));
        }
        st.pending = Pending::Rename;
        Ok(Some(CharacterRename { character_id: id, new_name: WString::from(name) }))
    }

    /// The offered row `GetCharacterCreationIdsByValues` gives first for these values and that the account may
    /// create now, and how many are offered at all.
    pub fn find_creation(
        &self,
        start: Option<u32>,
        faction: Option<u32>,
        class: Option<u32>,
        race: Option<u32>,
        sex: Option<u32>,
    ) -> (Option<CreationRow>, usize) {
        let Some(t) = &self.data.creations else { return (None, 0) };
        let st = self.st.borrow();
        let offered: Vec<&CreationRow> = matching(t, &st.rules, start, faction, class, race, sex).collect();
        (offered.iter().find(|r| self.allowed(&st.rules, r)).map(|&&r| r), offered.len())
    }

    fn allowed(&self, rules: &ListRules, row: &CreationRow) -> bool {
        let levels = self.data.creations.as_ref().map_or(&[][..], CreationTable::levels);
        is_allowed(row, rules, &Holdings(&self.units.borrow()), levels, self.data.max_level)
    }

    /// The Lua table of an offered row (`FUN_140025070`).
    fn creation_table(&self, lua: &Lua, row: &CreationRow) -> mlua::Result<Table> {
        let allowed = self.allowed(&self.st.borrow().rules, row);
        let t = lua.create_table()?;
        t.set("characterCreateId", row.id)?;
        t.set("factionId", row.faction)?;
        t.set("classId", row.class)?;
        t.set("raceId", row.race)?;
        t.set("genderId", row.sex)?;
        // An integer here, a boolean below.
        t.set("enabled", u8::from(allowed))?;
        t.set("xp", row.xp)?;
        t.set("monCost", Money::account(row.cost_currency as i32, row.cost_amount.into()))?;
        let free = self.free_level_50s();
        if row.start == rules::start::LEVEL_50 && row.cost_amount != 0 && free > 0 {
            t.set("nFreeCreationsRemaining", free)?;
        }
        let needed = row.entitlement_required;
        t.set("bHasEntitlement", needed == 0 || self.units.borrow().account_entitlement(needed) != 0)?;
        t.set("nRequiredEntitlementId", needed)?;
        // `tLinkInfo = { nOfferGroupId, nVariantIndex }`, the store offer that sells the entitlement
        // (`FUN_14044fe00`), is left out: the store's catalogue is not loaded here.
        t.set("nCharacterCreate", row.id)?;
        t.set("nFaction", row.faction)?;
        t.set("nClass", row.class)?;
        t.set("nRace", row.race)?;
        t.set("nGender", row.sex)?;
        t.set("bEnabled", allowed)?;
        t.set("nXp", row.xp)?;
        t.set("eCreationStart", row.start)?;
        Ok(t)
    }

    /// A character's `tChar` (`FUN_140021540`, `FUN_1400235d0`).
    fn character_table(&self, lua: &Lua, index: usize, c: &Character) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set("nIndex", index)?;
        t.set("strName", c.name.as_str())?;
        t.set("nLevel", c.level)?;
        t.set("idWorld", c.world_id)?;
        t.set("idClass", c.class)?;
        t.set("idRace", c.race)?;
        t.set("idGender", c.sex)?;
        t.set("idPath", c.path)?;
        t.set("idFaction", c.faction)?;
        t.set("bDisabled", c.is_locked)?;
        t.set("bRequiresRename", c.requires_rename)?;
        if let Some(zone) = self.units.borrow().map_zone_name_at(c.world_id, c.world_zone_id, c.position) {
            t.set("strZone", zone)?;
        }
        // Left out when 0 (`FUN_1400201f0`).
        if c.last_logged_out_days != 0.0 {
            t.set("fLastLoggedOutDays", c.last_logged_out_days)?;
        }
        Ok(t)
    }

    /// The arguments of `CharacterList`.
    fn character_list(&self, lua: &Lua) -> mlua::Result<MultiValue> {
        let st = self.st.borrow();
        let list = lua.create_table()?;
        for (i, c) in st.roster.iter().enumerate() {
            list.set(i + 1, self.character_table(lua, i + 1, c)?)?;
        }
        let (realm, id, remove_ms) = st.in_world;
        let in_world = lua.create_table()?;
        if realm != 0 && id != 0 {
            if let Some(i) = st.roster.iter().position(|c| c.id == id) {
                in_world.set("nCharacterRemoveTime", remove_ms)?;
                in_world.set("nCharacterIndex", i + 1)?;
            }
        }
        (st.max_characters, list, in_world, st.faction_restriction).into_lua_multi(lua)
    }

    /// Fire an event to the screen's addons.
    pub fn fire(&self, lua: &Lua, event: &Event) -> mlua::Result<()> {
        let (name, args) = match event {
            Event::CharacterList => ("CharacterList", self.character_list(lua)?),
            Event::CreateFailed(code) => {
                let answers = fire_event(lua, "CharacterCreateFailed", *code)?;
                // Without an addon that shows it, the client leaves for its error screen (`FUN_1400232f0`).
                if !answers.iter().any(|a| matches!(a.front(), Some(Value::Boolean(true)))) {
                    log::warn!("creating the character failed (result {code})");
                    self.ask(PreGameAction::ExitToLogin);
                }
                return Ok(());
            }
            Event::Delete(code, data) => ("CharacterDelete", (*code, *data).into_lua_multi(lua)?),
            Event::Rename(code, name) => ("CharacterRename", (*code, name.as_str()).into_lua_multi(lua)?),
            Event::Disabled(index, disabled) => ("CharacterDisabled", (*index, *disabled).into_lua_multi(lua)?),
            Event::SelectFail(code) => ("CharacterSelectFail", (*code).into_lua_multi(lua)?),
            Event::MaxLevel(level) => ("MaxCharacterLevelAchieved", (*level).into_lua_multi(lua)?),
            Event::Entitlement(id, count, load) => {
                let info = lua.create_table()?;
                info.set("nEntitlementId", *id)?;
                info.set("nCount", *count)?;
                ("AccountEntitlementUpdate", (info, "", *load).into_lua_multi(lua)?)
            }
            Event::RealmBroadcast(text, tier) => ("RealmBroadcast", (text.as_str(), *tier).into_lua_multi(lua)?),
            Event::QueueStatus(at, wait, guest) => ("QueueStatus", (*at, *wait, *guest).into_lua_multi(lua)?),
            Event::Plain(name) => (*name, MultiValue::new()),
        };
        fire_event(lua, name, args)?;
        Ok(())
    }

    /// What `CreateCharacter` takes from the actor it is given: nothing without one, as in the client. **PROVISIONAL**:
    /// the default looks when the actor is not one that can be read.
    fn actor_look(&self, lua: &Lua, actor: &Value, row: &CreationRow) -> ActorLook {
        if actor.is_nil() {
            return ActorLook::default();
        }
        let source = lua.app_data_ref::<ActorLooks>().map(|l| Rc::clone(&l.0));
        source.and_then(|read| read(lua, actor)).unwrap_or_else(|| {
            if !self.warned.replace(true) {
                log::warn!("CreateCharacter: the actor's looks are not readable; sending the default looks");
            }
            self.data.default_look(row)
        })
    }
}

/// The roster entry of a character just created, as far as the client knows it before the next list.
fn created_character(id: u64, row: &CreationRow, name: String, path: u8, look: ActorLook) -> Character {
    Character {
        id,
        name,
        sex: row.sex as u8,
        race: row.race as u8,
        class: row.class as u8,
        faction: row.faction,
        level: row.level,
        appearance: Vec::new(),
        gear: Vec::new(),
        world_id: 0,
        world_zone_id: 0,
        realm_id: 0,
        position: [0.0; 3],
        yaw: 0.0,
        pitch: 0.0,
        path,
        is_locked: false,
        requires_rename: false,
        gear_mask: 0x7f,
        customization: look.labels,
        bones: look.bones,
        last_logged_out_days: 0.0,
    }
}

/// An optional integer argument, as the natives read one (`FUN_140056d60` when given).
fn int(v: Option<f64>) -> Option<u32> {
    v.map(|v| v as i64 as u32)
}

struct CharacterScreenLib {
    screen: Rc<CharScreen>,
    stage: Rc<Stage>,
    /// What dresses a character of the list; `None` without game data.
    models: Option<Rc<StageModels>>,
}

impl CharacterScreenLib {
    /// Adds the native `name`, which is given the screen.
    fn add<A, R>(
        &self,
        lua: &Lua,
        t: &Table,
        name: &str,
        f: impl Fn(&Lua, &CharScreen, A) -> mlua::Result<R> + 'static,
    ) -> mlua::Result<()>
    where
        A: mlua::FromLuaMulti,
        R: IntoLuaMulti,
    {
        let screen = Rc::clone(&self.screen);
        let native: Function = lua.create_function(move |lua, args: A| f(lua, &screen, args))?;
        t.set(name, native)
    }
}

/// A text argument as the client reads it, up to a terminator.
fn text(s: &LuaString) -> String {
    s.to_string_lossy().split('\0').next().unwrap_or_default().to_owned()
}

impl ApiModule for CharacterScreenLib {
    fn name(&self) -> &'static str {
        "CharacterScreenLib"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // Unmodelled functions resolve to logged no-ops.
        t.set_metatable(stub_object(lua, "CharacterScreenLib")?.metatable())?;

        // FUN_140024d60.
        self.add(lua, &t, "SelectCharacter", |_, s, index: usize| {
            if s.idle() {
                let id = index.checked_sub(1).and_then(|i| s.st.borrow().roster.get(i).map(|c| c.id));
                if let Some(id) = id {
                    s.st.borrow_mut().pending = Pending::Select;
                    s.ask(PreGameAction::EnterWorld(id));
                }
            }
            Ok(())
        })?;
        self.add(lua, &t, "ExitToLogin", |_, s, ()| {
            s.ask(PreGameAction::ExitToLogin);
            Ok(())
        })?;
        // FUN_140023d50. The client keeps state 5 from here on; a new screen begins anew.
        self.add(lua, &t, "ExitToRealmSelect", |_, s, ()| {
            if s.st.borrow().pending == Pending::None {
                s.ask(PreGameAction::ExitToRealmSelect);
            }
            Ok(())
        })?;
        // FUN_140023e90(strName, nCharacterCreateId = -1, actor, ePath = 0).
        type CreateArgs = (Option<LuaString>, Option<f64>, Value, Option<f64>);
        self.add(lua, &t, "CreateCharacter", |lua, s, (name, creation, actor, path): CreateArgs| {
            let name = name.map(|n| text(&n)).unwrap_or_default();
            let valid = is_valid_text(lua, &name, CHARACTER_NAME);
            let look = |row: &CreationRow| s.actor_look(lua, &actor, row);
            let path = path.unwrap_or(0.0) as i32;
            match s.create(&name, valid, int(creation).unwrap_or(u32::MAX), look, path) {
                Ok(Some(m)) => s.ask(PreGameAction::CreateCharacter(m)),
                Ok(None) => {}
                Err(code) => s.fire(lua, &Event::CreateFailed(code))?,
            }
            Ok(())
        })?;
        self.add(lua, &t, "DeleteCharacter", |_, s, index: usize| {
            if let Some(m) = index.checked_sub(1).and_then(|i| s.delete(i)) {
                s.ask(PreGameAction::DeleteCharacter(m));
            }
            Ok(())
        })?;
        self.add(lua, &t, "RenameCharacter", |lua, s, (index, name): (usize, LuaString)| {
            let name = text(&name);
            let Some(index) = index.checked_sub(1) else { return Ok(()) };
            match s.rename(index, &name, is_valid_text(lua, &name, CHARACTER_NAME)) {
                Ok(Some(m)) => s.ask(PreGameAction::RenameCharacter(m)),
                Ok(None) => {}
                Err(event) => s.fire(lua, &event)?,
            }
            Ok(())
        })?;
        // FUN_1400272a0 / FUN_140027310.
        self.add(lua, &t, "IsCharacterNameValid", |lua, _, name: LuaString| {
            Ok(is_valid_text(lua, &text(&name), CHARACTER_NAME))
        })?;
        self.add(lua, &t, "IsCharacterNamePartValid", |lua, _, name: LuaString| {
            Ok(is_valid_text(lua, &text(&name), CHARACTER_NAME_PART))
        })?;

        // FUN_140025c50(eStart = 0): the offered rows of that start, in table order.
        self.add(lua, &t, "GetCharacterCreation", |lua, s, start: Option<f64>| {
            let start = int(start).unwrap_or(0);
            let list = lua.create_table()?;
            for row in s.data.rows().iter().filter(|r| r.start == start) {
                if is_offered(row, &s.st.borrow().rules) {
                    list.raw_push(s.creation_table(lua, row)?)?;
                }
            }
            Ok(list)
        })?;
        // FUN_140025b00(nCharacterCreateId = 0): nothing for a row not offered.
        self.add(lua, &t, "GetCharacterCreationById", |lua, s, id: Option<f64>| {
            let row = s.data.row(int(id).unwrap_or(0)).filter(|r| is_offered(r, &s.st.borrow().rules));
            Ok(Variadic::from_iter(row.map(|r| s.creation_table(lua, r)).transpose()?))
        })?;
        // FUN_1400268c0(eStart, eFaction, eClass, eRace, eGender), each -1 (any) when left out.
        self.add(lua, &t, "GetCharacterCreationIdsByValues", |lua, s, args: Variadic<Option<f64>>| {
            let arg = |i: usize| int(args.get(i).copied().flatten()).filter(|&v| v != u32::MAX);
            let (enabled, disabled) = (lua.create_table()?, lua.create_table()?);
            let mut count = 0;
            if let Some(table) = &s.data.creations {
                let st = s.st.borrow();
                for row in matching(table, &st.rules, arg(0), arg(1), arg(2), arg(3), arg(4)) {
                    count += 1;
                    if s.allowed(&st.rules, row) { &enabled } else { &disabled }.raw_push(row.id)?;
                }
            }
            let t = lua.create_table()?;
            t.set("arEnabledIds", enabled)?;
            t.set("arDisabledIds", disabled)?;
            t.set("nCount", count)?;
            Ok(t)
        })?;
        // FUN_1400266f0(eStart = -1): some row of that start is allowed.
        self.add(lua, &t, "IsCharacterCreationStartAllowed", |_, s, start: Option<f64>| {
            let start = int(start).unwrap_or(u32::MAX);
            let rules = &s.st.borrow().rules;
            Ok(s.data.rows().iter().any(|r| r.start == start && s.allowed(rules, r)))
        })?;
        self.add(lua, &t, "GetRaceName", |_, s, (race, gender): (Option<f64>, Option<f64>)| {
            Ok(s.data.race_name(int(race).unwrap_or(0), gender.unwrap_or(0.0) as i64))
        })?;
        self.add(lua, &t, "GetClassName", |_, s, (class, gender): (Option<f64>, Option<f64>)| {
            Ok(s.data.class_name(int(class).unwrap_or(0), gender.unwrap_or(0.0) as i64))
        })?;
        self.add(lua, &t, "GetPlayerPaths", |lua, s, ()| {
            let list = lua.create_table()?;
            for (path, text) in PATH_TEXTS.into_iter().enumerate() {
                let t = lua.create_table()?;
                t.set("path", path)?;
                t.set("name", s.data.text(text))?;
                list.raw_push(t)?;
            }
            Ok(list)
        })?;

        // What the server said.
        self.add(lua, &t, "GetMaxCharacterLevelAchieved", |_, s, ()| Ok(s.st.borrow().rules.max_level_achieved))?;
        self.add(lua, &t, "GetFreeLevel50sRemaining", |_, s, ()| Ok(s.free_level_50s()))?;
        self.add(lua, &t, "HasReceivedCharacterList", |_, s, ()| Ok(s.st.borrow().received))?;
        self.add(lua, &t, "GetSubscriptionExpired", |_, s, ()| Ok(s.st.borrow().subscription_expired))?;
        self.add(lua, &t, "GetGameTimeHoursRemaining", |_, s, ()| {
            let left = s.st.borrow().game_time_until.map(|t| t.saturating_duration_since(Instant::now()));
            Ok(left.unwrap_or_default().as_secs_f32() / 3600.0)
        })?;
        self.add(lua, &t, "WasDisconnectedForLag", |_, s, ()| Ok(s.st.borrow().disconnected_for_lag))?;
        self.add(lua, &t, "GetFactionRestriction", |_, s, ()| Ok(s.st.borrow().faction_restriction))?;
        self.add(lua, &t, "GetNumCharacterReservations", |_, s, ()| Ok(s.st.borrow().reservations))?;
        // FUN_140024fc0: the lowest tier's static `CharacterSlots`, entitlements left out, 0 unless an integer.
        self.add(lua, &t, "GetBaseCharacterSlots", |_, s, ()| {
            Ok(match s.units.borrow().static_reward_property(0, CHARACTER_SLOTS, 0, false) {
                Some((1, slots)) => slots,
                _ => 0,
            })
        })?;
        // FUN_140027900.
        self.add(lua, &t, "GetRealmInfo", |lua, s, ()| {
            let st = s.st.borrow();
            let r = lua.create_table()?;
            let (name, realm) = &st.realm;
            r.set("strName", name.as_str())?;
            r.set("nRealmPVPType", realm.pvp_type)?;
            r.set("bFreeRealmTransfer", st.transfer_flags & FREE_REALM_TRANSFER != 0)?;
            r.set("bFactionRestricted", realm.flags & REALM_FACTION_RESTRICTED != 0)?;
            if realm.note_text != 0 {
                r.set("strRealmNote", s.data.text(realm.note_text))?;
            }
            Ok(r)
        })?;
        // FUN_140028020.
        self.add(lua, &t, "GetDeletedCharacterInfo", |lua, s, ()| {
            let list = lua.create_table()?;
            for c in &s.st.borrow().deleted {
                let t = lua.create_table()?;
                t.set("name", c.name.to_string_lossy())?;
                t.set("level", c.unknown_18)?;
                t.set("factionId", c.unknown_28)?;
                t.set("classId", c.unknown_1c)?;
                t.set("raceId", c.unknown_20)?;
                t.set("genderId", c.unknown_24)?;
                t.set("path", c.unknown_2c)?;
                t.set("worldId", c.unknown_30)?;
                t.set("worldZoneId", c.unknown_34)?;
                t.set("purgeDate", f32::from_bits(c.unknown_38))?;
                list.raw_push(t)?;
            }
            Ok(list)
        })?;
        t.set("GetGameMode", lua.create_function(|_, ()| Ok(0))?)?;

        // FUN_140027380(nIndex, actor), FUN_1400275b0(nIndex, wndCostume).
        let (stage, models) = (Rc::clone(&self.stage), self.models.clone());
        self.add(lua, &t, "ApplyCharacterToActor", move |_, s, (index, actor): (usize, Value)| {
            let figure = models.as_ref().and_then(|m| Some(m.character(&s.listed(index)?)));
            if let (Some(actor), Some(figure)) = (stage::actor_arg(&actor), figure) {
                stage.apply_character(actor, &figure);
            }
            Ok(())
        })?;
        let models = self.models.clone();
        self.add(lua, &t, "ApplyCharacterToCostumeWindow", move |lua, s, (index, window): (usize, Value)| {
            match models.as_ref().and_then(|m| Some(m.character(&s.listed(index)?))) {
                Some(figure) => dress_window(lua, &window, &figure),
                None => Ok(()),
            }
        })?;
        let game_mode = lua.create_table()?;
        game_mode.set("West", 0)?;
        game_mode.set("China", 1)?;
        t.set("CodeEnumGameMode", game_mode)?;
        Ok(t)
    }
}

/// A library written in Lua.
struct LuaModule {
    name: &'static str,
    source: String,
}

impl ApiModule for LuaModule {
    fn name(&self) -> &'static str {
        self.name
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        lua.load(self.source.as_str())
            .set_name(format!("={}", self.name))
            .eval()
    }
}

/// An enum table whose unknown members read as 0 (placeholders until the
/// values are recovered), shared by the Lua stand-ins.
const ENUM_HELPER: &str = r#"
local function enum(t)
    return setmetatable(t or {}, { __index = function() return 0 end })
end
local function stub(name)
    return setmetatable({}, { __index = function(_, k)
        return function() return nil end
    end })
end
"#;

const STOREFRONT_LIB: &str = r#"
local L = stub("StorefrontLib")
L.CodeEnumStoreLink = enum({ Signature = -1 })
L.CodeEnumStoreError = enum()
L.CodeEnumRealCurrency = enum({ USD = 0, GBP = 1, EUR = 2 })
L.CodeEnumStoreDisplayInfoDisplayType = enum()
L.IsLinkValid = function() return false end
L.GetIsPTR = function() return false end
L.IsSteam = function() return false end
L.GetBalance = function() return 0 end
L.GetVirtualCurrencyPackages = function() return {} end
L.GetProtobucksOffers = function() return {} end
L.GetMannequins = function() return {} end
return L
"#;

const ALIEN_FX_LIB: &str = r#"
local L = stub("AlienFxLib")
L.IsReady = function() return false end
L.CanUse = function() return false end
return L
"#;

/// Register the screen's libraries on a fresh runtime (before its addons
/// run) and the native listener that reports the selected character.
pub fn install(
    rt: &mut LuaRuntime, screen: Rc<CharScreen>, stage: Rc<Stage>, models: Option<Rc<StageModels>>, sound: SoundLib,
) -> mlua::Result<()> {
    let lua = rt.lua().clone();
    lua.load(format!("{ENUM_HELPER}\n_G.__openstar_enum = enum\n_G.__openstar_stub = stub"))
        .exec()?;
    rt.attach_units(screen.units());
    for (name, registered) in [
        ("CharacterScreenLib", rt.register(CharacterScreenLib { screen: Rc::clone(&screen), stage, models })),
        ("AccountItemLib", rt.register(AccountItemLib::default())),
        ("Money", rt.register(MoneyLib)),
        ("Sound", rt.register(sound)),
    ] {
        if let Err(e) = registered {
            log::warn!(target: "lua", "{name}: {e}");
        }
    }
    for (name, source) in [("StorefrontLib", STOREFRONT_LIB), ("AlienFxLib", ALIEN_FX_LIB)] {
        let source = format!("local enum, stub = __openstar_enum, __openstar_stub\n{source}");
        if let Err(e) = rt.register(LuaModule { name, source }) {
            log::warn!(target: "lua", "{name}: {e}");
        }
    }

    // `Select_SetModel(idRace, idGender, idFaction, idClass, idPath, nIndex)`.
    let listener = lua.create_table()?;
    listener.set(
        "OnSetModel",
        lua.create_function(move |_, (_this, args): (Value, Variadic<Value>)| {
            let index = args.get(5).and_then(|v| v.as_i64()).and_then(|i| usize::try_from(i - 1).ok());
            if let Some(id) = index.and_then(|i| screen.st.borrow().roster.get(i).map(|c| c.id)) {
                screen.ask(PreGameAction::SelectCharacter(id));
            }
            Ok(())
        })?,
    )?;
    lua.globals().set("__openstar_charscreen", listener)?;
    rt.exec(
        "Openstar",
        "charscreen",
        br#"Apollo.RegisterEventHandler("Select_SetModel", "OnSetModel", __openstar_charscreen)"#,
    )
    .map_err(|e| mlua::Error::runtime(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use openstar_protocol::wire::{
        CharacterCreateResult, CharacterDeleteResult, CharacterDisabled, CharacterEntry, CharacterList,
        CharacterRenameResult, CharacterSelectFail, AccountStatus,
    };

    const HUMAN: u32 = 500;
    const NEXUS: u32 = 501;

    fn screen(names: &[&str]) -> Rc<CharScreen> {
        let row = |id, start, xp| CreationRow {
            id,
            class: 1,
            race: 1,
            sex: 0,
            faction: 167,
            xp,
            level: 1,
            enabled: true,
            costume_only: false,
            start,
            entitlement_required: 0,
            cost_currency: 0,
            cost_amount: 0,
        };
        let rows = vec![row(HUMAN, rules::start::PRE_TUTORIAL, 0), row(NEXUS, rules::start::NEXUS, 1710)];
        let levels = vec![(1, 0), (2, 655), (3, 1710), (4, i32::MAX as u32)];
        let creations = Some(CreationTable::new(rows, levels));
        let data = CreationData { creations, max_level: 3, ..Default::default() };
        let s = Rc::new(CharScreen::new(Rc::new(data), Rc::new(crate::units::account_only(None))));
        assert_eq!(s.apply(&list(names)), [Event::CharacterList]);
        s
    }

    /// 0x0117 with these characters, ids from 10.
    fn list(names: &[&str]) -> AnyMessage {
        let entry = |(i, name): (usize, &&str)| CharacterEntry {
            character_id: 10 + i as u64,
            name: WString::from(*name),
            ..Default::default()
        };
        AnyMessage::CharacterList(CharacterList {
            characters: names.iter().enumerate().map(entry).collect(),
            unknown_58: 12,
            unknown_60: 167,
            ..Default::default()
        })
    }

    fn runtime(s: &Rc<CharScreen>) -> LuaRuntime {
        let mut rt = LuaRuntime::new().unwrap();
        rt.register(openstar_lua::PreGameLib::default()).unwrap();
        install(&mut rt, Rc::clone(s), Rc::default(), None, SoundLib::default()).unwrap();
        rt.exec(
            "Test",
            "test",
            br#"
            seen = {}
            local h = {}
            for _, name in ipairs({ "CharacterList", "CharacterCreateFailed", "CharacterDelete", "CharacterRename",
                                    "CharacterDisabled", "CharacterSelectFail" }) do
                h[name] = function(self, ...) seen[#seen + 1] = { name, ... } return true end
                Apollo.RegisterEventHandler(name, name, h)
            end
            "#,
        )
        .unwrap();
        rt
    }

    fn eval<T: mlua::FromLuaMulti>(rt: &LuaRuntime, code: &str) -> T {
        rt.lua().load(code).eval().unwrap()
    }

    fn names(s: &CharScreen) -> Vec<String> {
        s.roster().into_iter().map(|c| c.name).collect()
    }

    #[test]
    fn a_created_character_enters_the_world() {
        let s = screen(&["Old One"]);
        let rt = runtime(&s);
        eval::<()>(&rt, "CharacterScreenLib.CreateCharacter('Ztest Alpha', 500, nil, 2)");
        let sent = CharacterCreate { creation_id: HUMAN, name: "Ztest Alpha".into(), path: 2, ..Default::default() };
        assert_eq!(s.take_actions(), [PreGameAction::CreateCharacter(sent)]);
        // Nothing else starts until the answer.
        eval::<()>(&rt, "CharacterScreenLib.DeleteCharacter(1) CharacterScreenLib.SelectCharacter(1)");
        assert_eq!(s.take_actions(), []);

        let ok = CharacterCreateResult { character_id: 77, unknown_8: 0, result: 3 };
        assert_eq!(s.apply(&AnyMessage::CharacterCreateResult(ok.clone())), []);
        // An Exile novice: their story intro comes first.
        assert_eq!(s.take_actions(), [PreGameAction::PlayIntro { movie: 4, character: 77 }]);
        let (c, row) = s.created().unwrap();
        assert_eq!((c.name.as_str(), c.race, c.class, c.path), ("Ztest Alpha", 1, 1, 2));
        assert_eq!((c.id, row), (77, HUMAN));
        assert_eq!(names(&s), ["Old One"]);
        // An answer nobody waits for is dropped.
        s.apply(&AnyMessage::CharacterCreateResult(ok));
        assert_eq!(s.take_actions(), []);
        // The world refused: the list takes requests again.
        let fail = AnyMessage::CharacterSelectFail(CharacterSelectFail { result: 2 });
        assert_eq!(s.apply(&fail), [Event::SelectFail(2)]);
        assert!(s.idle());
    }

    #[test]
    fn a_character_that_starts_on_nexus_has_no_intro() {
        let s = screen(&[]);
        // The start needs a level the account has reached.
        s.apply(&AnyMessage::MaxCharacterLevelAchieved(openstar_protocol::wire::MaxCharacterLevelAchieved { level: 50 }));
        let rt = runtime(&s);
        eval::<()>(&rt, "CharacterScreenLib.CreateCharacter('Ztest Alpha', 501, nil, 2)");
        assert!(matches!(s.take_actions()[..], [PreGameAction::CreateCharacter(_)]));
        s.apply(&AnyMessage::CharacterCreateResult(CharacterCreateResult { character_id: 77, unknown_8: 0, result: 3 }));
        assert_eq!(s.take_actions(), [PreGameAction::EnterWorld(77)]);
    }

    #[test]
    fn a_failed_create_reports_its_code() {
        let s = screen(&[]);
        let rt = runtime(&s);
        for (args, code) in [("'', 500, nil, 0", 10), ("'Ztest', 500, nil, 0", 10), ("'Zt Abc', 1, nil, 0", 4), ("'Zt Abc', 500, nil, 4", 4)] {
            eval::<()>(&rt, &format!("seen = {{}} CharacterScreenLib.CreateCharacter({args})"));
            assert_eq!(eval::<(String, u32)>(&rt, "return unpack(seen[1])"), ("CharacterCreateFailed".into(), code), "{args}");
            assert_eq!(s.take_actions(), []);
        }
        // The server's refusal, and then another try.
        eval::<()>(&rt, "CharacterScreenLib.CreateCharacter('Zt Abc', 500, nil, 0)");
        s.take_actions();
        let full = CharacterCreateResult { character_id: 0, unknown_8: 0, result: 9 };
        let events = s.apply(&AnyMessage::CharacterCreateResult(full));
        assert_eq!(events, [Event::CreateFailed(9)]);
        eval::<()>(&rt, "seen = {}");
        s.fire(rt.lua(), &events[0]).unwrap();
        assert_eq!(eval::<(String, u32)>(&rt, "return unpack(seen[1])").1, 9);
        // The addon showed it, so the screen stays.
        assert_eq!(s.take_actions(), []);
        assert!(s.idle());
    }

    #[test]
    fn the_actors_looks_are_sent() {
        let s = screen(&[]);
        let rt = runtime(&s);
        let look = ActorLook { labels: vec![(1, 4), (25, 2)], bones: vec![0.5] };
        rt.lua().set_app_data(ActorLooks(Rc::new(move |_, _| Some(look.clone()))));
        eval::<()>(&rt, "CharacterScreenLib.CreateCharacter('Zt Abc', 500, {}, 0)");
        let Some(PreGameAction::CreateCharacter(m)) = s.take_actions().pop() else { panic!() };
        assert_eq!((m.custom_labels, m.custom_values, m.bones), (vec![1, 25], vec![4, 2], vec![0.5f32.to_bits()]));
    }

    #[test]
    fn deleting_removes_the_character_asked_for() {
        let s = screen(&["A One", "B Two", "C Three"]);
        let rt = runtime(&s);
        eval::<()>(&rt, "CharacterScreenLib.DeleteCharacter(2)");
        assert_eq!(s.take_actions(), [PreGameAction::DeleteCharacter(CharacterDelete { character_id: 11 })]);
        let refused = CharacterDeleteResult { result: 2, value: 3 };
        assert_eq!(s.apply(&AnyMessage::CharacterDeleteResult(refused)), [Event::Delete(2, 3)]);
        assert_eq!(names(&s), ["A One", "B Two", "C Three"]);

        eval::<()>(&rt, "CharacterScreenLib.DeleteCharacter(2)");
        let done = AnyMessage::CharacterDeleteResult(CharacterDeleteResult { result: 0, value: 0 });
        assert_eq!(s.apply(&done), [Event::Delete(0, 0)]);
        assert_eq!(names(&s), ["A One", "C Three"]);
        s.take_actions();
        // The next index is counted in the list as it is now.
        eval::<()>(&rt, "CharacterScreenLib.SelectCharacter(2)");
        assert_eq!(s.take_actions(), [PreGameAction::EnterWorld(12)]);
        // No index, no request.
        assert_eq!(s.delete(0), None);
    }

    #[test]
    fn emptying_the_list_lifts_the_faction_restriction() {
        let s = screen(&["A One"]);
        let rt = runtime(&s);
        let restriction = |rt: &LuaRuntime| eval::<u32>(rt, "return CharacterScreenLib.GetFactionRestriction()");
        assert_eq!(restriction(&rt), 167);
        s.delete(0).unwrap();
        s.apply(&AnyMessage::CharacterDeleteResult(CharacterDeleteResult { result: 0, value: 0 }));
        assert_eq!(restriction(&rt), 0);
    }

    #[test]
    fn renaming() {
        let s = screen(&["A One", "B Two"]);
        let rt = runtime(&s);
        eval::<()>(&rt, "CharacterScreenLib.RenameCharacter(2, 'Bad')");
        assert_eq!(eval::<(String, u32, String)>(&rt, "return unpack(seen[1])"), ("CharacterRename".into(), 15, "".into()));
        assert_eq!(s.take_actions(), []);
        eval::<()>(&rt, "CharacterScreenLib.RenameCharacter(2, 'Ztest Beta')");
        let sent = CharacterRename { character_id: 11, new_name: "Ztest Beta".into() };
        assert_eq!(s.take_actions(), [PreGameAction::RenameCharacter(sent)]);
        let ok = CharacterRenameResult { result: 18, character_id: 11, new_name: "Ztest Beta".into() };
        assert_eq!(s.apply(&AnyMessage::CharacterRenameResult(ok)), [Event::Rename(18, "Ztest Beta".into())]);
        assert_eq!(names(&s), ["A One", "Ztest Beta"]);
    }

    #[test]
    fn the_list_event_and_what_the_server_said() {
        let s = screen(&["A One", "B Two"]);
        let rt = runtime(&s);
        let AnyMessage::CharacterList(mut m) = list(&["A One", "B Two"]) else { unreachable!() };
        (m.unknown_40, m.last_character_id, m.unknown_50, m.unknown_54) = (1, 11, 9000, 2);
        m.list_c = vec![NEXUS];
        s.apply(&AnyMessage::CharacterList(m));
        s.fire(rt.lua(), &Event::CharacterList).unwrap();
        let got: (u32, usize, String, u32, usize, u32) = eval(
            &rt,
            "local e = seen[1] return e[2], #e[3], e[3][2].strName, e[4].nCharacterRemoveTime, e[4].nCharacterIndex, e[5]",
        );
        assert_eq!(got, (12, 2, "B Two".into(), 9000, 2, 167));
        assert_eq!(eval::<u32>(&rt, "return CharacterScreenLib.GetNumCharacterReservations()"), 2);
        // The server disabled the only Nexus row, whatever the level.
        s.apply(&AnyMessage::MaxCharacterLevelAchieved(openstar_protocol::wire::MaxCharacterLevelAchieved { level: 50 }));
        let starts: (bool, bool, usize) = eval(
            &rt,
            "local L = CharacterScreenLib return L.IsCharacterCreationStartAllowed(3), \
             L.IsCharacterCreationStartAllowed(4), #L.GetCharacterCreation(4)",
        );
        assert_eq!(starts, (false, true, 1));

        let disabled = CharacterDisabled { character_id: 10, disabled: true };
        assert_eq!(s.apply(&AnyMessage::CharacterDisabled(disabled)), [Event::Disabled(1, true)]);
        s.set_realm("Realm".into(), RealmInfo { flags: 0x10, pvp_type: 1, note_text: 0 });
        let realm: (String, u32, bool, bool) = eval(
            &rt,
            "local r = CharacterScreenLib.GetRealmInfo() \
             return r.strName, r.nRealmPVPType, r.bFactionRestricted, r.strRealmNote == nil",
        );
        assert_eq!(realm, ("Realm".into(), 1, true, true));

        // An expired subscription stops every request.
        let expired =
            AccountStatus { realm_transfer_flags: 1, subscription_expired: true, game_time_hours_remaining: 0.0 };
        assert_eq!(s.apply(&AnyMessage::AccountStatus(expired))[0], Event::Plain("SubscriptionExpired"));
        eval::<()>(&rt, "CharacterScreenLib.SelectCharacter(1)");
        assert_eq!(s.take_actions(), []);
    }

    #[test]
    fn creation_rows_by_value() {
        let s = screen(&[]);
        let rt = runtime(&s);
        // The account has no character of level 3 yet, so the Nexus row is offered but not allowed.
        let ids: (String, String, u32) = eval(
            &rt,
            "local r = CharacterScreenLib.GetCharacterCreationIdsByValues(-1, 167, nil, 1) \
             return table.concat(r.arEnabledIds, ','), table.concat(r.arDisabledIds, ','), r.nCount",
        );
        assert_eq!(ids, ("500".into(), "501".into(), 2));
        let row: (u32, bool, u32, bool) = eval(
            &rt,
            "local c = CharacterScreenLib.GetCharacterCreationById(501) \
             return c.characterCreateId, c.bEnabled, c.enabled, c.bHasEntitlement",
        );
        assert_eq!(row, (501, false, 0, true));
        assert_eq!(eval::<usize>(&rt, "return select('#', CharacterScreenLib.GetCharacterCreationById(9))"), 0);
    }
}
