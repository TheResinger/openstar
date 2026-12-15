//! Headless client (`openstar --headless`): logs in, enters the world with a
//! character, loads the in-game UI addons into a Lua state (no window, no GPU),
//! and drives the player with typed or scripted movement commands. It is how
//! we check that the server and our client agree on world entry and
//! movement before there is a 3D world to walk in.
//!
//! Verification uses the server's `!where` chat command (a test-server
//! command, not part of the client): it replies on the System channel with the
//! position the server holds for the player, and that position is the one our
//! `ClientEntityCommand`s update. `verify` walks a few metres and checks that
//! the server's position followed.
//!
//! What is real and what is not:
//! - The login, world entry, movement-control ack and entity commands follow
//!   the layouts in `spec/protocol/` (`crates/protocol/src/world.rs`; world
//!   entry in `spec/protocol/_WORLD-ENTRY.md`, movement in
//!   `0x0637-ClientUnitCommands.md`).
//! - The player is a point: no collision, gravity or terrain following. Its
//!   height stays where the server put it, which the test server accepts.
//! - The in-game addon set is every folder directly under `UI` or
//!   `UI/Addons` with a `toc.xml` that is not a PreGame, external-tool or
//!   options-screen addon: the folders the client's in-game setup
//!   (FUN_140538fd0) lists with FUN_1401396e0. It also reads the per-user
//!   `Addons.xml` (FUN_1401380c0) and the user's `Addons` folder, which
//!   headless has none of. **PROVISIONAL**: the load order.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::BufRead;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use openstar_lua::openstar_ui::{UiFiles, WindowTree};
use openstar_lua::openstar_rules::CombatUnit;
use openstar_lua::{rez_type, AccountItemLib, ChatSystemLib, CostumesLib, GuildLib, GuildTypeLib, RewardTrackLib, RewardTrackTypeLib, ChallengesLib, ChallengesTypeLib, MailSystemLib, ContentFinderLib, CsisLib, CreddExchangeLib, CraftingLib, GalacticArchiveArticleLib, GalacticArchiveEntryLib, MarketplaceLib, FriendshipLib, HazardsLib, CustomerSurveyLib, CustomerSurveyTypeLib, LiveEventsLib, MatchMakingEntryLib, TooltipLib, HousingLib, AddonStatus, GroupLib, MatchMakingLib, MatchingGameLib, PublicEventLib, PublicEventsLib, StorefrontLib, ClientRequest, CombatFloaterLib, DialogSysLib, GameInfo, GameLib, CombatEvent, ItemLib, LuaRuntime, MoneyLib, P2PTradingLib, PathEpisodeLib, PathMissionLib, QuestLogLib, EpisodeLib, PlayerPathLib, QuestLib, SpellLib, UnitLib, Units};
use openstar_net::{NetEvent, NetHandle, ServerConfig, Status};
use openstar_protocol::commands::{chat_channel, chat_line, last_position, set_position, set_rotation};
use openstar_protocol::wire::{AnyMessage, ClientUnitCommands, TargetUnitChanged};
use openstar_vfs::FileSystem;

use crate::config::DataConfig;
use crate::lua_host::{load_ui_resources, read_ui_file, VfsFiles};

/// Walking speed, kept low so the test server accepts every step.
/// **PROVISIONAL**: the real client's run speed is a unit property.
const DEFAULT_SPEED: f32 = 7.0;

/// Movement send interval until the server gives one
/// (`spec/protocol/0x0070-MovementSendIntervalUpdate.md`: the client clamps
/// it to 25..1000 ms). **PROVISIONAL**: 125 ms is what the test server sends.
const DEFAULT_INTERVAL: Duration = Duration::from_millis(125);

/// How long to wait for a `!where` reply.
const WHERE_TIMEOUT: Duration = Duration::from_secs(5);

/// The verify check passes when the server's position is within this many
/// metres of where we walked to.
const VERIFY_TOLERANCE: f32 = 0.5;

/// Strata for the in-game window tree. **PROVISIONAL**: the in-game strata
/// list is not traced; the forms fall back to the default stratum.
const INGAME_STRATA: &[&str] = &["DefaultStratum"];

/// Addon folders loaded before the others (the shared helpers).
const BASE_ADDONS: &[&str] = &["UI/Util"];

pub struct Options {
    pub email: String,
    pub password: String,
    /// Character index or name (case-insensitive). Default: the first.
    pub character: Option<String>,
    /// Commands to run in order (from `--cmd` and `--script`).
    pub commands: Vec<String>,
    /// Keep reading stdin after the scripted commands finish.
    pub interactive: bool,
    /// Load the in-game addons.
    pub ui: bool,
    /// Server host override (`--host`), for a server elsewhere than the
    /// config's `host` (e.g. localhost).
    pub host: Option<String>,
}

impl Options {
    /// Parse the arguments after `--headless`:
    /// `[<email> <password>] [--host <host>] [--char <index|name>] [--cmd "<c>; <c>"]
    /// [--script <file>] [--verify [<metres>]] [--no-ui] [--interactive]`.
    /// The credentials default to `OPENSTAR_EMAIL` / `OPENSTAR_PASSWORD`.
    pub fn parse(args: &[String]) -> anyhow::Result<Self> {
        let mut positional = Vec::new();
        let mut o = Options {
            email: std::env::var("OPENSTAR_EMAIL").unwrap_or_default(),
            password: std::env::var("OPENSTAR_PASSWORD").unwrap_or_default(),
            character: None,
            commands: Vec::new(),
            interactive: false,
            ui: true,
            host: None,
        };
        let mut scripted = false;
        let mut it = args.iter().peekable();
        while let Some(a) = it.next() {
            let mut value = |flag: &str| {
                it.next().cloned().ok_or_else(|| anyhow::anyhow!("{flag} needs a value"))
            };
            match a.as_str() {
                "--char" => o.character = Some(value("--char")?),
                "--host" => o.host = Some(value("--host")?),
                "--cmd" => {
                    o.commands.extend(split_commands(&value("--cmd")?));
                    scripted = true;
                }
                "--script" => {
                    let path = value("--script")?;
                    let text = std::fs::read_to_string(&path)
                        .map_err(|e| anyhow::anyhow!("cannot read script {path}: {e}"))?;
                    o.commands.extend(
                        text.lines()
                            .map(str::trim)
                            .filter(|l| !l.is_empty() && !l.starts_with('#'))
                            .map(str::to_owned),
                    );
                    scripted = true;
                }
                "--verify" => {
                    let metres = it.next_if(|s| s.parse::<f32>().is_ok()).cloned();
                    o.commands.push(match metres {
                        Some(m) => format!("verify {m}"),
                        None => "verify".to_owned(),
                    });
                    scripted = true;
                }
                "--no-ui" => o.ui = false,
                "--interactive" => o.interactive = true,
                s if s.starts_with("--") => anyhow::bail!("unknown option {s}"),
                _ => positional.push(a.clone()),
            }
        }
        if let [email, password, ..] = positional.as_slice() {
            o.email = email.clone();
            o.password = password.clone();
        }
        if o.email.is_empty() || o.password.is_empty() {
            anyhow::bail!(
                "usage: openstar --headless [<email> <password>] [--host <host>] [--char <index|name>] \
                 [--cmd \"<c>; <c>\"] [--script <file>] [--verify [<metres>]] [--no-ui] \
                 [--interactive]\n(or set OPENSTAR_EMAIL / OPENSTAR_PASSWORD)"
            );
        }
        if !scripted {
            o.interactive = true;
        }
        Ok(o)
    }
}

fn split_commands(s: &str) -> Vec<String> {
    s.split(';').map(str::trim).filter(|c| !c.is_empty()).map(str::to_owned).collect()
}

const HELP: &str = "\
commands:
  where                 ask the server where we are (!where); prints its position
  pos                   our own idea of where we are
  move <dx> <dz> [<dy>] walk by an offset in world axes (metres)
  forward <m>           walk along our facing (negative: backwards)
  goto <x> <y> <z>      walk to a point
  turn <degrees>        turn on the spot (positive: to the left)
  face <degrees>        face an absolute yaw
  stop                  stop walking
  speed <m/s>           walking speed (default 7)
  say <text>            send a chat line on Say (a leading ! is a server command)
  wait <seconds>        pause the command queue
  waitmove              pause until we stop walking
  verify [<m>]          walk <m> metres (default 5) and check the server followed
  units [<id>]          units the server registered; with an id (or `me`), its vitals, level and cast
  units near [<n>]      the <n> (default 10) nearest units with health, nearest first
  combat [me|all|off]   which combat events to print (default: ours)
  abilities             our ability list: index, Spell4Base id, tier, Spell4 id
  target [<id>|nearest|none]  the unit our casts aim at (no argument: show it)
  approach [<m>]        walk to within <m> metres (default 3) of our target
  cast <index> [<id>]   cast the ability at that list index (0x009A CastAbilitySlot)
  press <index> [<id>]  press and release its action-bar button (0x04DB AbilityButton)
  death                 our death state: timers, the ways back on offer, their cost
  resurrect <how>       come back: here, holocrypt, caster, exit or token (0x015A ResurrectRequest)
  money                 what the character and the account hold of each currency
  items                 the character's items: location, slot, item id, stack, charges
  addons                in-game addon report
  lua <code>            run Lua in the in-game UI state
  help                  this text
  quit                  log out and exit";

/// Run the headless client until `quit`, the end of stdin or of the script.
/// Returns an error when the session fails or a `verify` check fails.
pub fn run(cfg: &ServerConfig, data_cfg: &DataConfig, opts: Options) -> anyhow::Result<()> {
    let data_dir = data_cfg.resolve_data_dir();
    let fs = match FileSystem::mount(&data_dir) {
        Ok(fs) => Some(Arc::new(fs)),
        Err(e) => {
            log::warn!("no game data at {} ({e}); the UI will not load", data_dir.display());
            None
        }
    };

    let mut cfg = cfg.clone();
    if let Some(host) = &opts.host {
        cfg.host = host.clone();
    }
    let crate::Login { handle, characters, messages: pregame, server_time } =
        crate::login_keeping_messages(&cfg, &opts.email, &opts.password)?;
    println!("{} character(s):", characters.len());
    for (i, ch) in characters.iter().enumerate() {
        println!(
            "  [{i}] {} (id {}, level {}): world {} at {:?}",
            ch.name, ch.id, ch.level, ch.world_id, ch.position
        );
    }
    let ch = match &opts.character {
        None => characters.first(),
        Some(sel) => match sel.parse::<usize>() {
            Ok(i) => characters.get(i),
            Err(_) => characters.iter().find(|c| c.name.eq_ignore_ascii_case(sel)),
        },
    }
    .ok_or_else(|| anyhow::anyhow!("no such character: {:?}", opts.character))?;
    println!("entering the world as {}", ch.name);
    handle.select_character(ch.id);

    let units = Rc::new(crate::units::load(fs.as_deref()));
    for m in &pregame {
        units.apply_pregame(m);
    }
    let info = Rc::new(GameInfo::default());
    *info.character_name.borrow_mut() = ch.name.clone();
    *info.wall_clock.borrow_mut() = Some(Rc::new(crate::wall_clock::SystemClock));
    if let Some((server, client)) = server_time {
        info.set_server_filetime(server, client);
    }
    let mut session = Session::new(handle, Rc::clone(&units), Rc::clone(&info));
    session.zones = fs.clone().map(crate::world::ZoneProbe::new);
    session.wait_in_world()?;
    info.loaded.set(true);

    let ui = match (&fs, opts.ui) {
        (Some(fs), true) => load_ingame_ui(fs, units, info),
        _ => None,
    };
    if let Some(ui) = &ui {
        ui.print_report(false);
    }

    let stdin = if opts.interactive { Some(spawn_stdin()) } else { None };
    if opts.interactive {
        println!("type `help` for commands");
    }
    session.run(opts.commands, stdin, ui.as_ref())
}

/// Read stdin lines on a thread (blocking reads can't share the main loop).
fn spawn_stdin() -> Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("stdin".into())
        .spawn(move || {
            for line in std::io::stdin().lock().lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        })
        .expect("spawn stdin thread");
    rx
}

/// The in-world state of the session and its movement.
struct Session {
    net: NetHandle,
    /// Our unit (ServerPlayerChanged).
    unit: Option<u32>,
    /// The units the server has registered, kept from its unit messages.
    units: Rc<Units>,
    /// The last position the server gave each other unit (0x0262 / 0x0638 SetPosition).
    positions: HashMap<u32, [f32; 3]>,
    /// The unit our casts aim at (0: none).
    cast_target: u32,
    /// Which combat events to print.
    combat_log: CombatLog,
    /// Whether we control our unit (ServerMovementControl names it).
    control: bool,
    world_id: u32,
    /// What `GameLib` reports of the session.
    info: Rc<GameInfo>,
    position: [f32; 3],
    yaw: f32,
    /// The facing last sent to the server.
    sent_yaw: Option<f32>,
    target: Option<[f32; 3]>,
    speed: f32,
    interval: Duration,
    last_step: Instant,
    started: Instant,
    chat_seq: u16,
    /// A `!where` in flight, and the last answer.
    where_sent: Option<Instant>,
    last_where: Option<[f32; 3]>,
    /// The walk a `verify` is checking: where we should end up, and how far.
    verify: Option<([f32; 3], f32)>,
    failures: Vec<String>,
    /// The terrain zone under our unit, read each loop (`None` without game data).
    zones: Option<crate::world::ZoneProbe>,
}

/// Which combat events the session prints.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CombatLog {
    Off,
    /// Those our unit casts or is hit by.
    Mine,
    All,
}

/// What a queued command is waiting for before the next one may run.
enum Block {
    None,
    Until(Instant),
    Stopped,
    Where,
}

/// What a command asks of the queue.
enum Flow {
    Quit,
    Block(Block),
    /// Run these commands next, before the rest of the queue.
    Expand(Vec<String>),
}

impl Session {
    fn new(net: NetHandle, units: Rc<Units>, info: Rc<GameInfo>) -> Self {
        let now = Instant::now();
        Session {
            net,
            unit: None,
            units,
            positions: HashMap::new(),
            cast_target: 0,
            combat_log: CombatLog::Mine,
            control: false,
            world_id: 0,
            info,
            position: [0.0; 3],
            yaw: 0.0,
            sent_yaw: None,
            target: None,
            speed: DEFAULT_SPEED,
            interval: DEFAULT_INTERVAL,
            last_step: now,
            started: now,
            chat_seq: 0,
            where_sent: None,
            last_where: None,
            verify: None,
            failures: Vec::new(),
            zones: None,
        }
    }

    /// Pump events until `ServerPlayerEnteredWorld`.
    fn wait_in_world(&mut self) -> anyhow::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            if Instant::now() >= deadline {
                anyhow::bail!("timed out entering the world");
            }
            match self.net.events.recv_timeout(Duration::from_millis(200)) {
                Ok(NetEvent::Status(Status::InWorld)) => {
                    println!(
                        "in world {} at {} (unit {})",
                        self.world_id,
                        fmt_pos(self.position),
                        self.unit.map_or("?".into(), |u| format!("{u:#x}"))
                    );
                    return Ok(());
                }
                Ok(ev) => self.on_event(ev)?,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    anyhow::bail!("connection ended before entering the world")
                }
            }
        }
    }

    fn on_event(&mut self, ev: NetEvent) -> anyhow::Result<()> {
        match ev {
            NetEvent::Status(Status::Failed(e)) => anyhow::bail!("session failed: {e}"),
            NetEvent::Status(s) => log::debug!("status {s:?}"),
            NetEvent::Log(l) => log::debug!("[net] {l}"),
            NetEvent::Characters(_) => {}
            NetEvent::ServerTime(t) => {
                let (server, client) = crate::wall_clock::server_time_sample(t);
                self.info.set_server_filetime(server, client);
            }
            NetEvent::ChangeWorld(cw) => {
                println!(
                    "ServerChangeWorld: world {} at {} yaw {:.3}",
                    cw.world_id,
                    fmt_pos(cw.position),
                    cw.yaw
                );
                self.world_id = cw.world_id;
                self.info.world_id.set(cw.world_id);
                self.position = cw.position;
                self.yaw = cw.yaw;
                self.sent_yaw = Some(cw.yaw);
                self.target = None;
                // A new world registers its units afresh.
                self.units.clear();
                self.positions.clear();
                self.cast_target = 0;
            }
            NetEvent::PlayerUnit(u) => {
                self.unit = Some(u);
                self.units.set_player(Some(u));
            }
            NetEvent::InstanceSettings(s) => {
                self.units.world_settings(&s);
                if s.movement_send_interval_ms > 0 {
                    self.interval = Duration::from_millis(s.movement_send_interval_ms.into());
                }
            }
            NetEvent::MovementControl(m) => {
                let ours = m.unit_id != 0 && Some(m.unit_id) == self.unit;
                if ours != self.control {
                    println!(
                        "{}",
                        if ours { "movement control: ours" } else { "movement control: taken away" }
                    );
                }
                self.control = ours;
            }
            NetEvent::EntityCommand(c) => {
                // The server moving our own unit: a correction or a forced move.
                if Some(c.unit_id) == self.unit {
                    if let Some(p) = last_position(&c.commands) {
                        println!("server moved us to {}", fmt_pos(p));
                        self.position = p;
                        self.target = None;
                    }
                } else if let Some(p) = last_position(&c.commands) {
                    self.positions.insert(c.unit_id, p);
                }
            }
            NetEvent::Chat(c) => {
                let text = c.text.text.to_string_lossy();
                let from = c.sender_name.to_string_lossy();
                if let Some(p) = parse_where(&text) {
                    self.last_where = Some(p);
                    self.where_sent = None;
                }
                if from.is_empty() {
                    println!("[chat {}] {}", c.channel.r#type, text);
                } else {
                    println!("[chat {}] {}: {}", c.channel.r#type, from, text);
                }
            }
            NetEvent::Message(m) => {
                match &*m {
                    AnyMessage::RegisterWorldUnit(r) => {
                        if let Some(p) = last_position(&r.entries_98) {
                            self.positions.insert(r.unit_id, p);
                        }
                    }
                    AnyMessage::UnitDestroy(d) => {
                        self.positions.remove(&d.unit_id);
                    }
                    _ => {}
                }
                if !self.units.apply(&m) {
                    log::trace!("net: {} (0x{:04X})", m.name(), m.opcode());
                }
            }
        }
        Ok(())
    }

    /// The main loop: events, commands, movement, UI timers.
    fn run(
        &mut self,
        script: Vec<String>,
        stdin: Option<Receiver<String>>,
        ui: Option<&IngameUi>,
    ) -> anyhow::Result<()> {
        let mut queue: VecDeque<String> = script.into();
        let mut block = Block::None;
        let mut stdin_open = stdin.is_some();
        let mut last_frame = Instant::now();
        loop {
            self.units.set_clock(self.started.elapsed().as_millis() as u32);
            // FUN_14053a990 compares the unit's zone with the world's every frame (`SubZoneChanged`).
            self.units.set_player_position(self.position);
            if let Some(zones) = &mut self.zones {
                self.units.set_player_zone(zones.zone(self.world_id, self.position[0], self.position[2]));
            }
            loop {
                match self.net.events.try_recv() {
                    Ok(ev) => self.on_event(ev)?,
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => anyhow::bail!("connection closed"),
                }
            }
            if let Some(rx) = &stdin {
                loop {
                    match rx.try_recv() {
                        Ok(line) => queue.extend(split_commands(&line)),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            stdin_open = false;
                            break;
                        }
                    }
                }
            }

            // Run queued commands until one blocks.
            loop {
                if !self.unblocked(&mut block) {
                    break;
                }
                let Some(cmd) = queue.pop_front() else { break };
                match self.command(&cmd, ui)? {
                    Some(Flow::Quit) => return self.finish(),
                    Some(Flow::Block(b)) => block = b,
                    Some(Flow::Expand(cmds)) => {
                        for c in cmds.into_iter().rev() {
                            queue.push_front(c);
                        }
                    }
                    None => {}
                }
            }
            self.print_combat();
            // The Apollo events the messages raised (`CombatLog*`, `DamageOrHealingDone`, buffs, ...); without
            // addons they are dropped.
            match ui {
                Some(ui) => {
                    ui.runtime.fire_unit_events();
                    for r in ui.sound.drain() {
                        log::debug!("sound {r:?}");
                    }
                }
                None => drop(self.units.drain_ui_events()),
            }
            for r in self.units.drain_requests() {
                match r {
                    ClientRequest::Resurrect(m) => self.net.send(&m),
                    ClientRequest::LeavePendingRemoval(m) => self.net.send(&m),
                    ClientRequest::RequestRewardUpdate(m) => self.net.send(&m),
                    ClientRequest::PlayerPreference(m) => self.net.send(&m),
                    ClientRequest::IgnoreDuels(m) => self.net.send(&m),
                    ClientRequest::CancelTrade(m) => self.net.send(&m),
                    ClientRequest::RequestOwnedItemAuctions(m) => self.net.send(&m),
                    ClientRequest::RequestOwnedCommodityOrders(m) => self.net.send(&m),
                    ClientRequest::RequestCreddExchangeInfo(m) => self.net.send(&m),
                    ClientRequest::Target(m) => {
                        self.cast_target = m.target_unit_id;
                        self.net.send(&m);
                    }
                }
            }
            let idle = queue.is_empty() && matches!(block, Block::None) && self.target.is_none();
            if idle && !stdin_open {
                return self.finish();
            }

            if self.last_step.elapsed() >= self.interval {
                let dt = self.last_step.elapsed().as_secs_f32();
                self.last_step = Instant::now();
                self.step(dt);
            }
            if let Some(ui) = ui {
                ui.runtime.update(last_frame.elapsed().as_secs_f64());
                ui.runtime.dispatch_ui_events();
                last_frame = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn finish(&mut self) -> anyhow::Result<()> {
        self.net.disconnect();
        if self.failures.is_empty() {
            Ok(())
        } else {
            anyhow::bail!("{} check(s) failed:\n  {}", self.failures.len(), self.failures.join("\n  "))
        }
    }

    /// Whether the queue may run its next command; clears a finished block.
    fn unblocked(&mut self, block: &mut Block) -> bool {
        let done = match block {
            Block::None => true,
            Block::Until(t) => Instant::now() >= *t,
            Block::Stopped => self.target.is_none(),
            Block::Where => self.where_done(),
        };
        if done {
            *block = Block::None;
        }
        done
    }

    /// A `!where` has been answered or has timed out (and then counts as a
    /// failure).
    fn where_done(&mut self) -> bool {
        match self.where_sent {
            None => true,
            Some(t) if t.elapsed() >= WHERE_TIMEOUT => {
                self.where_sent = None;
                self.last_where = None;
                self.fail("no reply to !where".into());
                true
            }
            Some(_) => false,
        }
    }

    fn fail(&mut self, msg: String) {
        println!("FAIL: {msg}");
        self.failures.push(msg);
    }

    fn check_verify(&mut self) {
        let Some((expect, metres)) = self.verify.take() else { return };
        let Some(server) = self.last_where else {
            return; // already reported by where_done
        };
        let off = dist(server, expect);
        if off <= VERIFY_TOLERANCE {
            println!(
                "PASS: walked {metres} m; the server has us at {} ({off:.2} m from where we walked to)",
                fmt_pos(server)
            );
        } else {
            self.fail(format!(
                "walked {metres} m to {} but the server has us at {} ({off:.2} m off)",
                fmt_pos(expect),
                fmt_pos(server)
            ));
        }
    }

    fn command(&mut self, line: &str, ui: Option<&IngameUi>) -> anyhow::Result<Option<Flow>> {
        let mut words = line.split_whitespace();
        let Some(cmd) = words.next() else { return Ok(None) };
        let args: Vec<&str> = words.collect();
        let rest = line.trim_start()[cmd.len()..].trim();
        let nums: Vec<f32> = args.iter().filter_map(|a| a.parse().ok()).collect();
        let want = |n: usize, usage: &str| -> Option<()> {
            if nums.len() >= n && nums.len() == args.len() {
                Some(())
            } else {
                println!("usage: {usage}");
                None
            }
        };
        if !cmd.starts_with('_') {
            println!("> {line}");
        }
        match cmd {
            "help" | "?" => println!("{HELP}"),
            "quit" | "exit" => return Ok(Some(Flow::Quit)),
            "pos" => println!(
                "we are at {} yaw {:.1}° (world {}, control {})",
                fmt_pos(self.position),
                self.yaw.to_degrees(),
                self.world_id,
                self.control
            ),
            "where" => {
                self.send_chat("!where");
                self.where_sent = Some(Instant::now());
                return Ok(Some(Flow::Block(Block::Where)));
            }
            "say" => self.send_chat(rest),
            "move" => {
                if want(2, "move <dx> <dz> [<dy>]").is_some() {
                    let dy = nums.get(2).copied().unwrap_or(0.0);
                    let [x, y, z] = self.position;
                    self.target = Some([x + nums[0], y + dy, z + nums[1]]);
                }
            }
            "forward" => {
                if want(1, "forward <m>").is_some() {
                    let [dx, dz] = forward(self.yaw);
                    let [x, y, z] = self.position;
                    self.target = Some([x + dx * nums[0], y, z + dz * nums[0]]);
                }
            }
            "goto" => {
                if want(3, "goto <x> <y> <z>").is_some() {
                    self.target = Some([nums[0], nums[1], nums[2]]);
                }
            }
            "turn" => {
                if want(1, "turn <degrees>").is_some() {
                    self.yaw = wrap_angle(self.yaw + nums[0].to_radians());
                    self.send_movement(false);
                }
            }
            "face" => {
                if want(1, "face <degrees>").is_some() {
                    self.yaw = wrap_angle(nums[0].to_radians());
                    self.send_movement(false);
                }
            }
            "stop" => {
                self.target = None;
                self.send_movement(true);
            }
            "speed" => {
                if want(1, "speed <m/s>").is_some() {
                    self.speed = nums[0].max(0.1);
                }
            }
            "wait" => {
                if want(1, "wait <seconds>").is_some() {
                    let until = Instant::now() + Duration::from_secs_f32(nums[0].max(0.0));
                    return Ok(Some(Flow::Block(Block::Until(until))));
                }
            }
            "waitmove" => return Ok(Some(Flow::Block(Block::Stopped))),
            // `verify` asks where we are, walks, lets the last packet land,
            // asks again and compares (steps below, run through the queue so
            // events keep flowing).
            "verify" => {
                let metres = nums.first().copied().unwrap_or(5.0);
                return Ok(Some(Flow::Expand(vec![
                    "where".into(),
                    format!("_verify_walk {metres}"),
                    "waitmove".into(),
                    "wait 0.5".into(),
                    "where".into(),
                    "_verify_check".into(),
                ])));
            }
            "_verify_walk" => return Ok(self.verify_walk(nums.first().copied().unwrap_or(5.0))),
            "_verify_check" => self.check_verify(),
            "units" => match args.as_slice() {
                ["near", n @ ..] => self.print_near(n.first().and_then(|n| n.parse().ok()).unwrap_or(10)),
                _ => self.print_units(rest),
            },
            "abilities" => self.print_abilities(),
            "target" => match rest {
                "" => println!("target: {}", self.fmt_target(self.cast_target)),
                "none" => self.set_target(0),
                "nearest" => match self.nearest().first() {
                    Some(&(id, _)) => {
                        self.set_target(id);
                        println!("target: {}", self.fmt_target(id));
                    }
                    None => println!("no unit with health nearby"),
                },
                s => match parse_unit_id(s) {
                    Some(id) => self.set_target(id),
                    None => println!("usage: target [<id>|nearest|none]"),
                },
            },
            "approach" => {
                let reach = nums.first().copied().unwrap_or(3.0);
                match self.positions.get(&self.cast_target).copied() {
                    Some(p) => {
                        let d = dist(p, self.position);
                        if d > reach {
                            let k = (d - reach) / d;
                            let [x, y, z] = self.position;
                            self.target = Some([x + (p[0] - x) * k, y + (p[1] - y) * k, z + (p[2] - z) * k]);
                        }
                    }
                    None => println!("no target, or its position is unknown; see `target`"),
                }
            }
            "cast" | "press" => {
                let index = args.first().and_then(|a| a.parse::<u16>().ok());
                let target = match args.get(1) {
                    Some(a) => parse_unit_id(a),
                    None => Some(self.cast_target),
                };
                match (index, target, args.len() <= 2) {
                    (Some(index), Some(target), true) => self.cast(index, target, cmd == "press"),
                    _ => println!("usage: {cmd} <index> [<unit id>]"),
                }
            }
            "combat" => match rest {
                "" | "me" => self.combat_log = CombatLog::Mine,
                "all" => self.combat_log = CombatLog::All,
                "off" => self.combat_log = CombatLog::Off,
                _ => println!("usage: combat [me|all|off]"),
            },
            "death" => self.print_death(),
            "money" => self.print_money(),
            "items" => self.print_items(),
            "resurrect" => {
                let rez = match rest {
                    "here" => Some(rez_type::WAKE_HERE),
                    "holocrypt" => Some(rez_type::HOLOCRYPT),
                    "caster" => Some(rez_type::SPELL_CASTER_LOCATION),
                    "exit" => Some(rez_type::EXIT_INSTANCE),
                    "token" => Some(rez_type::WAKE_HERE_SERVICE_TOKEN),
                    _ => None,
                };
                match rez {
                    Some(rez) => self.resurrect(rez),
                    None => println!("usage: resurrect here|holocrypt|caster|exit|token"),
                }
            }
            "addons" => match ui {
                Some(ui) => ui.print_report(true),
                None => println!("the in-game UI is not loaded"),
            },
            "lua" => match ui {
                Some(ui) => match ui.runtime.eval("headless", rest) {
                    Ok(values) => {
                        let out: Vec<String> = values.iter().map(|v| format!("{v:?}")).collect();
                        if !out.is_empty() {
                            println!("{}", out.join(", "));
                        }
                    }
                    Err(e) => println!("lua error: {e}"),
                },
                None => println!("the in-game UI is not loaded"),
            },
            _ => println!("unknown command `{cmd}`; type `help`"),
        }
        Ok(None)
    }

    /// Prints the combat events since the last call that [`CombatLog`] selects.
    fn print_combat(&self) {
        let events = self.units.drain_events();
        if self.combat_log == CombatLog::Off {
            return;
        }
        let me = self.unit.unwrap_or(u32::MAX);
        let fmt = |u: u32| if u == me { "us".to_owned() } else { format!("{u:#x}") };
        for e in events {
            let (caster, target) = match &e {
                CombatEvent::CastStarted { caster, target, .. } => (*caster, *target),
                CombatEvent::CastStopped { caster, .. } => (*caster, 0),
                CombatEvent::CastRefused { .. } => (me, 0),
                CombatEvent::Damage { caster, target, .. } | CombatEvent::Missed { caster, target, .. } => {
                    (*caster, *target)
                }
                CombatEvent::CcApplied { unit, .. } | CombatEvent::CcRemoved { unit, .. } => (0, *unit),
                CombatEvent::ThreatList { .. } => (me, 0),
                CombatEvent::Died { unit } | CombatEvent::Resurrected { unit, .. } => (0, *unit),
                CombatEvent::ResurrectOffered { caster } => (*caster, me),
                CombatEvent::BuffAdded { unit, .. }
                | CombatEvent::BuffUpdated { unit, .. }
                | CombatEvent::BuffRemoved { unit, .. } => (0, *unit),
            };
            if self.combat_log == CombatLog::Mine && caster != me && target != me {
                continue;
            }
            match e {
                CombatEvent::CastStarted { casting_id, spell4_id, shows_bar, .. } => println!(
                    "[combat] {} casts spell {spell4_id} at {} (cast {casting_id}{})",
                    fmt(caster),
                    fmt(target),
                    if shows_bar { ", cast bar" } else { "" }
                ),
                CombatEvent::CastStopped { casting_id, spell4_id, reason, .. } => {
                    println!("[combat] {} stopped spell {spell4_id} (cast {casting_id}): reason {reason}", fmt(caster))
                }
                CombatEvent::CastRefused { spell4_id, reason, .. } => {
                    println!("[combat] our spell {spell4_id} was refused: reason {reason}")
                }
                CombatEvent::Damage { spell4_id, tick, reflected, damage: d, .. } => println!(
                    "[combat] {} -> {}: spell {spell4_id} {} {} (type {}, result {}, absorbed {}, shield {}, overkill {}){}{}",
                    fmt(caster),
                    fmt(target),
                    if d.damage_type == 4 || d.damage_type == 5 { "heals" } else { "hits for" },
                    d.adjusted_damage,
                    d.damage_type,
                    d.combat_result,
                    d.absorbed_amount,
                    d.shield_absorbed_amount,
                    d.overkill_amount,
                    if tick { " [tick]" } else if reflected { " [reflected]" } else { "" },
                    if d.killed_target { " KILL" } else { "" },
                ),
                CombatEvent::Missed { spell4_id, .. } => {
                    println!("[combat] {} -> {}: spell {spell4_id} missed", fmt(caster), fmt(target))
                }
                CombatEvent::CcApplied { state, .. } => println!("[combat] {} gains CC state {state}", fmt(target)),
                CombatEvent::CcRemoved { state, .. } => println!("[combat] {} loses CC state {state}", fmt(target)),
                CombatEvent::Died { .. } => println!("[combat] {} died", fmt(target)),
                CombatEvent::Resurrected { health, .. } => match health {
                    Some(h) => println!("[combat] {} came back with {h} health", fmt(target)),
                    None => println!("[combat] {} came back", fmt(target)),
                },
                CombatEvent::ResurrectOffered { .. } => {
                    println!("[combat] {} offers to resurrect us (`resurrect caster` accepts)", fmt(caster))
                }
                CombatEvent::BuffAdded { buff_id, spell4_id, .. } => {
                    println!("[combat] {} gains buff {buff_id} (spell {spell4_id})", fmt(target))
                }
                CombatEvent::BuffUpdated { buff_id, count, .. } => {
                    println!("[combat] {}'s buff {buff_id} now has {count} stacks", fmt(target))
                }
                CombatEvent::BuffRemoved { buff_id, spell4_id, .. } => {
                    println!("[combat] {} loses buff {buff_id} (spell {spell4_id})", fmt(target))
                }
                CombatEvent::ThreatList { unit, entries } => {
                    let list: Vec<String> = entries.iter().map(|&(u, v)| format!("{} {v}", fmt(u))).collect();
                    println!("[combat] threat on {}: {}", fmt(unit), if list.is_empty() { "-".into() } else { list.join(", ") })
                }
            }
        }
    }

    /// Asks the server to cast the ability at `index` of our list on `target`: 0x009A, or with `button` the
    /// action bar's 0x04DB press and release.
    fn cast(&mut self, index: u16, target: u32, button: bool) {
        let Some(ability) = self.units.ability(index) else {
            println!("no ability at index {index}; see `abilities`");
            return;
        };
        if button {
            for pressed in [true, false] {
                if let Some(m) = self.units.ability_button(index, target, pressed) {
                    self.net.send(&m);
                }
            }
            println!("pressed ability {} (index {index}) at {}", ability.spell4_base_id, self.fmt_target(target));
        } else if let Some(m) = self.units.request_cast(index, target) {
            self.net.send(&m);
            println!(
                "cast {} ability {} (index {index}) at {}",
                m.client_cast_id,
                ability.spell4_base_id,
                self.fmt_target(target)
            );
        }
    }

    /// `money`: the wallet `GameLib.GetPlayerCurrency` and `Money:CanAfford` read, by currency id.
    fn print_money(&self) {
        let w = self.units.wallet();
        let held = |ids: std::ops::RangeInclusive<i32>, f: &dyn Fn(i32) -> u64| {
            let v: Vec<String> = ids.filter(|&t| f(t) != 0).map(|t| format!("{t}: {}", f(t))).collect();
            if v.is_empty() { "-".to_owned() } else { v.join(", ") }
        };
        println!("character currencies: {}", held(1..=14, &|t| w.currency(t)));
        println!("account currencies:   {}", held(1..=18, &|t| w.account_currency(t)));
    }

    /// `items`: the player's items as the `Item` class sees them (location, slot, item id, stack, charges).
    fn print_items(&self) {
        let items = self.units.items();
        println!("{} item(s)", items.len());
        for i in items {
            println!(
                "  loc {:>3} slot {:>3}  item {:>6}  x{}  charges {}  durability {:.2}  guid {:#x}",
                i.location, i.slot, i.item_id, i.stack_count.max(1), i.charges, i.durability, i.guid
            );
        }
    }

    /// `death`: what `GameLib.GetPlayerDeathState` would answer.
    fn print_death(&self) {
        let d = self.units.death_state();
        let alive = self.unit.and_then(|id| self.units.get(id)).map(|u| !u.dead);
        println!(
            "death state: {}{}",
            if d.is_dead { "dead" } else { "alive" },
            match alive {
                Some(a) if a == d.is_dead => format!(" (but our unit is {})", if a { "alive" } else { "dead" }),
                _ => String::new(),
            }
        );
        let names = [
            (rez_type::WAKE_HERE, "here"),
            (rez_type::HOLOCRYPT, "holocrypt"),
            (rez_type::SPELL_CASTER_LOCATION, "caster"),
            (rez_type::EXIT_INSTANCE, "exit"),
            (rez_type::WAKE_HERE_SERVICE_TOKEN, "token"),
        ];
        let offered: Vec<&str> = names.iter().filter(|(b, _)| d.offers(*b)).map(|&(_, n)| n).collect();
        println!(
            "  offered ({:#04x}): {}",
            d.options,
            if offered.is_empty() { "-".to_owned() } else { offered.join(", ") }
        );
        println!(
            "  penalty {:.1} s, wake-here cooldown {:.1} s, auto-release in {:.1} s",
            d.death_penalty_ms as f32 / 1000.0,
            d.wake_here_cooldown_ms as f32 / 1000.0,
            d.force_rez_ms as f32 / 1000.0
        );
        println!("  wake here costs {} copper or {} service tokens", d.rez_cost, d.service_token_cost);
        if d.has_caster_rez_request {
            println!("  pending resurrection from {}", d.caster.map_or("someone".to_owned(), |c| format!("{c:#x}")));
        }
        if d.instance_busy {
            println!("  boss encounter under way");
        }
        if let Some(c) = d.camera_unit {
            println!("  camera on {c:#x}");
        }
    }

    /// `resurrect`: 0x015A as `Unit:Resurrect`, or for `token` the confirm button, would send it.
    fn resurrect(&mut self, rez: u8) {
        let m = if rez == rez_type::WAKE_HERE_SERVICE_TOKEN {
            self.units.resurrect_with_service_tokens()
        } else {
            self.units.resurrect(rez, 0)
        };
        match m {
            Some(m) => {
                self.net.send(&m);
                println!("asked to resurrect (type {rez:#04x})");
            }
            None => println!("we have no unit yet"),
        }
    }

    /// Targets `id` (0: none) as the client does (`FUN_14055b0e0`): locally, and with 0x0185 TargetUnitChanged so
    /// the server streams the target's threat list.
    fn set_target(&mut self, id: u32) {
        self.cast_target = id;
        self.units.set_player_target(id);
        self.net.send(&TargetUnitChanged { target_unit_id: id });
    }

    fn fmt_target(&self, id: u32) -> String {
        match (id, self.positions.get(&id)) {
            (0, _) => "nothing".into(),
            (id, Some(&p)) => format!("{id:#x} ({:.1} m away)", dist(p, self.position)),
            (id, None) => format!("{id:#x}"),
        }
    }

    /// Units with health other than ours, by distance.
    fn nearest(&self) -> Vec<(u32, f32)> {
        let mut near: Vec<(u32, f32)> = self
            .positions
            .iter()
            .filter(|&(&id, _)| Some(id) != self.unit)
            .filter(|&(&id, _)| self.units.get(id).is_some_and(|u| !u.dead && u.max_health() > 0))
            .map(|(&id, &p)| (id, dist(p, self.position)))
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        near
    }

    /// `units near`: the nearest units with health.
    fn print_near(&self, n: usize) {
        for (id, d) in self.nearest().into_iter().take(n) {
            let Some(u) = self.units.get(id) else { continue };
            println!(
                "  {id:#x}: {d:.1} m, kind {} level {} health {}/{}{}",
                u.kind,
                u.level,
                u.health,
                u.max_health(),
                if u.in_combat { " in-combat" } else { "" }
            );
        }
    }

    /// `abilities`: the ability list the server gave us.
    fn print_abilities(&self) {
        let list = self.units.abilities();
        println!("{} abilit{} (spec {}):", list.len(), if list.len() == 1 { "y" } else { "ies" }, self.units.spec() + 1);
        for a in list {
            let cooldown = a.spell4_id.map_or(0, |s| self.units.cooldown_remaining_ms(s));
            let total = a.spell4_id.map_or(0, |s| self.units.cooldown_time_ms(s));
            println!(
                "  [{}] Spell4Base {} tier {} -> Spell4 {}{}{}",
                a.index,
                a.spell4_base_id,
                a.tier,
                a.spell4_id.map_or("?".into(), |s| s.to_string()),
                if total > 0 { format!(", cooldown {:.1} s", total as f32 / 1000.0) } else { String::new() },
                if cooldown > 0 { format!(" ({:.1} s left)", cooldown as f32 / 1000.0) } else { String::new() }
            );
        }
    }

    /// `units`: how many units are known by kind, or one unit's state.
    fn print_units(&self, arg: &str) {
        let id = match arg {
            "" => None,
            "me" => self.unit,
            s => parse_unit_id(s),
        };
        if arg.is_empty() {
            println!("{} unit(s) known; ours {}", self.units.len(), self.unit.map_or("?".into(), |u| format!("{u:#x}")));
            return;
        }
        let Some(u) = id.and_then(|id| self.units.get(id)) else {
            println!("no such unit: {arg}");
            return;
        };
        println!(
            "unit {arg}: kind {} level {} (scaled {}) health {}/{} shield {}/{} focus {} absorb {} IA {}/{}{}{}",
            u.kind,
            u.level,
            u.scaled_level,
            u.health,
            u.max_health(),
            u.shield,
            u.max_shield(),
            u.focus,
            u.absorption,
            u.interrupt_armor,
            u.interrupt_armor_max(),
            if u.in_combat { " in-combat" } else { "" },
            if u.dead { " dead" } else { "" },
        );
        let resources: Vec<String> = (0..11)
            .filter_map(|i| {
                let max = u.props.get(openstar_lua::openstar_rules::unit::prop::RESOURCE_MAX[i]);
                (u.resources[i] != 0.0 || max != 0.0).then(|| format!("{i}: {}/{}", u.resources[i], max))
            })
            .collect();
        if !resources.is_empty() {
            println!("  resources {}", resources.join(", "));
        }
        if u.creature_id != 0 {
            // The unit's properties next to what the creature tables alone give, to tell the server's overrides
            // from the client's synthesis.
            use openstar_lua::openstar_rules::creature::effective_level;
            use openstar_lua::openstar_rules::unit::prop;
            let base = self.units.base_props(u.creature_id, u.kind, effective_level(u.level, u.scaled_level));
            let shown: Vec<String> = [
                ("BaseHealth", prop::BASE_HEALTH),
                ("Stamina", prop::STAMINA),
                ("Strength", prop::STRENGTH),
                ("AssaultRating", prop::ASSAULT_RATING),
                ("Armor", prop::ARMOR),
                ("BaseDeflect", prop::BASE_DEFLECT),
                ("BaseCrit", prop::BASE_CRIT),
                ("CritSeverity", prop::CRIT_SEVERITY_MULTIPLIER),
            ]
            .iter()
            .map(|&(name, p)| format!("{name} {} (tables {})", u.props.get(p), base.get(p)))
            .collect();
            println!("  creature {}: {}", u.creature_id, shown.join(", "));
        }
        let id = id.unwrap_or_default();
        let mut extra = Vec::new();
        if u.target != 0 {
            extra.push(format!("target {:#x}", u.target));
        }
        if self.units.is_tagged(id) {
            extra.push(format!("tagged{}", if self.units.is_tagged_by_me(id) { " by us" } else { "" }));
        }
        if !u.aggro.is_empty() {
            let a: Vec<String> = u.aggro.keys().map(|k| format!("{k:#x}")).collect();
            extra.push(format!("hostile to {}", a.join(" ")));
        }
        for e in &u.cc {
            extra.push(format!("CC {} ({} ms)", e.state, self.units.cc_time_remaining_ms(id, e.state)));
        }
        if u.health_ceiling != 0 || u.health_floor != 0 {
            extra.push(format!("health limits {}..{}", u.health_floor, u.health_ceiling));
        }
        if !extra.is_empty() {
            println!("  {}", extra.join(", "));
        }
        if let Some(c) = self.units.cast(u.casting_id) {
            let elapsed = self.units.clock().wrapping_sub(c.started_ms);
            println!("  casting spell {} ({} / {} ms)", c.spell4_id, elapsed, c.duration_ms);
        }
    }

    /// `verify`'s walk: from the position the server just gave (so a stale
    /// local position can't fail the check), `metres` along our facing.
    fn verify_walk(&mut self, metres: f32) -> Option<Flow> {
        let Some(start) = self.last_where else {
            self.fail("verify: no position from the server to start from".into());
            return None;
        };
        if !self.control {
            self.fail("verify: we don't control our unit, so the server would drop our movement".into());
            return None;
        }
        if dist(start, self.position) > VERIFY_TOLERANCE {
            println!(
                "note: our position {} differs from the server's {}; starting from the server's",
                fmt_pos(self.position),
                fmt_pos(start)
            );
            self.position = start;
        }
        let [dx, dz] = forward(self.yaw);
        let expect = [start[0] + dx * metres, start[1], start[2] + dz * metres];
        println!("verify: walking {metres} m from {} to {}", fmt_pos(start), fmt_pos(expect));
        self.target = Some(expect);
        self.verify = Some((expect, metres));
        None
    }

    /// One movement tick: walk toward the target and tell the server.
    fn step(&mut self, dt: f32) {
        let Some(target) = self.target else { return };
        if !self.control {
            return; // the server ignores movement until we hold control
        }
        let d = [
            target[0] - self.position[0],
            target[1] - self.position[1],
            target[2] - self.position[2],
        ];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let reach = self.speed * dt.min(0.5);
        if d[0].abs() > 1e-3 || d[2].abs() > 1e-3 {
            self.yaw = yaw_towards(d[0], d[2]);
        }
        if len <= reach {
            self.position = target;
            self.target = None;
        } else {
            let k = reach / len;
            for (p, dd) in self.position.iter_mut().zip(d) {
                *p += dd * k;
            }
        }
        self.send_movement(true);
    }

    /// Send our position (when `with_position`) and our facing when it changed.
    fn send_movement(&mut self, with_position: bool) {
        let mut commands = Vec::new();
        if with_position {
            commands.push(set_position(self.position, false));
        }
        if self.sent_yaw != Some(self.yaw) {
            commands.push(set_rotation([self.yaw, 0.0, 0.0], false));
            self.sent_yaw = Some(self.yaw);
        }
        if commands.is_empty() {
            return;
        }
        let time = self.started.elapsed().as_millis() as u32;
        self.net.send(&ClientUnitCommands { time, commands });
    }

    fn send_chat(&mut self, text: &str) {
        self.chat_seq = self.chat_seq.wrapping_add(1).max(1); // message ids start at 1 (spec 0x01C3)
        self.net.send(&chat_line(chat_channel::SAY, text, self.chat_seq));
    }
}

/// Unit vector `[dx, dz]` the player faces at `yaw`: the inverse of
/// `yaw = atan2(-dx, -dz)` (`FUN_1401b3170`, `spec/protocol/0x00DE-Dash.md`),
/// so yaw 0 faces -z.
fn forward(yaw: f32) -> [f32; 2] {
    [-yaw.sin(), -yaw.cos()]
}

fn yaw_towards(dx: f32, dz: f32) -> f32 {
    (-dx).atan2(-dz)
}

fn wrap_angle(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let a = a.rem_euclid(tau);
    if a > std::f32::consts::PI { a - tau } else { a }
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn fmt_pos(p: [f32; 3]) -> String {
    format!("({:.2}, {:.2}, {:.2})", p[0], p[1], p[2])
}

/// The position in the server's `!where` reply:
/// `Position: x 1.000 y 2.000 z 3.000 | world ...` (the test server's format).
fn parse_where(text: &str) -> Option<[f32; 3]> {
    let rest = text.strip_prefix("Position: ")?;
    let mut words = rest.split_whitespace();
    let mut out = [0.0f32; 3];
    for (slot, axis) in out.iter_mut().zip(["x", "y", "z"]) {
        if words.next()? != axis {
            return None;
        }
        *slot = words.next()?.parse().ok()?;
    }
    Some(out)
}

/// The in-game UI: a Lua state with the in-game addons and their window tree.
struct IngameUi {
    runtime: LuaRuntime,
    /// `Sound`'s requests, logged as they come (there is no audio).
    sound: openstar_lua::SoundLib,
    tree: Rc<RefCell<WindowTree>>,
    load_time: Duration,
}

/// Every in-game addon folder: `UI/*` and `UI/Addons/*` with a `toc.xml`,
/// minus PreGame, external-tool and options-screen addons, `UI/Util` first,
/// then by path. **PROVISIONAL** order (module docs).
fn ingame_addon_folders(fs: &FileSystem) -> Vec<String> {
    let Some(archive) = fs.archive("ClientData") else { return Vec::new() };
    let mut block = archive.root_block();
    let (dirs, _) = archive.read_dir(block);
    match dirs.into_iter().find(|d| d.name.eq_ignore_ascii_case("UI")) {
        Some(d) => block = d.block,
        None => return Vec::new(),
    }
    // FUN_140538fd0 lists `UI\Addons\*` and `UI\*` (FUN_1401396e0), one level each, so a nested folder such as
    // `UI/PreGame/AccountServices` is never an in-game addon.
    let mut found = Vec::new();
    let (dirs, _) = archive.read_dir(block);
    for d in dirs {
        let path = format!("UI/{}", d.name);
        let (subdirs, files) = archive.read_dir(d.block);
        if files.iter().any(|f| f.name.eq_ignore_ascii_case("toc.xml")) {
            found.push(path.clone());
        }
        if d.name.eq_ignore_ascii_case("Addons") {
            for sub in subdirs {
                let (_, files) = archive.read_dir(sub.block);
                if files.iter().any(|f| f.name.eq_ignore_ascii_case("toc.xml")) {
                    found.push(format!("{path}/{}", sub.name));
                }
            }
        }
    }
    found.retain(|folder| {
        let Some(bytes) = read_ui_file(fs, &format!("{folder}/toc.xml")) else { return false };
        match openstar_lua::addon::parse_toc(&bytes) {
            Ok(toc) => !(toc.front_end_screen || toc.external_tool || toc.options_screen),
            Err(e) => {
                log::warn!("{folder}/toc.xml: {e}");
                false
            }
        }
    });
    found.sort_by_key(|f| (!BASE_ADDONS.iter().any(|b| b.eq_ignore_ascii_case(f)), f.to_lowercase()));
    found
}

/// Loads the in-game addons with `units` and `GameLib` attached, so their `OnLoad` already sees the player.
fn load_ingame_ui(fs: &Arc<FileSystem>, units: Rc<Units>, info: Rc<GameInfo>) -> Option<IngameUi> {
    let t = Instant::now();
    let res = load_ui_resources(fs, &mut |line| log::info!("{line}"));
    let mut runtime = match LuaRuntime::new() {
        Ok(rt) => rt,
        Err(e) => {
            println!("Lua runtime unavailable: {e}");
            return None;
        }
    };
    let tree = Rc::new(RefCell::new(WindowTree::new(INGAME_STRATA)));
    let files: Rc<dyn UiFiles> = Rc::new(VfsFiles(Arc::clone(fs)));
    runtime.attach_ui(Rc::clone(&tree), Rc::new(RefCell::new(res)), files);
    runtime.attach_units(units);
    if let Err(e) = runtime.register(UnitLib) {
        println!("Unit unavailable: {e}");
    }
    if let Err(e) = runtime.register(SpellLib) {
        println!("Spell unavailable: {e}");
    }
    // Nothing draws floaters yet, so their queue is left undrained.
    if let Err(e) = runtime.register(CombatFloaterLib::new()) {
        println!("CombatFloater unavailable: {e}");
    }
    if let Err(e) = runtime.register(DialogSysLib) {
        println!("DialogSys unavailable: {e}");
    }
    if let Err(e) = runtime.register(QuestLib) {
        println!("Quest unavailable: {e}");
    }
    if let Err(e) = runtime.register(PlayerPathLib) {
        println!("PlayerPathLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(AccountItemLib { info: Some(Rc::clone(&info)) }) {
        println!("AccountItemLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(GroupLib) {
        println!("GroupLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(MatchingGameLib) {
        println!("MatchingGameLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(MatchMakingLib) {
        println!("MatchMakingLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(PublicEventLib) {
        println!("PublicEvent unavailable: {e}");
    }
    if let Err(e) = runtime.register(PublicEventsLib) {
        println!("PublicEventsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(StorefrontLib) {
        println!("StorefrontLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CsisLib) {
        println!("CSIsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(MarketplaceLib) {
        println!("MarketplaceLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CreddExchangeLib) {
        println!("CREDDExchangeLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CraftingLib) {
        println!("CraftingLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(GalacticArchiveArticleLib) {
        println!("GalacticArchiveArticle unavailable: {e}");
    }
    if let Err(e) = runtime.register(GalacticArchiveEntryLib) {
        println!("GalacticArchiveEntry unavailable: {e}");
    }
    if let Err(e) = runtime.register(HazardsLib) {
        println!("HazardsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CustomerSurveyLib) {
        println!("CustomerSurveyLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CustomerSurveyTypeLib) {
        println!("CustomerSurveyTypeLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(FriendshipLib) {
        println!("FriendshipLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(ChatSystemLib) {
        println!("ChatSystemLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(CostumesLib) {
        println!("CostumesLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(GuildLib) {
        println!("GuildLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(GuildTypeLib) {
        println!("GuildTypeLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(RewardTrackLib) {
        println!("RewardTrackLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(RewardTrackTypeLib) {
        println!("RewardTrack unavailable: {e}");
    }
    if let Err(e) = runtime.register(ChallengesLib) {
        println!("ChallengesLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(ChallengesTypeLib) {
        println!("Challenges unavailable: {e}");
    }
    if let Err(e) = runtime.register(MailSystemLib) {
        println!("MailSystemLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(LiveEventsLib) {
        println!("LiveEventsLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(ContentFinderLib) {
        println!("ContentFinderLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(MatchMakingEntryLib) {
        println!("MatchMakingEntryLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(TooltipLib) {
        println!("Tooltip unavailable: {e}");
    }
    if let Err(e) = runtime.register(HousingLib) {
        println!("HousingLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::CollectiblesLib) {
        println!("CollectiblesLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::ActionSetLib) {
        println!("ActionSetLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::AbilityBookLib) {
        println!("AbilityBook unavailable: {e}");
    }
    if let Err(e) = runtime.register(openstar_lua::AlienFxLib) {
        println!("AlienFxLib unavailable: {e}");
    }
    let sound = openstar_lua::SoundLib::default();
    if let Err(e) = runtime.register(sound.clone()) {
        println!("Sound unavailable: {e}");
    }
    if let Err(e) = runtime.register(PathMissionLib) {
        println!("PathMission unavailable: {e}");
    }
    if let Err(e) = runtime.register(QuestLogLib) {
        println!("QuestLib unavailable: {e}");
    }
    if let Err(e) = runtime.register(EpisodeLib) {
        println!("Episode unavailable: {e}");
    }
    if let Err(e) = runtime.register(PathEpisodeLib) {
        println!("PathEpisode unavailable: {e}");
    }
    if let Err(e) = runtime.register(P2PTradingLib) {
        println!("P2PTrading unavailable: {e}");
    }
    if let Err(e) = runtime.register(GameLib::new(info)) {
        println!("GameLib unavailable: {e}");
    }
    runtime.attach_currencies(Rc::new(crate::units::currencies(Some(fs))));
    if let Err(e) = runtime.register(MoneyLib) {
        println!("Money unavailable: {e}");
    }
    runtime.attach_items(Rc::new(crate::units::items(Some(fs))));
    if let Err(e) = runtime.register(ItemLib) {
        println!("Item unavailable: {e}");
    }
    // Every other library the client registers in-game, from the catalogue: its constants, and its natives as
    // errors naming them until they are built.
    runtime.attach_lib_rows(Rc::new(crate::units::lib_rows(Some(fs))));
    if let Err(e) = openstar_lua::ingame::install_ingame_globals(runtime.lua()) {
        println!("in-game globals unavailable: {e}");
    }
    match runtime.register_catalog() {
        Ok(added) => log::info!("{} more Lua libraries from the catalogue", added.len()),
        Err(e) => println!("catalogue libraries unavailable: {e}"),
    }

    let folders = ingame_addon_folders(fs);
    println!("loading {} in-game addon(s)", folders.len());
    let source = |path: &str| read_ui_file(fs, path);
    for folder in &folders {
        if let Err(e) = runtime.add_addon(&source, folder) {
            println!("  addon {folder}: {e}");
        }
    }
    runtime.load_addons();
    Some(IngameUi { runtime, sound, tree, load_time: t.elapsed() })
}

impl IngameUi {
    /// Addon load results: totals, the natives addons missed most (the API
    /// roadmap), and with `detail` every addon's status and first error.
    fn print_report(&self, detail: bool) {
        let addons = self.runtime.addons();
        let mut by_status: BTreeMap<String, usize> = BTreeMap::new();
        let mut missing: BTreeMap<String, usize> = BTreeMap::new();
        for a in &addons {
            let label = match a.status {
                AddonStatus::Running if a.errors.is_empty() => "running".to_owned(),
                AddonStatus::Running => "running with errors".to_owned(),
                other => format!("{other:?}"),
            };
            *by_status.entry(label).or_default() += 1;
            for e in &a.errors {
                if let Some(name) = missing_global(e) {
                    *missing.entry(name).or_default() += 1;
                }
            }
        }
        let summary: Vec<String> = by_status.iter().map(|(k, v)| format!("{v} {k}")).collect();
        println!(
            "in-game UI: {} addon(s) in {:.1}s: {}; {} window(s), Lua heap {} KiB",
            addons.len(),
            self.load_time.as_secs_f32(),
            summary.join(", "),
            self.tree.borrow().len(),
            self.runtime.memory_bytes() / 1024
        );
        if !missing.is_empty() {
            let mut top: Vec<_> = missing.into_iter().collect();
            top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            let shown: Vec<String> =
                top.iter().take(20).map(|(n, c)| format!("{n} ({c})")).collect();
            println!("  missing natives most hit: {}", shown.join(", "));
        }
        if detail {
            for a in &addons {
                let first = a.errors.first().map_or(String::new(), |e| {
                    let e = e.lines().next().unwrap_or("");
                    format!(": {}", e.chars().take(160).collect::<String>())
                });
                println!("  {:28} {:?}{first}", a.name, a.status);
            }
        }
    }
}

/// The native an addon error tripped over: a library `require` could not
/// find (`module 'GameLib' not found`) or a nil global (Lua 5.1's
/// `attempt to index global 'GameLib' (a nil value)`, also `call`).
fn missing_global(error: &str) -> Option<String> {
    if let Some(i) = error.find("module '") {
        let rest = &error[i + "module '".len()..];
        let end = rest.find('\'')?;
        if rest[end..].starts_with("' not found") {
            return Some(rest[..end].to_owned());
        }
    }
    let i = error.find(" global '")?;
    let rest = &error[i + " global '".len()..];
    let name = &rest[..rest.find('\'')?];
    rest.contains("(a nil value)").then(|| name.to_owned())
}

/// A unit id in decimal or `0x` hex.
fn parse_unit_id(s: &str) -> Option<u32> {
    s.strip_prefix("0x").map_or_else(|| s.parse().ok(), |h| u32::from_str_radix(h, 16).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_where_reply() {
        let line = "Position: x -3825.500 y -797.880 z -4528.125 | world 51 | zone 1 | instance 1. \
                    Teleport here: /c teleport coordinates -3825.500 -797.880 -4528.125 51";
        assert_eq!(parse_where(line), Some([-3825.5, -797.88, -4528.125]));
        assert_eq!(parse_where("You are not in a zone, so there is no position to show."), None);
    }

    #[test]
    fn forward_inverts_yaw() {
        for deg in [0.0f32, 45.0, 90.0, 180.0, -135.0] {
            let yaw = deg.to_radians();
            let [dx, dz] = forward(yaw);
            assert!((wrap_angle(yaw_towards(dx, dz) - yaw)).abs() < 1e-5, "{deg}");
        }
        // yaw 0 faces -z.
        let [dx, dz] = forward(0.0);
        assert!(dx.abs() < 1e-6 && (dz + 1.0).abs() < 1e-6);
    }

    #[test]
    fn finds_missing_global() {
        let e = "[string \"UI/XPBar/XPBar.lua\"]:40: attempt to index global 'GameLib' (a nil value)";
        assert_eq!(missing_global(e).as_deref(), Some("GameLib"));
        assert_eq!(missing_global("attempt to call field 'x' (a nil value)"), None);
        let e = "[string \"UI/Abilities/AbilitiesBuilder.lua\"]:7: module 'Spell' not found:";
        assert_eq!(missing_global(e).as_deref(), Some("Spell"));
    }

    #[test]
    fn parses_options() {
        let args: Vec<String> = ["a@b", "pw", "--char", "Zed", "--verify", "8", "--no-ui"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let o = Options::parse(&args).unwrap();
        assert_eq!((o.email.as_str(), o.password.as_str()), ("a@b", "pw"));
        assert_eq!(o.character.as_deref(), Some("Zed"));
        assert_eq!(o.commands, ["verify 8"]);
        assert!(!o.ui && !o.interactive);
    }
}
