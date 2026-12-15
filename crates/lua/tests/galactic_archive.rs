//! The Galactic Archive from 0x0104 / 0x0102, `GalacticArchiveArticle.GetArticles` and `GetAllCategories`.

use std::rc::Rc;

use openstar_lua::galactic_archive::{ArchiveState, ArchiveTables};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{AnyMessage, GalacticArchiveArticleUpdate, GalacticArchiveReset};
use openstar_lua::{GalacticArchiveArticleLib, GalacticArchiveEntryLib, LuaRuntime, Units};

fn update(units: &Units, article_id: u16, unlock_mask: u32, viewed_mask: u32) -> Vec<String> {
    assert!(units.apply(&AnyMessage::GalacticArchiveArticleUpdate(GalacticArchiveArticleUpdate {
        article_id,
        unlock_mask,
        viewed_mask,
    })));
    units.drain_ui_events().into_iter().map(|e| e.name.to_string()).collect()
}

fn units() -> Rc<Units> {
    let mut entries = [0; 16];
    entries[0] = 900;
    entries[2] = 902;
    let tables = ArchiveTables {
        articles: [(5, entries), (7, [0; 16])].into(),
        categories: vec!["Lore".into(), "Creatures".into()],
    };
    Rc::new(Units::new(Formulas::from_rows([])).with_archive_tables(tables))
}

#[test]
fn article_updates_fire_the_unlock_events() {
    let units = units();
    // An id with no `ArchiveArticle.tbl` row is dropped.
    assert!(update(&units, 99, u32::MAX, 0).is_empty());
    assert_eq!(units.archive_article(99), None);
    // The article and entries 0 and 2 turn on; bit 1 names no entry.
    assert_eq!(
        update(&units, 5, 0x8000_0007, 0x4000_0000),
        ["GalacticArchiveArticleAdded", "GalacticArchiveEntryAdded", "GalacticArchiveEntryAdded"]
    );
    assert_eq!(units.archive_article(5), Some(ArchiveState { unlocked: 0x8000_0007, viewed: 0x4000_0000 }));
    // Nothing new.
    assert!(update(&units, 5, 0x8000_0007, 0).is_empty());
    // Back to 0: a refresh.
    assert_eq!(update(&units, 5, 0, 0), ["GalacticArchiveRefresh"]);
    // The reset drops everything.
    update(&units, 7, 0x8000_0000, 0);
    assert!(units.apply(&AnyMessage::GalacticArchiveReset(GalacticArchiveReset {})));
    let events: Vec<_> = units.drain_ui_events().into_iter().map(|e| e.name).collect();
    assert_eq!(events, ["GalacticArchiveRefresh"]);
    assert_eq!(units.archive_article(7), None);
}

#[test]
fn get_articles_lists_the_unlocked_articles() {
    let units = units();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GalacticArchiveArticleLib).unwrap();
    rt.register(GalacticArchiveEntryLib).unwrap();
    let r = rt.eval("t", "return #require('GalacticArchiveArticle').GetArticles()").unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(0)])");
    update(&units, 7, 0x8000_0000, 0);
    // Entries only: not listed.
    update(&units, 5, 0x1, 0);
    let r = rt
        .eval(
            "t",
            "local A = require('GalacticArchiveArticle') local l = A.GetArticles() \
             return #l, A.is(l[1]), require('GalacticArchiveEntry').is(l[1]), A.is({})",
        )
        .unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Integer(1), Boolean(true), Boolean(false), Boolean(false)])");
}

#[test]
fn all_categories_are_the_category_names_in_row_order() {
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(units());
    rt.register(GalacticArchiveArticleLib).unwrap();
    let out = rt
        .eval("t", "local c = require('GalacticArchiveArticle').GetAllCategories() return #c, c[1], c[2]")
        .unwrap();
    assert_eq!(format!("{out:?}"), r#"MultiValue([Integer(2), String("Lore"), String("Creatures")])"#);
}
