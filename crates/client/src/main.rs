//! Openstar client — entry point.
//!
//! Brings up a Vulkan-rendered window showing the login screen and drives the
//! network handshake against the configured server (default `192.168.1.11`).
//!
//! MVP milestone: the window shows the login form, "Connect" performs the TCP +
//! protocol handshake, and the status line reaches **Connected** on success.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod renderer;

use openstar_net::{Character, NetEvent, NetHandle, ServerConfig, Status};
use renderer::GfxContext;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

const CONFIG_PATH: &str = "config/client.toml";

struct LoginState {
    username: String,
    password: String,
    host: String,
    port: String,
    status: Status,
    log: Vec<String>,
    characters: Vec<Character>,
    selected: Option<u64>,
}

impl LoginState {
    fn new(cfg: &ServerConfig) -> Self {
        LoginState {
            username: String::new(),
            password: String::new(),
            host: cfg.host.clone(),
            port: cfg.port.to_string(),
            status: Status::Idle,
            log: vec!["Openstar client ready.".into()],
            characters: Vec::new(),
            selected: None,
        }
    }

    fn push_log(&mut self, line: impl Into<String>) {
        self.log.push(line.into());
        if self.log.len() > 200 {
            let drop = self.log.len() - 200;
            self.log.drain(0..drop);
        }
    }

    fn status_text(&self) -> (egui::Color32, String) {
        match &self.status {
            Status::Idle => (egui::Color32::GRAY, "Not connected".into()),
            Status::Connecting => (egui::Color32::YELLOW, "Connecting…".into()),
            Status::Handshaking => (egui::Color32::YELLOW, "Handshaking…".into()),
            Status::Connected => (egui::Color32::LIGHT_GREEN, "Connected — handshake OK".into()),
            Status::Authenticating => (egui::Color32::YELLOW, "Authenticating…".into()),
            Status::ConnectingWorld => (egui::Color32::YELLOW, "Connecting to world server…".into()),
            Status::CharacterList => (egui::Color32::LIGHT_GREEN, "Choose a character".into()),
            Status::EnteringWorld => (egui::Color32::YELLOW, "Entering world…".into()),
            Status::InWorld => (egui::Color32::GREEN, "In world".into()),
            Status::Authenticated => (egui::Color32::GREEN, "Logged in".into()),
            Status::Failed(e) => (egui::Color32::LIGHT_RED, format!("Failed: {e}")),
        }
    }
}

/// WildStar race ids → names (0/unknown shown numerically by the caller).
fn race_name(id: u8) -> &'static str {
    match id {
        1 => "Human",
        3 => "Granok",
        4 => "Aurin",
        5 => "Draken",
        12 => "Mechari",
        13 => "Chua",
        16 => "Mordesh",
        _ => "Race?",
    }
}

/// WildStar class ids → names.
fn class_name(id: u8) -> &'static str {
    match id {
        1 => "Warrior",
        2 => "Engineer",
        3 => "Esper",
        4 => "Medic",
        5 => "Stalker",
        7 => "Spellslinger",
        _ => "Class?",
    }
}

fn sex_name(id: u8) -> &'static str {
    match id {
        0 => "Male",
        1 => "Female",
        _ => "?",
    }
}

enum UiAction {
    Connect,
    Login,
    Disconnect,
    EnterWorld(u64),
}

struct App {
    cfg: ServerConfig,
    window: Option<Arc<Window>>,
    gfx: Option<GfxContext>,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    login: LoginState,
    net: Option<NetHandle>,
}

impl App {
    fn new(cfg: ServerConfig) -> Self {
        let login = LoginState::new(&cfg);
        App {
            cfg,
            window: None,
            gfx: None,
            egui_ctx: egui::Context::default(),
            egui_state: None,
            login,
            net: None,
        }
    }

    fn draw_frame(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(window), Some(gfx), Some(egui_state)) =
            (self.window.as_ref(), self.gfx.as_mut(), self.egui_state.as_mut())
        else {
            return;
        };

        let raw_input = egui_state.take_egui_input(window);
        let login = &mut self.login;
        let net_active = self.net.is_some();
        let mut action: Option<UiAction> = None;
        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            action = draw_login(ctx, login, net_active);
        });
        egui_state.handle_platform_output(window, full_output.platform_output);
        let ppp = full_output.pixels_per_point;
        let primitives = self.egui_ctx.tessellate(full_output.shapes, ppp);

        if let Err(e) = gfx.render(window, ppp, &primitives, &full_output.textures_delta) {
            log::error!("render error: {e}");
            event_loop.exit();
            return;
        }

        match action {
            Some(UiAction::Connect) => {
                let port = self.login.port.parse::<u16>().unwrap_or(self.cfg.port);
                let this_cfg = ServerConfig {
                    host: self.login.host.clone(),
                    port,
                    ..self.cfg.clone()
                };
                self.login.push_log(format!("connecting to {}:{}", this_cfg.host, port));
                self.net = Some(openstar_net::connect(this_cfg));
            }
            Some(UiAction::Login) => {
                if let Some(h) = &self.net {
                    h.submit_credentials(self.login.username.clone(), self.login.password.clone());
                }
            }
            Some(UiAction::Disconnect) => {
                self.net = None; // Drop disconnects + joins the thread.
                self.login.status = Status::Idle;
                self.login.characters.clear();
                self.login.selected = None;
            }
            Some(UiAction::EnterWorld(id)) => {
                if let Some(h) = &self.net {
                    h.select_character(id);
                }
            }
            None => {}
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Openstar — WildStar (Vulkan)")
            .with_inner_size(winit::dpi::LogicalSize::new(960.0, 600.0));
        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));

        let gfx = match GfxContext::new(&window) {
            Ok(g) => g,
            Err(e) => {
                log::error!("Vulkan init failed: {e:#}");
                event_loop.exit();
                return;
            }
        };

        let egui_state = egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            None,
            None,
            None,
        );

        self.window = Some(window);
        self.gfx = Some(gfx);
        self.egui_state = Some(egui_state);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _id: WindowId,
        event: WindowEvent,
    ) {
        // Drain network events into the UI state.
        if let Some(handle) = &self.net {
            while let Ok(ev) = handle.events.try_recv() {
                match ev {
                    NetEvent::Status(s) => self.login.status = s,
                    NetEvent::Log(l) => self.login.push_log(l),
                    NetEvent::Characters(chars) => {
                        self.login.selected = chars.first().map(|c| c.id);
                        self.login.characters = chars;
                    }
                }
            }
        }

        if let (Some(window), Some(egui_state)) = (self.window.as_ref(), self.egui_state.as_mut()) {
            let resp = egui_state.on_window_event(window, &event);
            if resp.repaint {
                window.request_redraw();
            }
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.draw_frame(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let cfg = ServerConfig::load_or_default(CONFIG_PATH);
    log::info!("server target {}:{}", cfg.host, cfg.port);

    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::new(cfg);
    event_loop.run_app(&mut app)?;
    Ok(())
}

fn draw_login(ctx: &egui::Context, login: &mut LoginState, connected: bool) -> Option<UiAction> {
    let mut action = None;

    egui::TopBottomPanel::bottom("log_panel").resizable(true).show(ctx, |ui| {
        ui.label(egui::RichText::new("Log").strong());
        egui::ScrollArea::vertical().max_height(120.0).stick_to_bottom(true).show(ui, |ui| {
            for line in &login.log {
                ui.monospace(line);
            }
        });
    });

    // Once the world server has returned characters, show the selection screen.
    if !login.characters.is_empty() {
        egui::CentralPanel::default().show(ctx, |ui| {
            action = draw_character_select(ui, login);
        });
        return action;
    }

    egui::CentralPanel::default().show(ctx, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(24.0);
            ui.heading("WILDSTAR");
            ui.label(egui::RichText::new("Openstar client — Vulkan").italics().weak());
            ui.add_space(16.0);
        });

        egui::Frame::group(ui.style()).show(ui, |ui| {
            egui::Grid::new("server_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                ui.label("Server");
                ui.add_enabled(!connected, egui::TextEdit::singleline(&mut login.host));
                ui.end_row();

                ui.label("Port");
                ui.add_enabled(!connected, egui::TextEdit::singleline(&mut login.port));
                ui.end_row();

                ui.label("Username");
                ui.text_edit_singleline(&mut login.username);
                ui.end_row();

                ui.label("Password");
                ui.add(egui::TextEdit::singleline(&mut login.password).password(true));
                ui.end_row();
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if !connected {
                    if ui.button("Connect").clicked() {
                        action = Some(UiAction::Connect);
                    }
                } else {
                    let can_login = matches!(login.status, Status::Connected);
                    if ui.add_enabled(can_login, egui::Button::new("Log In")).clicked() {
                        action = Some(UiAction::Login);
                    }
                    if ui.button("Disconnect").clicked() {
                        action = Some(UiAction::Disconnect);
                    }
                }
            });
        });

        ui.add_space(12.0);
        let (color, text) = login.status_text();
        ui.horizontal(|ui| {
            ui.label("Status:");
            ui.colored_label(color, text);
        });
    });

    action
}

/// The character-selection screen, shown after the world server returns the list.
fn draw_character_select(ui: &mut egui::Ui, login: &mut LoginState) -> Option<UiAction> {
    let mut action = None;

    ui.vertical_centered(|ui| {
        ui.add_space(16.0);
        ui.heading("Select your character");
        ui.label(
            egui::RichText::new(format!("{} on this realm", login.characters.len()))
                .italics()
                .weak(),
        );
        ui.add_space(12.0);
    });

    let entering = matches!(login.status, Status::EnteringWorld);

    egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
        for c in &login.characters {
            let selected = login.selected == Some(c.id);
            let label = format!(
                "{}\nLevel {} {} {} ({})",
                c.name,
                c.level,
                sex_name(c.sex),
                race_name(c.race),
                class_name(c.class),
            );
            let resp = ui.selectable_label(selected, egui::RichText::new(label));
            if resp.clicked() {
                login.selected = Some(c.id);
            }
            // Double-clicking a character enters the world directly.
            if resp.double_clicked() && !entering {
                action = Some(UiAction::EnterWorld(c.id));
            }
            ui.add_space(4.0);
        }
    });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        let can_enter = login.selected.is_some() && !entering;
        if ui.add_enabled(can_enter, egui::Button::new("Enter World")).clicked() {
            if let Some(id) = login.selected {
                action = Some(UiAction::EnterWorld(id));
            }
        }
        if ui.button("Disconnect").clicked() {
            action = Some(UiAction::Disconnect);
        }
    });

    ui.add_space(8.0);
    let (color, text) = login.status_text();
    ui.horizontal(|ui| {
        ui.label("Status:");
        ui.colored_label(color, text);
    });

    action
}
