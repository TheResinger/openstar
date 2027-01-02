//! `ControllerConfig`, the addon in the program: the window for the controller's buttons and settings (`/controller`).
//!
//! **DELIBERATE DEVIATION**: the client has no such addon, as it has no controllers (`docs/CONTROLLER.md`). Its files are in
//! `crates/client/addons`. It has the data path it would have in the player's `Addons` folder
//! ([`crate::user_data::USER_ADDONS`]), so it is listed, turned off and saved like any other addon there, and one of the
//! same name in that folder takes its place.

/// The addon's folder.
pub(crate) const FOLDER: &str = "ControllerConfig";

/// Its files by their names.
const FILES: [(&str, &[u8]); 3] = [
    ("toc.xml", include_bytes!("../addons/ControllerConfig/toc.xml")),
    ("ControllerConfig.lua", include_bytes!("../addons/ControllerConfig/ControllerConfig.lua")),
    ("ControllerConfig.xml", include_bytes!("../addons/ControllerConfig/ControllerConfig.xml")),
];

/// What `rel`, a path under the `Addons` folder, names within the addon; `None` outside it.
fn within(rel: &str) -> Option<String> {
    let mut parts = rel.split(['/', '\\']).filter(|p| !p.is_empty() && *p != ".");
    parts.next().filter(|folder| folder.eq_ignore_ascii_case(FOLDER))?;
    Some(parts.collect::<Vec<_>>().join("/"))
}

/// Whether `rel` is the addon's folder or in it.
pub(crate) fn has(rel: &str) -> bool {
    within(rel).is_some()
}

/// The addon's file at `rel`, a path under the `Addons` folder.
pub(crate) fn file(rel: &str) -> Option<&'static [u8]> {
    let name = within(rel)?;
    FILES.iter().find(|(n, _)| n.eq_ignore_ascii_case(&name)).map(|(_, bytes)| *bytes)
}

/// The names of the files in the folder `rel`.
pub(crate) fn list(rel: &str) -> Vec<String> {
    if within(rel).as_deref() != Some("") {
        return Vec::new();
    }
    FILES.iter().map(|(name, _)| (*name).to_owned()).collect()
}
