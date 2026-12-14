//! `GameLib.SetSharedChallengePreference` sends 0x012B.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::SetPlayerPreferenceOption;
use openstar_lua::{ClientRequest, GameInfo, GameLib, LuaRuntime, Units};

#[test]
fn shared_challenge_preference_is_sent() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt.eval("t", "return select('#', require('GameLib').SetSharedChallengePreference(2))").unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([Integer(0)])");
    let sent: Vec<_> = units.drain_requests();
    assert!(matches!(
        sent.as_slice(),
        [ClientRequest::PlayerPreference(SetPlayerPreferenceOption { option_type: 1, value: 2 })]
    ));
}
