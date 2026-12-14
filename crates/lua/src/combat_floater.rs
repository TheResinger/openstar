//! `CombatFloater` (preloaded, `FUN_140752690`): the floating combat text and particle effects the FloatText addon
//! shows over units, its digit and backer sprite registries, and the floater enums.
//!
//! Nothing draws floaters yet. The natives read their arguments as the client does and record the requests in a
//! [`Floaters`] queue for a renderer to drain. The enums are all set one by one in `FUN_140752690`.

use std::cell::RefCell;
use std::ffi::c_void;
use std::rc::Rc;

use mlua::{LightUserData, Lua, MultiValue, Table, Value};

use crate::apollo::set_enum;
use crate::module::ApiModule;
use crate::unit::{units, LuaUnit};

type Enum = (&'static str, &'static [(&'static str, i64)]);

/// The enums `FUN_140752690` sets on `CombatFloater`.
const ENUMS: &[Enum] = &[
    (
        "CodeEnumFloaterLocation",
        &[("Top", 1), ("Head", 15), ("Chest", 14), ("Back", 4), ("Bottom", 9)],
    ),
    (
        "CodeEnumFloaterCollisionMode",
        &[("IgnoreCollision", 2), ("Horizontal", 0), ("Vertical", 1)],
    ),
    (
        "CodeEnumFloaterEffect",
        &[
            ("Flames", 0),
            ("BluishWhite", 1),
            ("Sparks", 2),
            ("Spiral", 3),
            ("Cloud", 4),
            ("Splotches", 5),
            ("SlashBlood", 6),
            ("Impact", 7),
            ("SplatBlood", 8),
            ("Helix", 9),
            ("ShadowFire", 10),
            ("Cold", 11),
            ("Stars", 12),
        ],
    ),
    (
        "CodeEnumExpReason",
        &[
            ("Invalid", -1),
            ("Load", 0),
            ("Cheat", 1),
            ("KillCreature", 2),
            ("Quest", 3),
            ("ClusterBonus", 4),
            ("Spell", 5),
            ("Exploration", 6),
            ("QuestEpisodeCompletion", 7),
            ("PathMission", 8),
            ("PathEpisode", 9),
            ("KillPerformance", 10),
            ("MultiKill", 11),
            ("KillingSpree", 12),
            ("TelegraphInterrupt", 13),
            ("TelegraphEvade", 14),
            ("Momentum", 15),
            ("Rested", 16),
            ("PublicEvent", 17),
            ("PeriodicQuest", 18),
        ],
    ),
    (
        "CodeEnumCombatMomentum",
        &[
            ("Impulse", 23),
            ("KillingPerformance", 24),
            ("KillChain", 25),
            ("Evade", 26),
            ("Interrupt", 27),
            ("CCBreak", 28),
        ],
    ),
    (
        "CodeEnumCCStateApplyRulesResult",
        &[
            ("Ok", 0),
            ("InvalidCCState", 1),
            ("NoTargetSpecified", 2),
            ("Target_Immune", 3),
            ("Target_InfiniteInterruptArmor", 4),
            ("Target_InterruptArmorReduced", 5),
            ("Target_InterruptArmorBlocked", 6),
            ("Stacking_DoesNotStack", 7),
            ("Stacking_ShorterDuration", 8),
            ("DiminishingReturns_TriggerCap", 9),
        ],
    ),
];

/// The models `ShowParticleEffect` plays, indexed by `CodeEnumFloaterEffect` (the pointer table at `0x140b4bc10`).
pub const PARTICLE_MODELS: [&str; 13] = [
    "Art\\FX\\Model\\Cast\\Fire_Flame_OGE\\Fire_Flame_OGE.m3",
    "Art\\FX\\Model\\OT\\DOT_Frost_BLU\\DOT_Frost_BLU.m3",
    "Art\\FX\\Model\\Impacts\\Dual_Shock_YLW\\Dual_Shock_YLW.m3",
    "Art\\FX\\Model\\Impacts\\Dual_Wave_TRQ\\Dual_Wave_TRQ.m3",
    "Art\\FX\\Model\\OT\\Buff_Smoke_RED\\Buff_Smoke_RED_14.m3",
    "Art\\FX\\Model\\Cast\\Dot_Ball_PPL\\Dot_Ball_PPL.m3",
    "Art\\FX\\Blood\\Red\\Impacts\\Slash\\Slash_14.m3",
    "Art\\FX\\Model\\Impacts\\Generic_Hit_WTE\\Generic_Hit_WTE.m3",
    "Art\\FX\\Blood\\Red\\Impacts\\Slash_Spray\\Slash_Spray.m3",
    "Art\\FX\\Model\\Cast\\Waves_XZ_BLU\\Waves_XZ_BLU.m3",
    "Art\\FX\\OT\\Shadow_Fire_PPL\\Shadow_Fire_PPL.m3",
    "Art\\FX\\Model\\Impacts\\Cold_Impact_BLU\\Cold_Impact_BLU.m3",
    "Art\\FX\\Model\\Cast\\Magic_Ball\\Magic_Ball.m3",
];

/// One keyframe of a text floater (`FUN_140750220`). Times are in milliseconds. A `None` is a key the table did not
/// set; the client keeps a flag for each.
#[derive(Clone, Debug, PartialEq)]
pub struct FloaterFrame {
    /// `fTime` × 1000.
    pub time_ms: i32,
    /// `fScale` (1 when unset).
    pub scale: Option<f32>,
    /// `nColor` as ARGB with alpha 0xFF (the client adds `-0x1000000`).
    pub color: Option<u32>,
    /// `fAlpha` (1 when unset).
    pub alpha: Option<f32>,
    pub rotation: Option<f32>,
    /// `[min, max]` from `fVelocityDirection` ± `fVelocityDirectionRange` / 2. The client keeps one flag for all
    /// four velocity and acceleration ranges: [`FloaterFrame::motion`].
    pub velocity_direction: [f32; 2],
    pub velocity_magnitude: [f32; 2],
    pub acceleration_direction: [f32; 2],
    pub acceleration_magnitude: [f32; 2],
    /// Any of the velocity or acceleration keys was set.
    pub motion: bool,
}

impl Default for FloaterFrame {
    fn default() -> FloaterFrame {
        FloaterFrame {
            time_ms: 0,
            scale: None,
            color: None,
            alpha: None,
            rotation: None,
            velocity_direction: [0.0; 2],
            velocity_magnitude: [0.0; 2],
            acceleration_direction: [0.0; 2],
            acceleration_magnitude: [0.0; 2],
            motion: false,
        }
    }
}

/// A `ShowTextFloater` request (`FUN_140750ce0`), its option table read as the client reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct TextFloater {
    /// What the call returned to Lua (a light userdata holding this number).
    pub handle: u64,
    pub unit: u32,
    pub text: String,
    /// `nColor` with alpha 0xFF, or 0 when unset.
    pub color: u32,
    /// `arFrames[1..]`, or, without `arFrames`, the option table itself read as one frame.
    pub frames: Vec<FloaterFrame>,
    /// `nDuration` / `fDuration`, the fades and `n/fEndHoldDuration`, in milliseconds. The client reads them only
    /// without `arFrames`, and turns them into extra keyframes (`FUN_140750940`, `FUN_140750a60`,
    /// `FUN_140750bb0`); **PROVISIONAL**: those frames are not built here.
    pub duration_ms: i32,
    pub fade_in_ms: i32,
    pub fade_out_ms: i32,
    pub end_hold_ms: i32,
    /// `strFontFace`, at most 31 characters (a 32-wide-char buffer).
    pub font_face: Option<String>,
    pub spin_around_radius: Option<f32>,
    pub vibrate: f32,
    pub collision_mode: i32,
    /// `fExpandCollisionBoxWidth` / `Height`; 0 becomes 1.
    pub expand_collision_box: [f32; 2],
    /// `eLocation`, `CodeEnumFloaterLocation.Bottom` (9) when unset.
    pub location: i32,
    pub offset_direction: f32,
    pub offset: f32,
    /// `iUseDigitSpriteSet`: an index [`Floaters::digit_sprite_sets`] returned.
    pub digit_sprite_set: Option<i32>,
    pub digit_sprite_spacing: i32,
    /// `iUseBGSprite`: an index `AddTextBGSprite` returned.
    pub bg_sprite: Option<i32>,
    pub bg_sprite_margin: i32,
    /// `nBGSpriteColor` (0xFFFFFF when unset) plus `round(fBGSpriteAlpha × 255) << 24` (alpha 1 when unset).
    pub bg_sprite_color: u32,
    pub use_screen_pos: bool,
    pub show_on_top: bool,
    pub delay: i32,
    pub reposition: bool,
}

/// A `ShowParticleEffect` request (`FUN_140751fa0`).
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleEffect {
    /// The unit argument, or the player's unit when the client does not know it.
    pub unit: u32,
    /// The [`PARTICLE_MODELS`] entry `eEffect` picks; `None` when unset or out of range.
    pub model: Option<&'static str>,
    pub duration_ms: i32,
    pub location: i32,
}

/// The floater state the `CombatFloater` natives keep and the requests they queue.
#[derive(Debug)]
pub struct Floaters {
    state: RefCell<FloaterState>,
}

#[derive(Debug)]
struct FloaterState {
    next_handle: u64,
    text: Vec<TextFloater>,
    particles: Vec<ParticleEffect>,
    hides: Vec<u32>,
    digit_sprite_sets: Vec<String>,
    bg_sprites: Vec<String>,
    max_count: i32,
    max_per_unit: i32,
}

impl Default for Floaters {
    fn default() -> Floaters {
        Floaters {
            state: RefCell::new(FloaterState {
                next_handle: 1,
                text: Vec::new(),
                particles: Vec::new(),
                hides: Vec::new(),
                digit_sprite_sets: Vec::new(),
                bg_sprites: Vec::new(),
                // The initial values of `DAT_140c1e6c4` and `DAT_140c1e6a4`.
                max_count: 500,
                max_per_unit: 5,
            }),
        }
    }
}

impl Floaters {
    /// The text floaters shown since the last call.
    pub fn drain_text(&self) -> Vec<TextFloater> {
        std::mem::take(&mut self.state.borrow_mut().text)
    }

    /// The particle effects shown since the last call.
    pub fn drain_particles(&self) -> Vec<ParticleEffect> {
        std::mem::take(&mut self.state.borrow_mut().particles)
    }

    /// The units `HideTextFloater` was called for since the last call.
    pub fn drain_hides(&self) -> Vec<u32> {
        std::mem::take(&mut self.state.borrow_mut().hides)
    }

    /// The sprite names `AddDigitSpriteSet` registered, by the index it returned.
    pub fn digit_sprite_sets(&self) -> Vec<String> {
        self.state.borrow().digit_sprite_sets.clone()
    }

    /// The sprite names `AddTextBGSprite` registered, by the index it returned.
    pub fn bg_sprites(&self) -> Vec<String> {
        self.state.borrow().bg_sprites.clone()
    }

    /// `SetMaxFloaterCount` (500 until set).
    pub fn max_count(&self) -> i32 {
        self.state.borrow().max_count
    }

    /// `SetMaxFloaterPerUnitCount` (5 until set).
    pub fn max_per_unit(&self) -> i32 {
        self.state.borrow().max_per_unit
    }
}

/// `CombatFloater`. The requests land in [`CombatFloaterLib::floaters`].
#[derive(Default)]
pub struct CombatFloaterLib {
    floaters: Rc<Floaters>,
}

impl CombatFloaterLib {
    pub fn new() -> CombatFloaterLib {
        CombatFloaterLib::default()
    }

    /// The queue the natives fill, shared with the library.
    pub fn floaters(&self) -> Rc<Floaters> {
        Rc::clone(&self.floaters)
    }
}

impl ApiModule for CombatFloaterLib {
    fn name(&self) -> &'static str {
        "CombatFloater"
    }

    /// `CombatFloater` is among the libraries `FUN_14050b520` puts in `package.preload`.
    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;

        // FUN_140750ce0: `ShowTextFloater(unit, text, tOptions)`. Returns nil when the client does not know the
        // unit, otherwise a light userdata naming the floater.
        let f = Rc::clone(&self.floaters);
        t.set(
            "ShowTextFloater",
            lua.create_function(move |lua, args: MultiValue| {
                let Some(unit) = args.front().and_then(|v| known_unit(lua, v)) else { return Ok(Value::Nil) };
                let text = floater_text(args.get(1), args.get(2))?;
                let options = match args.get(2) {
                    Some(Value::Table(t)) => Some(t.clone()),
                    _ => None,
                };
                let mut state = f.state.borrow_mut();
                let handle = state.next_handle;
                state.next_handle += 1;
                let floater = read_text_floater(options.as_ref(), handle, unit, text)?;
                state.text.push(floater);
                Ok(Value::LightUserData(LightUserData(handle as usize as *mut c_void)))
            })?,
        )?;

        // FUN_140751f40: `HideTextFloater(unit)` calls the unit's floater component (vfunc 0xa8 with 0) when the
        // client knows the unit. Returns nothing.
        let f = Rc::clone(&self.floaters);
        t.set(
            "HideTextFloater",
            lua.create_function(move |lua, args: MultiValue| {
                if let Some(unit) = args.front().and_then(|v| known_unit(lua, v)) {
                    f.state.borrow_mut().hides.push(unit);
                }
                Ok(())
            })?,
        )?;

        // FUN_140751fa0: `ShowParticleEffect(unit, tOptions)` plays one of the `PARTICLE_MODELS` on the unit, or on
        // the player when the unit is unknown. Returns nothing.
        let f = Rc::clone(&self.floaters);
        t.set(
            "ShowParticleEffect",
            lua.create_function(move |lua, args: MultiValue| {
                let store = units(lua);
                let unit = args
                    .front()
                    .and_then(|v| known_unit(lua, v))
                    .or_else(|| store.as_ref().and_then(|u| u.player()));
                let Some(unit) = unit else { return Ok(()) };
                let mut effect = ParticleEffect { unit, model: None, duration_ms: 0, location: 0 };
                if let Some(Value::Table(o)) = args.get(1) {
                    if let Some(v) = field(o, "eEffect")? {
                        effect.model = usize::try_from(to_int(&v)).ok().and_then(|i| PARTICLE_MODELS.get(i).copied());
                    }
                    if let Some(v) = field(o, "nDuration")? {
                        effect.duration_ms = to_int(&v);
                    }
                    if let Some(v) = field(o, "fDuration")? {
                        effect.duration_ms = seconds_to_ms(&v);
                    }
                    if let Some(v) = field(o, "eLocation")? {
                        effect.location = to_int(&v);
                    }
                }
                f.state.borrow_mut().particles.push(effect);
                Ok(())
            })?,
        )?;

        // FUN_1407523f0 → FUN_1403f6f80: the index of the digit sprite set with that name, added at the end when
        // new.
        let f = Rc::clone(&self.floaters);
        t.set(
            "AddDigitSpriteSet",
            lua.create_function(move |_, name: Option<String>| {
                let name = name.unwrap_or_default();
                let sets = &mut f.state.borrow_mut().digit_sprite_sets;
                let index = match sets.iter().position(|s| *s == name) {
                    Some(i) => i,
                    None => {
                        sets.push(name);
                        sets.len() - 1
                    }
                };
                Ok(index as i64)
            })?,
        )?;

        // FUN_140752460 → FUN_1403f6830: adds the sprite (no de-duplication) and returns its index, or -1 when the
        // sprite is not loaded. **PROVISIONAL**: the sprite lookup (`FUN_140108e80`) is not checked here, so every
        // name is accepted.
        let f = Rc::clone(&self.floaters);
        t.set(
            "AddTextBGSprite",
            lua.create_function(move |_, name: Option<String>| {
                let sprites = &mut f.state.borrow_mut().bg_sprites;
                sprites.push(name.unwrap_or_default());
                Ok(sprites.len() as i64 - 1)
            })?,
        )?;

        // FUN_140752650 / FUN_140752670: set `DAT_140c1e6c4` / `DAT_140c1e6a4`. Return nothing.
        let f = Rc::clone(&self.floaters);
        t.set(
            "SetMaxFloaterCount",
            lua.create_function(move |_, args: MultiValue| {
                f.state.borrow_mut().max_count = args.front().map_or(0, to_int);
                Ok(())
            })?,
        )?;
        let f = Rc::clone(&self.floaters);
        t.set(
            "SetMaxFloaterPerUnitCount",
            lua.create_function(move |_, args: MultiValue| {
                f.state.borrow_mut().max_per_unit = args.front().map_or(0, to_int);
                Ok(())
            })?,
        )?;

        // `TestTextFloater` (FUN_140752500) is left out: it fires `DamageOrHealingDone` from the player at every
        // unit that passes two checks of its object (vfunc 0x350 with 1 and 0xE) not yet identified.

        for (name, values) in ENUMS {
            set_enum(lua, &t, name, values)?;
        }
        Ok(t)
    }
}

/// The text `ShowTextFloater` shows. A number is formatted with the third argument: `"%d"`, `"(%d)"` when the
/// number is 0 and the third is not, `"%d (%d)"` when both are or neither is 0. Anything else is `tostring`'d, or
/// empty.
fn floater_text(text: Option<&Value>, extra: Option<&Value>) -> mlua::Result<String> {
    Ok(match text {
        Some(v @ (Value::Integer(_) | Value::Number(_))) => {
            let a = to_int(v);
            let b = extra.map_or(0, to_int);
            match (a, b) {
                (0, b) if b != 0 => format!("({b})"),
                (a, 0) if a != 0 => a.to_string(),
                (a, b) => format!("{a} ({b})"),
            }
        }
        Some(Value::String(s)) => s.to_str()?.to_string(),
        _ => String::new(),
    })
}

/// Reads `tOptions` as `FUN_140750ce0` does.
fn read_text_floater(o: Option<&Table>, handle: u64, unit: u32, text: String) -> mlua::Result<TextFloater> {
    let mut f = TextFloater {
        handle,
        unit,
        text,
        color: 0,
        frames: Vec::new(),
        duration_ms: 0,
        fade_in_ms: 0,
        fade_out_ms: 0,
        end_hold_ms: 0,
        font_face: None,
        spin_around_radius: None,
        vibrate: 0.0,
        collision_mode: 0,
        expand_collision_box: [1.0, 1.0],
        location: 9,
        offset_direction: 0.0,
        offset: 0.0,
        digit_sprite_set: None,
        digit_sprite_spacing: 0,
        bg_sprite: None,
        bg_sprite_margin: 0,
        bg_sprite_color: 0x00FF_FFFF,
        use_screen_pos: false,
        show_on_top: false,
        delay: 0,
        reposition: false,
    };
    let Some(o) = o else {
        // No table to read: the defaults, and the alpha the client adds with `fBGSpriteAlpha` at 1.
        f.frames.push(FloaterFrame::default());
        f.bg_sprite_color = f.bg_sprite_color.wrapping_add(255 << 24);
        return Ok(f);
    };
    if let Some(v) = field(o, "nColor")? {
        f.color = argb(to_int(&v));
    }
    if let Some(Value::Table(frames)) = field(o, "arFrames")? {
        for i in 1.. {
            match frames.raw_get::<Value>(i)? {
                Value::Nil => break,
                Value::Table(frame) => f.frames.push(read_frame(&frame)?),
                // `FUN_140750220` on a non-table reads no keys.
                _ => f.frames.push(FloaterFrame::default()),
            }
        }
    }
    if f.frames.is_empty() {
        f.frames.push(read_frame(o)?);
        for (n_key, f_key, out) in [
            ("nDuration", "fDuration", &mut f.duration_ms),
            ("nFadeInDuration", "fFadeInDuration", &mut f.fade_in_ms),
            ("nFadeOutDuration", "fFadeOutDuration", &mut f.fade_out_ms),
            ("nEndHoldDuration", "fEndHoldDuration", &mut f.end_hold_ms),
        ] {
            if let Some(v) = field(o, n_key)? {
                *out = to_int(&v);
            }
            if let Some(v) = field(o, f_key)? {
                *out = seconds_to_ms(&v);
            }
        }
    }
    if let Some(v) = field(o, "strFontFace")? {
        let face = match v {
            Value::String(s) => s.to_str()?.to_string(),
            Value::Integer(_) | Value::Number(_) => format_number(to_num(&v)),
            _ => String::new(),
        };
        f.font_face = Some(face.chars().take(31).collect());
    }
    if let Some(v) = field(o, "fSpinAroundRadius")? {
        f.spin_around_radius = Some(to_num(&v) as f32);
    }
    if let Some(v) = field(o, "fVibrate")? {
        f.vibrate = to_num(&v) as f32;
    }
    if let Some(v) = field(o, "eCollisionMode")? {
        f.collision_mode = to_int(&v);
    }
    for (key, out) in [
        ("fExpandCollisionBoxWidth", 0),
        ("fExpandCollisionBoxHeight", 1),
    ] {
        let value = field(o, key)?.map_or(0.0, |v| to_num(&v) as f32);
        f.expand_collision_box[out] = if value == 0.0 { 1.0 } else { value };
    }
    if let Some(v) = field(o, "eLocation")? {
        f.location = to_int(&v);
    }
    if let Some(v) = field(o, "fOffsetDirection")? {
        f.offset_direction = to_num(&v) as f32;
    }
    if let Some(v) = field(o, "fOffset")? {
        f.offset = to_num(&v) as f32;
    }
    if let Some(v) = field(o, "iUseDigitSpriteSet")? {
        f.digit_sprite_set = Some(to_int(&v));
    }
    if let Some(v) = field(o, "nDigitSpriteSpacing")? {
        f.digit_sprite_spacing = to_int(&v);
    }
    if let Some(v) = field(o, "iUseBGSprite")? {
        f.bg_sprite = Some(to_int(&v));
    }
    if let Some(v) = field(o, "nBGSpriteMargin")? {
        f.bg_sprite_margin = to_int(&v);
    }
    if let Some(v) = field(o, "nBGSpriteColor")? {
        f.bg_sprite_color = to_int(&v) as u32;
    }
    let alpha = field(o, "fBGSpriteAlpha")?.map_or(1.0, |v| to_num(&v) as f32);
    let alpha = (alpha * 255.0 + 0.5).floor() as f64;
    f.bg_sprite_color = f.bg_sprite_color.wrapping_add((alpha * 16_777_216.0) as i64 as u32);
    f.use_screen_pos = truthy(&o.get::<Value>("bUseScreenPos")?);
    f.show_on_top = truthy(&o.get::<Value>("bShowOnTop")?);
    if let Some(v) = field(o, "nDelay")? {
        f.delay = to_int(&v);
    }
    f.reposition = truthy(&o.get::<Value>("bReposition")?);
    Ok(f)
}

/// One keyframe, as `FUN_140750220` reads it.
fn read_frame(t: &Table) -> mlua::Result<FloaterFrame> {
    let mut f = FloaterFrame::default();
    if let Some(v) = field(t, "fTime")? {
        f.time_ms = seconds_to_ms(&v);
    }
    if let Some(v) = field(t, "fScale")? {
        f.scale = Some(to_num(&v) as f32);
    }
    if let Some(v) = field(t, "nColor")? {
        f.color = Some(argb(to_int(&v)));
    }
    if let Some(v) = field(t, "fAlpha")? {
        f.alpha = Some(to_num(&v) as f32);
    }
    if let Some(v) = field(t, "fRotation")? {
        f.rotation = Some(to_num(&v) as f32);
    }
    for (key, out) in [
        ("fVelocityDirection", &mut f.velocity_direction),
        ("fVelocityMagnitude", &mut f.velocity_magnitude),
        ("fAccelerationDirection", &mut f.acceleration_direction),
        ("fAccelerationMagnitude", &mut f.acceleration_magnitude),
    ] {
        if let Some(v) = field(t, key)? {
            let x = to_num(&v) as f32;
            *out = [x, x];
            f.motion = true;
        }
        if let Some(v) = field(t, &format!("{key}Range"))? {
            let half = to_num(&v) as f32 * 0.5;
            // Widened about the value: the lower end -= half, the upper += half.
            *out = [out[0] - half, out[1] + half];
            f.motion = true;
        }
    }
    Ok(f)
}

/// The value at `key` unless it is nil.
fn field(t: &Table, key: &str) -> mlua::Result<Option<Value>> {
    Ok(match t.get::<Value>(key)? {
        Value::Nil => None,
        v => Some(v),
    })
}

/// `lua_tonumber`: numbers and numeric strings, 0 for anything else.
fn to_num(v: &Value) -> f64 {
    match v {
        Value::Integer(n) => *n as f64,
        Value::Number(n) => *n,
        Value::String(s) => s.to_str().ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0.0),
        _ => 0.0,
    }
}

/// `lua_tointeger` into the client's `int`: truncated toward zero.
fn to_int(v: &Value) -> i32 {
    to_num(v) as i64 as i32
}

/// An `f…` key in seconds as the client's whole milliseconds (`(int)(float × 1000)`).
fn seconds_to_ms(v: &Value) -> i32 {
    (to_num(v) as f32 * 1000.0) as i32
}

/// An `nColor` as the client stores it: plus `-0x1000000`, which sets the alpha of an RGB value to 0xFF.
fn argb(n: i32) -> u32 {
    n.wrapping_sub(0x0100_0000) as u32
}

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false))
}

/// A number as Lua 5.1's `tostring` writes it (`%.14g`), for the rare number given as a font face.
fn format_number(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// The id of a `Unit` argument the client still has (`FUN_1406622c0` then `FUN_1403d90d0`).
fn known_unit(lua: &Lua, v: &Value) -> Option<u32> {
    let Value::UserData(ud) = v else { return None };
    let id = ud.borrow::<LuaUnit>().ok()?.0;
    units(lua)?.get(id).map(|_| id)
}
