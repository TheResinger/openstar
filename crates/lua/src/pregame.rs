//! `PreGameLib` (registered by FUN_14003e5b0 in every PreGame screen; table
//! @0x140c566b0, 18 functions). See `docs/LUA_API.md` section 5.
//!
//! Implemented: `Event_FireGenericEvent`, `IsDemo`, `GetDemoType`,
//! `GetGameMode`, `GetVersionString`, `GetTimeBasedSeed`,
//! `String_GetWeaselString`, `GetLastRealmMessages`, `GetTextTypeMaxLength`,
//! `GetTextTypeMinLength` (`user_text`), `GetRandomName` and every enum. `SetMusic`, `InvokeOptions`,
//! `OnEULA`, `OnEULAClose`, `OnCredits`, `HideCredits` are recorded as
//! [`PreGameRequest`]s for the client to act on. `uScene` (the PreGame 3D
//! scene) is a stub object whose methods do nothing yet: the client stages
//! the login and character scenes natively.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use mlua::{Lua, MultiValue, Table, Value, Variadic};

use crate::apollo::set_enum;
use crate::host::host;
use crate::stub::stub_object;
use crate::ApiModule;

use openstar_rules::character_creation::{random_name, NameFragment};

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

/// What `CreateCharacter` sends of the `Client.ScreenModelActor` it is given (`FUN_140023e90`, the end of 0x025B).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActorLook {
    /// The actor's whole customisation map (`actor + 0x1298`), by ascending `CharacterCustomizationLabel` id: every
    /// label with its chosen value, also those with a single value, which `GetLooks` leaves out.
    pub labels: Vec<(u32, u32)>,
    /// What the actor's model gives for its bone sliders (`vtable + 0x140` of the model at `actor + 0x10`, over the
    /// sliders at `actor + 0x12d0`): the floats 0x0117 lists for the character afterwards, not the slider values
    /// `GetBones` returns. Empty without a model.
    pub bones: Vec<f32>,
}

/// How to read an [`ActorLook`] from the value a script holds as an actor. Whoever builds the actors sets it as the
/// Lua state's app data; `None` for a value that is not one of its actors.
pub struct ActorLooks(pub ReadActorLook);

/// Reads a script's value as an actor.
pub type ReadActorLook = Rc<dyn Fn(&Lua, &Value) -> Option<ActorLook>>;

/// `PreGameLib` (eager).
#[derive(Default)]
pub struct PreGameLib {
    /// `GetVersionString()`.
    pub version: String,
    /// `GetLastRealmMessages()`.
    pub realm_messages: Vec<String>,
    /// `RandomPlayerName.tbl`, for `GetRandomName`.
    pub names: Rc<Vec<NameFragment>>,
    /// Calls the client acts on, in order.
    pub requests: Rc<RefCell<Vec<PreGameRequest>>>,
}

/// The client's language (`*DAT_140c7aac0 + 8`): 1 English, the only one Openstar reads texts of.
const ENGLISH: u32 = 1;

/// A seed for `GetRandomName` from the clock. The client draws from its own generator (`DAT_140c77890`).
fn seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1
}

/// 32 random bits (splitmix64).
fn next_random(state: &Cell<u64>) -> u32 {
    let s = state.get().wrapping_add(0x9e37_79b9_7f4a_7c15);
    state.set(s);
    let z = (s ^ (s >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) >> 32) as u32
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
        t.set(
            "String_GetWeaselString",
            lua.create_function(|lua, (format, args): (Option<String>, Variadic<Value>)| {
                Ok(crate::spell_tokens::format(lua, &format.unwrap_or_default(), &crate::weasel::lua_args(lua, &args)?))
            })?,
        )?;
        let messages = self.realm_messages.clone();
        t.set(
            "GetLastRealmMessages",
            lua.create_function(move |_, ()| Ok(messages.clone()))?,
        )?;
        // FUN_140041d40 / FUN_140041dc0 (`user_text`): nothing for a type outside the table.
        t.set(
            "GetTextTypeMaxLength",
            lua.create_function(|lua, kind: f64| {
                Ok(Variadic::from_iter(crate::user_text::pregame_max_length(lua, kind as i32 as i64)))
            })?,
        )?;
        t.set(
            "GetTextTypeMinLength",
            lua.create_function(|_, kind: f64| {
                Ok(Variadic::from_iter(crate::user_text::pregame_min_length(kind as i32 as i64)))
            })?,
        )?;
        // FUN_140041420(eRace, eGender, eFaction): `{ strFirstName, strLastName }`, empty when the table has no
        // fragment for one of the four halves.
        let names = Rc::clone(&self.names);
        let random = Cell::new(seed());
        t.set(
            "GetRandomName",
            lua.create_function(move |lua, (race, gender, faction): (Option<f64>, Option<f64>, Option<f64>)| {
                let t = lua.create_table()?;
                let int = |v: Option<f64>| v.unwrap_or(0.0) as i32 as u32;
                let name = random_name(&names, int(race), int(gender), int(faction), ENGLISH, || next_random(&random));
                if let Some((first, last)) = name {
                    t.set("strFirstName", first)?;
                    t.set("strLastName", last)?;
                }
                Ok(t)
            })?,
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
    use super::*;

    fn library(names: Vec<NameFragment>) -> crate::LuaRuntime {
        let mut rt = crate::LuaRuntime::new().unwrap();
        rt.register(PreGameLib { names: Rc::new(names), ..Default::default() }).unwrap();
        rt
    }

    #[test]
    fn text_lengths_are_the_clients() {
        let rt = library(Vec::new());
        let get = |call: &str| -> Option<i64> { rt.lua().load(format!("return PreGameLib.{call}")).eval().unwrap() };
        assert_eq!(get("GetTextTypeMaxLength(PreGameLib.CodeEnumUserText.CharacterName)"), Some(29));
        assert_eq!(get("GetTextTypeMinLength(PreGameLib.CodeEnumUserText.CharacterName)"), Some(4));
        assert_eq!(get("GetTextTypeMaxLength(PreGameLib.CodeEnumUserText.CharacterNamePart)"), Some(28));
        assert_eq!(get("GetTextTypeMinLength(PreGameLib.CodeEnumUserText.CharacterNamePart)"), Some(0));
        assert_eq!((get("GetTextTypeMaxLength(29)"), get("GetTextTypeMinLength(-1)")), (None, None));
        let valid = |text: &str, kind| crate::user_text::is_valid_text(rt.lua(), text, kind);
        use crate::user_text::{CHARACTER_NAME, CHARACTER_NAME_PART};
        assert!(valid("Ztest Alpha", CHARACTER_NAME) && valid("A Bcd", CHARACTER_NAME));
        for bad in ["", "Ztest", "Zt A B", "Z2 Abc", " Zt Abc", "Zt Abc ", "Zt-a Abc", "Z Ab"] {
            assert!(!valid(bad, CHARACTER_NAME), "{bad:?}");
        }
        assert!(valid("Z", CHARACTER_NAME_PART) && valid("Zoë", CHARACTER_NAME_PART));
        for bad in ["", "Zt Abc", "Zt3", "Z'ta"] {
            assert!(!valid(bad, CHARACTER_NAME_PART), "{bad:?}");
        }
    }

    #[test]
    fn a_random_name_needs_its_four_halves() {
        let f = |text: &str, kind| NameFragment {
            text: text.into(),
            kind,
            race: 1,
            gender: 0,
            faction: 167,
            languages: 14,
        };
        let rt = library(vec![f("Ab", 0), f("ram", 1), f("Stone", 2), f("hill", 3)]);
        let (first, last): (Option<String>, Option<String>) = rt
            .lua()
            .load("local t = PreGameLib.GetRandomName(1, 0, 167) return t.strFirstName, t.strLastName")
            .eval()
            .unwrap();
        assert_eq!((first.as_deref(), last.as_deref()), (Some("Abram"), Some("Stonehill")));
        assert!(rt.lua().load("return next(PreGameLib.GetRandomName(4, 0, 167)) == nil").eval::<bool>().unwrap());
    }

    #[test]
    fn enum_values_match_catalogue_spot_checks() {
        let find = |n: &str| super::ENUMS.iter().find(|(k, _)| *k == n).unwrap().1;
        assert!(find("CodeEnumRace").contains(&("Mordesh", 16)));
        assert!(find("CodeEnumFaction").contains(&("Exile", 167)));
        assert!(find("CodeEnumClass").contains(&("Spellslinger", 7)));
        assert_eq!(super::ENUMS.len(), 20);
    }
}
