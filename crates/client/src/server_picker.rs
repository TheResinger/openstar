//! TEMP(server-picker): an egui panel on the login screen to change the server the client logs in to,
//! without editing `config/client.toml` and restarting. Delete once the client has a real realm or server
//! choice; nothing else depends on it.
//!
//! The panel edits the host, the realm port and the STS port. "Use" applies them to the next login;
//! "Save" also writes them into the config file, keeping its comments and other keys.

use crate::config::parse_port;
use openstar_net::ServerConfig;

/// The panel's text fields and the last result line.
pub struct ServerPicker {
    host: String,
    port: String,
    sts_port: String,
    status: Option<(bool, String)>,
}

impl ServerPicker {
    /// The fields filled from the current target.
    pub fn new(cfg: &ServerConfig) -> Self {
        ServerPicker {
            host: cfg.host.clone(),
            port: cfg.port.to_string(),
            sts_port: cfg.sts_port.to_string(),
            status: None,
        }
    }

    /// Draw the panel at the top right. Applies the fields to `cfg` on "Use" or "Save"; `config_path` is
    /// the file "Save" writes.
    pub fn ui(&mut self, ctx: &egui::Context, cfg: &mut ServerConfig, config_path: &str) {
        egui::Window::new("Server")
            .anchor(egui::Align2::RIGHT_TOP, [-12.0, 12.0])
            .resizable(false)
            .collapsible(true)
            .default_open(true)
            .show(ctx, |ui| {
                ui.label(format!("Current: {}:{} (STS {})", cfg.host, cfg.port, cfg.sts_port));
                egui::Grid::new("server_picker_grid").num_columns(2).show(ui, |ui| {
                    ui.label("Host");
                    ui.add(egui::TextEdit::singleline(&mut self.host).desired_width(140.0));
                    ui.end_row();
                    ui.label("Realm port");
                    ui.add(egui::TextEdit::singleline(&mut self.port).desired_width(140.0));
                    ui.end_row();
                    ui.label("STS port");
                    ui.add(egui::TextEdit::singleline(&mut self.sts_port).desired_width(140.0));
                    ui.end_row();
                });
                ui.horizontal(|ui| {
                    let use_it = ui.button("Use").on_hover_text("Log in to this server next time");
                    let save = ui.button("Save").on_hover_text(format!("Use it and write it to {config_path}"));
                    let reset = ui.button("Reset").on_hover_text("Refill the fields from the current target");
                    if reset.clicked() {
                        *self = ServerPicker::new(cfg);
                    }
                    if use_it.clicked() || save.clicked() {
                        self.status = Some(match self.apply(cfg) {
                            Err(e) => (false, e),
                            Ok(()) if save.clicked() => match save_target(config_path, cfg) {
                                Ok(()) => (true, format!("Saved to {config_path}")),
                                Err(e) => (false, format!("Using it, but not saved: {e}")),
                            },
                            Ok(()) => (true, "Used for the next login".to_owned()),
                        });
                    }
                });
                if let Some((ok, line)) = &self.status {
                    let colour = if *ok { egui::Color32::LIGHT_GREEN } else { egui::Color32::LIGHT_RED };
                    ui.colored_label(colour, line);
                }
            });
    }

    /// Parse the fields into `cfg`, changing nothing when one is invalid.
    fn apply(&self, cfg: &mut ServerConfig) -> Result<(), String> {
        let host = self.host.trim();
        if host.is_empty() {
            return Err("The host is empty".to_owned());
        }
        let port = parse_port("realm port", &self.port)?;
        let sts_port = parse_port("STS port", &self.sts_port)?;
        cfg.host = host.to_owned();
        cfg.port = port;
        cfg.sts_port = sts_port;
        log::info!(target: "client", "server target set to {}:{} (STS {})", cfg.host, cfg.port, cfg.sts_port);
        Ok(())
    }
}

/// Write the target's `host`, `port` and `sts_port` into the config file.
fn save_target(path: &str, cfg: &ServerConfig) -> std::io::Result<()> {
    use std::io::{ErrorKind, Write};

    match std::fs::read_to_string(path) {
        Ok(text) => std::fs::write(path, set_target_keys(&text, cfg)),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            // A standalone executable can start without a config directory.
            if let Some(dir) = std::path::Path::new(path).parent() {
                std::fs::create_dir_all(dir)?;
            }
            // If a file appeared since the read, keep it intact.
            std::fs::File::create_new(path)?.write_all(set_target_keys("", cfg).as_bytes())
        }
        Err(e) => Err(e),
    }
}

/// `text` with the top-level `host`, `port` and `sts_port` lines replaced (each line's trailing comment kept)
/// and any missing key added at the top.
fn set_target_keys(text: &str, cfg: &ServerConfig) -> String {
    let values = [
        ("host", format!("{:?}", cfg.host)),
        ("port", cfg.port.to_string()),
        ("sts_port", cfg.sts_port.to_string()),
    ];
    let mut found = [false; 3];
    let mut in_table = false;
    let mut lines: Vec<String> = text
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with('[') {
                in_table = true;
            }
            if in_table {
                return line.to_owned();
            }
            for (i, (key, value)) in values.iter().enumerate() {
                let Some(rest) = trimmed.strip_prefix(key) else { continue };
                if !rest.trim_start().starts_with('=') {
                    continue;
                }
                found[i] = true;
                let comment = comment_of(rest).map(|c| format!("  {c}")).unwrap_or_default();
                return format!("{key} = {value}{comment}");
            }
            line.to_owned()
        })
        .collect();
    let missing: Vec<String> = values
        .iter()
        .zip(found)
        .filter(|(_, f)| !f)
        .map(|((key, value), _)| format!("{key} = {value}"))
        .collect();
    lines.splice(0..0, missing);
    let mut out = lines.join("\n");
    if text.ends_with('\n') || text.is_empty() {
        out.push('\n');
    }
    out
}

/// The `# ...` comment after a value, ignoring `#` inside a quoted string.
fn comment_of(rest: &str) -> Option<&str> {
    let mut quote: Option<char> = None;
    for (i, c) in rest.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), c) if c == q => quote = None,
            (None, '#') => return Some(&rest[i..]),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(host: &str, port: u16, sts_port: u16) -> ServerConfig {
        let mut c: ServerConfig = toml::from_str("host = \"x\"\nport = 1\n").unwrap();
        c.host = host.to_owned();
        c.port = port;
        c.sts_port = sts_port;
        c
    }

    #[test]
    fn saving_in_a_fresh_install_creates_the_config_directory() {
        let dir = std::env::temp_dir().join(format!("openstar-new-target-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("config/client.toml");
        let target = cfg("game.example", 24000, 6601);
        save_target(path.to_str().unwrap(), &target).unwrap();
        let saved: ServerConfig = toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!((saved.host.as_str(), saved.port, saved.sts_port), ("game.example", 24000, 6601));
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir.join("config")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn a_read_error_preserves_the_existing_config() {
        let dir = std::env::temp_dir().join(format!("openstar-unreadable-target-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("client.toml");
        // Invalid UTF-8 fails read_to_string even when the file is writable.
        let original = b"data_path = 'Patch'\n# \xff";
        std::fs::write(&path, original).unwrap();
        let result = save_target(path.to_str().unwrap(), &cfg("game.example", 24000, 6601));
        let saved = std::fs::read(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(saved, original);
    }

    #[test]
    fn replaces_keys_and_keeps_comments() {
        let text = "# top\nhost = \"localhost\"\nport = 23115           # Realm server\nsts_port = 6600\n\
                    data_path = \"D:/WildStar/Patch\"\n";
        let out = set_target_keys(text, &cfg("10.0.0.5", 24000, 6601));
        assert_eq!(
            out,
            "# top\nhost = \"10.0.0.5\"\nport = 24000  # Realm server\nsts_port = 6601\n\
             data_path = \"D:/WildStar/Patch\"\n"
        );
    }

    #[test]
    fn adds_missing_keys_and_leaves_tables_alone() {
        let text = "host = \"a#b\" # c\n[other]\nport = 5\n";
        let out = set_target_keys(text, &cfg("h", 7, 8));
        assert_eq!(out, "port = 7\nsts_port = 8\nhost = \"h\"  # c\n[other]\nport = 5\n");
    }

    #[test]
    fn rejects_bad_ports_without_changing_the_target() {
        let mut c = cfg("old", 1, 2);
        let picker = ServerPicker { host: "new".into(), port: "70000".into(), sts_port: "6600".into(), status: None };
        assert!(picker.apply(&mut c).is_err());
        assert_eq!((c.host.as_str(), c.port, c.sts_port), ("old", 1, 2));
    }
}
