//! Exploración de carpetas y archivos sueltos.
use super::{
    err,
    names::{filename, infer, video},
    rows, snapshot, Corrections, Result, Snapshot,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

fn insert(db: &Connection, known: &Corrections, p: &Path, folder: Option<i64>) -> Result<i64> {
    let g = known.guess(p);
    let path = p.to_str().ok_or("El nombre del archivo no es válido.")?;
    db.prepare_cached(
        "INSERT INTO media(path,folder,title,season,episode,unsure) VALUES (?1,?2,?3,?4,?5,?6)
         ON CONFLICT(path) DO UPDATE SET folder=COALESCE(media.folder,excluded.folder),missing=0 RETURNING id",
    )
    .and_then(|mut q| {
        q.query_row(
            params![path, folder, g.title, g.season, g.episode, g.unsure],
            |r| r.get(0),
        )
    })
    .map_err(err)
}
/// Añade un archivo suelto y devuelve su número.
pub fn upsert(db: &Connection, p: &Path, folder: Option<i64>) -> Result<i64> {
    add_file(db, p, folder, &mut None)
}
fn add_file(
    db: &Connection,
    p: &Path,
    folder: Option<i64>,
    corrections: &mut Option<Corrections>,
) -> Result<i64> {
    let path = p.to_str().ok_or("El nombre del archivo no es válido.")?;
    // Reabrir un archivo presente no requiere inferir el título ni leer todas las correcciones.
    if let Some(id) = db
        .prepare_cached(
            "SELECT id FROM media WHERE path=?1 AND missing=0 AND (?2 IS NULL OR folder IS NOT NULL)",
        )
        .and_then(|mut q| q.query_row(params![path, folder], |r| r.get(0)))
        .optional()
        .map_err(err)?
    {
        return Ok(id);
    }
    let known = match corrections {
        Some(known) => known,
        None => corrections.insert(Corrections::load(db)?),
    };
    insert(db, known, p, folder)
}
/// Los vídeos de una carpeta y si alguna subcarpeta no se pudo leer.
fn videos(dir: &Path, deep: bool) -> Option<(Vec<PathBuf>, bool)> {
    let mut files = vec![];
    let mut unreadable = false;
    for entry in WalkDir::new(dir)
        .follow_links(false)
        .max_depth(if deep { usize::MAX } else { 1 })
    {
        match entry {
            Ok(e) if e.depth() == 0 && !e.file_type().is_dir() => return None,
            Ok(e) if e.file_type().is_file() && video(e.path()) => files.push(e.into_path()),
            Err(e) if e.depth() == 0 => return None,
            Err(_) => unreadable = true,
            _ => {}
        }
    }
    Some((files, unreadable))
}
#[derive(Serialize)]
pub struct Preview {
    series: usize,
    episodes: usize,
    unsure: usize,
}
pub fn preview(dir: &Path, deep: bool) -> Result<Preview> {
    let (files, _) = videos(dir, deep).ok_or("No se pudo acceder a la carpeta.")?;
    let mut titles = HashSet::new();
    let mut unsure = 0;
    for path in &files {
        let guess = infer(path);
        if guess.unsure {
            unsure += 1;
        } else {
            titles.insert(guess.title.to_lowercase());
        }
    }
    Ok(Preview {
        series: titles.len(),
        episodes: files.len() - unsure,
        unsure,
    })
}
/// Descarta los vídeos que ya estaban presentes y marca solo los que acaban de desaparecer.
fn changes(db: &Connection, folder: i64, files: &mut Vec<PathBuf>, unreadable: bool) -> Result<()> {
    // NOCASE en la columna path solo ignora las diferencias de mayúsculas en ASCII.
    let mut previous: HashMap<String, i64> = db
        .prepare("SELECT path,id FROM media WHERE folder=? AND missing=0")
        .and_then(|mut q| {
            q.query_map([folder], |r| {
                let mut path: String = r.get(0)?;
                path.make_ascii_lowercase();
                Ok((path, r.get(1)?))
            })?
            .collect()
        })
        .map_err(err)?;
    if previous.is_empty() {
        return Ok(());
    }
    files.retain(|p| {
        p.to_str()
            .is_none_or(|path| previous.remove(&path.to_ascii_lowercase()).is_none())
    });
    if !unreadable && !previous.is_empty() {
        let mut mark = db
            .prepare("UPDATE media SET missing=1 WHERE id=?")
            .map_err(err)?;
        for id in previous.into_values() {
            mark.execute([id]).map_err(err)?;
        }
    }
    Ok(())
}
pub fn scan(
    db: &mut Connection,
    dir: &Path,
    deep: Option<bool>,
    warnings: &mut Vec<String>,
) -> Result<()> {
    let name = dir.to_str().ok_or("Ruta no válida")?;
    let deep = match deep {
        Some(deep) => deep,
        None => db
            .query_row("SELECT deep FROM folders WHERE path=?1", [name], |r| {
                r.get(0)
            })
            .optional()
            .map_err(err)?
            .unwrap_or(true),
    };
    let Some((mut files, unreadable)) = videos(dir, deep) else {
        db.execute(
            "UPDATE folders SET online=0 WHERE path=?1 AND online<>0",
            [name],
        )
        .map_err(err)?;
        warnings.push(format!(
            "No se pudo acceder a {name}. Tu progreso sigue guardado."
        ));
        return Ok(());
    };
    if unreadable {
        warnings.push(format!(
            "Algunas subcarpetas de {name} no se pudieron leer."
        ));
    }
    if files.is_empty() {
        warnings.push(format!("Sin vídeos compatibles en {name}."));
    }
    // No modificar el índice mientras el sistema de archivos o la red estén respondiendo.
    let tx = db.transaction().map_err(err)?;
    tx.execute(
        "INSERT INTO folders(path,deep) VALUES (?1,?2)
         ON CONFLICT(path) DO UPDATE SET online=1,deep=excluded.deep
         WHERE online<>1 OR deep<>excluded.deep",
        params![name, deep],
    )
    .map_err(err)?;
    let id = tx
        .query_row("SELECT id FROM folders WHERE path=?", [name], |r| r.get(0))
        .map_err(err)?;
    changes(&tx, id, &mut files, unreadable)?;
    if files.is_empty() {
        return tx.commit().map_err(err);
    }
    // El orden de alta se conserva incluso si el sistema entrega las rutas desordenadas.
    files.sort();
    let last: i64 = tx
        .query_row("SELECT COALESCE(MAX(id),0) FROM media", [], |r| r.get(0))
        .map_err(err)?;
    let known = Corrections::load(&tx)?;
    for p in files {
        insert(&tx, &known, &p, Some(id))?;
    }
    replaced(&tx, id, last)?;
    tx.commit().map_err(err)
}
/// Un archivo recién encontrado ocupa el lugar del mismo episodio que perdió el suyo.
fn replaced(db: &Connection, folder: i64, last: i64) -> Result<()> {
    let pairs: Vec<(i64, i64, String)> = rows(
        db,
        // Una copia restaurada del historial no tiene carpeta hasta que aparecen los archivos.
        "SELECT o.id,n.id,n.path FROM media o JOIN media n
           ON n.season=o.season AND n.episode=o.episode AND n.title=o.title COLLATE NOCASE
           AND n.folder=?1 AND n.missing=0 AND n.unsure=0 AND n.id>?2
         WHERE (o.folder=?1 OR o.folder IS NULL) AND o.missing=1 AND o.unsure=0
         GROUP BY o.id HAVING COUNT(*)=1 ORDER BY o.played DESC",
        [folder, last],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    for (old, new, path) in pairs {
        // Dos registros perdidos no pueden quedarse con el mismo archivo.
        if db
            .execute("DELETE FROM media WHERE id=?", [new])
            .map_err(err)?
            == 1
        {
            db.execute(
                "UPDATE media SET path=?1,folder=?3,missing=0,info=NULL,found=NULL WHERE id=?2",
                params![path, old, folder],
            )
            .map_err(err)?;
        }
    }
    Ok(())
}
/// Cambia la ubicación de una carpeta y conserva el progreso de sus episodios.
pub fn relocate(db: &mut Connection, id: i64, dir: &Path) -> Result<Snapshot> {
    let name = dir.to_str().ok_or("Ruta no válida")?;
    let (old, deep): (String, bool) = db
        .query_row("SELECT path,deep FROM folders WHERE id=?", [id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(err)?;
    let tx = db.transaction().map_err(err)?;
    tx.execute("UPDATE folders SET path=?1 WHERE id=?2", params![name, id])
        .map_err(|_| "Esa carpeta ya está en tu biblioteca.")?;
    let items: Vec<(i64, String)> =
        rows(&tx, "SELECT id,path FROM media WHERE folder=?", [id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    for (media, path) in items {
        let Ok(rest) = Path::new(&path).strip_prefix(&old) else {
            continue;
        };
        let target = dir.join(rest);
        let target = target.to_str().ok_or("Ruta no válida")?;
        // Un archivo suelto que ya se abrió desde la nueva ruta cede el sitio si no tiene progreso.
        tx.execute(
            "DELETE FROM media WHERE path=?1 AND id<>?2 AND played=0",
            params![target, media],
        )
        .map_err(err)?;
        tx.execute(
            "UPDATE OR IGNORE media SET path=?1 WHERE id=?2",
            params![target, media],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    let mut warnings = vec![];
    scan(db, dir, Some(deep), &mut warnings)?;
    let mut res = snapshot(db)?;
    res.warnings = warnings;
    Ok(res)
}

/// Vincula un episodio con otro archivo.
pub fn locate(db: &Connection, id: i64, path: &Path) -> Result<()> {
    if !video(path) {
        return Err("Elige un archivo de vídeo compatible.".into());
    }
    let path = path.to_str().ok_or("Ruta no válida")?;
    let folder: Option<i64> = db
        .query_row(
            "SELECT id FROM folders WHERE instr(lower(?1),lower(rtrim(path,'\\') || '\\'))=1
             ORDER BY length(path) DESC LIMIT 1",
            [path],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    db.execute(
        "UPDATE media SET path=?, folder=?, missing=0, info=NULL, found=NULL WHERE id=?",
        params![path, folder, id],
    )
    .map_err(|_| "Ese vídeo ya está en tu biblioteca.")?;
    Ok(())
}
/// Quita una carpeta y sus episodios. Los archivos siguen en el disco.
pub fn forget(db: &mut Connection, id: i64) -> Result<()> {
    let tx = db.transaction().map_err(err)?;
    tx.execute("DELETE FROM media WHERE folder=?", [id])
        .map_err(err)?;
    tx.execute("DELETE FROM folders WHERE id=?", [id])
        .map_err(err)?;
    tx.commit().map_err(err)
}
/// Distingue un archivo borrado de una carpeta que no responde.
pub fn absent(db: &Connection, id: i64) -> Result<String> {
    let folder: Option<(i64, String)> = db
        .query_row(
            "SELECT f.id,f.path FROM media m JOIN folders f ON f.id=m.folder WHERE m.id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    if let Some((folder, path)) = folder.filter(|(_, path)| !Path::new(path).is_dir()) {
        db.execute("UPDATE folders SET online=0 WHERE id=?", [folder])
            .map_err(err)?;
        let name = filename(Path::new(&path));
        return Ok(format!(
            "La carpeta {name} no está disponible. Tu progreso sigue guardado."
        ));
    }
    db.execute("UPDATE media SET missing=1 WHERE id=?", [id])
        .map_err(err)?;
    Ok("No se encuentra el vídeo. Usa Localizar para volver a vincularlo.".into())
}
pub fn import(db: &mut Connection, paths: Vec<PathBuf>, folder: bool) -> Result<Snapshot> {
    let mut warnings = vec![];
    let mut opened = None;
    let mut corrections = None;
    let one = paths.len() == 1;
    for p in paths {
        if !p.is_absolute() {
            continue;
        }
        if folder || p.is_dir() {
            scan(db, &p, None, &mut warnings)?;
        } else if video(&p) && p.is_file() {
            let id = add_file(db, &p, None, &mut corrections)?;
            if one {
                opened = Some(id);
            }
        } else {
            warnings.push(format!("No se pudo abrir {}.", filename(&p)));
        }
    }
    let mut res = snapshot(db)?;
    res.warnings = warnings;
    res.opened = opened;
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{progress, store::memory};
    #[test]
    #[ignore = "Mide el reescaneo de 2000 vídeos temporales con la base en memoria"]
    fn measure_rescan() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&dir).unwrap();
        for n in 0..2000 {
            let name = format!("[Grupo] Serie {} S01E{:02} [1080p].mkv", n / 20, n % 20 + 1);
            std::fs::write(dir.join(name), []).unwrap();
        }
        let mut db = memory();
        let refresh = |db: &mut Connection| scan(db, &dir, None, &mut vec![]).unwrap();
        refresh(&mut db);
        let mut times = Vec::new();
        let before = db.total_changes();
        for _ in 0..11 {
            let start = std::time::Instant::now();
            refresh(&mut db);
            times.push(start.elapsed());
        }
        times.sort();
        let writes = (db.total_changes() - before) / times.len() as u64;
        println!(
            "Mediana del reescaneo: {:?}, {writes} filas modificadas",
            times[5]
        );
        assert_eq!(snapshot(&db).unwrap().items.len(), 2000);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    #[ignore = "Mide el coste de reabrir archivos de la biblioteca con y sin alias"]
    fn measure_reopen() {
        let db = memory();
        let path = Path::new("C:/Serie/[Grupo] Serie S01E02 [1080p].mkv");
        let id = upsert(&db, path, None).unwrap();
        for aliases in [0, 1000] {
            for n in 0..aliases {
                db.execute(
                    "INSERT INTO aliases(name,title) VALUES(?1,?2)",
                    params![format!("Alias {n}"), format!("Otra serie {n}")],
                )
                .unwrap();
            }
            let mut before = Vec::new();
            let mut after = Vec::new();
            for _ in 0..11 {
                // Antes cada reapertura cargaba las correcciones y ejecutaba el INSERT ON CONFLICT.
                let start = std::time::Instant::now();
                for _ in 0..100 {
                    let known = Corrections::load(&db).unwrap();
                    assert_eq!(insert(&db, &known, path, None).unwrap(), id);
                }
                before.push(start.elapsed());
                let start = std::time::Instant::now();
                for _ in 0..100 {
                    assert_eq!(upsert(&db, path, None).unwrap(), id);
                }
                after.push(start.elapsed());
            }
            before.sort();
            after.sort();
            println!(
                "Mediana de 100 reaperturas ({aliases} alias): {:?} -> {:?}",
                before[5], after[5]
            );
        }
    }
    #[test]
    fn partial_scan() {
        let db = memory();
        upsert(&db, Path::new("D:/Serie - 01.mkv"), Some(1)).unwrap();
        upsert(&db, Path::new("D:/Serie - 02.mkv"), Some(1)).unwrap();
        let mut found = vec![
            PathBuf::from("d:/serie - 01.MKV"),
            PathBuf::from("D:/Serie - 03.mkv"),
        ];
        let before = db.total_changes();
        changes(&db, 1, &mut found, true).unwrap();
        assert_eq!(found, [PathBuf::from("D:/Serie - 03.mkv")]);
        assert_eq!(db.total_changes(), before);
        assert!(snapshot(&db).unwrap().items.iter().all(|m| !m.missing));
    }
    #[test]
    fn existing_files_keep_their_folder_and_progress() {
        let db = memory();
        let path = Path::new("D:/Serie - 01.mkv");
        let id = upsert(&db, path, None).unwrap();
        progress(&db, id, 42., 240., false).unwrap();
        assert_eq!(upsert(&db, path, Some(3)).unwrap(), id);
        let before = db.total_changes();
        assert_eq!(upsert(&db, path, Some(4)).unwrap(), id);
        assert_eq!(db.total_changes(), before);
        let folder: i64 = db
            .query_row("SELECT folder FROM media WHERE id=?", [id], |r| r.get(0))
            .unwrap();
        assert_eq!(folder, 3);
        absent(&db, id).unwrap();
        assert!(snapshot(&db).unwrap().items[0].missing);
        assert_eq!(upsert(&db, path, None).unwrap(), id);
        let m = &snapshot(&db).unwrap().items[0];
        assert_eq!((m.position, m.missing), (42., false));
    }
    #[test]
    fn moving() {
        let base = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(a.join("T1")).unwrap();
        std::fs::write(a.join("T1/Serie - 01.mkv"), []).unwrap();
        std::fs::write(a.join("Serie - 02.mkv"), []).unwrap();
        let mut db = memory();
        let flat = preview(&a, false).unwrap();
        assert_eq!((flat.series, flat.episodes), (1, 1));
        assert_eq!(preview(&a, true).unwrap().episodes, 2);
        let snap = import(&mut db, vec![a.clone()], true).unwrap();
        let (folder, id) = (snap.folders[0].id, snap.items[0].id);
        progress(&db, id, 42., 240., false).unwrap();
        std::fs::rename(&a, &b).unwrap();
        assert!(absent(&db, id).unwrap().contains("no está disponible"));
        assert!(!snapshot(&db).unwrap().items[0].missing);
        let snap = relocate(&mut db, folder, &b).unwrap();
        assert_eq!((snap.items.len(), snap.folders.len()), (2, 1));
        assert!(snap.folders[0].online && snap.items.iter().all(|m| !m.missing));
        assert_eq!(snap.items[0].position, 42.);
        std::fs::remove_dir_all(base).unwrap();
    }
    #[test]
    fn replacing() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&dir).unwrap();
        let file = |name: &str| std::fs::write(dir.join(name), []).unwrap();
        file("Serie - 01.mkv");
        file("Serie - 02.mkv");
        let mut db = memory();
        let snap = import(&mut db, vec![dir.clone()], true).unwrap();
        let id = snap.items.iter().find(|m| m.episode == 1).unwrap().id;
        progress(&db, id, 42., 240., false).unwrap();
        // Otra versión del mismo episodio conserva el progreso.
        std::fs::remove_file(dir.join("Serie - 01.mkv")).unwrap();
        file("[Grupo] Serie - 01v2 [1080p].mkv");
        let snap = import(&mut db, vec![dir.clone()], true).unwrap();
        assert_eq!(snap.items.len(), 2);
        let m = snap.items.iter().find(|m| m.episode == 1).unwrap();
        assert_eq!((m.id, m.position, m.missing), (id, 42., false));
        assert!(m.path.contains("01v2"));
        // Con dos candidatos no se elige ninguno.
        std::fs::remove_file(dir.join("Serie - 02.mkv")).unwrap();
        file("[A] Serie - 02.mkv");
        file("[B] Serie - 02.mkv");
        let snap = import(&mut db, vec![dir.clone()], true).unwrap();
        assert_eq!(snap.items.iter().filter(|m| m.missing).count(), 1);
        assert_eq!(snap.items.len(), 4);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn standalone() {
        let path = std::env::temp_dir().join(format!("{} S03E09.mkv", uuid::Uuid::new_v4()));
        std::fs::write(&path, []).unwrap();
        let mut db = memory();
        let first = import(&mut db, vec![path.clone()], false).unwrap();
        let id = first.opened.unwrap();
        assert!(first.folders.is_empty());
        assert_eq!(first.items[0].id, id);
        progress(&db, id, 99.8, 100., true).unwrap();
        let before = db.total_changes();
        let fresh = import(&mut db, vec![path.clone()], false).unwrap();
        assert_eq!(db.total_changes(), before);
        assert_eq!(fresh.items.len(), 1);
        assert!(fresh.items[0].watched);
        assert!(fresh.items[0].played > 0);
        assert!(progress(&db, id, f64::NAN, 100., false).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn indexing() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&dir).unwrap();
        let f = dir.join("Serie - 01.mkv");
        std::fs::write(&f, []).unwrap();
        let mut db = memory();
        let load = |db: &mut Connection| import(db, vec![dir.clone()], true).unwrap();
        let id = load(&mut db).items[0].id;
        progress(&db, id, 42., 240., false).unwrap();
        let before = db.total_changes();
        assert_eq!(load(&mut db).items.len(), 1);
        assert_eq!(db.total_changes(), before);
        std::fs::remove_file(&f).unwrap();
        assert!(load(&mut db).items[0].missing);
        assert_eq!(db.total_changes(), before + 1);
        std::fs::write(&f, []).unwrap();
        let back = load(&mut db);
        assert_eq!((back.items[0].id, back.items[0].missing), (id, false));
        std::fs::remove_file(&f).unwrap();
        std::fs::remove_dir(&dir).unwrap();
        let snap = load(&mut db);
        assert!(!snap.folders[0].online);
        assert_eq!(snap.items[0].position, 42.);
    }
}
