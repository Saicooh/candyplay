use super::layout::{card, line, LOGO};
use super::*;
use crate::{catalog, player::store, room::Party};
use std::path::Path;

fn episode(db: &Connection) -> Episode {
    let id = catalog::upsert(db, Path::new("D:/Privado/[Grupo] 星空 S02E07.mkv"), None).unwrap();
    store::load(db, id, false).unwrap()
}

fn options() -> Options {
    serde_json::from_value(json!({
        "resume": true, "fullscreen": false, "remember": true, "smooth": false,
        "subtitleSize": 50, "subtitleColor": "#ffffff", "subtitleBorder": "#000000",
        "subtitleBack": false, "subtitleStyle": true, "volume": 80, "speed": 1
    }))
    .unwrap()
}

fn report() -> Report {
    serde_json::from_value(json!({
        "live":true, "pos":60, "dur":1200, "speed":2, "ended":false,
        "choice":{}, "changed":false, "remember":false, "forget":false,
        "info":{"tracks":[]}, "fullscreen":false, "volume":80
    }))
    .unwrap()
}

#[tokio::test]
#[ignore = "Requiere Discord de escritorio. No publica actividad."]
async fn desktop_handshake_and_join_subscription() {
    assert!(check_discord().await.unwrap());
}

#[test]
fn only_public_identified_playback() {
    let mut e = episode(&catalog::memory());
    let mut opts = options();
    assert!(Presence::new(&e, &opts, Default::default()).is_none());
    opts.discord = true;
    opts.discord_thumbs = true;
    assert!(!opts.discord_upload);
    assert!(Presence::new(&e, &opts, Default::default()).is_some());
    opts.private = true;
    assert!(Presence::new(&e, &opts, Default::default()).is_none());
    opts.private = false;
    e.unsure = true;
    assert!(Presence::new(&e, &opts, Default::default()).is_none());
    e.unsure = false;
    e.title = e.path.clone();
    assert!(Presence::new(&e, &opts, Default::default()).is_none());
}

#[test]
fn anilist_and_myanimelist_use_their_own_episode_metadata() {
    let e = episode(&catalog::memory());
    let mut art = json!({"selection":{"source":"anilist","id":123}, "malId":456});
    for paused in [true, false] {
        let mut r = report();
        r.paused = paused;
        for (prefer_mal, label, url) in [
            (false, "View on AniList", "https://anilist.co/anime/123"),
            (
                true,
                "View on MyAnimeList",
                "https://myanimelist.net/anime/456",
            ),
        ] {
            let shown = Timeline::new(&r, 100_000).activity(card(&e, false, &art, prefer_mal));
            assert_eq!(shown["buttons"], json!([{"label":label,"url":url}]));
        }
    }
    for bad in [json!(0), json!(null), json!("456"), json!(-1)] {
        art["malId"] = bad;
        assert!(card(&e, true, &art, true).get("buttons").is_none());
        assert_eq!(
            card(&e, true, &art, false)["buttons"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }
    art["malId"] = json!(456);
    art["selection"]["source"] = json!("tv");
    assert_eq!(
        card(&e, true, &art, true)["buttons"][0]["label"],
        "View on TMDB"
    );
}

#[test]
fn public_poster_and_episode_only() {
    let db = catalog::memory();
    let e = episode(&db);
    let poster = "https://s4.anilist.co/file/anilistcdn/media/anime/cover/large/7.jpg";
    let mut art = json!({
        "selection":{"source":"anilist","id":123}, "posterUrl":poster, "poster":"local.jpg",
        "details":{"7":{"title":"La despedida", "text":"Sinopsis"}}
    });
    let hidden = card(&e, false, &art, false);
    assert_eq!(hidden["details"], "星空");
    assert_eq!(hidden["state"], "S2E7");
    assert_eq!(hidden["assets"]["large_image"], poster);
    assert_eq!(hidden["buttons"][0]["label"], "View on AniList");
    assert_eq!(hidden["buttons"][0]["url"], "https://anilist.co/anime/123");
    for private in ["local.jpg", "Privado", "Grupo", "Sinopsis", "La despedida"] {
        assert!(!hidden.to_string().contains(private));
    }
    assert_eq!(card(&e, true, &art, false)["state"], "S2E7: La despedida");
    art["posterUrl"] = json!("https://image.tmdb.org.ejemplo.com/t/p/a.jpg");
    art["format"] = json!("MOVIE");
    art["year"] = json!(2024);
    art["selection"] = json!({"source":"movie","id":42});
    let movie = card(&e, true, &art, false);
    assert_eq!(movie["assets"]["large_image"], LOGO.as_str());
    assert_eq!(movie["buttons"][0]["label"], "View on TMDB");
    assert_eq!(
        movie["buttons"][0]["url"],
        "https://www.themoviedb.org/movie/42"
    );
    assert_eq!(movie["state"], "2024");
    art["year"] = Value::Null;
    assert!(card(&e, true, &art, false).get("state").is_none());
    assert!(line("空").chars().count() >= 2);
    assert_eq!(line(&"星空".repeat(80)).encode_utf16().count(), 128);
    assert_eq!(line(&"星空".repeat(60)), "星空".repeat(60));
    assert_eq!(line(&"🌙".repeat(65)), format!("{}...", "🌙".repeat(62)));
}

#[test]
fn vlc_rpc_video_layout_keeps_the_same_lines_while_paused() {
    let mut e = episode(&catalog::memory());
    e.episode = 5;
    let art = json!({
        "title":"Breaking Bad 2nd Season", "year":2008,
        "details":{"5":{"title":"The Long Night"}},
        "posterUrl":"https://image.tmdb.org/t/p/w500/poster.jpg",
        "selection":{"source":"tv","id":1396}
    });
    let mut r = report();
    r.info = json!({"width":1920,"height":1080,"tracks":[{"title":"Privado"}]});
    let playing = Timeline::new(&r, 100_000).activity(card(&e, true, &art, false));
    r.paused = true;
    let paused = Timeline::new(&r, 102_000).activity(card(&e, true, &art, false));
    for activity in [&playing, &paused] {
        assert_eq!(activity["type"], 3);
        assert_eq!(activity["status_display_type"], 2);
        assert_eq!(activity["instance"], false);
        assert_eq!(activity["details"], "Breaking Bad");
        assert_eq!(activity["state"], "S2E5: The Long Night");
        assert!(activity.get("name").is_none());
        assert!(activity["assets"].get("large_text").is_none());
        assert_eq!(activity["assets"]["large_image"], art["posterUrl"]);
        assert_eq!(
            activity["buttons"][0]["url"],
            "https://www.themoviedb.org/tv/1396"
        );
        assert!(!activity.to_string().contains("Privado"));
    }
    assert_eq!(playing["assets"]["small_text"], "Playing");
    assert_eq!(paused["assets"]["small_text"], "Paused");
    assert!(playing["assets"]["small_image"]
        .as_str()
        .unwrap()
        .ends_with("/1346544573677174815.png"));
    assert!(paused["assets"]["small_image"]
        .as_str()
        .unwrap()
        .ends_with("/1346545358028673084.png"));
    assert!(playing["timestamps"]["end"].is_number());
    assert!(paused.get("timestamps").is_none());
    assert_eq!(paused["created_at"], 102_000);
}

#[test]
fn avoids_repeating_the_season_or_episode_name() {
    let e = episode(&catalog::memory());
    let mut art = json!({"title":"La noche S02","details":{"7":{"title":"NOCHE"}}});
    assert_eq!(card(&e, true, &art, false)["state"], "S2E7");
    for (title, expected) in [
        ("La noche S02", "La noche"),
        ("La noche Season 2", "La noche"),
        ("La noche Part 1", "La noche Part 1"),
        ("La noche 2", "La noche 2"),
        ("D:/Privado/Archivo.mkv", "星空"),
    ] {
        art["title"] = json!(title);
        assert_eq!(card(&e, true, &art, false)["details"], expected);
    }
}

#[test]
fn resync_on_seek_pause_and_speed_change() {
    let mut r = report();
    let first = Timeline::new(&r, 100_000);
    let card = json!({"state":"S2E7"});
    assert_eq!(
        first.activity(card.clone())["assets"]["small_text"],
        "Playing"
    );
    assert_eq!(
        first.activity(card.clone())["timestamps"],
        json!({"start":70000,"end":670000})
    );
    r.pos += 3.;
    assert!(first.matches(&Timeline::new(&r, 102_000)));
    r.pos += 90.;
    assert!(!first.matches(&Timeline::new(&r, 104_000)));
    r.paused = true;
    let pause = Timeline::new(&r, 106_000);
    assert!(pause.activity(card.clone()).get("timestamps").is_none());
    assert!(pause.matches(&Timeline::new(&r, 200_000)));
    r.paused = false;
    let resumed = Timeline::new(&r, 206_000);
    assert!(!pause.matches(&resumed));
    r.speed = 1.;
    assert!(!resumed.matches(&Timeline::new(&r, 206_000)));
    r.dur = 0.;
    assert_eq!(
        Timeline::new(&r, 206_000).activity(card)["timestamps"],
        json!({"start":53000})
    );
}

#[test]
fn updates_only_for_the_current_season_when_art_arrives() {
    let file = std::env::temp_dir().join(format!("{}.sqlite", uuid::Uuid::new_v4()));
    let db = catalog::connect(&file).unwrap();
    catalog::init(&db).unwrap();
    let writer = catalog::connect(&file).unwrap();
    let e = episode(&db);
    let mut opts = options();
    opts.discord = true;
    let mut presence = Presence::new(&e, &opts, Default::default()).unwrap();
    let (tx, mut rx) = watch::channel(Value::Null);
    presence.sender = Some(tx);
    let r = report();
    presence.update(&db, &r, None);
    let unmatched = rx.borrow_and_update().clone();
    assert_eq!(unmatched["assets"]["large_image"], LOGO.as_str());
    assert_eq!(unmatched["details"], "Watching a video");
    assert!(unmatched.get("state").is_none());
    assert!(!unmatched.to_string().contains(&e.title));
    let poster = "https://image.tmdb.org/t/p/w500/test.jpg";
    for season in [1, 2] {
        writer
            .execute(
                "INSERT INTO artwork(title,season,data,pinned) VALUES(?,?,?,1)",
                params![e.title, season, json!({"posterUrl":poster}).to_string()],
            )
            .unwrap();
        presence.update(&db, &r, None);
        assert_eq!(rx.has_changed().unwrap(), season == e.season);
    }
    assert_eq!(rx.borrow()["assets"]["large_image"], poster);
    assert_eq!(rx.borrow()["details"], "星空");
    drop(writer);
    drop(db);
    std::fs::remove_file(file).unwrap();
}

#[test]
fn episode_images_only_for_identified_episodes() {
    let e = episode(&catalog::memory());
    let art = json!({"title":"Starry Sky Season 2"});
    assert_eq!(
        layout::titles(&e, &art),
        ["Starry Sky", "Starry Sky Season 2", e.title.as_str()]
    );
    assert!(layout::titles(&e, &json!({"title":"Película","format":"MOVIE"})).is_empty());
    let mut shown = json!({"assets":{"large_image":"poster"}});
    layout::thumbnail(&mut shown, "frame");
    assert_eq!(
        shown,
        json!({"assets":{"large_image":"frame"},"fallback":"poster"})
    );
}

#[test]
fn a_room_leaves_space_for_the_number_of_people() {
    let mut named = json!({"state": "S1E993: Actor: Makoto", "assets": {}});
    layout::room(&mut named);
    assert_eq!(named["state"], "S1E993 · In a room");
    assert_eq!(named["assets"]["large_text"], "S1E993: Actor: Makoto");
    let mut movie = json!({"state": "2019", "assets": {}});
    layout::room(&mut movie);
    assert_eq!(movie["state"], "2019 · In a room");
    assert!(movie["assets"].get("large_text").is_none());
    let mut unmatched = layout::unmatched();
    layout::room(&mut unmatched);
    assert_eq!(unmatched["state"], "In a room");
}

#[test]
fn a_room_can_be_joined_from_the_activity() {
    let db = catalog::memory();
    let e = episode(&db);
    let mut opts = options();
    opts.discord = true;
    let mut presence = Presence::new(&e, &opts, Default::default()).unwrap();
    let (tx, mut rx) = watch::channel(Value::Null);
    presence.sender = Some(tx);
    let r = report();
    let mut party = Party {
        id: "abc".into(),
        people: 1,
        seats: 16,
        link: Some("https://rooms.example.org/r/ABCDEFGH#JKMNPQRS".into()),
    };
    presence.update(&db, &r, Some(party.clone()));
    let shown = rx.borrow_and_update().clone();
    assert_eq!(
        shown["party"],
        json!({"id":"abc","size":[1,16],"privacy":1})
    );
    assert_eq!(shown["type"], 0);
    assert_eq!(shown["instance"], true);
    assert_eq!(shown["supported_platforms"], json!(["desktop"]));
    assert_eq!(shown["secrets"]["join"], json!(party.link));
    assert!(shown.get("buttons").is_none());
    presence.update(&db, &r, Some(party.clone()));
    assert!(!rx.has_changed().unwrap());
    party.people = 2;
    presence.update(&db, &r, Some(party.clone()));
    assert_eq!(rx.borrow_and_update()["party"]["size"], json!([2, 16]));
    // Nobody else can come in.
    party.link = None;
    presence.update(&db, &r, Some(party.clone()));
    assert!(rx.borrow_and_update().get("secrets").is_none());
    assert_eq!(rx.borrow()["type"], 3);
    assert!(lobby(&party).get("secrets").is_none());
    presence.update(&db, &r, None);
    assert!(rx.borrow_and_update().get("party").is_none());

    // Discord rejects secrets mixed with custom buttons.
    party.link = Some("https://rooms.example.org/r/ABCDEFGH#JKMNPQRS".into());
    let mut both =
        json!({"buttons":[{"label":"View on AniList","url":"https://anilist.co/anime/1"}]});
    let original = both.clone();
    layout::invite(&mut both, &party);
    assert!(both.get("buttons").is_none());
    assert_eq!(both["secrets"], lobby(&party)["secrets"]);
    assert_eq!(both["secrets"]["join"], json!(party.link));
    party.link = Some(format!(
        "https://{}.{}.org/r/ABCDEFGH#JKMNPQRS",
        "a".repeat(60),
        "b".repeat(60)
    ));
    let long = lobby(&party);
    assert!(long.get("secrets").is_none());
    assert_eq!(long["buttons"][0]["url"], json!(party.link));
    let mut fallback = original;
    layout::invite(&mut fallback, &party);
    assert_eq!(fallback["buttons"].as_array().unwrap().len(), 2);
    assert_eq!(fallback["buttons"][0]["url"], json!(party.link));
    assert_eq!(fallback["buttons"][1]["label"], "View on AniList");
    assert!(include_str!("../../../installer.nsh").contains(&format!("discord-{APPLICATION_ID}\"")));
}

#[test]
fn hide_during_pause_and_restore_on_resume_unless_hidden_for_the_session() {
    let db = catalog::memory();
    let e = episode(&db);
    let mut settings = serde_json::to_value(options()).unwrap();
    settings["discord"] = json!(true);
    settings["discordHidePaused"] = json!(true);
    let opts = serde_json::from_value(settings).unwrap();
    let mut presence = Presence::new(&e, &opts, Default::default()).unwrap();
    let mut r = report();
    let (tx, mut rx) = watch::channel(Value::Null);
    presence.sender = Some(tx);
    presence.update(&db, &r, None);
    assert!(rx.borrow_and_update()["timestamps"]["end"].is_number());

    r.buffering = true;
    presence.update(&db, &r, None);
    assert!(rx.has_changed().unwrap());
    assert!(rx.borrow_and_update().get("timestamps").is_none());
    r.paused = true;
    presence.update(&db, &r, None);
    assert!(rx.has_changed().is_err());
    assert!(presence.timeline.is_none());
    r.buffering = false;
    presence.update(&db, &r, None);
    assert!(presence.sender.is_none());

    let (tx, mut resumed) = watch::channel(Value::Null);
    presence.sender = Some(tx);
    r.paused = false;
    presence.update(&db, &r, None);
    assert!(resumed.borrow_and_update()["timestamps"]["end"].is_number());
    r.paused = true;
    presence.update(&db, &r, None);
    assert!(resumed.has_changed().is_err());
    r.paused = false;
    r.hide_discord = true;
    presence.update(&db, &r, None);
    assert!(presence.sender.is_none());
}

#[test]
fn sends_changes_and_clears_on_stop() {
    let db = catalog::memory();
    let e = episode(&db);
    let mut opts = options();
    opts.discord = true;
    let mut r = report();
    for (live, ended, hidden) in [
        (true, true, false),
        (false, false, false),
        (true, false, true),
    ] {
        r.ended = false;
        r.live = true;
        r.hide_discord = false;
        r.paused = false;
        let mut presence = Presence::new(&e, &opts, Default::default()).unwrap();
        let (tx, mut rx) = watch::channel(Value::Null);
        presence.sender = Some(tx);
        presence.update(&db, &r, None);
        assert_eq!(rx.borrow_and_update()["type"], 3);
        presence.update(&db, &r, None);
        assert!(!rx.has_changed().unwrap());
        r.paused = true;
        presence.update(&db, &r, None);
        assert!(rx.has_changed().unwrap());
        assert!(rx.borrow_and_update().get("timestamps").is_none());
        r.ended = ended;
        r.live = live;
        r.hide_discord = hidden;
        presence.update(&db, &r, None);
        assert!(rx.has_changed().is_err());
    }
}
