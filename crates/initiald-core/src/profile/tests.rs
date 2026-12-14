use super::*;

/// A synthetic Season 5 card shaped like the local server writes one after
/// a few plays: the avatar and title lists only, glasses' "none" (0) owned.
fn card() -> Value {
    let mut stock = Map::new();
    let mut hair = Bits::new(1216);
    hair.set(1);
    hair.set(19);
    let mut glasses = Bits::new(160);
    glasses.set(0);
    let mut title = Bits::new(4864);
    title.set(331);
    for (k, b) in [
        ("avatar_hair", &hair),
        ("avatar_glasses", &glasses),
        ("mytitle", &title),
    ] {
        stock.insert(format!("{k}_list"), Value::String(b.encode()));
        stock.insert(format!("{k}_new_list"), Value::String(b.encode()));
    }
    serde_json::json!({
        "profile": {"username": "TAKUMI", "cash": 150},
        "cars": [{"style_car_id": 131335, "color_stock_list": "oAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAA"}],
        "stock": stock,
        "tickets": [{"ticket_id": 3, "ticket_cnt": 2}],
    })
}

fn s5() -> &'static [List] {
    lists(GameId::TheArcade5).unwrap()
}

fn bits_of(doc: &Value, key: &str) -> Bits {
    Bits::decode(doc["stock"][key].as_str().unwrap()).unwrap()
}

#[test]
fn reads_and_writes_the_games_bit_arrays() {
    // from a card the game wrote: 160 bits, item 1 owned
    let b = Bits::decode("oAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAA").unwrap();
    assert_eq!(b.len, 160);
    assert!(b.get(1) && !b.get(0) && !b.get(2));
    assert_eq!(b.count(), 1);
    assert_eq!(b.encode(), "oAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAA");
    // 1500 bits (keyholders) take 47 words, as Unreal's TBitArray writes them
    let mut k = Bits::new(1500);
    k.set(1499);
    let text = k.encode();
    assert_eq!(text.len(), 256);
    assert_eq!(Bits::decode(&text).unwrap(), k);
    // padding, short and odd lengths
    let mut p = Bits::new(32);
    p.set(5);
    assert!(p.encode().ends_with('='));
    assert_eq!(Bits::decode(&p.encode()).unwrap(), p);
    assert!(Bits::decode("not base64!").is_err());
    assert!(Bits::decode("oAAAAA==").is_err()); // 160 bits announced, none there
    assert!(Bits::decode("").is_err());
}

#[test]
fn the_tables_know_only_named_items_within_each_lists_size() {
    for game in [GameId::TheArcade3, GameId::TheArcade5] {
        let lists = lists(game).unwrap();
        for l in lists {
            assert!(l.known_ids().all(|i| i < l.bits), "{game:?} {}", l.key);
        }
        for g in GROUPS {
            for key in g.lists {
                assert!(lists.iter().any(|l| l.key == *key), "{game:?} {key}");
            }
        }
    }
    let find = |k: &str| s5().iter().find(|l| l.key == k).unwrap();
    // a real card's own items are known: hair 1 and 19, titles 331 and 336
    assert!(find("avatar_hair").knows(1) && find("avatar_hair").knows(19));
    assert!(find("mytitle").knows(331) && find("mytitle").knows(336));
    // the dummies are not: avatar row 0 ("Dummy" / DUMMY_ITEM), the unnamed
    // title 0, the stamps named "Dummy", the reserved keyholder slots, the
    // body accessories' only row, no cup / no aura
    for (k, id) in [
        ("avatar_hair", 0),
        ("avatar_glasses", 0),
        ("mytitle", 0),
        ("stamp", 797),
        ("stamp", 817),
        ("keyholder", 0),
        ("keyholder", 17),
        ("keyholder", 32),
        ("avatar_body_accessory", 0),
        ("papercup", 0),
        ("aura", 0),
        ("aura_color", 0),
        ("aura_line", 0),
    ] {
        assert!(!find(k).knows(id), "{k} {id}");
    }
    // ids past the tables (where the reporter saw unfinished parts)
    assert!(!find("avatar_hair").knows(1100) && find("avatar_hair").bits == 1216);
    assert_eq!(find("aura").known_count(), 28);
    assert_eq!(find("aura_color").known_count(), 10);
    assert_eq!(find("bgm").known_count(), 0);
}

#[test]
fn show_counts_what_the_card_owns() {
    let shown = show(&card(), s5()).unwrap();
    let get = |k: &str| shown.iter().find(|o| o.key == k).unwrap();
    assert_eq!(get("avatar_hair_list").owned, Some(2));
    assert_eq!(get("avatar_hair_list").owned_known, 2);
    // glasses' 0 is "none": owned, not a known item
    assert_eq!(get("avatar_glasses_list").owned, Some(1));
    assert_eq!(get("avatar_glasses_list").owned_known, 0);
    assert_eq!(get("aura_list").owned, None);
    assert_eq!(get("aura_list").known, 28);
}

#[test]
fn unlock_owns_every_known_item_once_and_keeps_the_rest() {
    let mut doc = card();
    let before = doc.clone();
    let added = unlock(&mut doc, s5(), &groups("avatar,aura").unwrap()).unwrap();
    let get = |k: &str| added.iter().find(|a| a.key == k).unwrap().count;
    assert_eq!(get("avatar_hair_list"), 1041 - 2);
    assert_eq!(get("avatar_glasses_list"), 50);
    assert_eq!(get("aura_list"), 28);
    assert_eq!(get("avatar_body_accessory_list"), 0);

    let hair = bits_of(&doc, "avatar_hair_list");
    assert_eq!(hair.len, 1216);
    assert!(hair.get(1) && hair.get(1041) && !hair.get(0) && !hair.get(1042));
    // the newly owned ones are marked new; the ones owned before keep theirs
    let new = bits_of(&doc, "avatar_hair_new_list");
    assert!(new.get(500) && new.get(19));
    assert!(bits_of(&doc, "avatar_glasses_list").get(0));
    // lists the card lacked are made at the game's size
    let aura = bits_of(&doc, "aura_list");
    assert_eq!(aura.len, 64);
    assert!(!aura.get(0) && aura.get(1) && aura.get(28) && !aura.get(29));
    assert!(doc["stock"].get("aura_new_list").is_some());
    // a list the tables have nothing for is not made
    assert!(doc["stock"].get("avatar_body_accessory_list").is_none());
    // the rest of the card is untouched, in its order
    for k in ["profile", "cars", "tickets"] {
        assert_eq!(doc[k], before[k]);
    }
    let keys: Vec<&String> = doc.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["profile", "cars", "stock", "tickets"]);
    assert_eq!(
        doc["stock"]["mytitle_list"],
        before["stock"]["mytitle_list"]
    );

    // again: nothing more to own
    let again = unlock(&mut doc, s5(), &groups("all").unwrap()).unwrap();
    let mut third = doc.clone();
    let none = unlock(&mut third, s5(), &groups("all").unwrap()).unwrap();
    assert!(again.iter().any(|a| a.count > 0));
    assert!(none.iter().all(|a| a.count == 0));
    assert_eq!(third, doc);
}

#[test]
fn give_takes_any_id_the_list_has_room_for() {
    let mut doc = card();
    let (list, ids) = parse_give(s5(), "keyholder_list=520,521,17").unwrap();
    assert_eq!(list.key, "keyholder");
    let added = own(&mut doc, list, &ids).unwrap();
    assert_eq!(added.count, 3);
    assert_eq!(added.unknown, vec![17]);
    let k = bits_of(&doc, "keyholder_list");
    assert_eq!(k.len, 1500);
    assert!(k.get(520) && k.get(521) && k.get(17) && !k.get(522));
    // names without _list, and the one-list groups
    assert_eq!(parse_give(s5(), "meter=3").unwrap().0.key, "tachometer");
    assert_eq!(parse_give(s5(), "bgm=7").unwrap().0.key, "bgm");
    assert_eq!(
        parse_give(s5(), "under_neon_list=2").unwrap().0.new_key(),
        None
    );
    for bad in [
        "keyholder_list",
        "keyholder_list=",
        "keyholder_list=1500",
        "keyholder_list=x",
        "nope_list=1",
    ] {
        assert!(parse_give(s5(), bad).is_err(), "{bad}");
    }
    // Season 3's background list is smaller
    let s3 = lists(GameId::TheArcade3).unwrap();
    assert!(parse_give(s3, "avatar_bg=300").is_err());
    assert!(parse_give(s5(), "avatar_bg=300").is_ok());
}

#[test]
fn groups_by_name_alias_or_all() {
    let names = |s: &str| -> Vec<&str> { groups(s).unwrap().iter().map(|g| g.name).collect() };
    assert_eq!(names("all").len(), GROUPS.len());
    assert_eq!(names("Titles, cup,avatar"), ["avatar", "title", "papercup"]);
    assert_eq!(names("meter,tachometer"), ["meter"]);
    assert!(groups("colors").is_err());
    assert!(groups(" , ").is_err());
}

#[test]
fn refuses_what_is_not_a_profile() {
    let mut not = serde_json::json!(["x"]);
    assert!(show(&not, s5()).is_err());
    assert!(unlock(&mut not, s5(), &groups("all").unwrap()).is_err());
    let mut empty = serde_json::json!({"cars": []});
    assert!(unlock(&mut empty, s5(), &groups("all").unwrap()).is_err());
    let mut broken = card();
    broken["stock"]["avatar_hair_list"] = Value::String("oAAAAA==".into());
    assert!(unlock(&mut broken, s5(), &groups("avatar").unwrap()).is_err());
    assert!(lists(GameId::Id8).is_none());
}
