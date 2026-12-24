//! Dev tools for the create screen's customization without the screen (`docs/agents/debugging.md`): a race's options as
//! text, and a customized fake character for the stage.

use openstar_lua::openstar_rules::customization::{Availability, Customizations, Figure};
use openstar_net::Character;
use openstar_protocol::pregame::ItemVisual;
use openstar_vfs::FileSystem;

use crate::costume::{self, customized, FaceBones, Visual};

/// Print what a race and sex can be customized with: `--dump-customization <race> <sex> [<faction>] [<look>]`. The
/// `look` is one of [`figure`]'s.
pub fn dump(fs: &FileSystem, args: &[String]) -> anyhow::Result<()> {
    let tables = customized::customizations(fs).ok_or_else(|| anyhow::anyhow!("no customization tables"))?;
    let number = |i: usize| args.get(i).and_then(|a| a.parse::<u32>().ok());
    let (Some(race), Some(sex)) = (number(0), number(1)) else {
        println!("--dump-customization <race> <sex> [<faction>] [<look>], of:");
        for (race, sex) in tables.figures() {
            println!("  race {race} sex {sex}, faction {}", tables.faction_of(race));
        }
        return Ok(());
    };
    let faction = number(2).unwrap_or_else(|| tables.faction_of(race));
    let look = args.get(2 + usize::from(number(2).is_some())).map_or("", |s| s.as_str());
    let availability = customized::availability(fs, &tables, |_| 1).unwrap_or_default();
    let figure = figure(&tables, &availability, race, sex, faction, look)?;

    let texts = openstar_vfs::ltex::LanguageFile::parse(&fs.read("ClientDataEN://en-US.bin")?)?;
    let name = |id: u32| texts.get(id).unwrap_or_default();
    println!("race {race} sex {sex} faction {faction}");
    println!("looks (sliderId, name, nDisplayIndex, valueIdx of count, values):");
    for l in figure.looks(&tables).unwrap_or_default() {
        println!("  {:>2} {:<22} {:>2}  {:>2} of {:>2}  {:?}",
            l.slider_id, name(l.name), l.display_index, l.value_index, l.values.len(), l.values);
    }
    println!("bones (sliderId, name, value):");
    for b in figure.bones(&tables) {
        println!("  {:>2} {:<22} {:+.3}", b.slider_id, name(b.name), b.value);
    }
    let visuals: Vec<(u32, u32)> = figure.visuals(&tables).iter().map(|v| (v.slot, v.display)).collect();
    println!("visuals (slot, display): {visuals:?}");
    println!("sent: looks {:?}", figure.chosen());
    println!("      bones {:?}", customized::creation_bones(fs, &tables, &figure));
    println!("code: {}", figure.slider_codes());
    for (i, code) in figure.preset_slider_codes(&tables).iter().enumerate() {
        println!("preset {}: {code}", i + 1);
    }
    Ok(())
}

/// The figure of a race, sex and faction that `look` names: nothing for a new character's, a slider code, `preset:<n>`
/// (from 1), `random:<seed>`, or `<label id>=<value>` and `bone<sliderId>=<value>` with commas between.
fn figure(
    tables: &Customizations, availability: &Availability, race: u32, sex: u32, faction: u32, look: &str,
) -> anyhow::Result<Figure> {
    let mut figure = Figure::new(tables, race, sex, faction);
    if look.is_empty() {
        return Ok(figure);
    }
    if let Some(seed) = look.strip_prefix("random:") {
        let mut state: u64 = seed.parse()?;
        figure.randomize(tables, |n| {
            state = state.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
            (state >> 33) as usize % n
        });
        return Ok(figure);
    }
    let preset = match look.strip_prefix("preset:") {
        Some(n) => {
            let at: usize = n.parse()?;
            let codes = figure.preset_slider_codes(tables);
            let code = at.checked_sub(1).and_then(|i| codes.get(i));
            Some(code.ok_or_else(|| anyhow::anyhow!("no preset {at}"))?.to_string())
        }
        None => None,
    };
    let settings: Option<Vec<(&str, &str)>> = look.split(',').map(|s| s.trim().split_once('=')).collect();
    match (preset, settings) {
        // The `=` of a code end it.
        (None, Some(settings)) if settings.iter().all(|s| s.1.parse::<f32>().is_ok()) => {
            for (what, value) in settings {
                let taken = match what.strip_prefix("bone") {
                    Some(slider) => figure.set_bone(slider.parse()?, value.parse()?),
                    None => {
                        let (label, value) = (what.parse()?, value.parse()?);
                        figure.set_look(tables, label, value) || figure.chosen().contains(&(label, value))
                    }
                };
                anyhow::ensure!(taken, "race {race} sex {sex} faction {faction} has no {what}={value}");
            }
        }
        (preset, _) => {
            // Any class the race has will do.
            let code = preset.as_deref().unwrap_or(look);
            let read = |class| figure.clone().set_by_slider_codes(tables, code, Some(class), availability);
            let class = (0..0x17).find(|&c| read(c).is_ok_and(|r| r.applied()));
            let report = figure.set_by_slider_codes(tables, code, class, availability)?;
            anyhow::ensure!(report.applied(), "not for race {race} sex {sex} faction {faction}: {report:?}");
        }
    }
    Ok(figure)
}

/// Give the fake character `ch` the look of `OPENSTAR_FAKE_LOOK` ([`figure`]; nothing for a new character's), as the server's character list would
/// carry a character created with it. Its faction becomes one its race has.
pub fn dress_fake(fs: &FileSystem, ch: &mut Character, look: &str) -> anyhow::Result<()> {
    let tables = customized::customizations(fs).ok_or_else(|| anyhow::anyhow!("no customization tables"))?;
    let availability = customized::availability(fs, &tables, |_| 1).unwrap_or_default();
    let (race, sex) = (u32::from(ch.race), u32::from(ch.sex));
    let own = tables.race_slider(race, ch.faction).map_or_else(|| tables.faction_of(race), |_| ch.faction);
    // The humans are of both factions, and a code or a face can be of the other.
    let other = if own == 166 { 167 } else { 166 };
    let made = figure(&tables, &availability, race, sex, own, look).or_else(|e| {
        let figure = tables.race_slider(race, other).map(|_| figure(&tables, &availability, race, sex, other, look));
        figure.and_then(Result::ok).ok_or(e)
    });
    let figure = made?;
    ch.faction = figure.faction();
    ch.customization = figure.chosen();
    ch.bones = customized::creation_bones(fs, &tables, &figure);
    ch.appearance = figure.visuals(&tables).into_iter().filter(|v| v.display != 0).map(|v| ItemVisual {
        slot: v.slot as u16, display_id: v.display, colour_set_id: 0, dye_data: 0,
    }).collect();
    Ok(())
}

/// Say whether the figure of a roster character's own customization values is the one its displays from the server give
/// (`--dump-account`).
pub fn check_roster(fs: &FileSystem, ch: &Character) {
    let Some(tables) = customized::customizations(fs) else { return };
    let (race, sex) = (u32::from(ch.race), u32::from(ch.sex));
    let figure = Figure::with_looks(&tables, race, sex, ch.faction, ch.customization.iter().copied());
    println!("  customization (label, value): {:?}", ch.customization);
    let kept = figure.chosen().iter().filter(|&pair| ch.customization.contains(pair)).count();
    println!("  its labels: {} of {} chosen as sent, {} sent", kept, figure.chosen().len(), ch.customization.len());
    println!("  bones: {} ({} moved)", ch.bones.len(), ch.bones.iter().filter(|b| **b != 0.0).count());
    let gear: Vec<Visual> = ch.gear.iter()
        .map(|g| Visual { slot: g.slot, display: g.display_id, color_set: g.colour_set_id, dye: g.dye_data }).collect();
    let mut look = customized::appearance(&tables, &figure, &gear);
    let geared = |slot: u16| gear.iter().any(|g| g.slot == slot);
    let sent: Vec<(u16, u32, u32)> = ch.appearance.iter().filter(|v| v.display_id != 0 && !geared(v.slot))
        .map(|v| (v.slot, v.display_id, v.dye_data)).collect();
    let own: Vec<(u16, u32, u32)> =
        look.visuals.iter().filter(|v| !geared(v.slot)).map(|v| (v.slot, v.display, v.dye)).collect();
    for v in sent.iter().filter(|v| !own.contains(v)) {
        println!("  only from the server: slot {}, display {}, dye {:#x}", v.0, v.1, v.2);
    }
    for v in own.iter().filter(|v| !sent.contains(v)) {
        println!("  only from its values: slot {}, display {}", v.0, v.1);
    }
    look.bones = FaceBones::wire(&ch.bones);
    let (Some(server), Some(own)) = (costume::assemble_appearance(fs, &costume::Appearance::of(ch)), costume::assemble_appearance(fs, &look)) else {
        println!("  no figure");
        return;
    };
    let atlas = |a: &Option<costume::SkinAtlas>| a.as_ref().map(|a| (a.color.clone(), a.normal.clone()));
    // The pieces come in the order of the visuals, which is not the server's.
    let mesh = |c: &costume::Costume| {
        let part = |p: &costume::Piece| (p.slot, p.side, p.model.vertices.clone(), p.model.submeshes.len());
        let mut pieces: Vec<_> = c.pieces.iter().map(part).collect();
        pieces.sort_by_key(|p| (p.0, p.1));
        pieces
    };
    let same = [
        ("skin", atlas(&server.skin) == atlas(&own.skin)),
        ("armour", atlas(&server.armor) == atlas(&own.armor)),
        ("pieces", mesh(&server) == mesh(&own)),
        ("body", server.body.submeshes.len() == own.body.submeshes.len() && server.body_pose == own.body_pose),
    ];
    let differs: Vec<&str> = same.iter().filter(|s| !s.1).map(|s| s.0).collect();
    let verdict = if differs.is_empty() { "the same".into() } else { format!("DIFFERENT {differs:?}") };
    println!("  figure from its values: {verdict}");
}
