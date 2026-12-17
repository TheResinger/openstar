//! `PreGameLib` (registered by FUN_14003e5b0 in every PreGame screen; table
//! @0x140c566b0, 18 functions). See `docs/LUA_API.md` section 5.
//!
//! Implemented: `Event_FireGenericEvent`, `IsDemo`, `GetDemoType`,
//! `GetGameMode`, `GetVersionString`, `GetTimeBasedSeed`,
//! `String_GetWeaselString`, `GetLastRealmMessages`, `GetTextTypeMaxLength`,
//! `GetTextTypeMinLength` and every enum. `SetMusic`, `InvokeOptions`,
//! `OnEULA`, `OnEULAClose`, `OnCredits`, `HideCredits` are recorded as
//! [`PreGameRequest`]s for the client to act on. `uScene` (the PreGame 3D
//! scene) is a stub object whose methods do nothing yet: the client stages
//! the login and character scenes natively.

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{Lua, MultiValue, Table, Value, Variadic};

use crate::apollo::set_enum;
use crate::host::host;
use crate::stub::stub_object;
use crate::ApiModule;

/// A PreGameLib call the client handles (it owns music, the options screen,
/// and the EULA and credits screens).
#[derive(Debug, Clone, PartialEq)]
pub enum PreGameRequest {
    /// `SetMusic(eMusic)` (`CodeEnumMusic`).
    SetMusic(i64),
    InvokeOptions,
    OnEULA,
    OnEULAClose,
    OnCredits,
    HideCredits,
}

/// Enum tables, generated from `docs/lua_api_catalogue.md` (FUN_14003e5b0).
#[rustfmt::skip]
const ENUMS: &[(&str, &[(&str, i64)])] = &[    ("CodeEnumAccountCurrency", &[("CREDD", 1), ("RealmTransfer", 2), ("NameChange", 3), ("Essence", 4), ("MysticShiny", 5), ("Omnibits", 6), ("NCoins", 7), ("Loyalty", 8), ("ServiceToken", 9), ("Protobucks", 11), ("GiantPoints", 12), ("PromotionToken", 13), ("PromissoryNote", 14), ("RedEssence", 15), ("BlueEssence", 16), ("GreenEssence", 17), ("PurpleEssence", 18)]),
    ("CodeEnumAccountOperation", &[("MTXPurchase", 0), ("ClaimPending", 1), ("ReturnPending", 2), ("TakeItem", 3), ("GiftItem", 4), ("RedeemCoupon", 5), ("GetCREDDExchangeInfo", 6), ("SellCREDD", 7), ("BuyCREDD", 8), ("CancelCREDDOrder", 9), ("ExpireCREDDOrder", 10), ("SellCREDDComplete", 11), ("BuyCREDDComplete", 12), ("CREDDRedeem", 15), ("RequestDailyLoginRewards", 16), ("RequestPremiumLockboxKey", 17)]),
    ("CodeEnumAccountOperationResult", &[("Ok", 0), ("GenericFail", 1), ("DBError", 2), ("MTXError", 3), ("InvalidOffer", 4), ("InvalidPrice", 5), ("NotEnoughCurrency", 6), ("NeedTransaction", 7), ("InvalidAccountItem", 8), ("InvalidPendingItem", 9), ("InvalidInventoryItem", 10), ("NoConnection", 11), ("NoCharacter", 12), ("AlreadyClaimed", 13), ("MaxEntitlementCount", 14), ("NoRegift", 15), ("NoGifting", 16), ("InvalidFriend", 17), ("InvalidCoupon", 18), ("CannotReturn", 19), ("Prereq", 20), ("CREDDExchangeNotLoaded", 21), ("NoCREDD", 22), ("NoMatchingOrder", 23), ("InvalidCREDDOrder", 24), ("Cooldown", 25), ("MissingEntitlement", 26), ("AlreadyClaimedMultiRedeem", 27), ("PremiumOnly", 28)]),
    ("CodeEnumCharacterCreationStart", &[("Arkship", 0), ("Demo01", 1), ("Demo02", 2), ("Nexus", 3), ("PreTutorial", 4), ("Level50", 5), ("CostumeOnly", 99)]),
    ("CodeEnumCharacterModifyResults", &[("DeleteOk", 0), ("DeleteFailed", 1), ("DeleteFailed_GuildMaster", 2), ("CreateOk", 3), ("CreateFailed", 4), ("CreateFailed_Items", 5), ("CreateFailed_UniqueName", 6), ("CreateFailed_ActionBar", 7), ("CreateFailed_Quests", 8), ("CreateFailed_AccountFull", 9), ("CreateFailed_InvalidName", 10), ("CreateFailed_Faction", 11), ("CreateFailed_Internal", 12), ("RenameFailed", 13), ("RenameFailed_Internal", 14), ("RenameFailed_InvalidName", 15), ("RenameFailed_UniqueName", 16), ("RenameFailed_NoRename", 17), ("RenameOk", 18), ("RenameFailed_NoCurrency", 19), ("RealmTransferFailed_InvalidRealm", 20), ("RealmTransferOk", 21), ("RealmTransferFailed_ServerDown", 22), ("RealmTransferFailed_CharacterOnline", 23), ("RealmTransferFailed_InvalidCharacter", 24), ("RealmTransferFailed_CharacterLocked", 25), ("RealmTransferFailed_NoCurrency", 26), ("RealmTransferFailed_DbError", 27), ("RealmTransferFailed_HasAuction", 28), ("RealmTransferFailed_InGuild", 29), ("RealmTransferFailed_HasCREDDExchange", 30), ("RealmTransferFailed_CharacterBusy", 31), ("RealmTransferFailed_HasMail", 32), ("RealmTransferFailed_ServerFull", 33), ("RedeemCREDDFailed_NoCREDD", 34), ("RedeemCREDDFailed_NoEntitlement", 35), ("RedeemCREDDFailed_Internal", 36), ("RedeemCREDDOk", 37), ("RedeemCREDDFailed_InvalidCREDD", 38), ("RedeemCREDDFailed_PlatformError", 39), ("RedeemCREDDFailed_PlatformPermaFail", 40), ("RedeemCREDDFailed_PlatformTempFail", 41), ("DeleteFailed_CharacterOnline", 42), ("RenameFailed_CharacterOnline", 43), ("CreateFailed_CharacterOnline", 44), ("RealmTransferFailed_NoSubscription", 45), ("RealmTransferFailed_Internal", 46), ("RealmTransferFailed_Money", 47), ("RealmTransferFailed_CharacterCooldown", 48), ("RenameFailed_GameSessionMissing", 49), ("RealmTransferFailed_HasSavedInstance", 51), ("UndeleteOk", 52), ("UndeleteFailed", 53), ("RealmTransferFailed_FactionRestricted", 55), ("CreateFailed_MaxLevel", 56), ("CreateFailed_InsufficientFunds", 57), ("CreateFailed_MissingEntitlement", 58)]),
    ("CodeEnumCharacterSelectResults", &[("FailedRename", 1), ("Failed", 2), ("FailedDisabled", 3), ("FailedCharacterInWorld", 4)]),
    ("CodeEnumClass", &[("Warrior", 1), ("Engineer", 2), ("Esper", 3), ("Medic", 4), ("Stalker", 5), ("Spellslinger", 7)]),
    ("CodeEnumCreationGearSet", &[("Low", 0), ("Mid", 1), ("High", 2)]),
    ("CodeEnumFaction", &[("Dominion", 166), ("Exile", 167)]),
    ("CodeEnumGameMode", &[("West", 0), ("China", 1)]),
    ("CodeEnumGender", &[("Male", 0), ("Female", 1), ("Unisex", 2)]),
    ("CodeEnumModelAttachment", &[("SpellMisc01", 12), ("Head", 15), ("PropMisc01", 17), ("Passenger01", 20), ("FXMisc01", 21), ("FXMisc02", 22), ("FXMisc03", 23), ("FXMisc04", 24), ("FXMisc05", 68), ("FXMisc06", 69), ("FXMisc07", 70), ("Passenger02", 129), ("Passenger03", 130), ("Passenger04", 131), ("Passenger05", 132), ("Passenger06", 133), ("Passenger07", 134), ("Passenger08", 135), ("Passenger09", 136), ("Passenger10", 137)]),
    ("CodeEnumModelSequence", &[("TwoHReady", 86), ("TwoHStand", 94), ("DefaultStand", 150), ("PistolsReady", 326), ("PistolsStand", 452), ("TwoHGunStand", 707), ("APState0Idle", 1118), ("APState1Idle", 1120), ("APState2Idle", 1122), ("ClawsStand", 1151), ("ClawsReady", 1155), ("ShockPaddlesReady", 1318), ("ShockPaddlesStand", 1322), ("EsperReady", 1397), ("DefaultStartScreenLoop01", 5612), ("HeavyGunReady", 7183), ("DefaultDominionStartScreenLoop01", 7723), ("DefaultExileStartScreenLoop01", 7724)]),
    ("CodeEnumMusic", &[("Auth", 4), ("CharacterCreate", 5), ("CharacterDelete", 6), ("CharacterSelect", 7), ("Login", 10), ("Realm", 12), ("Default", 13)]),
    ("CodeEnumPlayerPathType", &[("Soldier", 0), ("Settler", 1), ("Scientist", 2), ("Explorer", 3)]),
    ("CodeEnumRace", &[("Human", 1), ("Granok", 3), ("Aurin", 4), ("Draken", 5), ("Mechari", 12), ("Chua", 13), ("Mordesh", 16)]),
    ("CodeEnumRealmPVPType", &[("PVE", 0), ("PVP", 1)]),
    ("CodeEnumRealmPopulation", &[("Low", 0), ("Medium", 1), ("High", 2), ("Full", 3)]),
    ("CodeEnumRealmStatus", &[("Unknown", 0), ("Offline", 1), ("Down", 2), ("Standby", 3), ("Up", 4)]),
    ("CodeEnumUserText", &[("CharacterName", 0), ("CharacterNamePart", 25)]),
];

/// `PreGameLib` (eager).
#[derive(Default)]
pub struct PreGameLib {
    /// `GetVersionString()`.
    pub version: String,
    /// `GetLastRealmMessages()`.
    pub realm_messages: Vec<String>,
    /// Calls the client acts on, in order.
    pub requests: Rc<RefCell<Vec<PreGameRequest>>>,
}

/// A text with named variables (`$n(unit)`, `$c(XP)`), as the client's text builder (`FUN_1400b7090` and the
/// variables `FUN_1400b7480` adds) renders it: each `$<letter>(<name>)` becomes the variable of that name, ignoring
/// case. **PROVISIONAL**: as [`weasel`], the letter's grammar is not applied; an unknown variable becomes "".
pub fn weasel_named(format: &str, vars: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(format.len());
    let mut rest = format;
    while let Some(i) = rest.find('$') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let mut chars = after.char_indices();
        let named = match (chars.next(), chars.next()) {
            (Some((_, l)), Some((open, '('))) if l.is_ascii_alphabetic() => {
                after[open + 1..].find(')').map(|close| (&after[open + 1..open + 1 + close], open + 1 + close + 1))
            }
            _ => None,
        };
        match named {
            Some((name, end)) => {
                if let Some((_, v)) = vars.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)) {
                    out.push_str(v);
                }
                rest = &after[end..];
            }
            None => {
                out.push('$');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// `String_GetWeaselString(strFormat, ...)` (0x140040ea0): `$1n`, `$2c`, ...
/// are replaced by the arguments (`n` noun, `c` count, `f` float, `t`, `p`,
/// `s`, or no letter). **PROVISIONAL**: every argument is inserted with
/// `tostring`; the client's grammar rules (plurals, articles) and `<...>`
/// modifiers after a placeholder are not applied.
pub fn weasel(format: &str, args: &[String]) -> String {
    let mut out = String::with_capacity(format.len());
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' {
            if let Some(d) = chars.peek().and_then(|d| d.to_digit(10)) {
                chars.next();
                if chars.peek().is_some_and(|l| "ncftps".contains(*l)) {
                    chars.next();
                }
                if let Some(a) = (d as usize).checked_sub(1).and_then(|i| args.get(i)) {
                    out.push_str(a);
                }
                continue;
            }
        }
        out.push(c);
    }
    out
}

impl ApiModule for PreGameLib {
    fn name(&self) -> &'static str {
        "PreGameLib"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // @0x140040e30 -> FUN_1400e9d50: dispatch any event name with the Lua
        // arguments unchanged. Addon-to-addon events travel this way.
        t.set(
            "Event_FireGenericEvent",
            lua.create_function(|lua, (event, args): (String, MultiValue)| {
                host(lua).fire(lua, &event, &args);
                Ok(())
            })?,
        )?;
        // Openstar is never the demo build.
        t.set("IsDemo", lua.create_function(|_, ()| Ok(false))?)?;
        t.set("GetDemoType", lua.create_function(|_, ()| Ok(0))?)?;
        // CodeEnumGameMode.West; China mode is not supported.
        t.set("GetGameMode", lua.create_function(|_, ()| Ok(0))?)?;
        let version = self.version.clone();
        t.set(
            "GetVersionString",
            lua.create_function(move |_, ()| Ok(version.clone()))?,
        )?;
        t.set(
            "GetTimeBasedSeed",
            lua.create_function(|_, ()| {
                let secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                Ok((secs % 0x7fff_ffff) as i64)
            })?,
        )?;
        let tostring: mlua::Function = lua.globals().get("tostring")?;
        t.set(
            "String_GetWeaselString",
            lua.create_function(move |_, (format, args): (Option<String>, Variadic<Value>)| {
                let args = args
                    .into_iter()
                    .map(|v| tostring.call::<String>(v))
                    .collect::<mlua::Result<Vec<_>>>()?;
                Ok(weasel(&format.unwrap_or_default(), &args))
            })?,
        )?;
        let messages = self.realm_messages.clone();
        t.set(
            "GetLastRealmMessages",
            lua.create_function(move |_, ()| Ok(messages.clone()))?,
        )?;
        // PROVISIONAL: limits of CodeEnumUserText (character names), taken
        // from the shipped UI's own checks rather than the client. The client's
        // (FUN_140041d40) reads the table `user_text` describes, less 2 for
        // type 0; whether that table is filled before PreGame is not traced.
        t.set(
            "GetTextTypeMaxLength",
            lua.create_function(|_, _kind: Value| Ok(24))?,
        )?;
        t.set(
            "GetTextTypeMinLength",
            lua.create_function(|_, _kind: Value| Ok(3))?,
        )?;
        let push = |req: fn(Option<i64>) -> PreGameRequest| {
            let requests = Rc::clone(&self.requests);
            lua.create_function(move |_, arg: Option<i64>| {
                requests.borrow_mut().push(req(arg));
                Ok(())
            })
        };
        t.set("SetMusic", push(|m| PreGameRequest::SetMusic(m.unwrap_or(0)))?)?;
        t.set("InvokeOptions", push(|_| PreGameRequest::InvokeOptions)?)?;
        t.set("OnEULA", push(|_| PreGameRequest::OnEULA)?)?;
        t.set("OnEULAClose", push(|_| PreGameRequest::OnEULAClose)?)?;
        t.set("OnCredits", push(|_| PreGameRequest::OnCredits)?)?;
        t.set("HideCredits", push(|_| PreGameRequest::HideCredits)?)?;
        t.set("uScene", stub_object(lua, "PreGameLib.uScene")?)?;
        for (name, values) in ENUMS {
            set_enum(lua, &t, name, values)?;
        }
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn enum_values_match_catalogue_spot_checks() {
        let find = |n: &str| super::ENUMS.iter().find(|(k, _)| *k == n).unwrap().1;
        assert!(find("CodeEnumRace").contains(&("Mordesh", 16)));
        assert!(find("CodeEnumFaction").contains(&("Exile", 167)));
        assert!(find("CodeEnumClass").contains(&("Spellslinger", 7)));
        assert_eq!(super::ENUMS.len(), 20);
    }

    #[test]
    fn named_texts() {
        let v = |n: &str| ("xp", n.to_string());
        assert_eq!(super::weasel_named("+$c(XP) Path XP", &[v("5")]), "+5 Path XP");
        assert_eq!(super::weasel_named("$n(unit)", &[("unit", "Tess".into())]), "Tess");
        assert_eq!(super::weasel_named("$p(owner) Scanbot", &[]), " Scanbot");
        assert_eq!(super::weasel_named("cost $5 $", &[]), "cost $5 $");
    }

    #[test]
    fn weasel_strings() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(super::weasel("#$1c in $2n", &a(&["3", "Thayd"])), "#3 in Thayd");
        assert_eq!(super::weasel("$1 and $3n", &a(&["x"])), "x and ");
        assert_eq!(super::weasel("cost $5", &a(&[])), "cost ");
        assert_eq!(super::weasel("$ sign", &a(&[])), "$ sign");
    }
}
