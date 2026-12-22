//! Biblioteca: qué archivos hay, a qué episodio corresponde cada uno y hasta dónde se han visto.
mod edit;
pub mod names;
mod scan;
mod store;

pub use edit::*;
pub use names::{video, FORMATS};
pub use scan::*;
pub use store::*;

pub type Result<T> = std::result::Result<T, String>;
pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
/// Recoge las filas de una consulta.
pub fn rows<T>(
    db: &rusqlite::Connection,
    sql: &str,
    params: impl rusqlite::Params,
    read: impl FnMut(&rusqlite::Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    db.prepare(sql)
        .and_then(|mut q| q.query_map(params, read)?.collect())
        .map_err(err)
}
