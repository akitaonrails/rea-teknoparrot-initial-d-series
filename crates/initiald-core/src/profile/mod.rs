//! THE ARCADE Season 3 and 5's Aime profile: what the player owns, and
//! unlocking what the local game server can never give (online play, the
//! limited and collaboration events: auras, meters, avatar parts, titles,
//! paper cups, keyholders, stamps, start menu backgrounds; #43).
//!
//! windowsarcadeloader's local server (`payload-alls`, `idac/store.rs`)
//! keeps one JSON document per Aime card, `AppData/idac/<card>.json`
//! (mirrored to `saves/<slug>/idac/`). Its `stock` object holds what the
//! game last sent in `stock_obj`: per item kind a `<kind>_list` and a
//! `<kind>_new_list` (the items still shown as new), each an Unreal
//! `TBitArray` in base64: a little-endian `u32` bit count, then that many
//! bits in `u32` words, bit `n` owning item `n`. The server sends the object
//! back unchanged, so a bit set here is owned in the game.
//!
//! The game decides each list's size; [`items`] has it per season (from the
//! game's inventory code) and the item ids its data tables name, without
//! the unfinished "dummy" rows (`scripts/idac-items.py`). Unlocking only
//! ever sets known ids; `give` takes any id the list has room for.

#[rustfmt::skip]
mod items;

use serde_json::{Map, Value};

use crate::catalog::GameId;

/// One stock list of a season: `<key>_list` (and `<key>_new_list`).
#[derive(Debug)]
pub struct List {
    pub key: &'static str,
    pub has_new: bool,
    /// The game's size of the list, in bits (items).
    pub bits: u32,
    /// The ids the game's tables name, as inclusive ranges.
    pub known: &'static [(u32, u32)],
}

impl List {
    pub fn json_key(&self) -> String {
        format!("{}_list", self.key)
    }

    pub fn new_key(&self) -> Option<String> {
        self.has_new.then(|| format!("{}_new_list", self.key))
    }

    pub fn knows(&self, id: u32) -> bool {
        self.known.iter().any(|&(a, b)| (a..=b).contains(&id))
    }

    pub fn known_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.known.iter().flat_map(|&(a, b)| a..=b)
    }

    pub fn known_count(&self) -> usize {
        self.known.iter().map(|&(a, b)| (b - a + 1) as usize).sum()
    }
}

/// A group of lists the player names: `--profile <game> unlock avatar,title`.
pub struct Group {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub lists: &'static [&'static str],
    pub what: &'static str,
}

pub const GROUPS: &[Group] = &[
    Group {
        name: "avatar",
        aliases: &[],
        lists: &[
            "avatar_face",
            "avatar_eye",
            "avatar_mouth",
            "avatar_hair",
            "avatar_glasses",
            "avatar_face_accessory",
            "avatar_body",
            "avatar_body_accessory",
            "avatar_behind",
            "avatar_bg",
            "avatar_effect",
            "avatar_special",
        ],
        what: "avatar parts",
    },
    Group {
        name: "title",
        aliases: &["titles", "mytitle"],
        lists: &["mytitle"],
        what: "titles",
    },
    Group {
        name: "stamp",
        aliases: &["stamps"],
        lists: &["stamp"],
        what: "chat stamps",
    },
    Group {
        name: "keyholder",
        aliases: &["keyholders"],
        lists: &["keyholder"],
        what: "keyholders",
    },
    Group {
        name: "papercup",
        aliases: &["cup", "cups", "papercups"],
        lists: &["papercup"],
        what: "paper cups",
    },
    Group {
        name: "meter",
        aliases: &["meters", "tachometer"],
        lists: &["tachometer"],
        what: "meters (tachometers)",
    },
    Group {
        name: "aura",
        aliases: &["auras"],
        lists: &["aura", "aura_color", "aura_line"],
        what: "aura shapes, colours and white lines",
    },
    Group {
        name: "menu",
        aliases: &["start_menu_bg", "background"],
        lists: &["start_menu_bg"],
        what: "start menu backgrounds",
    },
];

/// The stock lists of `game`'s season, `None` for a game without an Aime
/// profile of this kind.
pub fn lists(game: GameId) -> Option<&'static [List]> {
    match game {
        GameId::TheArcade3 => Some(items::S3),
        GameId::TheArcade5 => Some(items::S5),
        _ => None,
    }
}

/// The groups named in `spec` (`all`, or names and aliases separated by
/// commas), in [`GROUPS`] order.
pub fn groups(spec: &str) -> Result<Vec<&'static Group>, String> {
    let mut picked = vec![false; GROUPS.len()];
    for word in spec.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        let w = word.to_ascii_lowercase();
        if w == "all" {
            picked.iter_mut().for_each(|p| *p = true);
            continue;
        }
        match GROUPS
            .iter()
            .position(|g| g.name == w || g.aliases.contains(&w.as_str()))
        {
            Some(i) => picked[i] = true,
            None => return Err(format!("unknown group \"{word}\" ({})", group_names())),
        }
    }
    if !picked.contains(&true) {
        return Err(format!("name the groups to unlock ({})", group_names()));
    }
    Ok(GROUPS
        .iter()
        .zip(picked)
        .filter_map(|(g, p)| p.then_some(g))
        .collect())
}

fn group_names() -> String {
    let mut names: Vec<&str> = GROUPS.iter().map(|g| g.name).collect();
    names.push("all");
    names.join(", ")
}

/// The list of `lists` that `name` means: `keyholder_list`, `keyholder` or
/// a group with one list (`meter`).
pub fn find_list<'a>(lists: &'a [List], name: &str) -> Result<&'a List, String> {
    let n = name.trim().to_ascii_lowercase();
    let n = n.strip_suffix("_list").unwrap_or(&n);
    let key = GROUPS
        .iter()
        .find(|g| g.lists.len() == 1 && (g.name == n || g.aliases.contains(&n)))
        .map_or(n, |g| g.lists[0]);
    lists.iter().find(|l| l.key == key).ok_or_else(|| {
        let names: Vec<String> = lists.iter().map(List::json_key).collect();
        format!("unknown list \"{name}\" ({})", names.join(", "))
    })
}

/// `<list>=<id>,<id>...` of `give`.
pub fn parse_give<'a>(lists: &'a [List], spec: &str) -> Result<(&'a List, Vec<u32>), String> {
    let (name, ids) = spec
        .split_once('=')
        .ok_or_else(|| format!("\"{spec}\": give takes <list>=<id>[,<id>...]"))?;
    let list = find_list(lists, name)?;
    let mut out = Vec::new();
    for word in ids.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        let id: u32 = word
            .parse()
            .map_err(|_| format!("\"{word}\" is not an item number"))?;
        if id >= list.bits {
            return Err(format!(
                "{} has room for items 0 to {} in this season, not {id}",
                list.json_key(),
                list.bits - 1
            ));
        }
        out.push(id);
    }
    if out.is_empty() {
        return Err(format!("\"{spec}\": name at least one item number"));
    }
    Ok((list, out))
}

/// An Unreal `TBitArray` as the game serialises it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bits {
    pub len: u32,
    words: Vec<u32>,
}

impl Bits {
    pub fn new(len: u32) -> Bits {
        Bits {
            len,
            words: vec![0; len.div_ceil(32) as usize],
        }
    }

    /// The bits of a stock list's text, or why it isn't one.
    pub fn decode(text: &str) -> Result<Bits, String> {
        let bytes = base64_decode(text).ok_or("not base64")?;
        if bytes.len() < 4 || bytes.len() % 4 != 0 {
            return Err(format!("{} bytes, not a bit array", bytes.len()));
        }
        let words: Vec<u32> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect();
        let len = words[0];
        if (words.len() - 1) as u32 != len.div_ceil(32) {
            return Err(format!("{len} bits in {} words", words.len() - 1));
        }
        Ok(Bits {
            len,
            words: words[1..].to_vec(),
        })
    }

    pub fn encode(&self) -> String {
        let mut bytes = self.len.to_le_bytes().to_vec();
        for w in &self.words {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        base64_encode(&bytes)
    }

    pub fn get(&self, i: u32) -> bool {
        i < self.len && self.words[(i / 32) as usize] >> (i % 32) & 1 == 1
    }

    /// Sets bit `i` (`i < len`); whether it was clear.
    pub fn set(&mut self, i: u32) -> bool {
        assert!(i < self.len, "bit {i} of {}", self.len);
        let was = self.get(i);
        self.words[(i / 32) as usize] |= 1 << (i % 32);
        !was
    }

    /// At least `len` bits, the extra ones clear.
    pub fn grow(&mut self, len: u32) {
        if len > self.len {
            self.len = len;
            self.words.resize(len.div_ceil(32) as usize, 0);
        }
    }

    pub fn count(&self) -> usize {
        (0..self.len).filter(|&i| self.get(i)).count()
    }
}

/// What one list holds: `show`.
#[derive(Debug, PartialEq, Eq)]
pub struct Owned {
    pub key: String,
    /// `None`: the profile has no such list yet.
    pub owned: Option<usize>,
    /// Of the ids the game's tables name.
    pub owned_known: usize,
    pub known: usize,
}

/// The profile's `stock` object, or why `doc` is not a THE ARCADE profile.
fn stock(doc: &Value) -> Result<Option<&Map<String, Value>>, String> {
    let obj = doc
        .as_object()
        .ok_or("the card file is not a JSON object")?;
    if !obj.get("profile").is_some_and(Value::is_object) {
        return Err(
            "the card file has no player profile (was a card registered in the game?)".into(),
        );
    }
    match obj.get("stock") {
        None => Ok(None),
        Some(Value::Object(s)) => Ok(Some(s)),
        Some(_) => Err("the card file's \"stock\" is not an object".into()),
    }
}

fn read_bits(stock: Option<&Map<String, Value>>, key: &str) -> Result<Option<Bits>, String> {
    match stock.and_then(|s| s.get(key)) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(t)) if t.is_empty() => Ok(None),
        Some(Value::String(t)) => Bits::decode(t).map(Some).map_err(|e| format!("{key}: {e}")),
        Some(_) => Err(format!("{key} is not text")),
    }
}

/// What `doc` owns, per list of `lists`.
pub fn show(doc: &Value, lists: &[List]) -> Result<Vec<Owned>, String> {
    let stock = stock(doc)?;
    lists
        .iter()
        .map(|l| {
            let bits = read_bits(stock, &l.json_key())?;
            Ok(Owned {
                key: l.json_key(),
                owned: bits.as_ref().map(Bits::count),
                owned_known: bits
                    .as_ref()
                    .map_or(0, |b| l.known_ids().filter(|&i| b.get(i)).count()),
                known: l.known_count(),
            })
        })
        .collect()
}

/// Items newly owned in one list.
#[derive(Debug, PartialEq, Eq)]
pub struct Added {
    pub key: String,
    pub count: usize,
    /// Ids given that the game's tables don't name (`give` only).
    pub unknown: Vec<u32>,
}

/// Owns `ids` in `list` of `doc` (and marks the new ones new), creating
/// the list at the game's size when the profile lacks it. Nothing changes
/// for ids already owned.
pub fn own(doc: &mut Value, list: &List, ids: &[u32]) -> Result<Added, String> {
    let current = stock(doc)?;
    let key = list.json_key();
    let mut bits = read_bits(current, &key)?.unwrap_or_else(|| Bits::new(list.bits));
    let new_key = list.new_key();
    let mut new_bits = match &new_key {
        Some(k) => Some(read_bits(current, k)?.unwrap_or_else(|| Bits::new(list.bits))),
        None => None,
    };
    bits.grow(list.bits);
    if let Some(n) = &mut new_bits {
        n.grow(list.bits);
    }
    let mut count = 0;
    for &id in ids {
        if id >= bits.len {
            return Err(format!("{key} has no item {id}"));
        }
        if bits.set(id) {
            count += 1;
            if let Some(n) = &mut new_bits {
                n.set(id);
            }
        }
    }
    let unknown = ids.iter().copied().filter(|&i| !list.knows(i)).collect();
    if count > 0 {
        let obj = doc.as_object_mut().expect("checked by stock()");
        if !obj.get("stock").is_some_and(Value::is_object) {
            obj.insert("stock".into(), Value::Object(Map::new()));
        }
        let s = obj["stock"].as_object_mut().expect("just made");
        s.insert(key.clone(), Value::String(bits.encode()));
        if let (Some(k), Some(n)) = (new_key, new_bits) {
            s.insert(k, Value::String(n.encode()));
        }
    }
    Ok(Added {
        key,
        count,
        unknown,
    })
}

/// Owns every known item of `groups` in `doc`.
pub fn unlock(doc: &mut Value, lists: &[List], groups: &[&Group]) -> Result<Vec<Added>, String> {
    let mut out = Vec::new();
    for g in groups {
        for key in g.lists {
            let list = lists
                .iter()
                .find(|l| l.key == *key)
                .expect("every group's list is in every season");
            let ids: Vec<u32> = list.known_ids().collect();
            out.push(own(doc, list, &ids)?);
        }
    }
    Ok(out)
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            out.push(if i <= c.len() {
                B64[(n >> shift & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let t = text.trim().trim_end_matches('=');
    let mut out = Vec::with_capacity(t.len() * 3 / 4);
    let (mut acc, mut n) = (0u32, 0);
    for ch in t.bytes() {
        let v = B64.iter().position(|&b| b == ch)? as u32;
        acc = acc << 6 | v;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
            acc &= (1 << n) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;
