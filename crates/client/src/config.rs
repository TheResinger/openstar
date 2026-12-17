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
    /// Read `path`. A missing file gives the defaults; a file that does not
    /// parse is an error, since falling back would silently ignore the
    /// configured `data_path` (a Windows path in a basic string, e.g.
    /// `"D:\WildStar"`, is the usual cause: `\W` is not a TOML escape).
    pub fn load(path: &str) -> anyhow::Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(s) => toml::from_str(&s).map_err(|e| {
                anyhow::anyhow!(
                    "cannot parse {path}: {e}\n\
                     hint: write Windows paths with forward slashes (\"D:/WildStar/Patch\") \
                     or in single quotes ('D:\\WildStar\\Patch')"
                )
            }),
            Err(_) => Ok(DataConfig::default()),
        }
    }

    /// The directory to mount: `OPENSTAR_DATA_PATH` if set, then the
    /// configured `data_path` (unless empty), otherwise `<exe dir>/Patch` (falling back to
    /// `./Patch` if the exe path is unknown). The variable lets a second machine
    /// (e.g. Linux next to the Windows install) point elsewhere without editing
    /// the checked-in config.
    pub fn resolve_data_dir(&self) -> PathBuf {
        self.resolve_data_dir_with_source().0
    }

    /// [`Self::resolve_data_dir`] plus where the choice came from, for error
    /// messages.
    pub fn resolve_data_dir_with_source(&self) -> (PathBuf, &'static str) {
        if let Some(path) = std::env::var_os("OPENSTAR_DATA_PATH") {
            return (PathBuf::from(path), "OPENSTAR_DATA_PATH");
        }
        // An empty `data_path = ""` (the checked-in default) counts as unset.
        if let Some(path) = self.data_path.as_deref().filter(|p| !p.trim().is_empty()) {
            return (PathBuf::from(path), "data_path in config/client.toml");
        }
        let dir = match std::env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from)) {
            Some(dir) => dir.join(DEFAULT_DATA_DIR),
            None => PathBuf::from(".").join(DEFAULT_DATA_DIR),
        };
        (dir, "default: 'Patch' next to the executable (data_path unset)")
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
    fn backslash_path_in_basic_string_is_an_error() {
        let dir = std::env::temp_dir().join(format!("openstar-cfg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("client.toml");
        std::fs::write(&file, "data_path = \"D:\\WildStar\\Patch\"\n").unwrap();
        let err = DataConfig::load(file.to_str().unwrap()).unwrap_err();
        assert!(err.to_string().contains("forward slashes"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn defaults_to_patch_next_to_exe() {
        let cfg = DataConfig::default();
        assert!(cfg.data_path.is_none());
        assert!(cfg.resolve_data_dir().ends_with(DEFAULT_DATA_DIR));
    }

    #[test]
    fn empty_data_path_means_unset() {
        let cfg: DataConfig = toml::from_str("data_path = \"\"").unwrap();
        assert!(cfg.resolve_data_dir().ends_with(DEFAULT_DATA_DIR));
    }
}
