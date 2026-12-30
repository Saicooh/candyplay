mod edit;
mod identity;
pub mod names;
mod revisions;
mod scan;
mod store;
pub mod watch;

pub use edit::*;
pub(crate) use identity::{finish_numbers, stage_numbers};
pub use names::{video, FORMATS};
pub use scan::*;
pub use store::*;

pub type Result<T> = std::result::Result<T, String>;
pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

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
