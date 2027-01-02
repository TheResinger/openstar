//! Game data configuration and per-launch server selection.

use std::path::PathBuf;

use openstar_net::ServerConfig;
use serde::Deserialize;

/// The default folder to mount game data from, relative to the executable.
pub const DEFAULT_DATA_DIR: &str = "Patch";

/// The folder plugins are installed in, relative to the executable.
const PLUGINS_DIR: &str = "plugins";

/// Non-network bits of `config/client.toml`. Unknown keys (the server fields)
/// are ignored, so this parses the same file as `ServerConfig`.
#[derive(Debug, Default, Deserialize)]
pub struct DataConfig {
    /// Override for the game-data folder. When unset, the client uses the
    /// `Patch` folder next to the executable (drop-folder install).
    pub data_path: Option<String>,
    /// The plugins to load, by their folders' names. One that is only installed is not loaded.
    #[serde(default)]
    pub plugins: Vec<String>,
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

/// The folder to load plugins from: `<exe dir>/plugins`. Without the executable's place there is none, as the folder the
/// client runs in may be anybody's.
pub fn plugins_dir() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join(PLUGINS_DIR))
}

/// Whether these launch arguments open the game's window. The dev tools and the headless client do not: each is
/// asked for with an option of its own, so a new one that is not `--dump-` or `--gen-` has to be named here. An
/// option nobody knows counts as the window's, for the player to be shown the error.
pub fn opens_window<'a>(args: impl IntoIterator<Item = &'a str>) -> bool {
    !args.into_iter().any(|a| {
        a.starts_with("--dump-") || a.starts_with("--gen-")
            || matches!(a, "--headless" | "--nav-walk" | "--texture-memory" | "--ui-bench")
    })
}

/// Apply just the server fields a launcher supplied for this run. The login
/// screen and the connections both start with this target. Only the player's
/// explicit Save in the server panel writes it to disk.
pub fn server_for_launch<'a>(
    mut cfg: ServerConfig,
    args: impl IntoIterator<Item = &'a str>,
    auto_login: bool,
) -> anyhow::Result<ServerConfig> {
    let (mut host, mut port, mut sts_port) = (None, None, None);
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = arg.split_once('=').map_or((arg, None), |(k, v)| (k, Some(v)));
        let field = match flag {
            "--host" => &mut host,
            "--port" => &mut port,
            "--sts-port" => &mut sts_port,
            // A misspelled option must not leave the player at the saved server.
            _ if flag.starts_with('-') => anyhow::bail!("unknown option {flag}"),
            _ => continue,
        };
        // A shortcut must never redirect a developer's saved sign-in.
        anyhow::ensure!(!auto_login, "server overrides cannot be used with OPENSTAR_AUTO_LOGIN");
        anyhow::ensure!(field.is_none(), "duplicate {flag}");
        let value = inline.or_else(|| args.next()).filter(|v| !v.is_empty() && !v.starts_with('-'));
        *field = Some(value.ok_or_else(|| anyhow::anyhow!("{flag} needs a value"))?);
    }
    if let Some(name) = host {
        // Socket resolution takes a bare host and a separate port, including for IPv6.
        let dns = name.strip_suffix('.').unwrap_or(name);
        let valid = name.parse::<std::net::IpAddr>().is_ok()
            || dns.len() <= 253 && dns.split('.').all(|label| {
                (1..=63).contains(&label.len()) && !label.starts_with('-') && !label.ends_with('-')
                    && label.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
            });
        anyhow::ensure!(valid, "--host needs a host name or IP address without a port");
        cfg.host = name.to_owned();
    }
    if let Some(value) = port {
        cfg.port = parse_port("--port", value).map_err(anyhow::Error::msg)?;
    }
    if let Some(value) = sts_port {
        cfg.sts_port = parse_port("--sts-port", value).map_err(anyhow::Error::msg)?;
    }
    Ok(cfg)
}

pub(crate) fn parse_port(name: &str, text: &str) -> Result<u16, String> {
    match text.trim().parse::<u16>() {
        Ok(p) if p != 0 => Ok(p),
        _ => Err(format!("The {name} must be a number from 1 to 65535")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_overrides_only_the_supplied_server_fields() {
        let saved = ServerConfig {
            host: "saved.example".into(), port: 1234, sts_port: 5678, connect_timeout_ms: 750,
            ..ServerConfig::default()
        };
        let cfg = server_for_launch(saved.clone(), ["--sts-port", "1", "--host", "game.example", "--port", "65535"], false).unwrap();
        assert_eq!((cfg.host.as_str(), cfg.port, cfg.sts_port), ("game.example", 65535, 1));
        assert_eq!(cfg.connect_timeout_ms, 750);
        let cfg = server_for_launch(saved.clone(), ["--host=::1"], false).unwrap();
        assert_eq!((cfg.host.as_str(), cfg.port, cfg.sts_port), ("::1", 1234, 5678));
        let cfg = server_for_launch(saved, [], true).unwrap();
        assert_eq!((cfg.host.as_str(), cfg.port, cfg.sts_port), ("saved.example", 1234, 5678));
    }

    #[test]
    fn bad_server_arguments_never_fall_back_to_the_saved_server() {
        for args in [
            &["--host"][..], &["--host", ""], &["--host", "--port", "1"],
            &["--host", "a b"], &["--host", "host:1234"], &["--host=https://host"], &["--host", "a.."],
            &["--port", "0"], &["--sts-port", "65536"], &["--port", "text"],
            &["--port=1", "--port", "2"], &["--host", "a", "--host", "b"],
            &["--host", "a", "--sts_port", "7000"], &["--hostname", "a"], &["--Host=a"], &["-host", "a"],
        ] {
            assert!(server_for_launch(ServerConfig::default(), args.iter().copied(), false).is_err(), "{args:?}");
        }
    }

    #[test]
    fn server_arguments_open_the_window_and_tools_do_not() {
        for args in [&[][..], &["--host", "a", "--port=1", "--sts-port", "2"], &["--sts_port", "7000"]] {
            assert!(opens_window(args.iter().copied()), "{args:?}");
        }
        for args in [
            &["--headless", "--host", "a"][..], &["--dump-spawn", "51"], &["--gen-events-todo"], &["--nav-walk"],
            &["--texture-memory"], &["--ui-bench", "40"],
        ] {
            assert!(!opens_window(args.iter().copied()), "{args:?}");
        }
    }

    #[test]
    fn a_launch_argument_cannot_redirect_auto_login() {
        for flag in ["--host", "--port", "--sts-port"] {
            assert!(server_for_launch(ServerConfig::default(), [flag, "1234"], true).is_err());
        }
    }

    #[test]
    fn ignores_server_keys_and_reads_data_path() {
        let toml = r#"
            host = "localhost"
            port = 23115
            data_path = "D:/WildStar/Patch"
        "#;
        let cfg: DataConfig = toml::from_str(toml).unwrap();
        assert_eq!(cfg.resolve_data_dir(), PathBuf::from("D:/WildStar/Patch"));
    }

    #[test]
    fn plugins_are_off_unless_named() {
        let named = |s: &str| toml::from_str::<DataConfig>(s).unwrap().plugins;
        assert!(named("host = \"localhost\"").is_empty());
        assert_eq!(named("plugins = [\"hello\", \"vr\"]"), ["hello", "vr"]);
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
