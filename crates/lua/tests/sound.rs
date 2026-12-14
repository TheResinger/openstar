//! `Sound.Play` / `Sound.PlayFile` queue requests for the host.

use openstar_lua::{LuaRuntime, SoundLib, SoundRequest};

#[test]
fn plays_are_queued_in_order() {
    let sound = SoundLib::default();
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(sound.clone()).unwrap();
    rt.eval("t", "Sound.Play(184) Sound.Play('7') Sound.PlayFile('Sounds/Ping.wem') Sound.Play()").unwrap();
    assert_eq!(
        sound.drain(),
        [
            SoundRequest::UiContext(184),
            SoundRequest::UiContext(7),
            SoundRequest::File("Sounds/Ping.wem".into()),
            SoundRequest::UiContext(0)
        ]
    );
    assert!(sound.drain().is_empty());
    // PlayFile needs a string (luaL_checklstring).
    assert!(rt.eval("t", "Sound.PlayFile({})").is_err());
}
