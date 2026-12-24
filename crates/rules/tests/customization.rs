//! The looks of `spec/rules/character-customization.md` over the client's own tables, when `WS_TBL_DIR` points at
//! extracted `.tbl` files; skipped otherwise.

use openstar_rules::customization::{Availability, Customizations, CustomizationTables, Figure};
use openstar_tables::format::Tbl;

fn tables() -> Option<(Customizations, Availability)> {
    let Some(dir) = std::env::var_os("WS_TBL_DIR").filter(|d| !d.is_empty()) else {
        eprintln!("WS_TBL_DIR unset: skipping client-table test");
        return None;
    };
    let open = |name: &str| Tbl::open(std::path::Path::new(&dir).join(format!("{name}.tbl"))).unwrap();
    let tables = Customizations::from_tables(&CustomizationTables {
        customization: &open("CharacterCustomization"),
        label: &open("CharacterCustomizationLabel"),
        selection: &open("CharacterCustomizationSelection"),
        parameter: &open("CustomizationParameter"),
        parameter_map: &open("CustomizationParameterMap"),
        preset: &open("CharacterCreationPreset"),
    })
    .unwrap();
    let available = Availability::from_table(&open("CharacterCreation"), &tables, |_| 0).unwrap();
    Some((tables, available))
}

/// What the unmodified client's create screen sent for an Exile human woman (a capture of 2026-11-16): the seven labels
/// of her race, sex and faction.
#[test]
fn a_captured_creation_has_the_figures_labels() {
    let Some((t, _)) = tables() else { return };
    let sent = [(2, 7), (4, 4), (7, 2), (16, 6), (22, 8), (24, 2), (25, 20)];
    let figure = Figure::with_looks(&t, 1, 1, 167, sent);
    assert_eq!(figure.chosen(), sent);
    let shown: Vec<(u32, u32)> = figure.visuals(&t).iter().map(|v| (v.slot, v.display)).filter(|v| v.1 != 0).collect();
    assert_eq!(shown, [(24, 1424), (25, 8583), (26, 313), (27, 6617), (28, 1498), (70, 7280)]);
}

/// Every preset is a code its own figure takes whole and gives back.
#[test]
fn the_presets_are_taken_and_given_back() {
    let Some((t, available)) = tables() else { return };
    let mut count = 0;
    for (race, sex) in t.figures() {
        for faction in [166, 167].into_iter().filter(|&f| t.race_slider(race, f).is_some()) {
            let mut figure = Figure::new(&t, race, sex, faction);
            let codes: Vec<String> = figure.preset_slider_codes(&t).into_iter().map(String::from).collect();
            assert_eq!(codes.len(), 2, "race {race} sex {sex} faction {faction}");
            // Any class the race can be.
            let class = (0..0x17).find(|&c| {
                figure.clone().set_by_slider_codes(&t, &codes[0], Some(c), &available).is_ok_and(|r| r.applied())
            });
            for code in &codes {
                assert!(figure.set_by_slider_codes(&t, code, class, &available).unwrap().applied(), "{code}");
                let mut again = Figure::new(&t, race, sex, faction);
                again.set_by_slider_codes(&t, &figure.slider_codes(), class, &available).unwrap();
                assert_eq!(again, figure, "{code}");
                assert!(figure.visuals(&t).iter().filter(|v| v.display != 0).count() >= 5, "{code}");
                count += 1;
            }
        }
    }
    assert_eq!(count, 30);
}
