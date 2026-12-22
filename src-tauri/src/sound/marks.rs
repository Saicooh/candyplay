//! Apertura y créditos de una temporada. Son los tramos que se repiten en varios episodios.
use super::print::{prints, shared, LEAD, PACE, RATE, SILENCE};
use crate::{
    catalog::{err, Result},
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

/// Lo que se escucha del principio y del final de cada episodio, en segundos.
const HEAD: f64 = 600.;
const TAIL: f64 = 480.;
/// Un anuncio o una cortinilla no llegan. Dos canciones seguidas casi nunca pasan de aquí.
const SHORT: f64 = 25.;
const LONG: f64 = 200.;
/// Con cuántos episodios vecinos se compara. Las canciones cambian a mitad de temporada.
const NEAR: usize = 4;
/// Se deja fuera un poco de cada borde para no cortar un diálogo.
const MARGIN: f64 = 0.25;

type Span = (f64, f64);

struct Episode {
    id: i64,
    number: i64,
    path: PathBuf,
    duration: f64,
    /// Ya se buscó antes, así que solo sirve para comparar.
    known: Option<Value>,
}
#[derive(Serialize)]
pub struct Found {
    id: i64,
    intro: Option<Span>,
    ending: Option<Span>,
    /// No se pudo leer el archivo.
    failed: bool,
}

/// Huella del principio y del final en una sola lista, con un hueco que impide unirlos.
struct Sound {
    prints: Vec<u32>,
    tail: usize,
    tail_at: f64,
}
impl Sound {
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
/// El tramo en el que coinciden al menos `need` episodios distintos.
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
/// Compara cada episodio con sus vecinos. Devuelve la apertura y los créditos de cada uno.
fn compare(sounds: &[Option<Sound>], numbers: &[i64]) -> Vec<(Option<Span>, Option<Span>)> {
    let mut spans: Vec<Vec<(usize, Span)>> = vec![vec![]; sounds.len()];
    for i in 0..sounds.len() {
        let mut near = 0;
        for j in i + 1..sounds.len() {
            // Dos versiones del mismo episodio coinciden de principio a fin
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
    // Un resumen de lo anterior solo se repite en un episodio. Una canción, en varios.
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
                    known: r
                        .get::<_, Option<String>>(4)?
                        .and_then(|t| serde_json::from_str(&t).ok()),
                })
            },
        )
        .map_err(err)
    };
    let e = read()?;
    if e.duration > 0. {
        return Ok(e);
    }
    // Sin la duración no se sabe dónde empieza el final
    let _ = player::inspect(db, base, id);
    read()
}
/// Escucha los episodios que haga falta y guarda lo que encuentre. `ids` va en orden de emisión.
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
    // De los ya conocidos solo se escuchan los vecinos de los nuevos
    let needed: Vec<usize> = (0..list.len())
        .filter(|&i| {
            (i.saturating_sub(NEAR)..(i + NEAR + 1).min(list.len())).any(|j| fresh[j])
                && list[i].duration > 2. * SHORT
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
                    let e = &list[i];
                    let half = e.duration / 2.;
                    let tail_at = half.max(e.duration - TAIL);
                    let hear = |from, to| player::listen(base, &e.path, from, to, RATE, stop);
                    if let (Ok(head), Ok(tail)) =
                        (hear(0., half.min(HEAD)), hear(tail_at, e.duration))
                    {
                        *sounds[i].lock().unwrap() = Some(Sound::new(&head, &tail, tail_at));
                    }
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
    let tx = db.transaction().map_err(err)?;
    let mut out = vec![];
    for (i, (e, (intro, ending))) in list.iter().zip(found).enumerate() {
        if !fresh[i] {
            let span = |name: &str| {
                let s = &e.known.as_ref()?[name];
                Some((s["from"].as_f64()?, s["to"].as_f64()?))
            };
            out.push(Found {
                id: e.id,
                intro: span("intro"),
                ending: span("ending"),
                failed: false,
            });
            continue;
        }
        let failed = sounds[i].is_none();
        if !failed {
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
    /// Un episodio inventado: escena, apertura, escena… créditos y epílogo.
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
        // La apertura cambia en el quinto. El tercero no tiene canción y solo el sexto trae otra al final.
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
            // El epílogo empieza donde acaban los créditos
            assert_eq!(near(f.1, 1050., 1090.), i != 5, "{i} {f:?}");
        }
        assert_eq!(found[5].1, None);
    }
    #[test]
    fn recap_is_not_an_opening() {
        // Cada episodio empieza repitiendo una escena del anterior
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
