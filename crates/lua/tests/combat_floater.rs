//! The `CombatFloater` library: the enums, the sprite registries and the floater requests it queues.

use std::rc::Rc;

use openstar_lua::combat_floater::{Floaters, PARTICLE_MODELS};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{CombatFloaterLib, LuaRuntime, LuaUnit, UnitState, Units};

fn runtime() -> (LuaRuntime, Rc<Floaters>) {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    units.insert(7, UnitState::default());
    units.insert(8, UnitState::default());
    units.set_player(Some(8));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    let lib = CombatFloaterLib::new();
    let floaters = lib.floaters();
    rt.register(lib).unwrap();
    rt.lua().globals().set("u", LuaUnit(7)).unwrap();
    rt.lua().globals().set("gone", LuaUnit(99)).unwrap();
    (rt, floaters)
}

fn eval(rt: &LuaRuntime, code: &str) -> Vec<String> {
    rt.eval("t", code).unwrap().iter().map(|v| format!("{v:?}")).collect()
}

#[test]
fn combat_floater_is_preloaded_with_the_clients_enums() {
    let (rt, _) = runtime();
    assert_eq!(
        eval(
            &rt,
            "assert(CombatFloater == nil) require 'CombatFloater' local c = CombatFloater \
             return c.CodeEnumFloaterLocation.Head, c.CodeEnumFloaterCollisionMode.IgnoreCollision, \
             c.CodeEnumFloaterEffect.Stars, c.CodeEnumExpReason.Invalid, c.CodeEnumCombatMomentum.CCBreak, \
             c.CodeEnumCCStateApplyRulesResult.DiminishingReturns_TriggerCap"
        ),
        ["Integer(15)", "Integer(2)", "Integer(12)", "Integer(-1)", "Integer(28)", "Integer(9)"]
    );
}

#[test]
fn sprite_sets_and_limits() {
    let (rt, floaters) = runtime();
    assert_eq!((floaters.max_count(), floaters.max_per_unit()), (500, 5));
    assert_eq!(
        eval(
            &rt,
            "require 'CombatFloater' local c = CombatFloater \
             c.SetMaxFloaterCount(400) c.SetMaxFloaterPerUnitCount(30) \
             return c.AddDigitSpriteSet('sprA'), c.AddDigitSpriteSet('sprB'), c.AddDigitSpriteSet('sprA'), \
             c.AddTextBGSprite('bgA'), c.AddTextBGSprite('bgA')"
        ),
        ["Integer(0)", "Integer(1)", "Integer(0)", "Integer(0)", "Integer(1)"]
    );
    assert_eq!((floaters.max_count(), floaters.max_per_unit()), (400, 30));
    assert_eq!(floaters.digit_sprite_sets(), ["sprA", "sprB"]);
    assert_eq!(floaters.bg_sprites(), ["bgA", "bgA"]);
}

#[test]
fn show_text_floater_reads_the_options() {
    let (rt, floaters) = runtime();
    assert_eq!(
        eval(
            &rt,
            "require 'CombatFloater' local c = CombatFloater \
             local h = c.ShowTextFloater(u, 'Dodge', { nColor = 0x00ff00, fDuration = 1.5, fFadeOutDuration = 0.25, \
                 eLocation = c.CodeEnumFloaterLocation.Head, fOffset = 2, bShowOnTop = true, fBGSpriteAlpha = 0.5, \
                 iUseBGSprite = 3, fAlpha = 0.8, fVelocityDirection = 90, fVelocityDirectionRange = 20, \
                 bUseScreenPos = false }) \
             return type(h), c.ShowTextFloater(gone, 'x', {})"
        ),
        ["String(\"userdata\")", "Nil"]
    );
    let shown = floaters.drain_text();
    assert_eq!(shown.len(), 1);
    let f = &shown[0];
    assert_eq!((f.unit, f.text.as_str()), (7, "Dodge"));
    assert_eq!(f.color, 0xFF00_FF00);
    assert_eq!((f.duration_ms, f.fade_out_ms, f.fade_in_ms), (1500, 250, 0));
    assert_eq!((f.location, f.offset, f.show_on_top, f.use_screen_pos), (15, 2.0, true, false));
    assert_eq!((f.bg_sprite, f.bg_sprite_color), (Some(3), 0x80FF_FFFF));
    assert_eq!(f.expand_collision_box, [1.0, 1.0]);
    // Without `arFrames` the option table is the one frame.
    assert_eq!(f.frames.len(), 1);
    assert_eq!(f.frames[0].alpha, Some(0.8));
    assert_eq!(f.frames[0].velocity_direction, [80.0, 100.0]);
    assert!(floaters.drain_text().is_empty());
}

#[test]
fn show_text_floater_frames_and_numbers() {
    let (rt, floaters) = runtime();
    rt.eval(
        "t",
        "require 'CombatFloater' local c = CombatFloater \
         c.ShowTextFloater(u, 120, { fDuration = 2, arFrames = { { fTime = 0, fScale = 1.5 }, \
             { fTime = 0.3, nColor = 0xff0000, fAlpha = 0 } } }) \
         c.ShowTextFloater(u, 0, {}) c.ShowTextFloater(u, nil)",
    )
    .unwrap();
    let shown = floaters.drain_text();
    let texts: Vec<_> = shown.iter().map(|f| f.text.as_str()).collect();
    assert_eq!(texts, ["120", "0 (0)", ""]);
    // With `arFrames` the durations are not read.
    assert_eq!(shown[0].duration_ms, 0);
    assert_eq!(shown[0].frames.len(), 2);
    assert_eq!(shown[0].frames[0].scale, Some(1.5));
    assert_eq!((shown[0].frames[1].time_ms, shown[0].frames[1].color), (300, Some(0xFFFF_0000)));
    assert!(shown[1].handle < shown[2].handle);
}

#[test]
fn damage_has_its_options_after_the_shields_part() {
    let (rt, floaters) = runtime();
    // As FloatText:OnDamageOrHealing calls it.
    rt.eval(
        "t",
        "require 'CombatFloater' local c = CombatFloater \
         c.ShowTextFloater(u, 120, 30, { eLocation = 14 }) c.ShowTextFloater(u, 120, nil, { eLocation = 14 }) \
         c.ShowTextFloater(u, 'text', nil, { eLocation = 14 })",
    )
    .unwrap();
    let shown = floaters.drain_text();
    let read: Vec<_> = shown.iter().map(|f| (f.text.as_str(), f.location)).collect();
    assert_eq!(read, [("120 (30)", 14), ("120", 14), ("text", 9)]);
}

#[test]
fn hiding_a_unit_takes_back_what_was_asked_before() {
    let (rt, floaters) = runtime();
    rt.eval(
        "t",
        "require 'CombatFloater' local c = CombatFloater \
         c.ShowTextFloater(u, 'before', {}) c.HideTextFloater(u) c.ShowTextFloater(u, 'after', {})",
    )
    .unwrap();
    assert_eq!(floaters.drain_text().iter().map(|f| f.text.as_str()).collect::<Vec<_>>(), ["after"]);
    assert_eq!(floaters.drain_hides(), [7]);
    rt.eval("t", "CombatFloater.ShowTextFloater(u, 'x', {}) CombatFloater.HideTextFloater(u)").unwrap();
    floaters.discard();
    assert!(floaters.drain_text().is_empty() && floaters.drain_hides().is_empty());
}

#[test]
fn hiding_what_show_returned_takes_that_floater_alone() {
    let (rt, floaters) = runtime();
    rt.eval(
        "t",
        "require 'CombatFloater' local c = CombatFloater \
         local first = c.ShowTextFloater(u, 'first', {}) c.ShowTextFloater(u, 'second', {}) c.HideTextFloater(first)",
    )
    .unwrap();
    let text = floaters.drain_text();
    assert_eq!(text.iter().map(|f| f.text.as_str()).collect::<Vec<_>>(), ["second"]);
    // The one hidden is named for a host that already shows it; no unit's floaters go.
    assert_eq!(floaters.drain_hidden().len(), 1);
    assert!(floaters.drain_hides().is_empty());
}

#[test]
fn particles_and_hides() {
    let (rt, floaters) = runtime();
    rt.eval(
        "t",
        "require 'CombatFloater' local c = CombatFloater \
         c.ShowParticleEffect(u, { eEffect = c.CodeEnumFloaterEffect.Cold, fDuration = 0.5, eLocation = 14 }) \
         c.ShowParticleEffect(gone, { eEffect = 40 }) \
         c.HideTextFloater(u) c.HideTextFloater(gone)",
    )
    .unwrap();
    let p = floaters.drain_particles();
    assert_eq!(p.len(), 2);
    assert_eq!((p[0].unit, p[0].model, p[0].duration_ms, p[0].location), (7, Some(PARTICLE_MODELS[11]), 500, 14));
    // An unknown unit plays on the player; an out-of-range effect has no model.
    assert_eq!((p[1].unit, p[1].model), (8, None));
    assert_eq!(floaters.drain_hides(), [7]);
}
