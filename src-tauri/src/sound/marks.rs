use super::print::{prints, shared, LEAD, PACE, RATE, SILENCE};
use crate::{
    catalog::{err, rows, Result},
    player::{self, remote},
};
use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Mutex,
    },
};

/// Maximum audio sample lengths in seconds at the start and end of an episode.
const HEAD: f64 = 600.;
const TAIL: f64 = 480.;
const SHORT: f64 = 25.;
const LONG: f64 = 200.;
/// Compare nearby episodes because the theme can change mid-season.
const NEAR: usize = 4;
/// Trim both ends to reduce the risk of skipping dialogue.
const MARGIN: f64 = 0.25;

type Span = (f64, f64);

struct Episode {
    id: i64,
    number: i64,
    path: PathBuf,
    duration: f64,
    known: Option<Found>,
}
#[derive(Clone, Copy, Serialize)]
pub struct Found {
    id: i64,
    intro: Option<Span>,
    ending: Option<Span>,
    failed: bool,
}

impl Found {
    fn stored(id: i64, text: Option<String>) -> Option<Self> {
        let data: Value = serde_json::from_str(&text?).ok()?;
        let marks = data.as_object()?;
        let span = |key: &str| {
            let range = marks.get(key)?;
            Some((range["from"].as_f64()?, range["to"].as_f64()?))
        };
        // Both ranges may be null after a successful search with no matches.
        Some(Self {
            id,
            intro: span("intro"),
            ending: span("ending"),
            failed: false,
        })
    }
}

/// Reading previous results must also work when the video drive is disconnected.
pub fn saved(db: &Connection, ids: &[i64]) -> Result<Vec<Found>> {
    let saved = rows(
        db,
        "SELECT id,found FROM media WHERE found IS NOT NULL AND id IN (SELECT value FROM json_each(?1))",
        [serde_json::to_string(ids).map_err(err)?],
        |row| Ok(Found::stored(row.get(0)?, row.get(1)?)),
    )?;
    Ok(saved.into_iter().flatten().collect())
}

/// A silence gap keeps matches from crossing between the opening and closing samples.
struct Sound {
    prints: Vec<u32>,
    tail: usize,
    tail_at: f64,
}
impl Sound {
    fn read(base: &std::path::Path, e: &Episode, stop: &AtomicBool) -> Result<Self> {
        let half = e.duration / 2.;
        let tail_at = half.max(e.duration - TAIL);
        let head = player::listen(base, &e.path, 0., half.min(HEAD), RATE, stop)?;
        let tail = player::listen(base, &e.path, tail_at, e.duration, RATE, stop)?;
        Ok(Self::new(&head, &tail, tail_at))
    }

    fn new(head: &[i16], tail: &[i16], tail_at: f64) -> Self {
        let mut list = prints(head);
        list.extend([SILENCE; 8 * PACE as usize]);
        let start = list.len();
        list.extend(prints(tail));
        Self {
            prints: list,
            tail: start,
            tail_at,
        }
    }
    fn time(&self, i: usize) -> f64 {
        let (from, at) = if i >= self.tail {
            (self.tail, self.tail_at)
        } else {
            (0, 0.)
        };
        at + LEAD + (i - from) as f64 / PACE
    }
}

fn agree(spans: &[(usize, Span)], need: usize) -> Option<Span> {
    let close = |a: Span, b: Span| (a.0 - b.0).abs() < 5. && (a.1 - b.1).abs() < 5.;
    let middle = |mut list: Vec<f64>| {
        list.sort_by(f64::total_cmp);
        list[list.len() / 2]
    };
    spans
        .iter()
        .map(|(_, s)| {
            spans
                .iter()
                .filter(|(_, o)| close(*s, *o))
                .collect::<Vec<_>>()
        })
        .filter(|group| {
            let mut who: Vec<_> = group.iter().map(|(p, _)| p).collect();
            who.sort();
            who.dedup();
            who.len() >= need
        })
        .max_by(|a, b| {
            let length = |g: &Vec<&(usize, Span)>| g[0].1 .1 - g[0].1 .0;
            a.len().cmp(&b.len()).then(length(a).total_cmp(&length(b)))
        })
        .map(|group| {
            (
                middle(group.iter().map(|(_, s)| s.0).collect()),
                middle(group.iter().map(|(_, s)| s.1).collect()),
            )
        })
}

fn compare(sounds: &[Option<Sound>], numbers: &[i64]) -> Vec<(Option<Span>, Option<Span>)> {
    let mut spans: Vec<Vec<(usize, Span)>> = vec![vec![]; sounds.len()];
    for i in 0..sounds.len() {
        let mut near = 0;
        for j in i + 1..sounds.len() {
            // Alternate versions of the same episode can match well beyond the theme.
            let (Some(a), Some(b)) = (&sounds[i], &sounds[j]) else {
                continue;
            };
            if numbers[i] == numbers[j] {
                continue;
            }
            near += 1;
            if near > NEAR {
                break;
            }
            for s in shared(&a.prints, &b.prints, (SHORT * PACE) as usize) {
                let other = |k: usize| b.time((k as isize + s.shift) as usize);
                spans[i].push((j, (a.time(s.a.start), a.time(s.a.end - 1))));
                spans[j].push((i, (other(s.a.start), other(s.a.end - 1))));
            }
        }
    }
    let heard = sounds.iter().flatten().count();
    // Require a second match when possible to filter out recaps.
    let need = if heard > 2 { 2 } else { 1 };
    spans
        .iter()
        .zip(sounds)
        .map(|(list, sound)| {
            let Some(sound) = sound else {
                return (None, None);
            };
            let pick = |end: bool| {
                let part: Vec<_> = list
                    .iter()
                    .filter(|(_, s)| (s.0 >= sound.tail_at) == end && s.1 - s.0 <= LONG)
                    .copied()
                    .collect();
                let round = |v: f64| (v * 100.).round() / 100.;
                agree(&part, need).map(|(a, b)| (round(a + MARGIN), round(b - MARGIN)))
            };
            (pick(false), pick(true))
        })
        .collect()
}

fn load(db: &Connection, base: &std::path::Path, id: i64) -> Result<Episode> {
    let read = || {
        db.query_row(
            "SELECT id,episode,path,duration,found FROM media WHERE id=?",
            [id],
            |r| {
                Ok(Episode {
                    id: r.get(0)?,
                    number: r.get(1)?,
                    path: r.get::<_, String>(2)?.into(),
                    duration: r.get(3)?,
                    known: Found::stored(id, r.get(4)?),
                })
            },
        )
        .map_err(err)
    };
    let e = read()?;
    if e.duration > 0. || !e.path.is_file() {
        return Ok(e);
    }

    let _ = player::inspect(db, base, id);
    read()
}
/// Pass IDs in episode order so comparisons stay local.
pub fn search(
    db: &mut Connection,
    base: &std::path::Path,
    ids: &[i64],
    again: bool,
    stop: &AtomicBool,
    progress: &(dyn Fn(usize, usize) + Sync),
) -> Result<Vec<Found>> {
    let mut list = vec![];
    for id in ids {
        if stop.load(Ordering::Relaxed) {
            return Ok(vec![]);
        }
        list.push(load(db, base, *id)?);
    }
    let fresh: Vec<bool> = list.iter().map(|e| again || e.known.is_none()).collect();
    // Cached episodes still provide comparison audio for nearby unscanned episodes.
    let needed: Vec<usize> = (0..list.len())
        .filter(|&i| {
            (i.saturating_sub(NEAR)..(i + NEAR + 1).min(list.len())).any(|j| fresh[j])
                && list[i].duration > 2. * SHORT
                && list[i].path.is_file()
        })
        .collect();
    let slow = needed.iter().any(|&i| remote(&list[i].path));
    let cores = std::thread::available_parallelism().map_or(2, |n| n.get());
    let workers = if slow { 1 } else { (cores / 2).clamp(1, 4) };
    let sounds: Vec<Mutex<Option<Sound>>> = list.iter().map(|_| Mutex::new(None)).collect();
    let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
    progress(0, needed.len());
    std::thread::scope(|scope| {
        for _ in 0..workers.min(needed.len()) {
            scope.spawn(|| {
                while let Some(&i) = needed.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    let sound = Sound::read(base, &list[i], stop).ok();
                    *sounds[i].lock().unwrap() = sound;
                    progress(done.fetch_add(1, Ordering::Relaxed) + 1, needed.len());
                }
            });
        }
    });
    if stop.load(Ordering::Relaxed) {
        return Ok(vec![]);
    }
    let sounds: Vec<_> = sounds
        .into_iter()
        .map(|s| s.into_inner().unwrap())
        .collect();
    let numbers: Vec<_> = list.iter().map(|e| e.number).collect();
    let found = compare(&sounds, &numbers);
    if stop.load(Ordering::Relaxed) {
        return Ok(vec![]);
    }
    // A missing comparison partner must not cache an inconclusive search as a match-free one.
    let mut heard = sounds
        .iter()
        .zip(&numbers)
        .filter_map(|(sound, number)| sound.as_ref().map(|_| number));
    let can_compare = heard.next().is_some_and(|first| heard.any(|n| n != first));
    let tx = db.transaction().map_err(err)?;
    let mut out = vec![];
    for (i, (e, (intro, ending))) in list.iter().zip(found).enumerate() {
        if let Some(previous) = e.known.filter(|_| !again) {
            out.push(previous);
            continue;
        }
        let failed = sounds[i].is_none();
        if !failed && can_compare {
            let range = |s: Option<Span>| s.map(|(from, to)| json!({"from": from, "to": to}));
            let text = json!({"intro": range(intro), "ending": range(ending)}).to_string();
            tx.execute("UPDATE media SET found=?1 WHERE id=?2", params![text, e.id])
                .map_err(err)?;
        }
        out.push(Found {
            id: e.id,
            intro,
            ending,
            failed,
        });
    }
    tx.commit().map_err(err)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::super::print::tests::{pcm, tune};
    use super::*;

    #[test]
    fn saved_marks_include_empty_matches_without_opening_files() {
        let db = Connection::open_in_memory().unwrap();
        crate::catalog::init(&db).unwrap();
        db.execute_batch(
            r#"INSERT INTO media (id, path, title, season, episode, missing, found) VALUES
               (1,'missing.mkv','A',1,1,1,'{"intro":{"from":8.25,"to":94.5},"ending":null}'),
               (2,'none.mkv','A',1,2,0,'{"intro":null,"ending":null}'),
               (3,'new.mkv','A',1,3,0,NULL),
               (4,'bad.mkv','A',1,4,0,'broken'),
               (5,'other.mkv','A',2,1,0,'{"ending":{"from":1200,"to":1290}}');"#,
        )
        .unwrap();
        let mut marks = saved(&db, &[1, 2, 3, 4]).unwrap();
        marks.sort_by_key(|m| m.id);
        assert_eq!(marks.len(), 2);
        assert_eq!(marks[0].intro, Some((8.25, 94.5)));
        assert!(marks[0].ending.is_none());
        assert_eq!(marks[1].id, 2);
        assert!(marks[1].intro.is_none() && marks[1].ending.is_none() && !marks[1].failed);
        assert_eq!(saved(&db, &[5]).unwrap()[0].ending, Some((1200., 1290.)));
        assert!(saved(&db, &[]).unwrap().is_empty());
    }

    #[test]
    #[ignore = "Requiere rutas de episodios locales en CANDYPLAY_TEST_SEASON"]
    fn local_season() {
        let paths: Vec<PathBuf> =
            serde_json::from_str(&std::env::var("CANDYPLAY_TEST_SEASON").unwrap()).unwrap();
        let mut db = Connection::open_in_memory().unwrap();
        crate::catalog::init(&db).unwrap();
        let base = std::env::temp_dir();
        let missing = base.join(format!("{}.mkv", uuid::Uuid::new_v4()));
        let mut ids = vec![];
        for path in paths.iter().chain([&missing]) {
            let id = ids.len() as i64 + 1;
            db.execute(
                "INSERT INTO media(id,path,title,season,episode) VALUES(?1,?2,'Test',1,?1)",
                params![id, path.to_str().unwrap()],
            )
            .unwrap();
            ids.push(id);
        }
        let stop = AtomicBool::new(false);
        let found = search(&mut db, &base, &ids, false, &stop, &|done, total| {
            eprintln!("audio {done}/{total}");
            assert_eq!(total, paths.len());
        })
        .unwrap();
        assert_eq!(found.len(), ids.len());
        assert!(found.last().unwrap().failed);
        assert!(found[..paths.len()].iter().all(|f| !f.failed));
        eprintln!(
            "intros {} endings {}",
            found.iter().filter(|f| f.intro.is_some()).count(),
            found.iter().filter(|f| f.ending.is_some()).count()
        );
    }

    fn episode(n: u64, before: f64, intro: Option<u64>, ending: Option<u64>) -> Sound {
        let song = |s: Option<u64>| s.map(|s| tune(s, 40.)).unwrap_or_default();
        let head = pcm(
            &[tune(100 + n, before), song(intro), tune(200 + n, 60.)],
            900.,
            n,
        );
        let tail = pcm(
            &[tune(300 + n, 50.), song(ending), tune(400 + n, 20.)],
            900.,
            n + 50,
        );
        Sound::new(&head, &tail, 1000.)
    }
    fn near(span: Option<Span>, from: f64, to: f64) -> bool {
        span.is_some_and(|s| (s.0 - from).abs() < 1. && (s.1 - to).abs() < 1.)
    }
    #[test]
    fn season() {
        // Episode 3 skips the opening, episode 5 changes it and episode 6 has a unique ending.
        let list: Vec<_> = [
            (0, 5., Some(1), Some(9)),
            (1, 31., Some(1), Some(9)),
            (2, 12., None, Some(9)),
            (3, 64., Some(1), Some(9)),
            (4, 20., Some(2), Some(9)),
            (5, 8., Some(2), Some(7)),
            (6, 45., Some(2), Some(9)),
        ]
        .into_iter()
        .map(|(n, before, a, b)| Some(episode(n, before, a, b)))
        .collect();
        let found = compare(&list, &[1, 2, 3, 4, 5, 6, 7]);
        for (i, at) in [(0, 5.), (1, 31.), (3, 64.), (4, 20.), (5, 8.), (6, 45.)] {
            assert!(near(found[i].0, at, at + 40.), "{i} {:?}", found[i]);
        }
        assert_eq!(found[2].0, None);
        for (i, f) in found.iter().enumerate() {
            assert_eq!(near(f.1, 1050., 1090.), i != 5, "{i} {f:?}");
        }
        assert_eq!(found[5].1, None);
    }
    #[test]
    fn recap_is_not_an_opening() {
        let list: Vec<_> = (0..4)
            .map(|n| {
                let parts = [tune(500 + n, 35.), tune(600 + n, 60.), tune(501 + n, 35.)];
                Some(Sound::new(&pcm(&parts, 900., n), &[], 1000.))
            })
            .collect();
        let found = compare(&list, &[1, 2, 3, 4]);
        assert!(found.iter().all(|f| f.0.is_none()), "{found:?}");
    }
}
