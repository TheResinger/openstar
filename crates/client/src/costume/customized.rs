//! A customized figure (`openstar_rules::customization`, `spec/rules/character-customization.md`) as the costume that
//! is drawn: its looks as visuals, its face's bones moved by their sliders.

use glam::{Mat4, Quat, Vec3};
use openstar_lua::openstar_rules::customization::{
    self, Availability, BoneChanges, Customizations, CustomizationTables, Figure,
};
use openstar_tables::format::Tbl as Table;
use openstar_vfs::m3::{Bone, Model};
use openstar_vfs::FileSystem;

use super::{slot, Appearance, FaceBones, Visual};

/// The customization tables, `None` without one of them.
pub fn customizations(fs: &FileSystem) -> Option<Customizations> {
    let [customization, label, selection, parameter, parameter_map, preset] = [
        "CharacterCustomization",
        "CharacterCustomizationLabel",
        "CharacterCustomizationSelection",
        "CustomizationParameter",
        "CustomizationParameterMap",
        "CharacterCreationPreset",
    ]
    .map(|name| table(fs, name));
    let tables = CustomizationTables {
        customization: &customization?,
        label: &label?,
        selection: &selection?,
        parameter: &parameter?,
        parameter_map: &parameter_map?,
        preset: &preset?,
    };
    Customizations::from_tables(&tables).map_err(|e| log::warn!("customization: {e}")).ok()
}

/// The races and classes a slider code can be for, with `entitlement` telling how much of an account entitlement there
/// is.
pub fn availability(
    fs: &FileSystem, tables: &Customizations, entitlement: impl Fn(u32) -> u32,
) -> Option<Availability> {
    let creation = table(fs, "CharacterCreation")?;
    Availability::from_table(&creation, tables, entitlement).map_err(|e| log::warn!("customization: {e}")).ok()
}

fn table(fs: &FileSystem, name: &str) -> Option<Table> {
    let read = fs.read(&format!("ClientData://DB/{name}.tbl")).map_err(|e| e.to_string());
    let parsed = read.and_then(|bytes| Table::parse(bytes).map_err(|e| e.to_string()));
    parsed.map_err(|e| log::warn!("customization: {name}.tbl: {e}")).ok()
}

/// What `figure` looks like in `gear`: what [`super::assemble_appearance`] builds its costume from. Make it anew when a
/// look, a bone or the gear changes; two that are equal are drawn the same.
pub fn appearance(tables: &Customizations, figure: &Figure, gear: &[Visual]) -> Appearance {
    let mut visuals = visuals(tables, figure);
    visuals.retain(|v| !gear.iter().any(|g| g.slot == v.slot));
    visuals.extend_from_slice(gear);
    let bones = FaceBones::sliders(figure.sliders());
    Appearance { race: figure.race() as u8, sex: figure.sex() as u8, visuals, bones }
}

/// The visuals of a figure's looks, the slots they leave empty left out.
pub(super) fn visuals(tables: &Customizations, figure: &Figure) -> Vec<Visual> {
    let shown = figure.visuals(tables).into_iter().filter(|v| v.display != 0);
    shown.map(|v| Visual::new(v.slot as u16, v.display)).collect()
}

/// The `bones` a creation of `figure` sends (`0x025B`): the changes its sliders make to the bones of its face's model,
/// all 0 when the model is not to be had.
pub fn creation_bones(fs: &FileSystem, tables: &Customizations, figure: &Figure) -> Vec<f32> {
    let face = visuals(tables, figure).into_iter().find(|v| v.slot == slot::BODY_FACE);
    let model = face.and_then(|v| {
        let displays = super::read_tbl(fs, "ClientData://DB/ItemDisplay.tbl")?;
        let row = super::ItemDisplayRow::lookup(&displays, v.display)?;
        super::load_model(fs, &super::rewrite_skinned_path(row.skinned_model.as_deref()?)?)
    });
    let changes = model.map(|m| tables.bone_changes(figure.race(), figure.sex(), figure.sliders(), limits(&m)));
    tables.wire_bones(figure.race(), figure.sex(), &changes.unwrap_or_default())
}

/// The limits `model` gives the bone of a key bone id.
fn limits(model: &Model) -> impl Fn(u32) -> Option<customization::BoneLimits> + '_ {
    |id| {
        let of_bone = |l: &&openstar_vfs::m3::BoneLimits| u32::from(model.bones[l.bone].id) == id;
        let l = model.bone_limits.iter().find(of_bone)?;
        Some(customization::BoneLimits { position: l.position, rotation: l.rotation, scale: l.scale })
    }
}

impl FaceBones {
    /// The sliders of a figure, those that change something.
    pub fn sliders(sliders: &[(u32, f32)]) -> FaceBones {
        FaceBones::Sliders(sliders.iter().filter(|s| s.1 != 0.0).map(|&(id, value)| (id, value.to_bits())).collect())
    }

    /// A character's `bones` as the wire has them.
    pub fn wire(bones: &[f32]) -> FaceBones {
        FaceBones::Wire(bones.iter().map(|b| b.to_bits()).collect())
    }

    fn changes(&self, tables: &Customizations, race: u32, sex: u32, face: &Model) -> BoneChanges {
        match self {
            FaceBones::Sliders(sliders) => {
                let sliders: Vec<(u32, f32)> = sliders.iter().map(|&(id, bits)| (id, f32::from_bits(bits))).collect();
                tables.bone_changes(race, sex, &sliders, limits(face))
            }
            FaceBones::Wire(bones) => {
                let bones: Vec<f32> = bones.iter().map(|&bits| f32::from_bits(bits)).collect();
                tables.bone_changes_from_wire(race, sex, &bones)
            }
        }
    }

    /// Whether every bone is as the model has it, so that no table need be read.
    fn is_none(&self) -> bool {
        match self {
            FaceBones::Sliders(sliders) => sliders.iter().all(|s| f32::from_bits(s.1) == 0.0),
            FaceBones::Wire(bones) => bones.iter().all(|&b| f32::from_bits(b) == 0.0),
        }
    }

    /// Move the bones of `face`, the model of the `BodyFace` slot: the only one the costume gives the changes to
    /// (`FUN_1401e2ee0` asks for slot 25's).
    pub(super) fn shape(&self, fs: &FileSystem, race: u8, sex: u8, face: &mut Model) {
        if self.is_none() {
            return;
        }
        let Some(tables) = customizations(fs) else { return };
        let changes = self.changes(&tables, u32::from(race), u32::from(sex), face);
        reshape(face, &changes);
    }
}

/// Change `bone`'s place in the model as `changes` say.
fn change(changes: &BoneChanges, bone: &Bone, scale: &mut Vec3, turn: &mut Quat, at: &mut Vec3) {
    let Some(c) = changes.get(&u32::from(bone.id)) else { return };
    *at += *turn * (*scale * Vec3::from_array(c.position.unwrap_or_default()));
    *turn = (*turn * c.quaternion().map_or(Quat::IDENTITY, Quat::from_array)).normalize();
    *scale *= Vec3::ONE + Vec3::from_array(c.scale.unwrap_or_default());
}

/// Move `model`'s vertices as `changes` move its bones at rest, by key bone id.
///
/// The client changes the bones each time it poses them (`FUN_140300fd0`, `0x1403026f9..0x140302888`), after the
/// sequences and the parent bone: the position by the bone's whole matrix, the turn on its own turn, the scale on its
/// scale, all of which its children take on. A face is drawn here by the body's skinning matrices with its own bones
/// at rest (`scene::attachment_skin`), and all of its customizable bones follow the head, so doing it once to the
/// vertices comes to the same, but for the few under the jaw that the neck moves too: those are off while the head turns on the
/// neck, by less than a millimetre (estimated from the changes' size, up to a centimetre).
fn reshape(model: &mut Model, changes: &BoneChanges) {
    if changes.values().all(|c| c.is_none()) {
        return;
    }
    let rest = crate::scene::rest_transforms(&model.bones, |_, _, _, _| ());
    let moved = crate::scene::rest_transforms(&model.bones, |bone, s, r, t| change(changes, bone, s, r, t));
    let by_bone: Vec<Mat4> = moved.iter().zip(&rest).map(|(to, from)| *to * from.inverse()).collect();
    for v in &mut model.vertices {
        let mut m = Mat4::ZERO;
        let mut total = 0.0;
        for (&bone, &weight) in v.bone_indices.iter().zip(&v.bone_weights) {
            if let (Some(of_bone), true) = (by_bone.get(bone as usize), weight != 0.0) {
                m += *of_bone * weight;
                total += weight;
            }
        }
        if total <= 0.0 {
            continue;
        }
        m *= 1.0 / total;
        v.position = m.transform_point3(Vec3::from_array(v.position)).to_array();
        for axis in [&mut v.normal, &mut v.tangent, &mut v.bitangent] {
            *axis = m.transform_vector3(Vec3::from_array(*axis)).normalize_or_zero().to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new character's face of every race and sex has the limits of the eleven bones and, at rest, stands where its
    /// vertices were bound, which [`reshape`] counts on. Needs game data:
    /// `OPENSTAR_DATA_PATH=<Patch> cargo test -p openstar-client -- --ignored faces_rest --nocapture`.
    #[test]
    #[ignore]
    fn faces_rest_where_they_are_bound() {
        let fs = FileSystem::mount(std::env::var("OPENSTAR_DATA_PATH").expect("OPENSTAR_DATA_PATH")).unwrap();
        let tables = customizations(&fs).unwrap();
        let displays = super::super::read_tbl(&fs, "ClientData://DB/ItemDisplay.tbl").unwrap();
        for (race, sex) in tables.figures() {
            let figure = Figure::new(&tables, race, sex, tables.faction_of(race));
            let face = visuals(&tables, &figure).into_iter().find(|v| v.slot == slot::BODY_FACE).unwrap();
            let row = super::super::ItemDisplayRow::lookup(&displays, face.display).unwrap();
            let path = super::super::rewrite_skinned_path(row.skinned_model.as_deref().unwrap()).unwrap();
            let model = super::super::load_model(&fs, &path).unwrap();
            let rest = crate::scene::rest_transforms(&model.bones, |_, _, _, _| ());
            let off = |v: &openstar_vfs::m3::Vertex| {
                let p = Vec3::from_array(v.position);
                let moved = v.bone_indices.iter().zip(&v.bone_weights).filter(|(_, w)| **w > 0.0).map(|(&b, &w)| {
                    let skin = rest[b as usize] * Mat4::from_cols_array(&model.bones[b as usize].inverse_bind);
                    (skin.transform_point3(p) - p).length() * w
                });
                moved.sum::<f32>()
            };
            let off = model.vertices.iter().map(off).fold(0.0, f32::max);
            println!("{path}: {} limits, {off:.5} m off", model.bone_limits.len());
            assert!(model.bone_limits.len() == 11 && off < 0.003, "{path}");
        }
    }

    fn bone(id: u16, parent: Option<usize>, at: [f32; 3]) -> Bone {
        Bone {
            id, name_hash: 0, parent, flags: 0, render_state: 0, scale: Vec::new(), scale_divisor: Vec::new(),
            translation: vec![(0, at)], rotation: Vec::new(), bind: Mat4::IDENTITY.to_cols_array(),
            inverse_bind: Mat4::IDENTITY.to_cols_array(), bind_position: at,
        }
    }

    /// The change of a bone is taken on by the bone under it, about the changed bone's own place.
    #[test]
    fn a_changed_bone_takes_its_children_along() {
        let bones =
            [bone(73, None, [0.0, 2.0, 0.0]), bone(80, Some(0), [0.0, 0.0, 1.0]), bone(90, Some(1), [1.0, 0.0, 0.0])];
        let point = |changes: &BoneChanges, b: usize, p: Vec3| {
            let rest = crate::scene::rest_transforms(&bones, |_, _, _, _| ());
            let moved = crate::scene::rest_transforms(&bones, |bone, s, r, t| change(changes, bone, s, r, t));
            (moved[b] * rest[b].inverse()).transform_point3(p).to_array().map(|c| (c * 1000.0).round() / 1000.0)
        };
        let grown = customization::BoneChange { scale: Some([1.0, 0.0, 0.0]), ..Default::default() };
        let grown = BoneChanges::from([(80, grown)]);
        assert_eq!(point(&grown, 2, Vec3::new(1.0, 2.0, 1.0)), [2.0, 2.0, 1.0]);
        assert_eq!(point(&grown, 0, Vec3::new(1.0, 2.0, 1.0)), [1.0, 2.0, 1.0]);
        let turn = std::f32::consts::FRAC_PI_2;
        let turned = customization::BoneChange {
            rotation: Some([0.0, turn, 0.0]), position: Some([0.0, 0.5, 0.0]), ..Default::default()
        };
        assert_eq!(point(&BoneChanges::from([(80, turned)]), 2, Vec3::new(1.0, 2.0, 1.0)), [0.0, 2.5, 0.0]);
    }

    /// The bones of one side are the other's mirrored (the Mechari's brows): one that is only made larger does not turn
    /// what hangs on it.
    #[test]
    fn a_mirrored_bone_does_not_turn_its_children() {
        let mut bones = [bone(82, None, [0.0; 3]), bone(90, Some(0), [1.0, 0.0, 0.0])];
        bones[0].scale = vec![(0, [-1.0; 3])];
        let grown = customization::BoneChange { scale: Some([0.5; 3]), ..Default::default() };
        let changes = BoneChanges::from([(82, grown)]);
        let rest = crate::scene::rest_transforms(&bones, |_, _, _, _| ());
        let moved = crate::scene::rest_transforms(&bones, |bone, s, r, t| change(&changes, bone, s, r, t));
        let p = Vec3::new(-1.0, 2.0, 3.0);
        assert_eq!((moved[1] * rest[1].inverse()).transform_point3(p), p * 1.5);
    }
}
