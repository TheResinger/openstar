//! `Apollo.FormatNumber` (FUN_14011f4f0).

use openstar_lua::LuaRuntime;

fn ask(rt: &LuaRuntime, expr: &str) -> String {
    rt.eval("t", &format!("return {expr}")).unwrap().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")
}

#[test]
fn digits_and_grouping() {
    let rt = LuaRuntime::new().unwrap();
    assert_eq!(
        ask(&rt, "Apollo.FormatNumber(1234567), Apollo.FormatNumber(1234567, 0, true), Apollo.FormatNumber(-1234.567, 2, true)"),
        r#"String("1234567") String("1,234,567") String("-1,234.57")"#
    );
    assert_eq!(
        ask(&rt, "Apollo.FormatNumber(0.5, 1), Apollo.FormatNumber('999', 0, true), Apollo.FormatNumber('x'), Apollo.FormatNumber({})"),
        r#"String("0.5") String("999") String("") String("")"#
    );
}
