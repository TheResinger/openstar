//! What the client decides about creating a character: which `CharacterCreation.tbl` rows the create screen is
//! offered, which of them the account may use now, and what stops `CreateCharacter` before anything is sent
//! (`spec/rules/character-creation.md`).
//!
//! The client keeps two sets of row ids on the character screen, both rebuilt with the character list:
//! the offered rows (`screen + 0x128`, `FUN_140021bb0`) and, of those, the allowed ones (`screen + 0x148`,
//! `FUN_140021d40`, also rebuilt by 0x0036 MaxCharacterLevelAchieved and a new account entitlement).

use openstar_tables::creation::{CreationRow, CreationTable};

/// `characterCreationStartEnum` (`PreGameLib.CodeEnumCharacterCreationStart`).
pub mod start {
    pub const ARKSHIP: u32 = 0;
    pub const NEXUS: u32 = 3;
    pub const PRE_TUTORIAL: u32 = 4;
    pub const LEVEL_50: u32 = 5;
}

/// The result codes of the character list's actions (`PreGameLib.CodeEnumCharacterModifyResults`) the client itself
/// uses or compares with.
pub mod result {
    pub const DELETE_OK: u32 = 0;
    pub const CREATE_OK: u32 = 3;
    pub const CREATE_FAILED: u32 = 4;
    pub const CREATE_FAILED_UNIQUE_NAME: u32 = 6;
    pub const CREATE_FAILED_INVALID_NAME: u32 = 10;
    pub const RENAME_FAILED_INVALID_NAME: u32 = 15;
    pub const RENAME_OK: u32 = 18;
    pub const CREATE_FAILED_INSUFFICIENT_FUNDS: u32 = 57;
    pub const CREATE_FAILED_MISSING_ENTITLEMENT: u32 = 58;
}

/// `Entitlement.tbl` 73 (`0x49`): the free level 50 characters the account has used.
pub const FREE_LEVEL_50_ENTITLEMENT: u32 = 0x49;
/// `GameFormula.tbl` 145 (`0x91`) `dataint0`: the highest level.
pub const MAX_LEVEL_FORMULA: u32 = 0x91;
/// The account currencies the wallet holds are those below this (`FUN_140023e90`).
const ACCOUNT_CURRENCIES: u32 = 0x13;
/// The highest path id `CreateCharacter` takes.
const LAST_PATH: i32 = 3;

/// What the server told the character screen that bears on creating a character.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListRules {
    /// 0x0117's first id list (`screen + 0xe8`), ascending: rows offered although the table has them disabled.
    pub enabled: Vec<u32>,
    /// Its second (`screen + 0xf8`), ascending: rows never offered.
    pub disabled: Vec<u32>,
    /// 0x0036: the highest level a character of the account reached (`screen + 0x16c`).
    pub max_level_achieved: u32,
    /// 0x0117's last bit (`screen + 0x240`): the free level 50 characters are on.
    pub free_level_50s: bool,
}

/// What the account holds, as the rules ask for it.
pub trait Account {
    /// Its count of an entitlement (`FUN_1400068f0`), 0 when it has none.
    fn entitlement(&self, id: u32) -> u32;
    /// Its balance of an account currency.
    fn currency(&self, id: u32) -> u64;
}

/// Whether the create screen is offered `row` (`FUN_140021bb0`): not when the server disabled it; otherwise when the
/// table (`enabled`) or the server enables it.
pub fn is_offered(row: &CreationRow, rules: &ListRules) -> bool {
    rules.disabled.binary_search(&row.id).is_err() && (row.enabled || rules.enabled.binary_search(&row.id).is_ok())
}

/// The level of a start `xp` (`FUN_140029820`), by bisection over the `XpPerLevel.tbl` rows up to index `max_level`:
/// the client's error values -1 (a row missing at either end), -2 (one missing between) and -3 (`xp` outside them)
/// are levels no gate stops.
pub fn start_level(levels: &[(u32, u32)], max_level: usize, xp: u32) -> i32 {
    let (Some(first), Some(last)) = (levels.first(), levels.get(max_level)) else { return -1 };
    let xp = xp as i32;
    if xp < first.1 as i32 || xp > last.1 as i32 {
        return -3;
    }
    let (mut low, mut high) = (0, max_level);
    while high - low > 1 {
        let mid = (low + high) / 2;
        let Some(row) = levels.get(mid) else { return -2 };
        if xp < row.1 as i32 {
            high = mid;
        } else {
            low = mid;
        }
    }
    levels[low].0 as i32
}

/// Whether the account may create `row` now (`FUN_140021d40`): it is offered, and
/// - a row that needs an entitlement is allowed by holding it, whatever its level;
/// - a row with a price is allowed whatever its level (the price is checked by [`check`]);
/// - any other when its start level is at most the highest level the account reached (at least 1).
///
/// (The demo build, `client + 0x1648`, skips the last; Openstar is never one.)
pub fn is_allowed(
    row: &CreationRow,
    rules: &ListRules,
    account: &impl Account,
    levels: &[(u32, u32)],
    max_level: usize,
) -> bool {
    if !is_offered(row, rules) {
        return false;
    }
    if row.entitlement_required != 0 {
        return account.entitlement(row.entitlement_required) != 0;
    }
    row.cost_amount != 0 || start_level(levels, max_level, row.xp) <= rules.max_level_achieved.max(1) as i32
}

/// The free level 50 characters left (`FUN_140028ec0`): what entitlement 73 allows (`maxCount`, -1 with no row or 0)
/// less what the account used, 0 while they are off.
pub fn free_level_50s(rules: &ListRules, account: &impl Account, max_count: u32) -> u32 {
    if !rules.free_level_50s {
        return 0;
    }
    let max = if max_count == 0 { -1 } else { max_count as i32 };
    let left = max.wrapping_sub(account.entitlement(FREE_LEVEL_50_ENTITLEMENT) as i32);
    left.max(0).min(max.max(0)) as u32
}

/// What `CreateCharacter` (`FUN_140023e90`) checks, in its order; `Err` is the `CharacterCreateFailed` code it fires
/// instead of sending. `row` is the `CharacterCreation.tbl` row asked for, offered or not: the client leaves that to
/// the server.
pub fn check(
    name_valid: bool,
    row: Option<&CreationRow>,
    path: i32,
    account: &impl Account,
    free_level_50s: u32,
) -> Result<(), u32> {
    // An empty name fails the same way, with its own text (`LocalizedText` 0x230ae instead of 0x230b2).
    if !name_valid {
        return Err(result::CREATE_FAILED_INVALID_NAME);
    }
    let row = row.ok_or(result::CREATE_FAILED)?;
    if row.entitlement_required != 0 && account.entitlement(row.entitlement_required) == 0 {
        return Err(result::CREATE_FAILED_MISSING_ENTITLEMENT);
    }
    // The client compares it as signed, so a negative path passes here.
    if path > LAST_PATH {
        return Err(result::CREATE_FAILED);
    }
    let free = row.start == start::LEVEL_50 && free_level_50s >= 1;
    if row.cost_currency != 0 && row.cost_amount != 0 && !free {
        let balance = if row.cost_currency < ACCOUNT_CURRENCIES { account.currency(row.cost_currency) } else { 0 };
        if balance < u64::from(row.cost_amount) {
            return Err(result::CREATE_FAILED_INSUFFICIENT_FUNDS);
        }
    }
    Ok(())
}

/// Whether the client plays the opening cinematic between creating a character of this start and entering the world
/// with it (`FUN_140021fb0`): for every start but Nexus and level 50.
pub fn has_opening_cinematic(start: u32) -> bool {
    !matches!(start, start::NEXUS | start::LEVEL_50)
}

/// The offered rows that match, `None` matching any (`GetCharacterCreationIdsByValues`, `FUN_1400268c0`).
pub fn matching<'a>(
    table: &'a CreationTable,
    rules: &'a ListRules,
    start: Option<u32>,
    faction: Option<u32>,
    class: Option<u32>,
    race: Option<u32>,
    sex: Option<u32>,
) -> impl Iterator<Item = &'a CreationRow> {
    let is = |want: Option<u32>, have: u32| want.is_none_or(|w| w == have);
    table.rows().iter().filter(move |r| {
        is_offered(r, rules)
            && is(faction, r.faction)
            && is(class, r.class)
            && is(race, r.race)
            && is(sex, r.sex)
            && is(start, r.start)
    })
}

/// A `RandomPlayerName.tbl` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NameFragment {
    pub text: String,
    /// `nameFragmentTypeEnum`: 0 and 1 the two halves of a first name, 2 and 3 of a last name.
    pub kind: u32,
    pub race: u32,
    pub gender: u32,
    pub faction: u32,
    /// `languageFlags`: bit `1 << language`.
    pub languages: u32,
}

/// A random (first, last) name (`GetRandomName`, `FUN_140041420`): one fragment of each kind, evenly among the rows of
/// the race, faction and `language` (1 English), the first name's also of the gender. `None` when a kind has none.
/// `random` gives 32 random bits; it is asked once per kind, in order.
pub fn random_name(
    rows: &[NameFragment],
    race: u32,
    gender: u32,
    faction: u32,
    language: u32,
    mut random: impl FnMut() -> u32,
) -> Option<(String, String)> {
    let mask = 1u32.rotate_left(language & 0x1f);
    let picked: [Option<&str>; 4] = std::array::from_fn(|kind| {
        let of_kind: Vec<&NameFragment> = rows
            .iter()
            .filter(|r| r.kind as usize == kind && r.race == race && r.faction == faction && r.languages & mask != 0)
            .filter(|r| kind >= 2 || r.gender == gender)
            .collect();
        let at = (f64::from(random()) / 4_294_967_296.0 * of_kind.len() as f64) as usize;
        of_kind.get(at).map(|r| r.text.as_str())
    });
    let [a, b, c, d] = picked;
    Some((format!("{}{}", a?, b?), format!("{}{}", c?, d?)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVELS: [(u32, u32); 6] = [(1, 0), (2, 655), (3, 1710), (4, 2860), (5, 4320), (6, i32::MAX as u32)];

    fn row(id: u32) -> CreationRow {
        CreationRow {
            id,
            class: 1,
            race: 1,
            sex: 0,
            faction: 167,
            xp: 0,
            level: 1,
            enabled: true,
            costume_only: false,
            start: start::PRE_TUTORIAL,
            entitlement_required: 0,
            cost_currency: 0,
            cost_amount: 0,
        }
    }

    #[derive(Default)]
    struct Holds {
        entitlements: Vec<(u32, u32)>,
        currencies: Vec<(u32, u64)>,
    }

    impl Account for Holds {
        fn entitlement(&self, id: u32) -> u32 {
            self.entitlements.iter().find(|e| e.0 == id).map_or(0, |e| e.1)
        }
        fn currency(&self, id: u32) -> u64 {
            self.currencies.iter().find(|e| e.0 == id).map_or(0, |e| e.1)
        }
    }

    #[test]
    fn the_servers_lists_override_the_table() {
        let rules = ListRules { enabled: vec![5, 9], disabled: vec![7, 9], ..Default::default() };
        assert!(is_offered(&row(1), &rules));
        assert!(!is_offered(&row(7), &rules));
        let off = |id| CreationRow { enabled: false, ..row(id) };
        assert!(!is_offered(&off(1), &rules));
        assert!(is_offered(&off(5), &rules));
        // Disabled wins.
        assert!(!is_offered(&off(9), &rules));
    }

    #[test]
    fn start_levels() {
        let at = |xp| start_level(&LEVELS, 5, xp);
        assert_eq!([at(0), at(654), at(655), at(1710), at(4320)], [1, 1, 2, 3, 5]);
        assert_eq!(at(u32::MAX), -3);
        assert_eq!(start_level(&LEVELS, 6, 0), -1);
        assert_eq!(start_level(&[], 0, 0), -1);
    }

    #[test]
    fn a_nexus_start_needs_a_level_3_character() {
        let nexus = CreationRow { xp: 1710, start: start::NEXUS, ..row(1) };
        let allowed = |max| {
            let rules = ListRules { max_level_achieved: max, ..Default::default() };
            is_allowed(&nexus, &rules, &Holds::default(), &LEVELS, 5)
        };
        assert_eq!([allowed(0), allowed(2), allowed(3), allowed(50)], [false, false, true, true]);
        // A fresh start always is, a priced one too.
        assert!(is_allowed(&row(1), &ListRules::default(), &Holds::default(), &LEVELS, 5));
        let fifty = CreationRow { cost_currency: 13, cost_amount: 1, xp: 4320, start: start::LEVEL_50, ..row(1) };
        assert!(is_allowed(&fifty, &ListRules::default(), &Holds::default(), &LEVELS, 5));
    }

    #[test]
    fn a_sold_combination_needs_its_entitlement() {
        let sold = CreationRow { entitlement_required: 61, ..row(1) };
        let holds = Holds { entitlements: vec![(61, 1)], ..Default::default() };
        assert!(!is_allowed(&sold, &ListRules::default(), &Holds::default(), &LEVELS, 5));
        assert!(is_allowed(&sold, &ListRules::default(), &holds, &LEVELS, 5));
        assert_eq!(check(true, Some(&sold), 0, &Holds::default(), 0), Err(58));
        assert_eq!(check(true, Some(&sold), 0, &holds, 0), Ok(()));
    }

    #[test]
    fn the_checks_before_sending() {
        let none = Holds::default();
        assert_eq!(check(false, None, 9, &none, 0), Err(10));
        assert_eq!(check(true, None, 0, &none, 0), Err(4));
        assert_eq!(check(true, Some(&row(1)), 4, &none, 0), Err(4));
        assert_eq!(check(true, Some(&row(1)), 3, &none, 0), Ok(()));
        let fifty = CreationRow { cost_currency: 13, cost_amount: 1, start: start::LEVEL_50, ..row(1) };
        assert_eq!(check(true, Some(&fifty), 0, &none, 0), Err(57));
        assert_eq!(check(true, Some(&fifty), 0, &none, 1), Ok(()));
        let token = Holds { currencies: vec![(13, 1)], ..Default::default() };
        assert_eq!(check(true, Some(&fifty), 0, &token, 0), Ok(()));
    }

    #[test]
    fn free_level_50_characters() {
        let on = ListRules { free_level_50s: true, ..Default::default() };
        let used = |n| Holds { entitlements: vec![(73, n)], ..Default::default() };
        assert_eq!(free_level_50s(&on, &used(0), 1), 1);
        assert_eq!(free_level_50s(&on, &used(1), 1), 0);
        assert_eq!(free_level_50s(&on, &used(3), 1), 0);
        assert_eq!(free_level_50s(&on, &used(0), 0), 0);
        assert_eq!(free_level_50s(&ListRules::default(), &used(0), 1), 0);
    }

    #[test]
    fn random_names_join_two_halves_each() {
        let f = |text: &str, kind, gender, languages| NameFragment {
            text: text.into(),
            kind,
            race: 4,
            gender,
            faction: 167,
            languages,
        };
        let rows = [
            f("Li", 0, 0, 14),
            f("Lo", 0, 1, 14),
            f("ra", 1, 1, 14),
            f("Leaf", 2, 0, 2),
            f("Blatt", 2, 0, 4),
            f("wing", 3, 0, 2),
            f("song", 3, 0, 2),
        ];
        // The last name's halves ignore the gender; German rows are out.
        let name = |r| random_name(&rows, 4, 1, 167, 1, || r).unwrap();
        assert_eq!(name(0), ("Lora".to_owned(), "Leafwing".to_owned()));
        assert_eq!(name(u32::MAX), ("Lora".to_owned(), "Leafsong".to_owned()));
        // No second half for a male first name, no rows for another race.
        assert_eq!(random_name(&rows, 4, 0, 167, 1, || 0), None);
        assert_eq!(random_name(&rows, 1, 1, 167, 1, || 0), None);
    }
}
