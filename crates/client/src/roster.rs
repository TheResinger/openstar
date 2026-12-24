//! The headless client's character list commands (`openstar --headless --roster "<c>; <c>"`): create, delete and
//! rename characters through the character screen's own rules ([`crate::charscreen::CharScreen`]), print the server's
//! answers and the list after each.
//!
//! Names are matched whole and without case. A delete is final: nothing asks again.

use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use openstar_lua::mlua::Lua;
use openstar_lua::openstar_rules::character_creation::{result, start};
use openstar_lua::user_text::{is_valid_text, CHARACTER_NAME};
use openstar_net::{Character, NetEvent, NetHandle, Status};
use openstar_protocol::wire::{AnyMessage, CharacterListRequest};

use crate::charscreen::{CharScreen, Event};

/// How long to wait for the server's answer to a request.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(15);

pub const HELP: &str = "\
roster commands:
  list                  the characters, the slots the server gives and the creation rows it enabled or disabled
  create <race> <class> <male|female> <exile|dominion> <path> [novice|expert|50] <First Last>
                        create a character with default looks (novice, the full start, by default)
  delete <First Last>   delete the character of that name, without asking again
  rename <First Last> = <First Last>  rename a character";

/// `PreGameLib.CodeEnumRace`, `CodeEnumClass`, `CodeEnumFaction`, `CodeEnumPlayerPathType` and the starts by name.
const RACES: &[(&str, u32)] = &[
    ("human", 1),
    ("cassian", 1),
    ("granok", 3),
    ("aurin", 4),
    ("draken", 5),
    ("mechari", 12),
    ("chua", 13),
    ("mordesh", 16),
];
const CLASSES: &[(&str, u32)] =
    &[("warrior", 1), ("engineer", 2), ("esper", 3), ("medic", 4), ("stalker", 5), ("spellslinger", 7)];
const SEXES: &[(&str, u32)] = &[("male", 0), ("female", 1)];
const FACTIONS: &[(&str, u32)] = &[("dominion", 166), ("exile", 167)];
const PATHS: &[(&str, u32)] = &[("soldier", 0), ("settler", 1), ("scientist", 2), ("explorer", 3)];
const STARTS: &[(&str, u32)] = &[("novice", start::PRE_TUTORIAL), ("expert", start::NEXUS), ("50", start::LEVEL_50)];

fn named(kind: &str, names: &[(&str, u32)], word: &str) -> anyhow::Result<u32> {
    names.iter().find(|(n, _)| n.eq_ignore_ascii_case(word)).map(|n| n.1).ok_or_else(|| {
        let known: Vec<&str> = names.iter().map(|n| n.0).collect();
        anyhow::anyhow!("no {kind} {word:?}: one of {}", known.join(", "))
    })
}

/// What `create` was asked for.
#[derive(Debug, PartialEq)]
struct Create {
    race: u32,
    class: u32,
    sex: u32,
    faction: u32,
    path: u32,
    start: u32,
    name: String,
}

impl Create {
    fn parse(rest: &str) -> anyhow::Result<Create> {
        let words: Vec<&str> = rest.split_whitespace().collect();
        let [race, class, sex, faction, path, tail @ ..] = words.as_slice() else {
            anyhow::bail!("create <race> <class> <male|female> <exile|dominion> <path> [novice|expert|50] <First Last>")
        };
        let given = tail.first().and_then(|w| named("start", STARTS, w).ok());
        let name = if given.is_some() { &tail[1..] } else { tail };
        Ok(Create {
            race: named("race", RACES, race)?,
            class: named("class", CLASSES, class)?,
            sex: named("sex", SEXES, sex)?,
            faction: named("faction", FACTIONS, faction)?,
            path: named("path", PATHS, path)?,
            start: given.unwrap_or(start::PRE_TUTORIAL),
            name: name.join(" "),
        })
    }
}

/// A result code's name (`PreGameLib.CodeEnumCharacterModifyResults`), for the codes these requests can give.
fn result_name(code: u32) -> &'static str {
    match code {
        0 => "DeleteOk",
        1 => "DeleteFailed",
        2 => "DeleteFailed_GuildMaster",
        3 => "CreateOk",
        4 => "CreateFailed",
        5 => "CreateFailed_Items",
        6 => "CreateFailed_UniqueName",
        7 => "CreateFailed_ActionBar",
        8 => "CreateFailed_Quests",
        9 => "CreateFailed_AccountFull",
        10 => "CreateFailed_InvalidName",
        11 => "CreateFailed_Faction",
        12 => "CreateFailed_Internal",
        13 => "RenameFailed",
        14 => "RenameFailed_Internal",
        15 => "RenameFailed_InvalidName",
        16 => "RenameFailed_UniqueName",
        17 => "RenameFailed_NoRename",
        18 => "RenameOk",
        19 => "RenameFailed_NoCurrency",
        42 => "DeleteFailed_CharacterOnline",
        43 => "RenameFailed_CharacterOnline",
        44 => "CreateFailed_CharacterOnline",
        49 => "RenameFailed_GameSessionMissing",
        56 => "CreateFailed_MaxLevel",
        57 => "CreateFailed_InsufficientFunds",
        58 => "CreateFailed_MissingEntitlement",
        _ => "?",
    }
}

/// Run the commands on the logged-in session; an error stops at the command that failed.
pub fn run(net: &NetHandle, screen: &CharScreen, commands: &[String]) -> anyhow::Result<()> {
    for command in commands {
        println!("> {command}");
        let (word, rest) = command.split_once(char::is_whitespace).unwrap_or((command, ""));
        match word {
            "list" => {}
            "create" => create(net, screen, &Create::parse(rest)?)?,
            "delete" => delete(net, screen, rest.trim())?,
            "rename" => {
                let (old, new) =
                    rest.split_once('=').ok_or_else(|| anyhow::anyhow!("rename <First Last> = <First Last>"))?;
                rename(net, screen, old.trim(), new.trim())?;
            }
            _ => anyhow::bail!("unknown roster command {word:?}\n{HELP}"),
        }
        print_roster(screen);
    }
    Ok(())
}

fn print_roster(screen: &CharScreen) {
    let (max, rules) = screen.list_rules();
    let roster = screen.roster();
    println!("{} character(s), at most {max}:", roster.len());
    for (i, c) in roster.iter().enumerate() {
        println!(
            "  [{i}] {} (id {}): level {} {} {} {} path {} faction {} world {}, {} look(s), {} bone(s){}",
            c.name,
            c.id,
            c.level,
            if c.sex == 1 { "female" } else { "male" },
            // Some race names carry their plural: `Granok{p:Granok}`.
            screen.data().race_name(c.race.into(), c.sex.into()).split('{').next().unwrap_or_default(),
            screen.data().class_name(c.class.into(), c.sex.into()),
            c.path,
            c.faction,
            c.world_id,
            c.customization.len(),
            c.bones.len(),
            if c.requires_rename { ", must be renamed" } else { "" },
        );
    }
    println!(
        "highest level reached {}, {} creation row(s) enabled and {} disabled by the server, free level 50s {}",
        rules.max_level_achieved,
        rules.enabled.len(),
        rules.disabled.len(),
        rules.free_level_50s
    );
}

/// The one character called `name`, and its index.
fn find(screen: &CharScreen, name: &str) -> anyhow::Result<(usize, Character)> {
    let mut named = screen.roster().into_iter().enumerate().filter(|(_, c)| c.name.eq_ignore_ascii_case(name));
    match (named.next(), named.next()) {
        (Some(c), None) => Ok(c),
        (None, _) => anyhow::bail!("no character called {name:?}"),
        _ => anyhow::bail!("more than one character called {name:?}"),
    }
}

fn is_name(name: &str) -> bool {
    is_valid_text(&Lua::new(), name, CHARACTER_NAME)
}

fn create(net: &NetHandle, screen: &CharScreen, c: &Create) -> anyhow::Result<()> {
    let (row, offered) =
        screen.find_creation(Some(c.start), Some(c.faction), Some(c.class), Some(c.race), Some(c.sex));
    let Some(row) = row else {
        anyhow::bail!("the account may not create that combination ({offered} row(s) offered for it)")
    };
    println!("CharacterCreation row {}: start {}, level {}", row.id, c.start, row.level);
    let look = |row: &_| screen.data().default_look(row);
    let request = match screen.create(&c.name, is_name(&c.name), row.id, look, c.path as i32) {
        Ok(Some(m)) => m,
        Ok(None) => anyhow::bail!("the character list takes no requests now"),
        Err(code) => anyhow::bail!("not sent: {} ({code})", result_name(code)),
    };
    println!("-> CharacterCreate (0x025B): looks {:?} = {:?}", request.custom_labels, request.custom_values);
    net.send(&request);
    let answer = wait(net, screen, |m, _| match m {
        AnyMessage::CharacterCreateResult(m) => Some(m.clone()),
        _ => None,
    })?;
    let code = u32::from(answer.result);
    println!("<- CharacterCreateResult (0x00DC): {} ({code}), id {}", result_name(code), answer.character_id);
    if code != result::CREATE_OK {
        anyhow::bail!("not created");
    }
    // The window client enters the world with it here; stay on the list, and ask for it again to see the character.
    screen.enter();
    println!("-> CharacterListRequest (0x07E0)");
    net.send(&CharacterListRequest {});
    wait(net, screen, |_, events| events.contains(&Event::CharacterList).then_some(()))
}

fn delete(net: &NetHandle, screen: &CharScreen, name: &str) -> anyhow::Result<()> {
    let (index, c) = find(screen, name)?;
    let request = screen.delete(index).ok_or_else(|| anyhow::anyhow!("the character list takes no requests now"))?;
    println!("-> CharacterDelete (0x0352): {} (id {})", c.name, c.id);
    net.send(&request);
    let (code, data) = wait(net, screen, |_, events| {
        events.iter().find_map(|e| if let Event::Delete(code, data) = e { Some((*code, *data)) } else { None })
    })?;
    println!("<- CharacterDeleteResult (0x00E6): {} ({code}), value {data}", result_name(code));
    anyhow::ensure!(code == result::DELETE_OK, "not deleted");
    Ok(())
}

fn rename(net: &NetHandle, screen: &CharScreen, old: &str, new: &str) -> anyhow::Result<()> {
    let (index, c) = find(screen, old)?;
    let request = match screen.rename(index, new, is_name(new)) {
        Ok(Some(m)) => m,
        Ok(None) => anyhow::bail!("the character list takes no requests now"),
        Err(_) => anyhow::bail!("not sent: {new:?} is not a valid name"),
    };
    println!("-> CharacterRename (0x0786): {} (id {}) to {new}", c.name, c.id);
    net.send(&request);
    let (code, name) = wait(net, screen, |_, events| {
        events.iter().find_map(|e| if let Event::Rename(code, name) = e { Some((*code, name.clone())) } else { None })
    })?;
    println!("<- CharacterRenameResult (0x014B): {} ({code}), name {name:?}", result_name(code));
    anyhow::ensure!(code == result::RENAME_OK, "not renamed");
    Ok(())
}

/// Take messages into the screen until `answer` finds what it waits for in one and the events it raised.
fn wait<T>(
    net: &NetHandle,
    screen: &CharScreen,
    answer: impl Fn(&AnyMessage, &[Event]) -> Option<T>,
) -> anyhow::Result<T> {
    let deadline = Instant::now() + ANSWER_TIMEOUT;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match net.events.recv_timeout(left) {
            Ok(NetEvent::Message(m)) => {
                let events = screen.apply(&m);
                if let Some(found) = answer(&m, &events) {
                    return Ok(found);
                }
                println!("  [net] {} (0x{:04X})", m.name(), m.opcode());
            }
            Ok(NetEvent::Status(Status::Failed(e))) => anyhow::bail!("session failed: {e}"),
            Ok(NetEvent::Log(l)) => log::debug!("[net] {l}"),
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => break,
            Err(RecvTimeoutError::Disconnected) => anyhow::bail!("the connection ended"),
        }
    }
    anyhow::bail!("no answer within {} s", ANSWER_TIMEOUT.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_reads_its_words() {
        let c = Create::parse("Aurin esper female exile scientist Ztest Alpha").unwrap();
        let start = start::PRE_TUTORIAL;
        let name = "Ztest Alpha".to_owned();
        assert_eq!(c, Create { race: 4, class: 3, sex: 1, faction: 167, path: 2, start, name });
        let c = Create::parse("chua medic male dominion soldier expert Ztest Beta").unwrap();
        assert_eq!((c.start, c.name.as_str()), (start::NEXUS, "Ztest Beta"));
        assert!(Create::parse("elf esper female exile scientist A Bcd").is_err());
        assert!(Create::parse("aurin esper").is_err());
    }
}
