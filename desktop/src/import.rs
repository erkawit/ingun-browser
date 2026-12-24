//! Bookmarks and history from the other browsers on this computer.
//!
//! Their password stores are locked to them on purpose, so passwords come through the file that each
//! browser can export; see `vault::read_csv`.

use crate::{address, store::{Bookmark, Visit}};
use serde::Serialize;
use serde_json::Value;
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    fs,
    path::{Path, PathBuf},
    ptr,
    sync::atomic::{AtomicU32, Ordering},
};

const HISTORY: usize = 5000;

#[derive(Clone, Copy, PartialEq)]
enum Family {
    Chromium,
    Firefox,
}

#[derive(Serialize)]
pub struct Source {
    pub name: String,
    #[serde(skip)]
    family: Family,
    #[serde(skip)]
    folder: PathBuf,
}

#[derive(Default)]
pub struct Found {
    pub bookmarks: Vec<Bookmark>,
    /// From oldest to newest.
    pub history: Vec<Visit>,
}

fn roots() -> Vec<(&'static str, Family, PathBuf)> {
    let (local, config) = (dirs::data_local_dir().unwrap_or_default(), dirs::config_dir().unwrap_or_default());
    let home = dirs::home_dir().unwrap_or_default();
    use Family::{Chromium as C, Firefox as F};
    if cfg!(windows) {
        vec![
            ("Chrome", C, local.join(r"Google\Chrome\User Data")),
            ("Edge", C, local.join(r"Microsoft\Edge\User Data")),
            ("Brave", C, local.join(r"BraveSoftware\Brave-Browser\User Data")),
            ("Vivaldi", C, local.join(r"Vivaldi\User Data")),
            ("Opera", C, config.join(r"Opera Software\Opera Stable")),
            ("Firefox", F, config.join(r"Mozilla\Firefox\Profiles")),
        ]
    } else if cfg!(target_os = "macos") {
        vec![
            ("Chrome", C, config.join("Google/Chrome")),
            ("Edge", C, config.join("Microsoft Edge")),
            ("Brave", C, config.join("BraveSoftware/Brave-Browser")),
            ("Vivaldi", C, config.join("Vivaldi")),
            ("Opera", C, config.join("com.operasoftware.Opera")),
            ("Firefox", F, config.join("Firefox/Profiles")),
        ]
    } else {
        vec![("Chrome", C, config.join("google-chrome")), ("Chromium", C, config.join("chromium")), ("Firefox", F, home.join(".mozilla/firefox"))]
    }
}

/// The profiles that hold something to import.
pub fn sources() -> Vec<Source> {
    roots().into_iter().flat_map(|(name, family, root)| profiles(name, family, &root)).collect()
}

fn profiles(name: &str, family: Family, root: &Path) -> Vec<Source> {
    let mut folders: Vec<PathBuf> = fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).chain([root.to_owned()]).collect();
    folders.sort();
    folders.retain(|f| match family {
        Family::Chromium => f.join("Bookmarks").is_file() || f.join("History").is_file(),
        Family::Firefox => f.join("places.sqlite").is_file(),
    });
    let names: Value = fs::read(root.join("Local State")).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    let many = folders.len() > 1;
    folders
        .into_iter()
        .map(|folder| {
            let id = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let profile = names["profile"]["info_cache"][&id]["name"].as_str().map_or(id, str::to_owned);
            Source { name: if many { format!("{name} ({profile})") } else { name.into() }, family, folder }
        })
        .collect()
}

pub fn read(source: &Source) -> Found {
    let mut found = Found::default();
    match source.family {
        Family::Chromium => {
            let text = fs::read(source.folder.join("Bookmarks")).unwrap_or_default();
            let tree: Value = serde_json::from_slice(&text).unwrap_or_default();
            for root in ["bookmark_bar", "other", "synced"] {
                chromium_bookmarks(&tree["roots"][root], &mut found.bookmarks);
            }
            // Chromium counts microseconds from 1601.
            found.history = visits(
                &source.folder.join("History"),
                "SELECT url, title, visit_count, last_visit_time/1000000-11644473600 FROM urls WHERE hidden=0 ORDER BY last_visit_time DESC LIMIT ?1",
            );
        }
        Family::Firefox => {
            let places = source.folder.join("places.sqlite");
            let rows = query(
                &places,
                "SELECT p.url, coalesce(b.title, p.title), 0, 0 FROM moz_bookmarks b JOIN moz_places p ON p.id=b.fk WHERE b.type=1 AND p.url LIKE 'http%' ORDER BY b.parent, b.position LIMIT ?1",
            );
            found.bookmarks = rows.into_iter().map(|(url, title, ..)| Bookmark { url, title }).collect();
            found.history = visits(
                &places,
                "SELECT url, title, visit_count, last_visit_date/1000000 FROM moz_places WHERE hidden=0 AND visit_count>0 AND last_visit_date IS NOT NULL ORDER BY last_visit_date DESC LIMIT ?1",
            );
        }
    }
    found.bookmarks.retain(|b| address::is_web(&b.url));
    found
}

fn chromium_bookmarks(node: &Value, list: &mut Vec<Bookmark>) {
    if let (Some("url"), Some(url)) = (node["type"].as_str(), node["url"].as_str()) {
        list.push(Bookmark { url: url.into(), title: node["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(url).into() });
    }
    for child in node["children"].as_array().into_iter().flatten() {
        chromium_bookmarks(child, list);
    }
}

fn visits(file: &Path, sql: &str) -> Vec<Visit> {
    let mut list: Vec<Visit> = query(file, sql)
        .into_iter()
        .filter(|(url, ..)| address::is_web(url))
        .map(|(url, title, visits, last)| Visit { url, title, visits: visits.clamp(1, i64::from(u32::MAX)) as u32, last: last.max(0) as u64 })
        .collect();
    list.reverse();
    list
}

// Windows, macOS and Linux all come with SQLite, so the app does not need its own copy.
#[cfg_attr(windows, link(name = "winsqlite3"))]
#[cfg_attr(not(windows), link(name = "sqlite3"))]
unsafe extern "C" {
    fn sqlite3_open_v2(name: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_prepare_v2(db: *mut c_void, sql: *const c_char, length: c_int, statement: *mut *mut c_void, rest: *mut *const c_char) -> c_int;
    fn sqlite3_bind_int64(statement: *mut c_void, index: c_int, value: i64) -> c_int;
    fn sqlite3_step(statement: *mut c_void) -> c_int;
    fn sqlite3_column_text(statement: *mut c_void, column: c_int) -> *const c_char;
    fn sqlite3_column_int64(statement: *mut c_void, column: c_int) -> i64;
    fn sqlite3_finalize(statement: *mut c_void) -> c_int;
}

/// Runs a query with two text and two number columns. The other browser may be running and hold
/// its file, so this reads a copy and removes it again.
fn query(file: &Path, sql: &str) -> Vec<(String, String, i64, i64)> {
    static COPIES: AtomicU32 = AtomicU32::new(0);
    let copy = std::env::temp_dir().join(format!("ingun-import-{}-{}", std::process::id(), COPIES.fetch_add(1, Ordering::Relaxed)));
    let _ = fs::remove_dir_all(&copy);
    let made = fs::create_dir_all(&copy).and_then(|()| fs::copy(file, copy.join("db")));
    let _ = fs::copy(format!("{}-wal", file.display()), copy.join("db-wal"));
    let rows = match made {
        Ok(_) => rows(&copy.join("db"), sql),
        Err(e) => {
            eprintln!("could not read {}: {e}", file.display());
            Vec::new()
        }
    };
    let _ = fs::remove_dir_all(&copy);
    rows
}

fn rows(file: &Path, sql: &str) -> Vec<(String, String, i64, i64)> {
    const READ_WRITE: c_int = 2;
    const ROW: c_int = 100;
    let mut list = Vec::new();
    let (Ok(name), Ok(sql)) = (CString::new(file.to_string_lossy().as_bytes()), CString::new(sql)) else { return list };
    let (mut db, mut statement) = (ptr::null_mut(), ptr::null_mut());
    // SAFETY: plain use of the C interface. Everything opened here is closed here, and column text is
    // copied before the next step.
    unsafe {
        let text = |statement, column| {
            let start = sqlite3_column_text(statement, column);
            if start.is_null() { String::new() } else { CStr::from_ptr(start).to_string_lossy().into_owned() }
        };
        if sqlite3_open_v2(name.as_ptr(), &mut db, READ_WRITE, ptr::null()) == 0
            && sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut statement, ptr::null_mut()) == 0
        {
            sqlite3_bind_int64(statement, 1, HISTORY as i64);
            while sqlite3_step(statement) == ROW {
                list.push((text(statement, 0), text(statement, 1), sqlite3_column_int64(statement, 2), sqlite3_column_int64(statement, 3)));
            }
        }
        sqlite3_finalize(statement);
        sqlite3_close(db);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ingun-import-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Default")).unwrap();
        dir
    }

    /// Python makes the database, because the app itself only reads.
    fn database(file: &Path, sql: &str) {
        let python = if cfg!(windows) { "python" } else { "python3" };
        let script = "import sqlite3,sys;d=sqlite3.connect(sys.argv[1]);d.executescript(sys.argv[2]);d.close()";
        assert!(Command::new(python).args(["-c", script]).arg(file).arg(sql).status().unwrap().success());
    }

    #[test]
    fn chrome_profile() {
        let root = folder("chrome");
        let bookmarks = r#"{"roots":{"bookmark_bar":{"type":"folder","children":[{"type":"url","name":"แมว","url":"https://cat.example/"},
            {"type":"folder","children":[{"type":"url","name":"","url":"https://deep.example/"}]},{"type":"url","name":"x","url":"javascript:alert(1)"}]}}}"#;
        fs::write(root.join("Default/Bookmarks"), bookmarks).unwrap();
        fs::write(root.join("Local State"), r#"{"profile":{"info_cache":{"Default":{"name":"บ้าน"}}}}"#).unwrap();
        database(
            &root.join("Default/History"),
            "CREATE TABLE urls(url,title,visit_count,last_visit_time,hidden);
             INSERT INTO urls VALUES('https://new.example/','ใหม่',3,13400000000000000,0),('https://old.example/','Old',1,13300000000000000,0),('chrome://settings','s',1,13300000000000000,0)",
        );
        let sources = profiles("Chrome", Family::Chromium, &root);
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].name, "Chrome");
        let found = read(&sources[0]);
        assert_eq!(found.bookmarks.iter().map(|b| b.title.as_str()).collect::<Vec<_>>(), ["แมว", "https://deep.example/"]);
        assert_eq!(found.history.iter().map(|v| (v.title.as_str(), v.visits, v.last)).collect::<Vec<_>>(), [("Old", 1, 1655526400), ("ใหม่", 3, 1755526400)]);
    }

    #[test]
    fn firefox_profile() {
        let root = folder("firefox");
        database(
            &root.join("Default/places.sqlite"),
            "CREATE TABLE moz_places(id,url,title,visit_count,last_visit_date,hidden);CREATE TABLE moz_bookmarks(type,fk,title,parent,position);
             INSERT INTO moz_places VALUES(1,'https://fox.example/','Fox',2,1700000000000000,0),(2,'place:sort','x',0,NULL,0);
             INSERT INTO moz_bookmarks VALUES(1,1,'จิ้งจอก',1,0),(1,2,'q',1,1)",
        );
        let found = read(&profiles("Firefox", Family::Firefox, &root)[0]);
        assert_eq!((found.bookmarks.len(), found.bookmarks[0].title.as_str()), (1, "จิ้งจอก"));
        assert_eq!((found.history.len(), found.history[0].last), (1, 1700000000));
    }
}
