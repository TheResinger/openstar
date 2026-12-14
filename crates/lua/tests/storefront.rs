//! `StorefrontLib.IsLinkValid` without a store catalog (`Signature` is -1; the other links are `StoreLink.tbl` ids).

use openstar_lua::{LuaRuntime, StorefrontLib};

#[test]
fn only_signature_is_valid_without_a_catalog() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.register(StorefrontLib).unwrap();
    let got = rt
        .eval(
            "t",
            "local S = require 'StorefrontLib' \
             return S.IsLinkValid(-1), S.IsLinkValid(5)",
        )
        .unwrap();
    assert_eq!(format!("{got:?}"), "MultiValue([Boolean(true), Boolean(false)])");
}
