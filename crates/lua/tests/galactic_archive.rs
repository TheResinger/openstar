//! The Galactic Archive from 0x0104 / 0x0102, `GalacticArchiveArticle.GetArticles` and `GetAllCategories`, and the
//! article and entry objects' getters.

use std::rc::Rc;

use openstar_lua::galactic_archive::{ArchiveState, ArchiveTables, ArticleRow, EntryRow};
use openstar_lua::openstar_rules::Formulas;
use openstar_lua::openstar_wire::{
    AnyMessage, GalacticArchiveArticleUpdate, GalacticArchiveReset, GalacticArchiveSetViewed,
};
use openstar_lua::unit::ClientRequest;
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
    let article = ArticleRow {
        entries,
        title: "Augmented".into(),
        text: vec!["One. ".into(), "Two.".into()],
        creature: 31,
        icon: "Icon_Lore".into(),
        categories: [2, 9, 1],
        title_reward: 40,
        ..Default::default()
    };
    let entry = |heading: &str, flags| EntryRow {
        heading: heading.into(),
        text: vec!["Plain".into()],
        scientist_text: vec!["Scanned".into()],
        flags,
    };
    let tables = ArchiveTables {
        articles: [(5, article), (7, ArticleRow::default())].into(),
        // 900 hidden until unlocked; 902 shown and with a Scientist text.
        entries: [(900, entry("First", 2)), (902, entry("Third", 1))].into(),
        categories: vec![(1, "Lore".into()), (2, "Creatures".into())],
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

#[test]
fn article_getters_need_a_player_and_an_unlocked_article() {
    let units = units();
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GalacticArchiveArticleLib).unwrap();
    rt.register(GalacticArchiveEntryLib).unwrap();
    update(&units, 5, 0x8000_0000, 0);
    rt.eval("t", "art = require('GalacticArchiveArticle').GetArticles()[1]").unwrap();
    let all = "return art:GetTitle(), art:GetText(), #art:GetEntries(), art:GetHeaderIcon(), art:IsViewed()";
    // No player: the defaults.
    let r = rt.eval("t", all).unwrap();
    assert_eq!(format!("{r:?}"), r#"MultiValue([String(""), String(""), Integer(0), Nil, Boolean(false)])"#);
    units.set_player(Some(1));
    let r = rt.eval("t", all).unwrap();
    assert_eq!(
        format!("{r:?}"),
        r#"MultiValue([String("Augmented"), String("One. Two."), Integer(1), String("Icon_Lore"), Boolean(false)])"#
    );
    // Categories by name, numbered over the rows found (9 has none); the creature and the completion title.
    let r = rt
        .eval(
            "t",
            "local c = art:GetCategories() return c.Creatures, c.Lore, art:GetHeaderCreature(), \
             art:GetCompletionTitle() ~= nil, art:GetWorldZone()",
        )
        .unwrap();
    assert_eq!(format!("{r:?}"), r#"MultiValue([Integer(1), Integer(2), Integer(31), Boolean(true), String("")])"#);
    // A locked article keeps its title only.
    update(&units, 5, 0x1, 0);
    let r = rt.eval("t", "return art:GetTitle(), art:GetText(), art:GetCategories(), art:GetHeaderCreature()").unwrap();
    assert_eq!(format!("{r:?}"), r#"MultiValue([String("Augmented"), String(""), Nil, Nil])"#);
}

#[test]
fn entries_read_their_slot_in_the_article_masks() {
    let units = units();
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GalacticArchiveArticleLib).unwrap();
    rt.register(GalacticArchiveEntryLib).unwrap();
    // Slot 2 (entry 902) unlocked; 900 hidden until its slot 0 is.
    update(&units, 5, 0x8000_0004, 0x4);
    let r = rt
        .eval(
            "t",
            "local art = require('GalacticArchiveArticle').GetArticles()[1] local l = art:GetEntries() \
             return #l, l[1]:GetTitle(), l[1]:IsUnlocked(), l[1]:IsViewed(), l[1]:GetText()",
        )
        .unwrap();
    assert_eq!(
        format!("{r:?}"),
        r#"MultiValue([Integer(1), String("Third"), Boolean(true), Boolean(true), String("Plain")])"#
    );
    update(&units, 5, 0x8000_0005, 0x4);
    let r = rt
        .eval(
            "t",
            "local l = require('GalacticArchiveArticle').GetArticles()[1]:GetEntries() \
             return #l, l[1]:GetTitle(), l[1]:IsViewed()",
        )
        .unwrap();
    assert_eq!(format!("{r:?}"), r#"MultiValue([Integer(2), String("First"), Boolean(false)])"#);
}

#[test]
fn set_viewed_marks_the_masks_and_sends_0x0105_once() {
    let units = units();
    units.set_player(Some(1));
    let mut rt = LuaRuntime::new().unwrap();
    rt.attach_units(Rc::clone(&units));
    rt.register(GalacticArchiveArticleLib).unwrap();
    update(&units, 5, 0x8000_0001, 0);
    let r = rt
        .eval(
            "t",
            "local art = require('GalacticArchiveArticle').GetArticles()[1] \
             local before = art:IsViewed() art:SetViewed() art:SetViewed() return before, art:IsViewed()",
        )
        .unwrap();
    assert_eq!(format!("{r:?}"), "MultiValue([Boolean(false), Boolean(true)])");
    assert_eq!(units.archive_article(5), Some(ArchiveState { unlocked: 0xC000_0001, viewed: 0xC000_0001 }));
    let sent = units.drain_requests();
    assert!(matches!(
        sent.as_slice(),
        [ClientRequest::ArchiveSetViewed(GalacticArchiveSetViewed { article_id: 5 })]
    ));
}
