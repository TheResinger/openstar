//! `GameLib.GetTextTypeMaxLength` from the word filter's length table.

use std::rc::Rc;

use openstar_lua::openstar_rules::Formulas;
use openstar_lua::{GameInfo, GameLib, LuaRuntime, Units};

#[test]
fn max_lengths_by_type() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let v = rt
        .eval(
            "t",
            "local G = require 'GameLib' local E = G.CodeEnumUserText \
             return G.GetTextTypeMaxLength(E.CharacterName), G.GetTextTypeMaxLength(E.GuildName), \
               G.GetTextTypeMaxLength(E.Chat), G.GetTextTypeMaxLength(3), G.GetTextTypeMaxLength(27), \
               G.GetTextTypeMaxLength(28), select('#', G.GetTextTypeMaxLength(29)), select('#', G.GetTextTypeMaxLength(-1))",
        )
        .unwrap();
    // Type 27 without GameFormula row 1213: 500 000 - 1.
    assert_eq!(
        format!("{v:?}"),
        "MultiValue([Integer(30), Integer(25), Integer(499), Integer(0), Integer(499999), Integer(1023), Integer(0), Integer(0)])"
    );
}

#[test]
fn text_validity_by_type() {
    let units = Rc::new(Units::new(Formulas::from_rows([])));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units);
    rt.register(GameLib::new(Rc::new(GameInfo::default()))).unwrap();
    let check = |rt: &LuaRuntime, text: &str, kind: &str| -> bool {
        let bytes: Vec<String> = text.bytes().map(|b| b.to_string()).collect();
        let v = rt
            .eval(
                "t",
                &format!("local G = require 'GameLib' return G.IsTextValid(string.char({}), {kind})", bytes.join(",")),
            )
            .unwrap();
        v.into_iter().next().unwrap().as_boolean().unwrap()
    };
    // Type 0 (flags 0x506, 5..=30): one space, no double, leading or trailing space, a letter first.
    assert!(check(&rt, "Tessa Moon", "0"));
    assert!(!check(&rt, "TessaMoon", "0"));
    assert!(!check(&rt, "Tessa  Moon", "0"));
    assert!(!check(&rt, " Tessa Moon", "0"));
    assert!(!check(&rt, "Tessa Moon ", "0"));
    assert!(check(&rt, "Te Mo", "0"));
    assert!(!check(&rt, "T Mo", "0"));
    assert!(!check(&rt, "1essa Moon", "0"));
    assert!(!check(&rt, "Tessa Moon Star", "0"));
    // Type 25 (flags 0x116, 1..=28): letters only, a letter first, no spaces.
    assert!(check(&rt, "Tessa", "25"));
    assert!(!check(&rt, "Tess4", "25"));
    assert!(!check(&rt, "Tes sa", "25"));
    // Type 10 (flags 0x30, 1..=20): no spaces, letters and digits only.
    assert!(check(&rt, "Team42", "10"));
    assert!(!check(&rt, "Team-42", "10"));
    // Type 2 (flags 35, 3..=25): punctuation and spaces in moderation.
    assert!(check(&rt, "My Arena Team", "2"));
    assert!(!check(&rt, "My", "2"));
    assert!(!check(&rt, &"x".repeat(26), "2"));
    assert!(check(&rt, &"x".repeat(25), "2"));
    // Type 9 (flags 0xc0): empty text and line breaks allowed; type 7 refuses both.
    assert!(check(&rt, "", "9"));
    assert!(check(&rt, "a\nb", "9"));
    assert!(!check(&rt, "", "7"));
    assert!(!check(&rt, "a\nb", "7"));
    // Type 28 (flag 0x200): underscores; a control character fails anywhere.
    assert!(check(&rt, "a_b", "28"));
    assert!(!check(&rt, "a\u{1}b", "28"));
    // Type 3 has no length; types past the table fail.
    assert!(!check(&rt, "", "3"));
    assert!(!check(&rt, "abc", "29"));
    assert!(!check(&rt, "abc", "-1"));
}
