//! `LiveEventsLib.GetBonusLiveEventList` (`FUN_1406f37f0`) with no started live event.

use openstar_lua::{LiveEventsLib, LuaRuntime};

#[test]
fn no_bonus_events_without_live_events() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(LiveEventsLib).unwrap();
    let v = rt
        .eval("t", "local L = require 'LiveEventsLib' local t = L.GetBonusLiveEventList() return type(t), #t")
        .unwrap();
    assert_eq!(format!("{v:?}"), "MultiValue([String(\"table\"), Integer(0)])");
}
