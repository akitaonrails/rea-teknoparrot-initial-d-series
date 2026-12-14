//! `--profile`: THE ARCADE Season 3 and 5's Aime card profiles, shown and
//! unlocked (`initiald_core::profile` decides what changes). The card that
//! changes is the saves folder's (`saves/<slug>/idac/<card>.json`), which
//! the next start copies into the runtime: first the two copies are put in
//! step the way a start does, the old card is copied to
//! `saves/<slug>/profile-backups/`, and the new one replaces it in one
//! step. Nothing is written when nothing changes, and never while a
//! launcher (and so its game) runs: the caller holds the single instance.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use initiald_core::catalog::{self, Game};
use initiald_core::profile::{self, Added, List};
use initiald_core::saves;
use rea_launcher::catalog::Host;
use rea_launcher::fsx;
use rea_launcher::hub::HubPaths;
use serde_json::Value;

use crate::paths::Folders;

pub const USAGE: &str = "\
THE ARCADE profile (Aime card) editor, Season 3 (ta3) and Season 5 (ta5):
  initiald-launcher --profile <ta3|ta5> show [--card <n>]
      what the card owns, per item list
  initiald-launcher --profile <ta3|ta5> unlock <groups> [--card <n>]
      own every item the game's tables name in <groups>: all, or some of
      avatar, title, stamp, keyholder, papercup, meter, aura, menu
  initiald-launcher --profile <ta3|ta5> give <list>=<id>[,<id>...] [--card <n>]
      own these item numbers of one list (e.g. keyholder_list=520,521)
  Close the launcher and the game first. The card is backed up to
  saves/<game>/profile-backups/ before it changes; --card picks one when
  the saves folder has several (its number, the file's name).
";

/// What `--profile` was asked.
#[derive(Debug)]
pub struct Request {
    pub game: &'static Game,
    pub action: Action,
    pub card: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Show,
    Unlock(String),
    Give(String),
}

/// `args` after `--profile`.
pub fn parse(args: &[String]) -> Result<Request, String> {
    let mut words = Vec::new();
    let mut card = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--card" {
            let n = it.next().ok_or("--card needs the card's number")?;
            if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("--card {n}: a card is a number (its file's name)"));
            }
            card = Some(n.clone());
        } else if a.starts_with("--") {
            return Err(format!("--profile doesn't take {a}"));
        } else {
            words.push(a.as_str());
        }
    }
    let (slug, rest) = words
        .split_first()
        .ok_or("--profile needs a game (ta3 or ta5)")?;
    let game = catalog::by_slug(slug)
        .filter(|g| profile::lists(g.id).is_some())
        .ok_or_else(|| {
            format!(
                "--profile {slug}: only THE ARCADE Season 3 (ta3) and 5 (ta5) have this profile"
            )
        })?;
    let action = match rest {
        ["show"] => Action::Show,
        ["unlock", groups] => {
            profile::groups(groups)?;
            Action::Unlock(groups.to_string())
        }
        ["give", spec] => {
            profile::parse_give(profile::lists(game.id).expect("filtered"), spec)?;
            Action::Give(spec.to_string())
        }
        [] => return Err("--profile needs show, unlock <groups> or give <list>=<ids>".into()),
        [verb, ..] => {
            return Err(format!(
                "--profile {slug} {verb}: say show, unlock <groups> or give <list>=<ids>"
            ));
        }
    };
    Ok(Request { game, action, card })
}

/// The card file `card` (or the only one) in `saves/<slug>/idac/`.
fn card_file(dir: &Path, card: Option<&str>) -> Result<PathBuf, String> {
    let mut cards: Vec<String> = fs::read_dir(dir)
        .map(|d| {
            d.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    let stem = name.strip_suffix(".json")?;
                    (!stem.is_empty() && stem.bytes().all(|b| b.is_ascii_digit()))
                        .then(|| stem.to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    cards.sort();
    match (card, cards.as_slice()) {
        (Some(c), _) if cards.iter().any(|x| x == c) => Ok(dir.join(format!("{c}.json"))),
        (_, []) => Err(format!(
            "No card in {}: register one in the game first (it saves when you finish a credit).",
            dir.display()
        )),
        (Some(c), _) => Err(format!(
            "No card {c} in {} (cards: {}).",
            dir.display(),
            cards.join(", ")
        )),
        (None, [one]) => Ok(dir.join(format!("{one}.json"))),
        (None, _) => Err(format!(
            "{} holds several cards ({}): pick one with --card <n>.",
            dir.display(),
            cards.join(", ")
        )),
    }
}

/// Runs `req` against the data folder of `paths`; the exit code.
pub fn run(paths: &HubPaths, req: &Request) -> Result<u8, String> {
    let game = req.game;
    let lists = profile::lists(game.id).expect("parse() checked");
    let saves_dir = paths.saves(game.slug);
    let runtime = paths.runtime(game.slug);
    let editing = req.action != Action::Show;
    // a start's sync first: a card the last session left only in the
    // runtime (an abrupt stop) comes to the saves folder, one restored
    // there by the player stays
    if editing && runtime.is_dir() {
        saves::sync_before(game, &runtime, &saves_dir, Host::current())
            .map_err(|e| format!("Couldn't put the saves of {} in step: {e}", game.title))?;
    }
    let file = card_file(&saves_dir.join("idac"), req.card.as_deref())?;
    let text =
        fs::read_to_string(&file).map_err(|e| format!("Couldn't read {}: {e}", file.display()))?;
    let mut doc: Value = serde_json::from_str(&text).map_err(|e| {
        format!(
            "{} is not a card file the launcher can read: {e}",
            file.display()
        )
    })?;
    println!("{}, card {}", game.title, file.display());
    let added = match &req.action {
        Action::Show => {
            let shown = profile::show(&doc, lists).map_err(|e| card_err(&file, &e))?;
            println!("{:<32} {:>6} {:>14}", "list", "owned", "of the game's");
            for o in shown {
                let owned = o.owned.map_or("-".to_string(), |n| n.to_string());
                println!(
                    "{:<32} {owned:>6} {:>7} / {}",
                    o.key, o.owned_known, o.known
                );
            }
            println!("(- : not on the card yet; the game adds a list when it first gives an item)");
            return Ok(0);
        }
        Action::Unlock(spec) => {
            let groups = profile::groups(spec)?;
            profile::unlock(&mut doc, lists, &groups).map_err(|e| card_err(&file, &e))?
        }
        Action::Give(spec) => {
            let (list, ids) = profile::parse_give(lists, spec)?;
            vec![profile::own(&mut doc, list, &ids).map_err(|e| card_err(&file, &e))?]
        }
    };
    report(&added, lists);
    if added.iter().all(|a| a.count == 0) {
        println!("Nothing to change: the card already owns all of it.");
        return Ok(0);
    }
    let backup = backup(&saves_dir, &file, &text)?;
    let out = serde_json::to_string(&doc).map_err(|e| e.to_string())?;
    fsx::write_atomic(&file, out).map_err(|e| {
        format!(
            "Couldn't write {}: {e} (the card is unchanged)",
            file.display()
        )
    })?;
    println!(
        "Saved. The card before: {}\nThe game sees it at its next start.",
        backup.display()
    );
    Ok(0)
}

fn card_err(file: &Path, e: &str) -> String {
    format!("{}: {e}; nothing was changed.", file.display())
}

fn report(added: &[Added], lists: &[List]) {
    for a in added {
        println!("{:<32} +{}", a.key, a.count);
        if !a.unknown.is_empty() {
            let ids: Vec<String> = a.unknown.iter().map(u32::to_string).collect();
            let key = a.key.trim_end_matches("_list");
            let named = lists
                .iter()
                .find(|l| l.key == key)
                .map_or(0, List::known_count);
            println!(
                "  not in the game's tables ({named} named): {} (the game may show it unfinished, or not at all)",
                ids.join(", ")
            );
        }
    }
}

/// `text`, the card as read from `file`, in `saves/<slug>/profile-backups/`
/// (outside the folder the game sees), under a name no earlier backup has.
fn backup(saves_dir: &Path, file: &Path, text: &str) -> Result<PathBuf, String> {
    let dir = saves_dir.join("profile-backups");
    fs::create_dir_all(&dir).map_err(|e| format!("Couldn't create {}: {e}", dir.display()))?;
    let stem = file
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut n = 0;
    let target = loop {
        let name = match n {
            0 => format!("{stem}-{secs}.json"),
            _ => format!("{stem}-{secs}-{n}.json"),
        };
        let t = dir.join(name);
        if !t.exists() {
            break t;
        }
        n += 1;
    };
    fsx::write_atomic(&target, text)
        .map_err(|e| format!("Couldn't back up the card to {}: {e}", target.display()))?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn parses_each_action_and_refuses_the_rest() {
        let r = parse(&args("ta5 show")).unwrap();
        assert_eq!((r.game.slug, r.action, r.card), ("ta5", Action::Show, None));
        let r = parse(&args("ta3 unlock avatar,title --card 1000000001")).unwrap();
        assert_eq!(r.action, Action::Unlock("avatar,title".into()));
        assert_eq!(r.card.as_deref(), Some("1000000001"));
        let r = parse(&args("--card 7 ta5 give keyholder_list=520,521")).unwrap();
        assert_eq!(r.action, Action::Give("keyholder_list=520,521".into()));
        for bad in [
            "",
            "id8 show",
            "zero show",
            "ta5",
            "ta5 dance",
            "ta5 unlock",
            "ta5 unlock colors",
            "ta5 give keyholder_list",
            "ta5 give keyholder_list=99999",
            "ta5 show --card",
            "ta5 show --card ../x",
            "ta5 show --verbose",
            "ta5 show extra",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn picks_the_only_card_or_the_one_named() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        assert!(card_file(d, None).is_err());
        fs::write(d.join("1000000001.json"), "{}").unwrap();
        fs::write(d.join("teams.json"), "{}").unwrap();
        fs::write(d.join("1000000001.json.tmp"), "{}").unwrap();
        assert_eq!(card_file(d, None).unwrap(), d.join("1000000001.json"));
        fs::write(d.join("1000000002.json"), "{}").unwrap();
        assert!(card_file(d, None).unwrap_err().contains("--card"));
        assert_eq!(
            card_file(d, Some("1000000002")).unwrap(),
            d.join("1000000002.json")
        );
        assert!(card_file(d, Some("5")).is_err());
    }
}
