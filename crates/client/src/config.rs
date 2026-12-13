//! Client-side configuration that isn't about the server connection.
//!
//! The server target lives in [`openstar_net::ServerConfig`]; this covers the
//! rest of `config/client.toml`, currently just where the packed game data is.

use std::path::PathBuf;

use serde::Deserialize;

/// The default folder to mount game data from, relative to the executable.
pub const DEFAULT_DATA_DIR: &str = "Patch";

/// Non-network bits of `config/client.toml`. Unknown keys (the server fields)
/// are ignored, so this parses the same file as `ServerConfig`.
#[derive(Debug, Default, Deserialize)]
pub struct DataConfig {
    /// Override for the game-data folder. When unset, the client uses the
    /// `Patch` folder next to the executable (drop-folder install).
    pub data_path: Option<String>,
}

impl DataConfig {
    pub fn load(path: &str) -> Self {
        match std::fs::read_to_string(path) {
            Ok(s) => toml::from_str(&s).unwrap_or_else(|e| {
                log::warn!("client config parse error ({e}); using data defaults");
                DataConfig::default()
            }),
            Err(_) => DataConfig::default(),
        }
    }

    /// The directory to mount: `OPENSTAR_DATA_PATH` if set, then the
    /// configured `data_path`, otherwise `<exe dir>/Patch` (falling back to
    /// `./Patch` if the exe path is unknown). The variable lets a second machine
    /// (e.g. Linux next to the Windows install) point elsewhere without editing
    /// the checked-in config.
    pub fn resolve_data_dir(&self) -> PathBuf {
        if let Some(path) = std::env::var_os("OPENSTAR_DATA_PATH") {
            return PathBuf::from(path);
        }
        if let Some(path) = &self.data_path {
            return PathBuf::from(path);
        }
        match std::env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from)) {
            Some(dir) => dir.join(DEFAULT_DATA_DIR),
            None => PathBuf::from(".").join(DEFAULT_DATA_DIR),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_server_keys_and_reads_data_path() {
        let toml = r#"
            host = "192.168.1.11"
            port = 23115
            data_path = "D:/WildStar/Patch"
        "#;
        let cfg: DataConfig = toml::from_str(toml).unwrap();
        assert_eq!(cfg.resolve_data_dir(), PathBuf::from("D:/WildStar/Patch"));
    }

    #[test]
    fn defaults_to_patch_next_to_exe() {
        let cfg = DataConfig::default();
        assert!(cfg.data_path.is_none());
        assert!(cfg.resolve_data_dir().ends_with(DEFAULT_DATA_DIR));
    }
}
