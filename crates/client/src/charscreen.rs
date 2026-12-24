//! The character-select screen's native libraries, for the shipped
//! `Character` and `CharacterSelection` addons.
//!
//! - `CharacterScreenLib` (table 0x140c56330, 32 functions) is backed by the
//!   roster from the world server: `SelectCharacter(nIndex)` enters the world,
//!   `ExitToLogin()` returns to the login screen. Creation, deletion, renames
//!   and realm transfers are not implemented and only log.
//! - `AccountItemLib`, `StorefrontLib` and `AlienFxLib` are
//!   stand-ins that report an account with no premium currency, no store and
//!   no AlienFX lighting, so the addons take their plain code paths.
//!   **PROVISIONAL**: the stand-ins' enum values are not recovered from the
//!   client (catalogue: "values set in a loop") and are placeholders.
//!
//! The roster reaches the addons as the `CharacterList` event
//! (`nMaxNumCharacters, arCharacters, arCharacterInWorld,
//! eFactionRestriction`, Character.lua `OnCharacterList`). The selected
//! character is reported back through the generic `Select_SetModel` event
//! CharacterSelect.lua fires, whose last argument is the roster index.
//! `ApplyCharacterToActor` dresses an actor of the 3D stage ([`openstar_lua::stage`]) as a roster character.

use std::cell::RefCell;
use std::rc::Rc;

use openstar_lua::mlua::{self, Lua, Table, Value, Variadic};
use openstar_lua::stage::{self, Dress, Stage};
use openstar_lua::{stub_object, ApiModule, LuaRuntime, SoundLib};
use openstar_net::Character;

use crate::costume::Appearance;
use crate::lua_host::PreGameAction;

/// Character slots reported to the addons. **PROVISIONAL**: the server does
/// not send the account's slot count yet.
const CHARACTER_SLOTS: i64 = 12;

struct CharacterScreenLib {
    roster: Vec<Character>,
    stage: Rc<Stage>,
    actions: Rc<RefCell<Vec<PreGameAction>>>,
}

impl ApiModule for CharacterScreenLib {
    fn name(&self) -> &'static str {
        "CharacterScreenLib"
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // Unmodelled functions resolve to logged no-ops.
        t.set_metatable(stub_object(lua, "CharacterScreenLib")?.metatable())?;

        let ids: Vec<u64> = self.roster.iter().map(|c| c.id).collect();
        {
            let (ids, actions) = (ids.clone(), Rc::clone(&self.actions));
            t.set(
                "SelectCharacter",
                lua.create_function(move |_, index: usize| {
                    if let Some(id) = index.checked_sub(1).and_then(|i| ids.get(i)) {
                        actions.borrow_mut().push(PreGameAction::EnterWorld(*id));
                    }
                    Ok(())
                })?,
            )?;
        }
        {
            let actions = Rc::clone(&self.actions);
            t.set(
                "ExitToLogin",
                lua.create_function(move |_, ()| {
                    actions.borrow_mut().push(PreGameAction::ExitToLogin);
                    Ok(())
                })?,
            )?;
        }
        t.set(
            "GetRealmInfo",
            lua.create_function(|lua, ()| {
                let r = lua.create_table()?;
                r.set("strName", "")?;
                r.set("nRealmPVPType", 0)?;
                r.set("strRealmNote", "")?;
                r.set("bFactionRestricted", false)?;
                Ok(r)
            })?,
        )?;
        t.set("HasReceivedCharacterList", lua.create_function(|_, ()| Ok(true))?)?;
        t.set("GetSubscriptionExpired", lua.create_function(|_, ()| Ok(false))?)?;
        t.set("WasDisconnectedForLag", lua.create_function(|_, ()| Ok(false))?)?;
        t.set("GetFreeLevel50sRemaining", lua.create_function(|_, ()| Ok(0))?)?;
        t.set(
            "GetBaseCharacterSlots",
            lua.create_function(|_, ()| Ok(CHARACTER_SLOTS))?,
        )?;
        t.set("GetFactionRestriction", lua.create_function(|_, ()| Ok(0))?)?;
        t.set("GetGameMode", lua.create_function(|_, ()| Ok(0))?)?;
        t.set("GetNumCharacterReservations", lua.create_function(|_, ()| Ok(0))?)?;
        t.set(
            "IsCharacterCreationStartAllowed",
            lua.create_function(|_, _: Variadic<Value>| Ok(true))?,
        )?;
        t.set("GetPlayerPaths", lua.create_function(|lua, ()| lua.create_table())?)?;
        // FUN_140027380(nIndex, actor): the character's visual in each of the actor's 72 slots, with its colours, and
        // the body's bone values. **PROVISIONAL**: the costume it wears over its gear (the record's `+0x2cc`) is not
        // told apart; the list's gear visuals are shown as they come.
        let (stage, roster) = (Rc::clone(&self.stage), self.roster.clone());
        t.set(
            "ApplyCharacterToActor",
            lua.create_function(move |_, (index, actor): (usize, Value)| {
                let Some(ch) = index.checked_sub(1).and_then(|i| roster.get(i)) else { return Ok(()) };
                if let Some(actor) = stage::actor_arg(&actor) {
                    let visuals = Appearance::of(ch).visuals.into_iter().map(|v| {
                        (u32::from(v.slot), Dress { display: v.display, color_set: v.color_set, dye: v.dye })
                    });
                    stage.apply_character(actor, visuals, ch.bones.clone());
                }
                Ok(())
            })?,
        )?;
        t.set("ApplyCharacterToCostumeWindow", lua.create_function(|_, _: Variadic<Value>| Ok(()))?)?;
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

const ACCOUNT_ITEM_LIB: &str = r#"
local L = stub("AccountItemLib")
local function money(n) return { GetAmount = function() return n end, GetMoneyType = function() return 0 end } end
L.CodeEnumAccountCurrency = enum(PreGameLib.CodeEnumAccountCurrency)
L.CodeEnumRewardProperty = enum()
L.CodeEnumEntitlement = enum()
L.CodeEnumPremiumSystem = enum({ Hybrid = 1 })
L.GetPremiumTier = function() return 0 end
L.GetPremiumSystem = function() return 0 end
L.GetAccountCurrency = function() return money(0) end
L.GetPremiumCurrency = function() return money(0) end
L.GetAlternativeCurrency = function() return money(0) end
L.GetStaticRewardPropertyForTier = function() return { nValue = CHARACTER_SLOTS } end
L.GetAccountEntitlement = function() return nil end
L.GetEntitlementCount = function() return 0 end
L.GetPendingAccountItemGroups = function() return {} end
L.GetAccountItems = function() return {} end
return L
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
    rt: &mut LuaRuntime,
    roster: Vec<Character>,
    stage: Rc<Stage>,
    sound: SoundLib,
    actions: Rc<RefCell<Vec<PreGameAction>>>,
) -> mlua::Result<()> {
    let lua = rt.lua().clone();
    lua.globals().set("CHARACTER_SLOTS", CHARACTER_SLOTS)?;
    lua.load(format!("{ENUM_HELPER}\n_G.__openstar_enum = enum\n_G.__openstar_stub = stub"))
        .exec()?;
    let ids: Vec<u64> = roster.iter().map(|c| c.id).collect();
    let lib = CharacterScreenLib {
        roster,
        stage,
        actions: Rc::clone(&actions),
    };
    if let Err(e) = rt.register(lib) {
        log::warn!(target: "lua", "CharacterScreenLib: {e}");
    }
    if let Err(e) = rt.register(sound) {
        log::warn!(target: "lua", "Sound: {e}");
    }
    for (name, source) in [
        ("AccountItemLib", ACCOUNT_ITEM_LIB),
        ("StorefrontLib", STOREFRONT_LIB),
        ("AlienFxLib", ALIEN_FX_LIB),
    ] {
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
            if let Some(index) = args.get(5).and_then(|v| v.as_i64()) {
                if let Some(id) = usize::try_from(index - 1).ok().and_then(|i| ids.get(i)) {
                    actions.borrow_mut().push(PreGameAction::SelectCharacter(*id));
                }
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

/// Send the roster to the addons (`CharacterList`).
pub fn fire_character_list(rt: &LuaRuntime, roster: &[Character]) {
    let lua = rt.lua();
    let build = || -> mlua::Result<Table> {
        let list = lua.create_table()?;
        for (i, c) in roster.iter().enumerate() {
            let t = lua.create_table()?;
            t.set("strName", c.name.as_str())?;
            t.set("nLevel", c.level)?;
            t.set("idRace", c.race)?;
            t.set("idGender", c.sex)?;
            t.set("idClass", c.class)?;
            t.set("idFaction", c.faction)?;
            t.set("idPath", c.path)?;
            // PROVISIONAL: the zone name needs the WorldZone table.
            t.set("strZone", "")?;
            t.set("fLastLoggedOutDays", c.last_logged_out_days)?;
            t.set("bRequiresRename", c.requires_rename)?;
            t.set("bDisabled", c.is_locked)?;
            list.set(i + 1, t)?;
        }
        Ok(list)
    };
    match build() {
        Ok(list) => {
            if let Err(e) = rt.fire_event(
                "CharacterList",
                (CHARACTER_SLOTS, list, Value::Nil, 0),
            ) {
                log::warn!(target: "lua", "CharacterList: {e}");
            }
        }
        Err(e) => log::warn!(target: "lua", "CharacterList: {e}"),
    }
}
