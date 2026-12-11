//! The client's Lua host: owns the PreGame environment's [`LuaRuntime`],
//! drives it once per frame (timers, modifier keys, profiler frame) and draws
//! the profiler overlay (F9).
//!
//! At startup it loads the addons the client's PreGame setup loads before any
//! screen (FUN_140040310 step 5): `UI/Util` from the game data. The screens'
//! own addons (Login, CharacterSelection, ...) need the window system
//! (`Apollo.LoadForm`, `XmlDoc`) and are not loaded yet.
//!
//! Debug switches:
//! - `OPENSTAR_LUA_OVERLAY=1`: show the profiler overlay from startup.
//! - `OPENSTAR_LUA_SCRIPT=<file.lua>`: run a Lua file at startup (attributed to
//!   the addon name `DebugScript`), e.g. to load-test the runtime.
//! - Profiler thresholds: see `ProfilerConfig::from_env` in `openstar-lua`.

use std::time::{Duration, Instant};

use openstar_lua::{AddonStatus, FrameSample, KeyMods, LuaRuntime, PreGameLib};
use openstar_vfs::FileSystem;

/// Addon name the startup debug script is attributed to.
const DEBUG_SCRIPT_ADDON: &str = "DebugScript";

/// Addons loaded into PreGame before any screen (FUN_140040310).
const PREGAME_BASE_ADDONS: &[&str] = &["UI/Util"];

pub struct LuaHost {
    runtime: LuaRuntime,
    overlay_open: bool,
    last_frame: FrameSample,
    last_update: Instant,
}

/// Reads addon files from the mounted archives. The UI lives in `ClientData`;
/// the localised archive is tried first in case it overrides a file.
/// **PROVISIONAL**: whether the client lets `ClientDataEN` override UI files.
fn read_ui_file(fs: &FileSystem, path: &str) -> Option<Vec<u8>> {
    ["ClientDataEN", "ClientData"]
        .iter()
        .find_map(|archive| fs.read(&format!("{archive}://{path}")).ok())
}

impl LuaHost {
    /// Create the PreGame runtime, load its base addons from `fs`, and run
    /// the debug script, if any. Failures are logged (and pushed to
    /// `log_line`) rather than fatal: the client works without Lua.
    pub fn new(fs: Option<&FileSystem>, mut log_line: impl FnMut(String)) -> Option<Self> {
        let mut runtime = match LuaRuntime::new() {
            Ok(rt) => rt,
            Err(e) => {
                log_line(format!("Lua runtime unavailable: {e}"));
                return None;
            }
        };
        if let Err(e) = runtime.register(PreGameLib) {
            log_line(format!("PreGameLib unavailable: {e}"));
        }
        if let Some(fs) = fs {
            let source = |path: &str| read_ui_file(fs, path);
            for folder in PREGAME_BASE_ADDONS {
                match runtime.add_addon(&source, folder) {
                    Ok(_) => {}
                    Err(e) => log_line(format!("addon {folder}: {e}")),
                }
            }
            runtime.load_addons();
            for a in runtime.addons() {
                let state = match a.status {
                    AddonStatus::Running => "loaded".to_owned(),
                    other => format!("{other:?}: {}", a.errors.join("; ")),
                };
                log_line(format!("addon {}: {state}", a.name));
            }
        }
        log::info!(
            "Lua runtime started ({} KiB heap)",
            runtime.memory_bytes() / 1024
        );

        if let Ok(path) = std::env::var("OPENSTAR_LUA_SCRIPT") {
            match std::fs::read(&path) {
                Ok(src) => match runtime.exec(DEBUG_SCRIPT_ADDON, &path, &src) {
                    Ok(()) => log_line(format!("ran Lua script {path}")),
                    Err(e) => log_line(format!("Lua script {path} failed: {e}")),
                },
                Err(e) => log_line(format!("cannot read Lua script {path}: {e}")),
            }
        }

        Some(Self {
            runtime,
            overlay_open: std::env::var("OPENSTAR_LUA_OVERLAY").is_ok(),
            last_frame: FrameSample::default(),
            last_update: Instant::now(),
        })
    }

    /// Run the frame's Lua work (timers, async addon loads) and close the
    /// profiler frame. Call once per rendered frame.
    pub fn end_frame(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_update).as_secs_f64();
        self.last_update = now;
        self.runtime.update(dt);
        self.last_frame = self.runtime.end_frame();
    }

    /// Pass input to Lua, handle the overlay toggle and draw the overlay if it
    /// is open.
    pub fn ui(&mut self, ctx: &egui::Context) {
        let m = ctx.input(|i| i.modifiers);
        self.runtime.set_key_mods(KeyMods {
            shift: m.shift,
            control: m.ctrl,
            alt: m.alt,
        });
        if ctx.input(|i| i.key_pressed(egui::Key::F9)) {
            self.overlay_open = !self.overlay_open;
        }
        if !self.overlay_open {
            return;
        }
        let mut open = true;
        egui::Window::new("Lua profiler")
            .open(&mut open)
            .default_pos([12.0, 12.0])
            .default_width(520.0)
            .resizable(true)
            .show(ctx, |ui| self.overlay_contents(ui));
        self.overlay_open &= open;
    }

    fn overlay_contents(&mut self, ui: &mut egui::Ui) {
        let p = self.runtime.profiler();
        let budget = p.config().frame_budget;
        let (avg, worst) = p.frame_time_summary();
        let frame = self.last_frame;

        ui.label(format!(
            "frame {}: {:.3} ms, {} call(s)   avg {:.3} ms   worst {:.3} ms   budget {:.1} ms",
            frame.index,
            ms(frame.lua_time),
            frame.calls,
            ms(avg),
            ms(worst),
            ms(budget),
        ));
        ui.label(format!(
            "heap {:.1} KiB",
            self.runtime.memory_bytes() as f64 / 1024.0
        ));

        let samples: Vec<Duration> = p.history().map(|f| f.lua_time).collect();
        frame_graph(ui, &samples, budget);

        ui.separator();
        let mut rows: Vec<_> = p.addons().collect();
        if rows.is_empty() {
            ui.weak("no addons loaded");
        }
        rows.sort_by_key(|(_, s)| std::cmp::Reverse(s.total_time));
        egui::ScrollArea::vertical()
            .max_height(260.0)
            .show(ui, |ui| {
                egui::Grid::new("lua_addons").striped(true).show(ui, |ui| {
                    for h in [
                        "addon", "calls", "total s", "max ms", "ms/frame", "mem KiB", "errs",
                    ] {
                        ui.strong(h);
                    }
                    ui.end_row();
                    for (name, s) in rows {
                        ui.label(name);
                        ui.monospace(s.total_calls.to_string());
                        ui.monospace(format!("{:.3}", s.total_time.as_secs_f64()));
                        ui.monospace(format!("{:.3}", ms(s.longest_call)));
                        let per_frame = ui.monospace(format!("{:.3}", ms(s.call_time_per_frame)));
                        if s.call_time_per_frame > budget {
                            per_frame.highlight();
                        }
                        ui.monospace(format!("{:.1}", s.memory_bytes as f64 / 1024.0));
                        ui.monospace(s.errors.to_string());
                        ui.end_row();
                    }
                });
            });

        drop(p);
        if ui.button("Reset counters").clicked() {
            self.runtime.profiler_mut().reset_counters();
        }
    }
}

/// Bar graph of Lua time per frame, scaled to twice the budget, with the
/// budget drawn as a line and frames over it in red.
fn frame_graph(ui: &mut egui::Ui, samples: &[Duration], budget: Duration) {
    let height = 48.0;
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 2.0, ui.visuals().extreme_bg_color);

    let scale = (budget.as_secs_f64() * 2.0).max(1e-6);
    let y_of = |d: Duration| rect.bottom() - (d.as_secs_f64() / scale).min(1.0) as f32 * height;
    if !samples.is_empty() {
        let w = rect.width() / samples.len() as f32;
        for (i, &d) in samples.iter().enumerate() {
            let x = rect.left() + i as f32 * w;
            let colour = if d > budget {
                egui::Color32::from_rgb(220, 70, 60)
            } else {
                egui::Color32::from_rgb(90, 170, 220)
            };
            let bar = egui::Rect::from_min_max(
                egui::pos2(x, y_of(d)),
                egui::pos2(x + w.max(1.0), rect.bottom()),
            );
            painter.rect_filled(bar, egui::Rounding::ZERO, colour);
        }
    }
    let y = y_of(budget);
    painter.line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(240, 200, 80)),
    );
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}
