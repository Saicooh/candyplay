mod marks;
mod print;

use crate::{
    catalog::{err, path_of, Result},
    player, with_db, Library,
};
use print::{prints, shared, PACE, RATE};
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
use tauri::{Emitter, State, WebviewWindow};

#[tauri::command]
pub async fn saved_marks(state: State<'_, Library>, ids: Vec<i64>) -> Result<Vec<marks::Found>> {
    with_db(&state, move |db| marks::saved(db, &ids)).await
}

#[tauri::command]
pub async fn find_marks(
    window: WebviewWindow,
    state: State<'_, Library>,
    ids: Vec<i64>,
    again: bool,
) -> Result<Vec<marks::Found>> {
    let (base, stop) = (state.dir(), state.stop.clone());
    stop.store(false, Ordering::Relaxed);
    with_db(&state, move |db| {
        marks::search(db, &base, &ids, again, &stop, &|done, total| {
            let _ = window.emit("listening", (done, total));
        })
    })
    .await
}

#[tauri::command]
pub fn stop_listening(state: State<'_, Library>) {
    state.stop.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub async fn same_moment(
    state: State<'_, Library>,
    from: i64,
    to: i64,
    at: f64,
) -> Result<Option<f64>> {
    let base = state.dir();
    with_db(&state, move |db| {
        let length = |id: i64| {
            db.query_row("SELECT duration FROM media WHERE id=?", [id], |r| {
                r.get::<_, f64>(0)
            })
            .map_err(err)
        };
        let apart = (length(from)? - length(to)?).abs();
        align(
            &base,
            Path::new(&path_of(db, from)?),
            Path::new(&path_of(db, to)?),
            at,
            apart,
        )
    })
    .await
}
fn align(base: &Path, a: &Path, b: &Path, at: f64, apart: f64) -> Result<Option<f64>> {
    const AROUND: f64 = 45.;
    let stop = AtomicBool::new(false);
    // Extra footage can fall on either side of the resume point.
    let reach = AROUND + apart.min(900.) + 5.;
    let (start, wide) = ((at - AROUND).max(0.), (at - reach).max(0.));
    let hear =
        |path, from, to| player::listen(base, path, from, to, RATE, &stop).map(|pcm| prints(&pcm));
    let (one, two) = (hear(a, start, at + AROUND)?, hear(b, wide, at + reach)?);
    let point = ((at - start) * PACE) as usize;
    Ok(shared(&one, &two, 12 * PACE as usize)
        .into_iter()
        .find(|s| s.a.start <= point && point <= s.a.end)
        .map(|s| (wide + at - start + s.shift as f64 / PACE).max(0.)))
}
