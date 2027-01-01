//! Headless client (`openstar --headless`): logs in, enters the world with a
//! character, loads the in-game UI addons into a Lua state (no window, no GPU),
//! and drives the player with typed or scripted movement commands. It is how
//! we check that the server and our client agree on world entry and
//! movement before there is a 3D world to walk in.
//!
//! Verification uses the server's `!where` chat command (a test-server
//! command, not part of the client): it replies on the System channel with the
//! position the server holds for the player, and that position is the one our
//! 0x0637 ClientUnitCommands update. `verify` walks a few metres and checks that
//! the server's position followed.
//!
//! What is real and what is not:
//! - The login, world entry, movement-control ack and entity commands follow
//!   the layouts in `spec/protocol/` (`crates/protocol/src/world.rs`; world
//!   entry in `spec/protocol/_WORLD-ENTRY.md`, movement in
//!   `0x0637-ClientUnitCommands.md`).
//! - The player is a point: no collision and no gravity. `goto`, `approach` and the walk to a unit to interact with
//!   follow a way over a walkable grid made of what the window client's mover collides with ([`crate::nav_worker`]), at
//!   the height of its floors, and go in a straight line when there is none. This is a help for scripts: the client
//!   finds no path for the player. `move` and `forward` are always straight, at the height they are given. The grid has the
//!   shut doors in it, and is made again as they open and shut. Only what a spell makes the player do goes by the
//!   mover and the world's ground ([`crate::forced_move`]).
//! - The in-game addons and libraries are the window client's
//!   ([`crate::ingame_ui`]).

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io::BufRead;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use openstar_lua::csi::CsiInput;
use openstar_lua::openstar_ui::{UiFiles, UiResources, WindowTree};
use openstar_lua::openstar_rules::dash::{Asked, Dash, Direction, Kind};
use openstar_lua::openstar_rules::forced_move::{ForcedMove, Parties, Place};
use openstar_lua::openstar_rules::vehicle::player_box;
use openstar_lua::openstar_rules::{cinematic, CcHold, CombatUnit};
use openstar_lua::forced_move::MoveCause;
use openstar_lua::{rez_type, AddonStatus, ClientRequest, CombatEvent, GameInfo, LuaRuntime, Units};
use openstar_net::{NetEvent, NetHandle, ServerConfig, Status};
use openstar_protocol::commands::{
    chat_channel, chat_line, last_position, movement_batch, set_position, set_rotation, Movement,
};
use openstar_protocol::commands::{put_batch, way_batch, Turning, WayKey};
use openstar_protocol::wire::{AnyMessage, ClientUnitCommands, RegisterUnitVariantF0, TargetUnitChanged};
use openstar_vfs::FileSystem;

use crate::cast_anim::CastAnimations;
use crate::config::DataConfig;
use crate::entities;
use crate::forced_move::{self, Outcome};
use crate::lua_host::{load_ui_resources, VfsFiles};
use crate::headless_emotes::EmoteWatch;
use crate::nav_walk::Walker;
use crate::nav_worker::{Planner, Told, Way};
use crate::play::cutscene;
use crate::server_reports::{option_flags, ZoneReport};

/// Walking speed, kept low so the test server accepts every step.
/// **PROVISIONAL**: the real client's run speed is a unit property.
const DEFAULT_SPEED: f32 = 7.0;

/// Movement send interval until the server gives one
/// (`spec/protocol/0x0070-MovementSendIntervalUpdate.md`: the client clamps
/// it to 25..1000 ms). **PROVISIONAL**: 125 ms is what the test server sends.
const DEFAULT_INTERVAL: Duration = Duration::from_millis(125);

/// How long to wait for a `!where` reply.
const WHERE_TIMEOUT: Duration = Duration::from_secs(5);

/// A way to a unit is planned anew once the unit is this far from where it was planned to (m).
const UNIT_MOVED: f32 = 3.0;

/// The verify check passes when the server's position is within this many
/// metres of where we walked to.
const VERIFY_TOLERANCE: f32 = 0.5;

pub struct Options {
    pub email: String,
    pub password: String,
    /// Character index or name (case-insensitive). Default: the first.
    pub character: Option<String>,
    /// Character list commands to run before entering the world ([`crate::roster`], from `--roster`).
    pub roster: Vec<String>,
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
    /// `[<email> <password>] [--host <host>] [--roster "<c>; <c>"] [--char <index|name>] [--cmd "<c>; <c>"]
    /// [--script <file>] [--verify [<metres>]] [--no-ui] [--interactive]`.
    /// The credentials default to `OPENSTAR_EMAIL` / `OPENSTAR_PASSWORD`.
    pub fn parse(args: &[String]) -> anyhow::Result<Self> {
        let mut positional = Vec::new();
        let mut o = Options {
            email: std::env::var("OPENSTAR_EMAIL").unwrap_or_default(),
            password: std::env::var("OPENSTAR_PASSWORD").unwrap_or_default(),
            character: None,
            roster: Vec::new(),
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
                "--roster" => o.roster.extend(split_commands(&value("--roster")?)),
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
                "usage: openstar --headless [<email> <password>] [--host <host>] [--roster \"<c>; <c>\"] [--char <index|name>] \
                 [--cmd \"<c>; <c>\"] [--script <file>] [--verify [<metres>]] [--no-ui] \
                 [--interactive]\n(or set OPENSTAR_EMAIL / OPENSTAR_PASSWORD)\n{}",
                crate::roster::HELP
            );
        }
        // Roster commands alone end with the last of them.
        if !scripted && (o.roster.is_empty() || o.character.is_some()) {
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
  goto <x> <y> <z>      walk to a point, round what is in the way
  path on|off           whether `goto`, `approach` and the walk before an `interact` go round things or straight (default on)
  turn <degrees>        turn on the spot (positive: to the left)
  face <degrees>        face an absolute yaw
  stop                  stop walking
  dash [forward|back|left|right]  dash that way and wait for its end: an evade dash (0x00DE), or out of a knockdown (0x015C)
  energy                our dash resource (stamina) as the server last told it, with the time
  speed <m/s>           walking speed (default 7)
  say <text>            send a chat line on Say (a leading ! is a server command)
  sprint on|off         tell the server the sprint started or stopped (0x017E Sprint)
  wait <seconds>        pause the command queue
  waitmove              pause until we stop walking
  verify [<m>]          walk <m> metres (default 5) and check the server followed
  units [<id>]          units the server registered; with an id (or `me`), its vitals, level and cast
  units near [<n>]      the <n> (default 10) nearest units with health, nearest first
  doors                 the door units: the prop each stands for and whether it is shut
  combat [me|all|off]   which combat events to print (default: ours)
  abilities             our ability list: index, Spell4Base id, tier, Spell4 id
  target [<id>|nearest|none]  the unit our casts aim at (no argument: show it)
  approach [<m>]        walk to within <m> metres (default 3) of our target, round what is in the way
  cast <index> [<id>]   cast the ability at that list index (0x009A CastAbilitySlot)
  castat <index> <x> <y> <z>  cast the ability at that list index at a place (0x009B CastAbilitySlotAtPosition)
  press <index> [<id>]  press and release its action-bar button (0x04DB AbilityButton)
  interact [<id>|list|end]  act on the unit the Interact key would, or on that one, as a click does (0x07EA, 0x0097,
                        ...), walking there first when it is out of reach; list what the units nearby offer; end the
                        open interaction
  csi [start|yes|no|down|up|pick <n>|cancel]  the client-side interaction a cast opened, or what to do in it: answer
                        it, press or let go of its key, a memory game's button 1..4 or a keypad's code
  vendor [buy <id> [<n>]|sell <location> <slot> [<n>]|junk|back <id>]  the open vendor's stock and the buyback list
                        (after `interact`), or trade with it; repairs go through `lua RepairAllItemsVendor()`
  loot [take <id> [yes]|vacuum]  the drops we know of, or ask for one (`yes`: a bind-on-pickup one confirmed) or all;
                        rolls go through `lua GameLib.RollOnLoot(<id>, true)` and `lua GameLib.PassOnLoot(<id>)`
  bar [<slot>]          press and release action bar slot 0..47's key, as the window's keys do; no argument: what each
                        ActionBarButton showing a shortcut looks like
  barkey <action>       press and release a shortcut bar's key by its input action: 190..195 the pet bar's slots,
                        134..139 and 218 the floating bar's
  innate                press and release the class innate ability's key (CastInnateAbility)
  gadget                press and release the key of the gadget worn (CastGadgetAbility); `potion` that of the potion
                        (UsePotion), which `lua GameLib.SetShortcutPotion(<item id>)` chooses
  click [<x> <y> [<x2> <y2>]]  the left button down at (x, y) and up there or at (x2, y2) on the in-game UI, laid out
                        at 1920x1080; no argument: the ActionBarButtons showing and what is on top of each
  click bag <slot>      a right click on that inventory slot in the open Inventory window
  death                 our death state: timers, the ways back on offer, their cost
  resurrect <how>       come back: here, holocrypt, caster, exit or token (0x015A ResurrectRequest)
  money                 what the character and the account hold of each currency
  items                 the character's items: location, slot, item id, stack, charges
  addons                in-game addon report
  unbuilt               the library natives and window methods not implemented yet
  unfired               the events the addons wait for that nothing fires (docs/LUA_EVENTS_TODO.md)
  lua <code>            run Lua in the in-game UI state
  options               open the Options screen (as InvokeOptionsScreen does)
  store                 whether the in-game store is open, and its addons' states and errors
  slua <code>           run Lua in the store's environment
  olua <code>           run Lua in the Options screen's state
  camp [<character>]    leave for the character list as the Options screen's button does, its countdown to the end, and enter
                        the world again with that character (index or name); without one that is the end
  help                  this text
  quit                  log out and exit";

/// Run the headless client until `quit`, the end of stdin or of the script.
/// Returns an error when the session fails or a `verify` check fails.
pub fn run(cfg: &ServerConfig, data_cfg: &DataConfig, mut opts: Options) -> anyhow::Result<()> {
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
    let mut login = crate::login_keeping_messages(&cfg, &opts.email, &opts.password)?;
    let stdin = opts.interactive.then(spawn_stdin);
    // The character list, a character in the world, and back to the list with `camp`.
    while let Some(next) = play(fs.as_ref(), login, &mut opts, stdin.as_ref())? {
        login = next;
    }
    Ok(())
}

/// Enter the world with `login`'s character `opts` names and run its commands there; the login again, with the list the
/// server sent, when the player went back to it, and then `opts` has what is still to do.
fn play(
    fs: Option<&Arc<FileSystem>>,
    login: crate::Login,
    opts: &mut Options,
    stdin: Option<&Receiver<String>>,
) -> anyhow::Result<Option<crate::Login>> {
    let crate::Login { handle, mut characters, messages: pregame, server_time, realm, realm_id } = login;
    println!("{} character(s):", characters.len());
    for (i, ch) in characters.iter().enumerate() {
        println!(
            "  [{i}] {} (id {}, level {}): world {} at {:?}",
            ch.name, ch.id, ch.level, ch.world_id, ch.position
        );
    }
    let units = Rc::new(crate::units::load(fs.map(|fs| &**fs)));
    units.set_wall_clock(std::sync::Arc::new(crate::wall_clock::SystemClock));
    for m in &pregame {
        units.apply_pregame(m);
    }
    if !opts.roster.is_empty() {
        let data = Rc::new(crate::charscreen::CreationData::load(fs.map(|fs| &**fs)));
        let screen = crate::charscreen::CharScreen::new(data, Rc::clone(&units));
        screen.set_roster(characters);
        for m in &pregame {
            screen.apply(m);
        }
        crate::roster::run(&handle, &screen, &std::mem::take(&mut opts.roster))?;
        if opts.commands.is_empty() && !opts.interactive {
            handle.disconnect();
            return Ok(None);
        }
        characters = screen.roster();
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

    let info = Rc::new(GameInfo::default());
    *info.character_name.borrow_mut() = ch.name.clone();
    info.character_id.set(ch.id);
    info.realm_id.set(realm_id.unwrap_or(0));
    units.set_own_character(info.realm_id.get(), ch.id);
    *info.character_names.borrow_mut() = characters.iter().map(|c| c.name.clone()).collect();
    *info.account_name.borrow_mut() = opts.email.clone();
    if let Some((name, token)) = realm.clone() {
        *info.realm_name.borrow_mut() = Some(name);
        info.realm_token.set(token);
    }
    *info.wall_clock.borrow_mut() = Some(Rc::new(crate::wall_clock::SystemClock));
    if let Some((server, client)) = server_time {
        info.set_server_filetime(server, client);
    }
    let mut session = Session::new(handle, Rc::clone(&units), Rc::clone(&info));
    session.zones = fs.cloned().map(crate::world::ZoneProbe::new);
    session.planner = fs.cloned().map(Planner::new);
    session.emotes = fs.filter(|_| std::env::var_os("OPENSTAR_EMOTES").is_some()).cloned().map(EmoteWatch::new);
    if let (Some(fs), true) = (fs, opts.ui) {
        session.casts = Some(CastAnimations::new(Arc::clone(fs), false));
        units.host_times_hits();
    }

    // The console variables and their settings files: `Machine.ini` and `User.ini` first, then the Options
    // screen's environment, which the client builds once at startup (FUN_140042520) and whose documents are ready
    // while it is still on the User layer (the Options addon's `OnDocumentReady` sets `player.doubleTapToDash`),
    // then the session's account, realm and character files.
    let cvars = openstar_lua::new_console_variables();
    let mut settings = crate::user_data::SettingsFiles::open(&cvars);
    let ui_parts = match (fs, opts.ui) {
        (Some(fs), true) => {
            let res = Rc::new(RefCell::new(load_ui_resources(fs, &mut |line| log::info!("{line}"))));
            let options = crate::options_ui::OptionsUi::new(
                fs,
                Rc::clone(&res),
                Rc::clone(&cvars),
                vec![openstar_lua::options::DisplayMode { width: 1920, height: 1080, refresh: 60, current: true }],
                &mut |line| println!("{line}"),
            );
            if let Some(options) = &options {
                options.update(0.0);
            }
            Some((fs, res, options))
        }
        _ => None,
    };
    settings.follow(&cvars, &info.save_identity());
    cvars.borrow_mut().take_changed();
    session.cvars = Rc::clone(&cvars);
    // The client builds the in-game UI as the first 0x00AD creates the world (`FUN_1403e68f0` -> `FUN_140538fd0`),
    // before the player's unit is known. The documents' ready callbacks run with the next pump (see `main.rs`).
    let mut ui_parts = ui_parts;
    let mut ui = None;
    session.wait_in_world(&mut || {
        let Some((fs, res, options)) = ui_parts.take() else { return };
        ui = load_ingame_ui(fs, Rc::clone(&units), Rc::clone(&info), res, Rc::clone(&cvars), options);
    })?;
    info.loaded.set(true);
    if let Some(ui) = &ui {
        ui.print_report(false);
    }

    if opts.interactive {
        println!("type `help` for commands");
    }
    let result = session.run(std::mem::take(&mut opts.commands), stdin, &mut ui);
    // Leaving the world closes the in-game UI, whose addons save their data (FUN_140539640).
    if let Some(ui) = &ui {
        ui.close();
    }
    settings.close(&cvars);
    let Some(rest) = result? else { return Ok(None) };
    // As in the window client, not before the world is closed.
    session.net.send(&openstar_protocol::wire::CharacterListRequest {});
    // The realm's own messages came with the login, the account's come with each list.
    let next = crate::await_characters(session.net)?;
    let mut messages = pregame;
    messages.extend(next.messages);
    if let Some(name) = session.camp_to.take() {
        opts.character = Some(name);
        opts.commands = rest;
    } else if stdin.is_none() {
        println!("{} character(s) again; done", next.characters.len());
        next.handle.disconnect();
        return Ok(None);
    }
    Ok(Some(crate::Login { messages, realm: next.realm.or(realm), realm_id: next.realm_id.or(realm_id), ..next }))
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

/// `UnitProperty2` 130.
const GRAVITY_MULTIPLIER: u32 = 130;

/// The forced moves of our unit (`spec/rules/forced-movement.md` §3).
#[derive(Default)]
struct Forced {
    /// Those whose delay is not over.
    due: Vec<(Instant, MoveCause)>,
    /// The one asked of the planner: its id, its rule, and the yaw it leaves us with.
    asked: Option<(u32, ForcedMove, f32)>,
    /// The way we are on, since when, and whether the server was told of it whole.
    way: Option<(Vec<WayKey>, Instant, bool)>,
}

/// The in-world state of the session and its movement.
struct Session {
    net: NetHandle,
    /// The console variables (the action bar reads `spell.holdToContinueCasting`).
    cvars: openstar_lua::ConsoleVariables,
    /// The `player.moveSpeed` the server was last told (0x063B), `None` before the first 0x00F1.
    move_speed_sent: Option<u32>,
    /// The zone told to the server.
    zone_report: ZoneReport,
    /// Our unit (0x019B AssignLocalPlayer).
    unit: Option<u32>,
    /// The units the server has registered, kept from its unit messages.
    units: Rc<Units>,
    /// The last position the server gave each other unit (0x0262 / 0x0638 SetPosition).
    positions: HashMap<u32, [f32; 3]>,
    /// The unit our casts aim at (0: none).
    cast_target: u32,
    /// Which combat events to print.
    combat_log: CombatLog,
    /// Whether we control our unit (0x0636 SetControlledUnit names it).
    control: bool,
    world_id: u32,
    /// What `GameLib` reports of the session.
    info: Rc<GameInfo>,
    position: [f32; 3],
    yaw: f32,
    /// The facing last sent to the server.
    sent_yaw: Option<f32>,
    target: Option<[f32; 3]>,
    /// How the walk to `target`, or to the unit to interact with, goes there.
    route: Route,
    /// Plans the ways; `None` without game data.
    planner: Option<Planner>,
    /// The units that stand for props of the map, as they came, each with its prop's guid; and what the planner was last
    /// told of them: the props, and which are shut doors.
    standing: Vec<(u32, u64)>,
    bound: Vec<(u64, Option<bool>)>,
    /// Whether ways are planned at all (`path`).
    paths: bool,
    /// The unit the way was planned to for an interaction, 0 for none.
    walk_unit: u32,
    /// The walk to it waited for its way.
    walk_waited: bool,
    /// The dash under way, when its last frame was and where it started.
    dash: Option<(Dash, Instant, [f32; 3])>,
    /// What spells make us do.
    forced: Forced,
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
    /// The casts as the window client follows them, for how long a hit is on its way to its unit. `None` without the
    /// addons, who alone hear of it.
    casts: Option<CastAnimations>,
    /// `OPENSTAR_EMOTES`: what the emotes give their units ([`EmoteWatch`]).
    emotes: Option<EmoteWatch>,
    /// The scripted cinematics: nothing is shown of them, but the server is told what a client that shows them tells it.
    director: cinematic::Director,
    /// The character `camp` goes on with.
    camp_to: Option<String>,
    /// 0x0594 took us out of the world, for the character list.
    left: bool,
}

/// The units as points, with no figures: a hit that waits for its caster's animation waits for nothing here.
struct PointStage<'a> {
    player: Option<(u32, (glam::Vec3, f32))>,
    positions: &'a HashMap<u32, [f32; 3]>,
    fallbacks: HashMap<u16, u16>,
}

impl crate::cast_anim::Stage for PointStage<'_> {
    fn weapon_class(&self, _: u32) -> u32 {
        0
    }
    fn place(&self, unit: u32) -> Option<(glam::Vec3, f32)> {
        let own = self.player.filter(|&(id, _)| id == unit).map(|(_, place)| place);
        own.or_else(|| self.positions.get(&unit).map(|&at| (at.into(), 0.0)))
    }
    fn player(&self) -> Option<u32> {
        self.player.map(|(id, _)| id)
    }
    fn fallbacks(&self) -> &HashMap<u16, u16> {
        &self.fallbacks
    }
}

/// How a walk goes to its goal.
#[derive(Default)]
enum Route {
    #[default]
    Straight,
    /// The way there was asked for under that id: the walk waits for it.
    Asked { id: u32, goal: [f32; 3], within: f32 },
    /// Along the corners left of a way planned to `goal`, to stop `within` metres short of it.
    Along { way: Way, next: usize, goal: [f32; 3], within: f32 },
}

impl Route {
    /// Where it was planned to go, `None` for a straight one.
    fn goal(&self) -> Option<[f32; 3]> {
        match self {
            Route::Straight => None,
            Route::Asked { goal, .. } | Route::Along { goal, .. } => Some(*goal),
        }
    }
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
    /// 0x0594, which ends the session.
    Left,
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
            cvars: openstar_lua::new_console_variables(),
            move_speed_sent: None,
            zone_report: ZoneReport::default(),
            combat_log: CombatLog::Mine,
            control: false,
            world_id: 0,
            info,
            position: [0.0; 3],
            yaw: 0.0,
            sent_yaw: None,
            target: None,
            route: Route::Straight,
            planner: None,
            standing: Vec::new(),
            bound: Vec::new(),
            paths: true,
            walk_unit: 0,
            walk_waited: false,
            dash: None,
            forced: Forced::default(),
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
            casts: None,
            emotes: None,
            director: cinematic::Director::default(),
            camp_to: None,
            left: false,
        }
    }

    /// Pump events until 0x0061 WorldEntered; `load_ui` is called once the first 0x00AD is taken.
    fn wait_in_world(&mut self, load_ui: &mut dyn FnMut()) -> anyhow::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            if Instant::now() >= deadline {
                anyhow::bail!("timed out entering the world");
            }
            match self.net.events.recv_timeout(Duration::from_millis(200)) {
                Ok(NetEvent::Status(Status::InWorld)) => {
                    self.entered_world();
                    println!(
                        "in world {} at {} (unit {})",
                        self.world_id,
                        fmt_pos(self.position),
                        self.unit.map_or("?".into(), |u| format!("{u:#x}"))
                    );
                    return Ok(());
                }
                Ok(ev) => {
                    let world = matches!(ev, NetEvent::ChangeWorld(_));
                    self.on_event(ev)?;
                    if world {
                        load_ui();
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    anyhow::bail!("connection ended before entering the world")
                }
            }
        }
    }

    /// 0x0061: the player's position and zone, which `ZoneCompletionUpdated` is found from, then the world events.
    fn entered_world(&mut self) {
        self.units.set_player_position(self.position);
        if let Some(zones) = &mut self.zones {
            self.units.set_player_zone(zones.zone(self.world_id, self.position[0], self.position[2]));
        }
        // FUN_14043aff0 (see `ingame_ui::GameState::on_net_event`).
        self.units.communicator_world_ready();
        self.units.entered_world();
    }

    fn on_event(&mut self, ev: NetEvent) -> anyhow::Result<()> {
        if let Some(watch) = &mut self.emotes {
            watch.on_event(&ev);
        }
        match ev {
            NetEvent::Status(Status::Failed(e)) => anyhow::bail!("session failed: {e}"),
            // FUN_14043aff0 at world ready. PROVISIONAL: 0x0061, not the client's 0x00F2 (see `ingame_ui`).
            NetEvent::Status(Status::InWorld) => self.entered_world(),
            NetEvent::Status(s) => log::debug!("status {s:?}"),
            NetEvent::Log(l) => log::debug!("[net] {l}"),
            NetEvent::Arrived(_) | NetEvent::Characters(_) | NetEvent::Realm { .. } => {}
            // The login's own; its failures come as a status too.
            NetEvent::Progress(_) | NetEvent::Failed(_) | NetEvent::OneTimePassword | NetEvent::IpVerification => {}
            NetEvent::ServerTime(t) => {
                let (server, client) = crate::wall_clock::server_time_sample(t);
                self.info.set_server_filetime(server, client);
            }
            NetEvent::RealmId(id) => self.info.realm_id.set(id),
            NetEvent::Latency(ms) => self.info.latency_ms.set(ms),
            NetEvent::ChangeWorld(cw) => {
                println!(
                    "0x00AD WorldEntryPrepare: world {} at {} yaw {:.3}",
                    cw.world_id,
                    fmt_pos(cw.position),
                    cw.yaw
                );
                self.world_id = cw.world_id;
                self.info.world_id.set(cw.world_id);
                self.position = cw.position;
                self.yaw = cw.yaw;
                self.sent_yaw = Some(cw.yaw);
                self.drop_way();
                self.forced = Forced::default();
                // A new world registers its units afresh.
                self.units.change_world(cw.world_id);
                self.zone_report = ZoneReport::default();
                self.positions.clear();
                self.standing.clear();
                self.bound.clear();
                if let Some(planner) = &self.planner {
                    planner.bound(cw.world_id, Vec::new());
                }
                if let Some(casts) = &mut self.casts {
                    casts.clear();
                }
                self.cast_target = 0;
            }
            NetEvent::PlayerUnit(u) => {
                self.unit = Some(u);
                self.units.assign_player(u);
            }
            NetEvent::InstanceSettings(s) => {
                self.units.world_settings(&s);
                // `FUN_1403b67e0`: every 0x00F1 is answered with `player.moveSpeed` (0x063B), which the server's
                // out-of-combat sprint hangs on.
                let speed = crate::play::move_speed_cvar(&self.cvars);
                self.net.send(&option_flags(&self.cvars));
                self.net.send(&crate::play::move_speed_option(speed));
                self.move_speed_sent = Some(speed);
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
                if !ours {
                    self.forced = Forced::default();
                }
                if let Some(m) = ours.then(|| self.zone_report.given()).flatten() {
                    self.net.send(&m);
                }
            }
            NetEvent::EntityCommand(c) => {
                // `FUN_14057a830`: not of a unit we have the control of (see `play.rs`).
                if Some(c.unit_id) == self.unit && self.control {
                    if let Some(p) = last_position(&c.commands) {
                        println!("server says we are at {}: ignored, the control is ours", fmt_pos(p));
                    }
                } else if Some(c.unit_id) == self.unit {
                    if let Some(p) = last_position(&c.commands) {
                        println!("server moved us to {}", fmt_pos(p));
                        self.position = p;
                        self.drop_way();
                    }
                } else if let Some(p) = last_position(&c.commands) {
                    self.positions.insert(c.unit_id, p);
                }
            }
            NetEvent::Message(m) => {
                let now = self.started.elapsed().as_millis() as u64;
                let relocation_ms = self.units.formulas().int(cinematic::RELOCATION_FORMULA, 0, 0);
                cutscene::direct(&mut self.director, &m, relocation_ms, now);
                match &*m {
                    AnyMessage::LeaveWorld(l) => {
                        println!("out of the world (0x0594: to the characters {}, reason {})", l.to_character_select, l.reason);
                        if let Some(f) = openstar_net::Failure::left_world(l.to_character_select, l.reason.into()) {
                            anyhow::bail!("{}", f.detail);
                        }
                        self.left = true;
                    }
                    // 0x0162: the world was refused.
                    AnyMessage::CharacterSelectFail(f) => {
                        anyhow::bail!("character select refused by the server (0x0162 result {})", f.result)
                    }
                    AnyMessage::ControlRevoked(_) => {
                        self.zone_report.revoked();
                        self.forced = Forced::default();
                        if std::mem::take(&mut self.control) {
                            println!("movement control: taken away");
                        }
                    }
                    AnyMessage::RegisterWorldUnit(r) => {
                        if let Some(p) = last_position(&r.entries_98) {
                            self.positions.insert(r.unit_id, p);
                        }
                        self.standing.retain(|s| s.0 != r.unit_id);
                        if let RegisterUnitVariantF0::Tag1(p) = &r.variant_f0 {
                            self.standing.extend(entities::bound_guid(p.value_0, p.value_1.into()).map(|guid| (r.unit_id, guid)));
                        }
                    }
                    AnyMessage::UnitDestroy(d) => {
                        self.positions.remove(&d.unit_id);
                        self.standing.retain(|s| s.0 != d.unit_id);
                    }
                    AnyMessage::UnitDestroyedByEvent(d) => {
                        self.positions.remove(&d.info.removed_unit_id);
                        self.standing.retain(|s| s.0 != d.info.removed_unit_id);
                    }
                    // 0x01C8: printed, and the `!where` reply (System channel) read.
                    AnyMessage::ChatMessage(c) => {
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
                    _ => {}
                }
                if !self.units.apply(&m) {
                    log::trace!("net: {} (0x{:04X})", m.name(), m.opcode());
                }
                self.follow_cast(&m);
                let now = Instant::now();
                let due = |c: MoveCause| (now + Duration::from_millis(c.delay_ms.into()), c);
                self.forced.due.extend(self.units.forced_moves(&m).into_iter().map(due));
                // One with no delay begins inside the message's handler, before what the server says next.
                self.begin_forced();
            }
        }
        Ok(())
    }

    /// Times the hits of the message `units` just took ([`Units::time_hits`]) and drops what else the casts show.
    fn follow_cast(&mut self, m: &AnyMessage) {
        let Some(casts) = &mut self.casts else { return };
        let place = self.unit.map(|unit| (unit, (self.position.into(), self.yaw)));
        let stage = PointStage { player: place, positions: &self.positions, fallbacks: HashMap::new() };
        casts.on_message(m, &self.units, &stage);
        // This also takes the tables once they are read.
        casts.take(&stage, true);
        drop((casts.take_effects(), casts.take_sounds(), casts.take_missiles()));
    }

    /// The main loop: events, commands, movement, UI timers. The commands left when the server took us out of the world.
    fn run(
        &mut self,
        script: Vec<String>,
        stdin: Option<&Receiver<String>>,
        ui_slot: &mut Option<IngameUi>,
    ) -> anyhow::Result<Option<Vec<String>>> {
        let mut queue: VecDeque<String> = script.into();
        let mut block = Block::None;
        let mut stdin_open = stdin.is_some();
        let mut last_frame = Instant::now();
        loop {
            // FUN_14053a990 checks `RequestReloadUI`'s flag before the frame's other UI work.
            if ui_slot.as_ref().is_some_and(|ui| ui.runtime.take_reload_request() || ui.options_reload) {
                *ui_slot = ui_slot.take().and_then(IngameUi::reload);
                last_frame = Instant::now();
            }
            let ui = ui_slot.as_ref();
            self.units.set_clock(self.started.elapsed().as_millis() as u32);
            // FUN_14053a990 compares the unit's zone with the world's every frame (`SubZoneChanged`).
            self.units.set_player_position(self.position);
            self.units.set_player_yaw(self.yaw);
            self.units.set_unit_positions(self.positions.iter().map(|(&unit, &at)| (unit, at)));
            self.units.set_walk_settings(openstar_lua::auto_walk::WalkSettings::read(&self.cvars));
            // Only the player's own hit radius is known here.
            self.units.set_hit_radii(self.units.player().map(|p| (p, crate::telegraph::HIT_RADIUS)).into_iter());
            if let Some(zones) = &mut self.zones {
                self.units.set_player_zone(zones.zone(self.world_id, self.position[0], self.position[2]));
            }
            loop {
                if self.left {
                    return Ok(Some(queue.into()));
                }
                match self.net.events.try_recv() {
                    Ok(ev) => self.on_event(ev)?,
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => anyhow::bail!("connection closed"),
                }
            }
            if let Some(rx) = stdin {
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
                    Some(Flow::Quit) => return self.finish().map(|()| None),
                    Some(Flow::Block(b)) => block = b,
                    Some(Flow::Expand(cmds)) => {
                        for c in cmds.into_iter().rev() {
                            queue.push_front(c);
                        }
                    }
                    None => {}
                }
            }
            self.follow_doors();
            if let Some(watch) = &mut self.emotes {
                watch.frame();
            }
            self.hear_planner();
            self.tell_move_speed();
            self.direct_cinematic();
            self.print_combat();
            // The Apollo events the messages raised (`CombatLog*`, `DamageOrHealingDone`, buffs, ...); without
            // addons they are dropped.
            match ui {
                Some(ui) => {
                    ui.runtime.fire_unit_events();
                    crate::user_data::save_tutorials(&self.units);
                    crate::user_data::save_level_up_unlocks(&self.units);
                    crate::user_data::save_macros(&self.units);
                    for r in ui.sound.drain().into_iter().chain(self.units.drain_context_sounds()) {
                        log::debug!("sound {r:?}");
                    }
                    for f in ui.floaters.drain_text() {
                        log::debug!("floater on unit {}: {}", f.unit, f.text);
                    }
                    ui.floaters.discard();
                }
                None => drop(self.units.drain_ui_events()),
            }
            self.units.action_bar_tick(openstar_lua::action_bar::ActionBarSettings::read(&self.cvars), bar_clock());
            for r in self.units.drain_requests() {
                if let ClientRequest::Target(m) = &r {
                    self.cast_target = m.target_unit_id;
                }
                crate::ingame_ui::send_request(&self.net, r);
            }
            let still = self.stands();
            let idle = queue.is_empty() && matches!(block, Block::None) && still;
            if self.units.quits() {
                println!("the client closes");
                return self.finish().map(|()| None);
            }
            if idle && !stdin_open {
                return self.finish().map(|()| None);
            }

            self.begin_forced();
            if self.forced.way.is_some() {
                self.forced_step();
            } else if self.dash.is_some() {
                self.dash_step();
                self.last_step = Instant::now();
            } else if self.last_step.elapsed() >= self.interval {
                let dt = self.last_step.elapsed().as_secs_f32();
                self.last_step = Instant::now();
                self.step(dt);
                if let Some(m) = self.control.then(|| self.zone_report.step(self.units.zone_state().current)).flatten() {
                    self.net.send(&m);
                }
            }
            if let Some(ui) = ui_slot.as_mut() {
                let dt = last_frame.elapsed().as_secs_f64();
                // The tree's clock: its opacity fades, sprite animation and double clicks.
                ui.tree.borrow_mut().advance(dt);
                ui.runtime.update(dt);
                ui.runtime.dispatch_ui_events();
                if let Some(store) = &ui.store {
                    store.tree.borrow_mut().advance(dt);
                    store.update(dt, ui.options.as_ref().is_some_and(|o| o.visible()));
                }
                if let Some(options) = &ui.options {
                    options.update(dt);
                    let outcome = options.handle_requests(Some(&ui.runtime));
                    if outcome.quit {
                        return self.finish().map(|()| None);
                    }
                    // `ReloadUI` (FUN_1400446d0): the reload at the top of the next pass.
                    ui.options_reload = outcome.reload;
                }
                last_frame = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Go on with a cinematic, and answer the server for it. The paths are not read here: a camera along one reports no
    /// speed, as the client does for a path it does not have.
    fn direct_cinematic(&mut self) {
        let now = self.started.elapsed().as_millis() as u64;
        for request in self.units.drain_cinematic_requests() {
            if request == openstar_lua::cinematic::CinematicRequest::Play {
                self.director.accept();
            }
        }
        self.director.tick(true, true, now);
        for act in self.director.take_acts() {
            if act == cinematic::Act::Notify {
                self.units.notify_cinematic();
            }
            if act == cinematic::Act::HideStoryPanel {
                self.units.hide_story_panel();
            }
            cutscene::tell(Some(&self.net), &act, |_| 0.0);
            log::debug!(target: "cinematics", "{act:?}");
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
            Block::Stopped => self.stands(),
            Block::Where => self.where_done(),
            Block::Left => false,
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
            // As the Options screen's button does, the countdown to its end.
            "camp" => {
                self.camp_to = Some(rest.to_owned()).filter(|name| !name.is_empty());
                self.units.request_exit(openstar_lua::game_exit::CAMP);
                return Ok(Some(Flow::Block(Block::Left)));
            }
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
            "sprint" => match rest.trim() {
                "on" => self.net.send(&openstar_protocol::wire::Sprint { sprinting: true }),
                "off" => self.net.send(&openstar_protocol::wire::Sprint { sprinting: false }),
                _ => println!("usage: sprint on|off"),
            },
            "move" => {
                if want(2, "move <dx> <dz> [<dy>]").is_some() {
                    let dy = nums.get(2).copied().unwrap_or(0.0);
                    let [x, y, z] = self.position;
                    self.walk_straight([x + nums[0], y + dy, z + nums[1]]);
                }
            }
            "forward" => {
                if want(1, "forward <m>").is_some() {
                    let [dx, dz] = forward(self.yaw);
                    let [x, y, z] = self.position;
                    self.walk_straight([x + dx * nums[0], y, z + dz * nums[0]]);
                }
            }
            "goto" => {
                if want(3, "goto <x> <y> <z>").is_some() {
                    self.walk_round([nums[0], nums[1], nums[2]], 0.0);
                }
            }
            "path" => match rest {
                "on" => self.paths = true,
                "off" => self.paths = false,
                _ => println!("usage: path on|off"),
            },
            "turn" => {
                if want(1, "turn <degrees>").is_some() {
                    self.turn_to(self.yaw + nums[0].to_radians());
                }
            }
            "face" => {
                if want(1, "face <degrees>").is_some() {
                    self.turn_to(nums[0].to_radians());
                }
            }
            "dash" => {
                let direction = match rest {
                    "" | "forward" => Direction::Forward,
                    "back" => Direction::Backward,
                    "left" => Direction::Left,
                    "right" => Direction::Right,
                    _ => {
                        println!("usage: dash [forward|back|left|right]");
                        return Ok(None);
                    }
                };
                self.dash(direction);
                return Ok(Some(Flow::Block(Block::Stopped)));
            }
            "energy" => {
                println!("dash energy {} at {} ms", self.dash_energy(), self.started.elapsed().as_millis());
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
            "doors" => self.print_doors(),
            "emotes" => match &self.emotes {
                Some(watch) => watch.report(),
                None => println!("emotes: start with OPENSTAR_EMOTES=1"),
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
                        if dist(p, self.position) > reach {
                            self.walk_round(p, reach);
                        }
                    }
                    None => println!("no target, or its position is unknown; see `target`"),
                }
            }
            "csi" => {
                let mut words = rest.split_whitespace();
                let input = match (words.next(), words.next().and_then(|n| n.parse().ok())) {
                    (Some("start"), _) => Some(CsiInput::Start),
                    (Some("yes" | "down"), _) => Some(CsiInput::Process(true)),
                    (Some("no" | "up"), _) => Some(CsiInput::Process(false)),
                    (Some("pick"), Some(n)) => Some(CsiInput::Select(n)),
                    (Some("cancel"), _) => Some(CsiInput::Cancel),
                    (None, _) => None,
                    _ => {
                        println!("usage: csi [start|yes|no|down|up|pick <n>|cancel]");
                        return Ok(None);
                    }
                };
                match input {
                    Some(input) => self.units.csi_input(input),
                    None => println!("{}", self.units.describe_csi()),
                }
            }
            "interact" => match rest {
                "" => {
                    println!("interact target: {}", self.fmt_target(self.units.interact_target()));
                    self.units.interact(true);
                    self.print_interaction();
                }
                "list" => self.print_activations(),
                "end" => {
                    let (unit, _) = self.units.interaction();
                    if unit != 0 {
                        self.units.end_interaction();
                    }
                    self.print_interaction();
                }
                s => match parse_unit_id(s) {
                    Some(id) => {
                        let row = self.units.primary_activation(id);
                        // A click makes it the target first.
                        self.units.target_unit(id);
                        let done = self.units.act_on(id);
                        let outcome = match (done, self.units.walking_to()) {
                            (true, Some(_)) => "out of reach, walking there",
                            (true, None) => "done",
                            (false, _) => "refused",
                        };
                        println!("{} {:?}: {outcome}", row.id, row.name);
                        self.print_interaction();
                    }
                    None => println!("usage: interact [<id>|list|end]"),
                },
            },
            "vendor" => {
                let n = |i: usize| args.get(i).and_then(|a| a.parse::<u32>().ok());
                match (args.first().copied(), n(1), n(2)) {
                    (None, ..) => self.print_vendor(),
                    (Some("buy"), Some(id), count) => self.units.buy_from_vendor(id, count.unwrap_or(1)),
                    (Some("sell"), Some(location), Some(slot)) => {
                        self.units.sell_to_vendor(location as u16, slot, n(3).unwrap_or(1), None);
                    }
                    (Some("junk"), ..) => self.units.sell_junk(),
                    (Some("back"), Some(id), _) => self.units.buy_back(id),
                    _ => println!("usage: vendor [buy <id> [<n>]|sell <location> <slot> [<n>]|junk|back <id>]"),
                }
            }
            "loot" => match (args.first().copied(), args.get(1).and_then(|a| parse_unit_id(a))) {
                (None, _) => self.print_loot(),
                (Some("vacuum"), _) if !self.units.vacuum_loot() => println!("no loot to vacuum"),
                (Some("vacuum"), _) => {}
                (Some("take"), Some(id)) => {
                    if !self.units.request_loot(id, args.get(2) == Some(&"yes")) {
                        println!("no drop {id}");
                    }
                }
                _ => println!("usage: loot [take <id> [yes]|vacuum]"),
            },
            "barkey" => match args.first().and_then(|a| a.parse::<u32>().ok()) {
                Some(action) if openstar_lua::action_bar::is_bar_action(action) => {
                    let bar = openstar_lua::action_bar::ActionBarSettings::read(&self.cvars);
                    let now = bar_clock();
                    self.units.shortcut_bar_key(action, true, bar, now);
                    self.units.shortcut_bar_key(action, false, bar, now);
                    println!("pressed input action {action}");
                }
                _ => println!("usage: barkey <190..195|134..139|218>"),
            },
            "bar" => match args.first().and_then(|a| a.parse::<u8>().ok()).filter(|&s| s < 48) {
                Some(slot) => {
                    let bar = openstar_lua::action_bar::ActionBarSettings::read(&self.cvars);
                    let now = bar_clock();
                    self.units.action_bar_key(slot, true, bar, now);
                    self.units.action_bar_key(slot, false, bar, now);
                    println!("pressed action bar slot {slot}");
                }
                None => match ui {
                    Some(ui) if args.is_empty() => bar_states(ui),
                    _ => println!("usage: bar [<slot 0..47>]"),
                },
            },
            "innate" => {
                let bar = openstar_lua::action_bar::ActionBarSettings::read(&self.cvars);
                let now = bar_clock();
                self.units.innate_key(true, bar, now);
                self.units.innate_key(false, bar, now);
                println!("pressed the innate ability's key");
            }
            "gadget" | "potion" => {
                use openstar_lua::action_bar::{ActionBarSettings, GADGET_ACTION, POTION_ACTION};
                let action = if cmd == "gadget" { GADGET_ACTION } else { POTION_ACTION };
                let (bar, now) = (ActionBarSettings::read(&self.cvars), bar_clock());
                self.units.item_key(action, true, bar, now);
                self.units.item_key(action, false, bar, now);
                println!("pressed the {cmd}'s key");
            }
            "click" => match ui {
                Some(ui) => click(ui, &args),
                None => println!("no in-game UI"),
            },
            "type" => match ui {
                Some(ui) => type_text(ui, rest),
                None => println!("no in-game UI"),
            },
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
            "castat" => {
                let index = args.first().and_then(|a| a.parse::<u16>().ok());
                let at: Vec<f32> = args.iter().skip(1).filter_map(|a| a.parse().ok()).collect();
                match (index.and_then(|i| self.units.request_cast(i, 0)), &at[..]) {
                    (Some(m), &[x, y, z]) => {
                        self.net.send(&openstar_protocol::wire::CastAbilitySlotAtPosition {
                            client_cast_id: m.client_cast_id,
                            slot: m.slot,
                            position: openstar_protocol::wire::Vector3 { x, y, z },
                        });
                        println!("cast {} ability index {} at ({x}, {y}, {z})", m.client_cast_id, m.slot);
                    }
                    _ => println!("usage: castat <index> <x> <y> <z>"),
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
            "unbuilt" => match ui {
                Some(ui) => {
                    ui.runtime.unbuilt_natives().iter().for_each(|n| println!("unbuilt {n}"));
                    match ui.runtime.unbuilt_window_methods() {
                        Ok(methods) => methods.iter().for_each(|m| println!("unbuilt {}:{}", m.class, m.name)),
                        Err(e) => println!("the window classes: {e}"),
                    }
                }
                None => println!("the in-game UI is not loaded"),
            },
            "unfired" => match ui {
                Some(ui) => {
                    let store = ui.store.as_ref().map(|s| &s.runtime);
                    crate::events_todo::live_report(&ui.runtime, store, &ui.fs).iter().for_each(|l| println!("{l}"));
                }
                None => println!("the in-game UI is not loaded"),
            },
            "options" => match ui.and_then(|ui| ui.options.as_ref()) {
                Some(options) => {
                    options.open();
                    println!("Options screen open: {}", options.visible());
                }
                None => println!("the Options screen is not loaded"),
            },
            "store" => match ui.and_then(|ui| ui.store.as_ref()) {
                Some(store) => {
                    println!("store open: {}, catalog ready: {}", store.visible(), self.units.store_ready());
                    for a in store.runtime.addons() {
                        println!("  {:28} {:?}{}", a.name, a.status, a.errors.iter().map(|e| format!("\n    {e}")).collect::<String>());
                    }
                }
                None => println!("the store is not loaded"),
            },
            "slua" => match ui.and_then(|ui| ui.store.as_ref()) {
                Some(store) => match store.runtime.eval("headless", rest) {
                    Ok(values) => {
                        let out: Vec<String> = values.iter().map(|v| format!("{v:?}")).collect();
                        if !out.is_empty() {
                            println!("{}", out.join(", "));
                        }
                    }
                    Err(e) => println!("store Lua error: {e}"),
                },
                None => println!("the store is not loaded"),
            },
            "olua" => match ui.and_then(|ui| ui.options.as_ref()) {
                Some(options) => match options.runtime.eval("headless", rest) {
                    Ok(values) => {
                        let out: Vec<String> = values.iter().map(|v| format!("{v:?}")).collect();
                        if !out.is_empty() {
                            println!("{}", out.join(", "));
                        }
                    }
                    Err(e) => println!("lua error: {e}"),
                },
                None => println!("the Options screen is not loaded"),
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

    /// `FUN_1404dafb0`: a `player.moveSpeed` that changed in the world goes to the server (0x063B) and fires
    /// `PlayerMovementSpeedUpdate`.
    fn tell_move_speed(&mut self) {
        let Some(sent) = self.move_speed_sent else { return };
        let speed = crate::play::move_speed_cvar(&self.cvars);
        if speed != sent {
            self.net.send(&crate::play::move_speed_option(speed));
            self.units.move_speed_changed(speed);
            self.move_speed_sent = Some(speed);
        }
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

    /// The open vendor's stock, and what can be bought back.
    fn print_vendor(&self) {
        let Some(vendor) = self.units.open_vendor() else {
            println!("no vendor is open; see `interact`");
            return;
        };
        let stock = self.units.vendor_stock(vendor);
        println!("{}: buys x{}, sells x{}", self.fmt_target(vendor), stock.buy_multiplier, stock.sell_multiplier);
        for i in &stock.items {
            let costs: Vec<String> = i.costs.iter().filter(|c| c.kind != 0).map(|c| format!("{c:?}")).collect();
            println!(
                "  {}: type {} id {} group {} stock {} {}",
                i.index, i.item_type, i.item_id, i.group_id, i.stock_count, costs.join(" ")
            );
        }
        for b in self.units.buyback() {
            println!("  back {}: item {} x{} for {}", b.buyback_id, b.item_id, b.quantity, b.price1_amount);
        }
    }

    /// The drops the server told of.
    fn print_loot(&self) {
        println!("can vacuum: {}", self.units.can_vacuum());
        for (id, d, rolled) in self.units.loot_drops() {
            let state = match (rolled, d.can_loot) {
                (true, _) => "being rolled for",
                (false, true) => "free to take",
                (false, false) => "not ours",
            };
            println!("  {id}: type {} id {} x{} from {}, {state}", d.kind, d.static_id, d.count, self.fmt_target(d.owner));
        }
    }

    /// The player's open interaction.
    fn print_interaction(&self) {
        match self.units.interaction() {
            (0, _) => println!("no interaction"),
            (unit, kind) => println!("interaction {kind:#04x} with {}", self.fmt_target(unit)),
        }
    }

    /// The units that offer something, nearest first, with their activation rows and the mark over the head.
    fn print_activations(&self) {
        let mut near: Vec<_> = self.positions.iter().map(|(&id, &at)| (id, dist(at, self.position))).collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (id, distance) in near {
            let rows = self.units.activation_rows(id);
            if rows.is_empty() {
                continue;
            }
            let rows: Vec<String> = rows.iter().map(|r| format!("{} {}", r.id, r.name)).collect();
            let mark = self.units.overhead_icon(id).map(|m| format!(", under {m}")).unwrap_or_default();
            println!("  {distance:6.1} m  {}: {}{mark}", self.fmt_target(id), rows.join(", "));
        }
    }

    /// `units near`: the nearest units with health.
    fn print_near(&self, n: usize) {
        let mut near: Vec<(u32, f32)> =
            self.positions.iter().filter(|&(&id, _)| Some(id) != self.unit).map(|(&id, &p)| (id, dist(p, self.position))).collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (id, d) in near.into_iter().take(n) {
            let Some(u) = self.units.get(id) else { continue };
            println!(
                "  {id:#x}: {} (creature {}) at {}, {d:.1} m, kind {} level {} health {}/{}{}",
                u.name,
                u.creature_id,
                self.positions.get(&id).map_or("?".into(), |&p| fmt_pos(p)),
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
        self.walk_straight(expect);
        self.verify = Some((expect, metres));
        None
    }

    /// Dash `direction`, as its key does on the ground: the client's checks, the request, then [`Session::dash_step`].
    fn dash(&mut self, direction: Direction) {
        if !self.control || self.dash.is_some() {
            println!("we don't control our unit, or it dashes already");
            return;
        }
        let asked = Asked::straight(direction);
        let queue_max_ms = openstar_lua::action_bar::ActionBarSettings::read(&self.cvars).queue_max_ms;
        match self.units.ask_dash(asked, true, queue_max_ms) {
            Some(kind) => {
                println!(
                    "{kind:?} {direction:?} from {}, dash energy {} at {} ms",
                    fmt_pos(self.position),
                    self.dash_energy(),
                    self.started.elapsed().as_millis()
                );
                self.target = None;
                self.dash = Some((Dash::new(kind, asked, self.units.formulas()), Instant::now(), self.position));
            }
            None => println!("no dash: refused by the client's checks, dash energy {}", self.dash_energy()),
        }
    }

    /// Our unit's dash resource (7).
    fn dash_energy(&self) -> f32 {
        self.unit.and_then(|u| self.units.get(u)?.resources.get(7).copied()).unwrap_or(0.0)
    }

    /// A frame of the dash, on flat ground and through anything: the move alone, without the controller's lag.
    fn dash_step(&mut self) {
        let hold = self.cc_hold();
        let Some((dash, last, from)) = &mut self.dash else { return };
        let (dt, from) = (last.elapsed().as_secs_f32(), *from);
        *last = Instant::now();
        // In steps of a 60 Hz frame at most: the loop may take longer, and the speed falls fast at the end.
        let steps = (dt * 60.0).ceil().max(1.0);
        let dt = dt / steps;
        let mut told = None;
        for _ in 0..steps as u32 {
            let frame = if hold.no_move && dash.kind == Kind::Evade { None } else { dash.frame(dt * 1000.0) };
            let (state, velocity) = match &frame {
                Some(f) => {
                    let (ahead, side, [fx, fz]) = (f.ahead as f32, f.side as f32, forward(self.yaw));
                    let speed = if hold.no_move { 0.0 } else { f.speed };
                    // Right of the facing (fx, fz) is (-fz, fx).
                    (f.state, [(fx * ahead - fz * side) * speed, 0.0, (fz * ahead + fx * side) * speed])
                }
                None => (0, [0.0; 3]),
            };
            for (p, v) in self.position.iter_mut().zip(velocity) {
                *p += v * dt;
            }
            told = frame.map(|_| (state, velocity));
            if told.is_none() {
                break;
            }
        }
        let over = told.is_none();
        let (state, velocity) = told.unwrap_or_default();
        if over {
            self.dash = None;
            println!("the dash ended at {}, {:.2} m on", fmt_pos(self.position), dist(self.position, from));
        }
        let time = self.started.elapsed().as_millis() as u32;
        let moving = if velocity == [0.0; 3] { 0 } else { 0x2 };
        let still = if over { 0x1 } else { 0 };
        let movement = Movement {
            time: time + 2 * self.interval.as_millis() as u32,
            platform: 0,
            stepped: false,
            position: self.position,
            velocity,
            moving_to: velocity,
            yaw: self.yaw,
            state: 0x100 | moving | still | state,
            mode: 0,
            blend: true,
        };
        self.net.send(&ClientUnitCommands { time, commands: movement_batch(&movement) });
    }

    /// Whether nothing moves us, nor is about to.
    fn stands(&self) -> bool {
        let f = &self.forced;
        let forced = !f.due.is_empty() || f.asked.is_some() || f.way.is_some();
        self.target.is_none() && self.units.walking_to().is_none() && self.dash.is_none() && !forced
    }

    /// Ask the planner's thread, which has the world's ground, what the spells whose delay is over make us do.
    fn begin_forced(&mut self) {
        let now = Instant::now();
        while let Some(i) = self.forced.due.iter().position(|d| d.0 <= now) {
            let (_, cause) = self.forced.due.remove(i);
            let place = |at: [f32; 3]| Place { at, radius: crate::telegraph::HIT_RADIUS };
            let anchor = match cause.anchor.map(|a| self.positions.get(&a)) {
                Some(None) => {
                    println!("forced move (effect {}): the unit it goes by is not here", cause.effect_id);
                    continue;
                }
                at => at.flatten().map(|&at| place(at)),
            };
            let [x, z] = forward(self.yaw);
            let who = Parties { mover: place(self.position), facing: [x, 0.0, z], velocity: [0.0; 3], anchor };
            let Some(to) = cause.rule.destination(&who, forced_move::random()) else { continue };
            let Some(planner) = self.planner.as_mut().filter(|_| self.control) else { continue };
            println!("forced move (effect {}, mode {}) from {} toward {}", cause.effect_id, cause.rule.mode, fmt_pos(self.position), fmt_pos(to));
            let gravity = self.unit.and_then(|u| Some(self.units.get(u)?.prop(GRAVITY_MULTIPLIER))).unwrap_or(1.0);
            let mover = Walker::new(player_box(self.units.formulas()), gravity).mover;
            let caster = self.positions.get(&cause.caster).filter(|_| Some(cause.caster) != self.unit).copied();
            let yaw = cause.rule.yaw(self.position, to, caster).unwrap_or(self.yaw);
            let id = planner.carry(self.world_id, cause.rule, mover, self.position.into(), to.into());
            self.forced.asked = Some((id, cause.rule, yaw));
            (self.dash, self.forced.way) = (None, None);
            self.drop_way();
        }
    }

    /// The planner's answer: go, and tell the server as the window client does (`play/forced.rs`).
    fn carried(&mut self, id: u32, outcome: Option<Outcome>, flown: Vec<WayKey>) {
        let Some((_, rule, yaw)) = self.forced.asked.take_if(|a| a.0 == id) else { return };
        let Some(outcome) = outcome.filter(|_| self.control) else {
            return println!("the forced move has no way: we stay at {}", fmt_pos(self.position));
        };
        (self.yaw, self.sent_yaw) = (yaw, Some(yaw));
        let time = self.started.elapsed().as_millis() as u32;
        let shown = time + 2 * self.interval.as_millis() as u32;
        let commands = match outcome {
            Outcome::Put(at) => {
                self.position = at.into();
                println!("the forced move put us at {}", fmt_pos(self.position));
                put_batch(shown, self.position, [0.0; 3], yaw)
            }
            Outcome::Thrown(v) => {
                self.forced.way = Some((flown, Instant::now(), false));
                put_batch(shown, self.position, v.into(), yaw)
            }
            Outcome::Way(way) => {
                let turning = (rule.spin() != 0.0).then_some(Turning { duration_ms: rule.duration_ms, speed: rule.spin() });
                let keys: Vec<WayKey> = way.iter().map(|k| WayKey { time: time.wrapping_add(k.time), ..*k }).collect();
                self.forced.way = Some((way, Instant::now(), true));
                way_batch(shown, &keys, rule.keeps_velocity(), yaw, turning)
            }
        };
        self.net.send(&ClientUnitCommands { time, commands });
    }

    /// Go on along the way a spell has us on. A flight is told of as it goes, like a walk.
    fn forced_step(&mut self) {
        let Some((way, since, told)) = &self.forced.way else { return };
        let (ms, told) = (since.elapsed().as_millis() as u32, *told);
        if let Some((at, _)) = forced_move::at(way, ms) {
            self.position = at.into();
        }
        let over = way.last().is_none_or(|k| ms >= k.time);
        if over {
            self.forced.way = None;
            println!("the forced move ended at {}", fmt_pos(self.position));
        }
        if over || !told && self.last_step.elapsed() >= self.interval {
            self.send_movement(true);
            self.last_step = Instant::now();
        }
    }

    /// What crowd control keeps our unit from.
    fn cc_hold(&self) -> CcHold {
        self.unit.map(|u| self.units.cc_hold(u)).unwrap_or_default()
    }

    /// Turn to `yaw` and tell the server, unless crowd control holds the facing.
    fn turn_to(&mut self, yaw: f32) {
        if self.cc_hold().no_turn {
            println!("crowd control keeps us from turning");
            return;
        }
        self.yaw = wrap_angle(yaw);
        self.send_movement(false);
    }

    /// We are put elsewhere: the walk is over, and one to a unit goes by a new way from here.
    fn drop_way(&mut self) {
        self.target = None;
        self.route = Route::Straight;
        self.walk_unit = 0;
    }

    /// Walk to `target` in a straight line, up or down as it goes.
    fn walk_straight(&mut self, target: [f32; 3]) {
        self.route = Route::Straight;
        self.target = Some(target);
    }

    /// Walk to within `within` metres of `goal` over the walkable grid.
    fn walk_round(&mut self, goal: [f32; 3], within: f32) {
        self.plan(goal, within);
        self.target = Some(goal);
        if matches!(self.route, Route::Straight) {
            self.target = Some(self.short_of(goal, within));
        }
    }

    /// The place `within` metres short of `goal`, straight from here.
    fn short_of(&self, goal: [f32; 3], within: f32) -> [f32; 3] {
        let k = 1.0 - within / dist(goal, self.position).max(within).max(1e-3);
        let mut place = self.position;
        for (p, g) in place.iter_mut().zip(goal) {
            *p += (g - *p) * k;
        }
        place
    }

    /// Ask for the way to `goal`, for a walk that stops `within` metres short of it.
    fn plan(&mut self, goal: [f32; 3], within: f32) {
        self.route = match &mut self.planner {
            Some(planner) if self.paths => {
                Route::Asked { id: planner.ask(self.world_id, self.position.into(), goal.into()), goal, within }
            }
            _ => Route::Straight,
        };
    }

    /// The props that units stand for, and of the doors whether each is shut. The last unit to come has the prop.
    fn bound_props(&self) -> Vec<(u64, Option<bool>)> {
        let of = |&(unit, guid): &(u32, u64)| self.units.get(unit).map(|u| (guid, entities::shut(u.kind, u.posture)));
        self.standing.iter().filter_map(of).collect()
    }

    /// Tell the planner of the doors as they open and shut; a walk under way goes by a new way from here.
    fn follow_doors(&mut self) {
        let bound = self.bound_props();
        if bound == self.bound {
            return;
        }
        let doors = |of: &[(u64, Option<bool>)]| of.iter().filter(|b| b.1.is_some()).copied().collect::<Vec<_>>();
        let (was, are) = (doors(&self.bound), doors(&bound));
        self.bound = bound;
        for &(guid, shut) in are.iter().filter(|d| !was.contains(d)) {
            println!("door {guid:#x} is {}", if shut == Some(true) { "shut" } else { "open" });
        }
        for (guid, _) in was.iter().filter(|d| !are.iter().any(|a| a.0 == d.0)) {
            println!("door {guid:#x} has no unit any more: it is shut");
        }
        let Some(planner) = &self.planner else { return };
        planner.bound(self.world_id, self.bound.clone());
        if let (true, Route::Asked { goal, within, .. } | Route::Along { goal, within, .. }) = (was != are, &self.route) {
            let (goal, within) = (*goal, *within);
            self.plan(goal, within);
        }
    }

    /// Each door unit: its prop, its state and how far it is.
    fn print_doors(&self) {
        let mut doors = 0;
        for &(unit, guid) in &self.standing {
            let Some(u) = self.units.get(unit) else { continue };
            let Some(shut) = entities::shut(u.kind, u.posture) else { continue };
            doors += 1;
            let at = self.positions.get(&unit).map_or("?".into(), |p| format!("{} ({:.1} m)", fmt_pos(*p), dist(*p, self.position)));
            println!(
                "  {unit:#x} {:?} creature {} kind {} prop {guid:#x} posture {}: {}, at {at}",
                u.name, u.creature_id, u.kind, u.posture, if shut { "shut" } else { "open" }
            );
        }
        println!("{doors} door(s), {} unit(s) that stand for props", self.standing.len());
    }

    /// Keep the planner's grid with us, and take what it tells.
    fn hear_planner(&mut self) {
        let Some(planner) = &mut self.planner else { return };
        planner.follow(self.world_id, self.position.into());
        let mut told: Vec<Told> = Vec::new();
        loop {
            match planner.told.try_recv() {
                Ok(t) => told.push(t),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    // Its thread died: whoever waits for it goes straight, as do all after.
                    self.planner = None;
                    self.forced.asked = None;
                    if let Route::Asked { id, .. } = self.route {
                        told.push(Told::Way(id, Err("the path planner stopped".into())));
                    }
                    break;
                }
            }
        }
        for told in told {
            let (id, way) = match told {
                Told::Line(line) => {
                    println!("{line}");
                    continue;
                }
                Told::Carried(id, outcome, flown) => {
                    self.carried(id, outcome, flown);
                    continue;
                }
                Told::Way(id, way) => (id, way),
            };
            // An answer to a walk that is over, or was planned again since, is dropped.
            let Route::Asked { id: asked, goal, within } = self.route else { continue };
            if id != asked {
                continue;
            }
            match way {
                Ok(way) => {
                    let from = glam::Vec3::from(self.position);
                    let far = way.corners.iter().fold((0.0, from), |(sum, last), c| (sum + last.distance(*c), *c)).0;
                    println!("a way of {far:.1} m, {} corner(s), for {:.1} m straight", way.corners.len(), dist(self.position, goal));
                    self.route = Route::Along { way, next: 0, goal, within };
                }
                Err(why) => {
                    println!("{why}: walking straight to {}", fmt_pos(goal));
                    self.route = Route::Straight;
                    if self.target.is_some() {
                        self.target = Some(self.short_of(goal, within));
                    }
                }
            }
        }
    }

    /// Go `reach` metres on along the way under way, on its floors, and face as it goes. Whether that is its end.
    fn step_along(&mut self, reach: f32) -> bool {
        let Route::Along { way, next, goal, within } = &mut self.route else { return true };
        let (from, goal) = (glam::Vec3::from(self.position), glam::Vec3::from(*goal));
        let mut at = from;
        let over = way.step(&mut at, next, goal, *within, reach);
        // The way ends on a floor by the goal: a walk to a place ends on the place itself.
        if over && *within == 0.0 && (goal.x - at.x).hypot(goal.z - at.z) <= 1.0 && (goal.y - at.y).abs() <= 2.5 {
            at = goal;
        }
        if (at.x - from.x).hypot(at.z - from.z) > 1e-3 {
            self.yaw = yaw_towards(at.x - from.x, at.z - from.z);
        }
        self.position = at.into();
        over
    }

    /// One movement tick: walk toward the target and tell the server.
    fn step(&mut self, dt: f32) {
        self.step_to_unit(dt);
        let Some(target) = self.target else { return };
        if !self.control {
            return; // the server ignores movement until we hold control
        }
        // Crowd control stops the walk (`spec/rules/spell-effects.md` §5.4). Our own choice: it is dropped, not
        // taken up again, so `waitmove` does not wait for it.
        if self.cc_hold().no_move {
            println!("crowd control stopped our walk at {}", fmt_pos(self.position));
            self.target = None;
            if self.verify.take().is_some() {
                self.fail("verify: crowd control stopped the walk".into());
            }
            return;
        }
        let reach = self.speed * dt.min(0.5);
        match self.route {
            // Its way is being planned.
            Route::Asked { .. } => return,
            Route::Along { .. } => {
                if self.step_along(reach) {
                    self.target = None;
                    self.route = Route::Straight;
                    println!("the way ends at {}, {:.1} m from {}", fmt_pos(self.position), dist(self.position, target), fmt_pos(target));
                }
            }
            Route::Straight => self.step_straight(target, reach),
        }
        self.send_movement(true);
    }

    fn step_straight(&mut self, target: [f32; 3], reach: f32) {
        let d = [
            target[0] - self.position[0],
            target[1] - self.position[1],
            target[2] - self.position[2],
        ];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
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
    }

    /// The walk to a unit an `interact` found out of reach, along a way over the walkable grid, or with none straight
    /// toward it, up or down as the way goes. When it is over is the client's rule ([`Units::walk_step`]). A walk of
    /// our own (`self.target`) ends it, as a move key does.
    fn step_to_unit(&mut self, dt: f32) {
        let Some(unit) = self.units.walking_to() else { return };
        let cc = self.cc_hold();
        let held = cc.no_move && cc.no_turn;
        let to = self.positions.get(&unit).copied();
        if self.target.is_none() {
            // The way to it, and another when it has moved off. (A straight walk on for want of a way keeps to that.)
            let planned = if self.walk_unit == unit { self.route.goal() } else { None };
            if let Some(to) = to.filter(|to| {
                self.walk_unit != unit || planned.is_some_and(|p| dist(p, *to) > UNIT_MOVED) && !matches!(self.route, Route::Asked { .. })
            }) {
                self.walk_unit = unit;
                self.plan(to, 0.0);
            }
        }
        // The rule waits while the way is planned, as it does in the air: standing still would end the walk. Then we go a
        // step before it looks again, or it would take the wait for being stuck.
        let waiting = matches!(self.route, Route::Asked { .. });
        let free = self.control && !cc.no_move;
        let step = self.speed * dt.min(0.5);
        if self.walk_waited && !waiting && free && self.target.is_none() {
            if let Some(to) = to {
                self.step_toward_unit(to, step);
                self.units.set_player_position(self.position);
            }
        }
        self.walk_waited = waiting;
        let input = openstar_lua::auto_walk::WalkInput { steered: self.target.is_some(), held, airborne: waiting };
        let toward = self.units.walk_step(input);
        if self.units.walking_to().is_none() {
            println!("the walk to unit {unit:#x} ended at {}", fmt_pos(self.position));
            self.walk_unit = 0;
            if self.target.is_none() {
                self.route = Route::Straight;
            }
            self.print_interaction();
        }
        if let (Some(_), Some(to), true) = (toward, to, free) {
            self.step_toward_unit(to, step);
            self.send_movement(true);
        }
    }

    /// Go `step` metres to the unit at `to`: along the way planned, or straight.
    fn step_toward_unit(&mut self, to: [f32; 3], step: f32) {
        if matches!(self.route, Route::Along { .. }) {
            if self.step_along(step) {
                self.route = Route::Straight;
            }
            return;
        }
        let (dx, dz) = (to[0] - self.position[0], to[2] - self.position[2]);
        let flat = dx.hypot(dz);
        if flat > 0.0 {
            let part = (step / flat).min(1.0);
            self.yaw = yaw_towards(dx, dz);
            let [x, y, z] = self.position;
            self.position = [x + dx * part, y + (to[1] - y) * part, z + dz * part];
        }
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
/// The screen the `click` command lays the in-game UI out on.
const CLICK_SCREEN: (f32, f32) = (1920.0, 1080.0);

/// The `click` command: the left button down and up on the in-game UI, through the window tree as the window client's
/// mouse goes, or with no argument the ActionBarButtons to click.
fn click(ui: &IngameUi, args: &[&str]) {
    if let ["bag", slot] = args {
        return click_bag(ui, slot);
    }
    let numbers: Vec<f32> = args.iter().filter_map(|a| a.parse().ok()).collect();
    if numbers.len() != args.len() || !matches!(numbers.len(), 0 | 2 | 4) {
        println!("usage: click [<x> <y> [<x2> <y2>]] | click bag <slot>");
        return;
    }
    lay_out_for_clicks(ui);
    if numbers.is_empty() {
        let tree = ui.tree.borrow();
        for id in tree.all_windows() {
            let Some(w) = tree.get(id).filter(|w| w.class == "ActionBarButton" && tree.is_visible(id)) else {
                continue;
            };
            let (x, y) = ((w.rect.left + w.rect.right) * 0.5, (w.rect.top + w.rect.bottom) * 0.5);
            let top = match tree.hit_test(x, y) {
                Some(hit) if hit == id => "clickable".to_owned(),
                Some(hit) => format!("under {}", tree.get(hit).map_or("?", |w| w.name.as_str())),
                None => "takes no mouse".to_owned(),
            };
            println!("{} {} {} at {x:.0} {y:.0}: {top}", w.name, w.content_type, w.content_id);
        }
        return;
    }
    let (x, y) = (numbers[0], numbers[1]);
    let release = numbers.get(2).zip(numbers.get(3)).map_or((x, y), |(&x, &y)| (x, y));
    for (at, down) in [((x, y), true), (release, false)] {
        {
            let mut tree = ui.tree.borrow_mut();
            tree.mouse_move(at.0, at.1);
            tree.mouse_button(openstar_lua::openstar_ui::MouseButton::Left, down);
        }
        ui.runtime.dispatch_ui_events();
    }
    println!("clicked at {x:.0} {y:.0}, let go at {:.0} {:.0}", release.0, release.1);
}

/// The `bar` command without a slot: the state each visible ActionBarButton with a shortcut is drawn in
/// (`spec/rules/action-bar-button.md` §4 to §8).
fn bar_states(ui: &IngameUi) {
    ui.runtime.update(0.0);
    let tree = ui.tree.borrow();
    for id in tree.all_windows() {
        let shown = |w: &&openstar_lua::openstar_ui::tree::Window| {
            w.class == "ActionBarButton" && !w.shortcut_icon.is_empty() && tree.is_visible(id)
        };
        let Some(w) = tree.get(id).filter(shown) else { continue };
        let (s, c) = (&w.shortcut_state, &w.shortcut_cooldown);
        let mut looks = Vec::new();
        for (on, look) in [(s.refused, "red key"), (s.darkened, "dark"), (s.casting, "casting"), (!w.enabled, "disabled")] {
            looks.extend(on.then(|| look.to_owned()));
        }
        looks.extend((s.saturation < 1.0).then(|| format!("saturation {}", s.saturation)));
        looks.extend(s.prompt.as_ref().map(|p| format!("prompt {}", p.0)));
        looks.extend((!s.count.is_empty()).then(|| format!("count {}, recharge {:.2}", s.count, s.recharge)));
        let kind = if c.global { "global cooldown" } else { "cooldown" };
        looks.extend((c.gone > 0.0 && c.gone < 1.0).then(|| format!("{kind} {:.2} gone {}", c.gone, c.text)));
        let looks = if looks.is_empty() { "lit".to_owned() } else { looks.join(", ") };
        println!("{} {} {} [{}] {}: {looks}", w.name, w.content_type, w.content_id, w.shortcut_hotkey, w.shortcut_icon);
    }
}

fn lay_out_for_clicks(ui: &IngameUi) {
    let mut tree = ui.tree.borrow_mut();
    tree.set_screen_size(CLICK_SCREEN.0, CLICK_SCREEN.1);
    tree.layout(&ui.res.borrow());
}

/// The `type` command: `text` for the window with the focus, `\t` in it the Tab key and `\b` the Backspace.
fn type_text(ui: &IngameUi, text: &str) {
    use openstar_lua::openstar_ui::Key;
    let text = text.replace("\\t", "\t").replace("\\b", "\u{8}");
    for c in text.chars() {
        {
            let mut tree = ui.tree.borrow_mut();
            let taken = match c {
                '\t' => tree.key_down(Key::Tab),
                '\u{8}' => tree.key_down(Key::Backspace),
                c => tree.text_input(c.encode_utf8(&mut [0; 4])),
            };
            if !taken {
                println!("no window with the focus takes {c:?}");
                return;
            }
        }
        ui.runtime.dispatch_ui_events();
    }
    let tree = ui.tree.borrow();
    if let Some(w) = tree.focus().and_then(|f| tree.get(f)) {
        println!("typed into {}: {}", w.name, w.text);
    }
}

/// `click bag <slot>`: a right click on that inventory slot in the open Inventory window, which sells, equips or uses
/// what is in it (`spec/rules/bag-window.md` §8).
fn click_bag(ui: &IngameUi, slot: &str) {
    lay_out_for_clicks(ui);
    // The cells take the items.
    ui.runtime.update(0.0);
    let cell = {
        let tree = ui.tree.borrow();
        tree.shown_bags().into_iter().filter(|&(_, location)| location == 1).find_map(|(id, _)| {
            let w = tree.get(id)?;
            let bag = w.bag.as_ref()?;
            let i = bag.cells.iter().position(|c| slot.parse() == Ok(c.slot))?;
            Some(bag.cell_rect(i, w.client, (w.hscroll, w.vscroll)))
        })
    };
    let Some(r) = cell else {
        println!("no such slot in an open bag window; open it with `lua Event_FireGenericEvent(\"InterfaceMenu_ToggleInventory\")`");
        return;
    };
    let (x, y) = ((r.left + r.right) * 0.5, (r.top + r.bottom) * 0.5);
    {
        let mut tree = ui.tree.borrow_mut();
        tree.mouse_move(x, y);
        tree.mouse_button(openstar_lua::openstar_ui::MouseButton::Right, true);
        tree.mouse_button(openstar_lua::openstar_ui::MouseButton::Right, false);
    }
    ui.runtime.dispatch_ui_events();
    println!("right-clicked bag slot {slot} at {x:.0} {y:.0}");
}

struct IngameUi {
    runtime: LuaRuntime,
    /// The Options screen, which outlives the in-game UI's reloads, and whether it asked for one.
    options: Option<crate::options_ui::OptionsUi>,
    options_reload: bool,
    /// The in-game store's environment, built with this one.
    store: Option<crate::store_ui::StoreUi>,
    res: Rc<RefCell<UiResources>>,
    cvars: openstar_lua::ConsoleVariables,
    fs: Arc<FileSystem>,
    units: Rc<Units>,
    /// `Sound`'s requests, logged as they come: headless plays no sound.
    sound: openstar_lua::SoundLib,
    /// `CombatFloater`'s requests, logged and dropped: headless draws none.
    floaters: Rc<openstar_lua::combat_floater::Floaters>,
    tree: Rc<RefCell<WindowTree>>,
    load_time: Duration,
    /// The session the addons' saved data belongs to.
    info: Rc<GameInfo>,
}

/// Loads the in-game addons with `units` and `GameLib` attached, so their `OnLoad` already sees the player, over
/// the session's UI data `res` and console variables `cvars`, and points the Options screen `options` at them.
fn load_ingame_ui(
    fs: &Arc<FileSystem>,
    units: Rc<Units>,
    info: Rc<GameInfo>,
    res: Rc<RefCell<UiResources>>,
    cvars: openstar_lua::ConsoleVariables,
    options: Option<crate::options_ui::OptionsUi>,
) -> Option<IngameUi> {
    let t = Instant::now();
    let mut runtime = match LuaRuntime::with_console_variables(Rc::clone(&cvars)) {
        Ok(rt) => rt,
        Err(e) => {
            println!("Lua runtime unavailable: {e}");
            return None;
        }
    };
    let tree = Rc::new(RefCell::new(WindowTree::new(crate::ingame_ui::INGAME_STRATA)));
    let files: Rc<dyn UiFiles> = Rc::new(VfsFiles(Arc::clone(fs)));
    runtime.attach_ui(Rc::clone(&tree), Rc::clone(&res), files);
    let items = Rc::new(crate::units::items(Some(fs)));
    crate::user_data::load_tutorials(&units);
    crate::user_data::load_level_up_unlocks(&units);
    crate::user_data::load_macros(&units);
    let libs = crate::ingame_ui::register_ingame_libs(&mut runtime, fs, Rc::clone(&units), Rc::clone(&info), Rc::clone(&items));
    let count = crate::ingame_ui::add_ingame_addons(&runtime, fs, &info);
    println!("loading {count} in-game addon(s)");
    runtime.load_addons();
    // FUN_140139ae0 hands the addons their saved data right after their `OnLoad`s.
    crate::user_data::restore(&runtime, &info);
    if let Some(options) = &options {
        options.attach_world(Some(&runtime));
    }
    let store = crate::store_ui::StoreUi::new(
        fs,
        Rc::clone(&res),
        Rc::clone(&cvars),
        Rc::clone(&units),
        Rc::clone(&info),
        items,
        &mut |line| println!("{line}"),
    );
    Some(IngameUi {
        runtime,
        store,
        options,
        options_reload: false,
        res,
        cvars,
        fs: Arc::clone(fs),
        units,
        sound: libs.sound,
        floaters: libs.floaters,
        tree,
        load_time: t.elapsed(),
        info,
    })
}

impl IngameUi {
    /// The in-game UI closing (FUN_140539640): the addons save their data and `Addons.xml` is written.
    fn close(&self) {
        crate::user_data::save(&self.runtime, &self.info);
        crate::user_data::save_addons_xml(&self.runtime);
    }

    /// `RequestReloadUI` (FUN_14053b4a0): close this UI, then load the in-game addons again into a new Lua state
    /// and window tree, over the same console variables and Options screen.
    fn reload(self) -> Option<IngameUi> {
        println!("reloading the UI");
        self.close();
        let IngameUi { runtime, fs, units, info, res, cvars, options, store, .. } = self;
        drop(store);
        drop(runtime);
        let ui = load_ingame_ui(&fs, units, info, res, cvars, options)?;
        // The new addons know none of the units (`0x14053957f`, `spec/rules/ui-lifecycle.md` §1.1).
        ui.units.announce_units();
        ui.print_report(false);
        Some(ui)
    }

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

/// The action bar's clock for `bar` and its debounce timers: milliseconds since the Unix epoch.
fn bar_clock() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}
