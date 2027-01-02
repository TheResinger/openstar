//! Loads the example plugin (`examples/hello`), which `cargo test` builds as a library, as the client would.

use openstar_plugins::{Plugins, MANIFEST};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Log;

impl log::Log for Log {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        LINES.lock().unwrap().push(record.args().to_string());
    }
    fn flush(&self) {}
}

fn logged() -> Vec<String> {
    std::mem::take(&mut LINES.lock().unwrap())
}

/// Install the example in `dir` as `id`, with `from` in its manifest replaced by `to`.
fn install(dir: &Path, id: &str, from: &str, to: &str) {
    let file = libloading::library_filename("hello_plugin");
    // In the profile's folder; how deep under that this test is depends on cargo's version.
    let test = std::env::current_exe().unwrap();
    let built = test.ancestors().map(|dir| dir.join("examples").join(&file)).find(|f| f.is_file());
    let built = built.expect("cargo test builds the example");
    let folder = dir.join(id);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(&built, folder.join(&file)).unwrap();
    let manifest = include_str!("../examples/hello/plugin.toml");
    assert!(manifest.contains(from));
    std::fs::write(folder.join(MANIFEST), manifest.replace(from, to)).unwrap();
}

// One test, as the log is the whole program's.
#[test]
fn only_sound_enabled_plugins_run() {
    log::set_logger(&Log).unwrap();
    log::set_max_level(log::LevelFilter::Info);
    let dir: PathBuf = std::env::temp_dir().join(format!("openstar-plugins-{}", std::process::id()));
    let names = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    install(&dir, "hello", "", "");

    // Installed is not enabled.
    assert!(Plugins::load(&dir, &[]).is_empty());
    assert_eq!(logged(), ["plugin hello is installed but not enabled"]);

    // Named twice it runs once.
    let mut plugins = Plugins::load(&dir, &names(&["hello", "hello"]));
    assert_eq!(plugins.len(), 1);
    plugins.frame(0.01);
    plugins.frame(0.01);
    drop(plugins);
    assert_eq!(logged(), ["hello: hello", "plugin hello: Hello 1.0.0 runs", "hello: the first frame", "hello: goodbye after 2 frames"]);

    // What is wrong with one keeps neither the client nor the others from running.
    install(&dir, "newer", "api = 1", "api = 2");
    install(&dir, "escapes", "\"hello_plugin\"", "\"../hello/hello_plugin\"");
    install(&dir, "lost", "\"hello_plugin\"", "\"nothing\"");
    let plugins = Plugins::load(&dir, &names(&["newer", "escapes", "lost", "../hello", "", "absent", "hello"]));
    assert_eq!(plugins.len(), 1);
    drop(plugins);
    let lines = logged();
    let failed = |id: &str, why: &str| {
        let start = format!("plugin {id} is not loaded: ");
        assert!(lines.iter().any(|l| l.starts_with(&start) && l.contains(why)), "{id}: {lines:#?}");
    };
    failed("newer", "interface 2");
    failed("escapes", "not a plugin's name");
    failed("lost", "cannot load");
    failed("../hello", "not a plugin's name");
    failed("", "not a plugin's name");
    failed("absent", "cannot read");

    // Windows keeps a loaded library's file, so this may leave some.
    std::fs::remove_dir_all(&dir).ok();
}
