//! IngUn Antivirus as an add-on: its list of dangerous sites, which is newer than the one in this program, its rules for
//! sites that no list knows yet, and its check of finished downloads. The app leaves its address in its folder. Nothing here runs or takes memory between the uses.

use crate::lookalike::Rules;
use serde_json::Value;
use std::{
    cell::RefCell,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
    time::SystemTime,
};

thread_local! {
    /// The rules that were read last, and when their file was written.
    static RULES: RefCell<Option<(SystemTime, Rc<Rules>)>> = RefCell::default();
}

/// Whether the user left it on in the settings.
static ON: AtomicBool = AtomicBool::new(false);

pub fn turn(on: bool) {
    ON.store(on, Relaxed);
}

fn home() -> Option<PathBuf> {
    if cfg!(feature = "testing") {
        return Some(Path::new(&std::env::var_os("INGUN_ADDONS")?).join("antivirus-home"));
    }
    Some(dirs::data_local_dir()?.join("IngUn Antivirus"))
}

/// The folder and the program, if the app is there and neither side turned this off.
fn find() -> Option<(PathBuf, PathBuf)> {
    if !ON.load(Relaxed) {
        return None;
    }
    let home = home()?;
    let about: Value = serde_json::from_slice(&std::fs::read(home.join("app.json")).ok()?).ok()?;
    let program = PathBuf::from(about["path"].as_str()?);
    (about["browser"] != Value::Bool(false) && program.is_file()).then_some((home, program))
}

/// Searches a sorted list on the disk, so that a new one counts at once.
fn has(list: &mut (impl Read + Seek), mark: &[u8; 5]) -> std::io::Result<bool> {
    let (mut low, mut high) = (0, list.seek(SeekFrom::End(0))? / 5);
    while low < high {
        let middle = u64::midpoint(low, high);
        let mut found = [0; 5];
        list.seek(SeekFrom::Start(middle * 5))?;
        list.read_exact(&mut found)?;
        match found.cmp(mark) {
            std::cmp::Ordering::Equal => return Ok(true),
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
        }
    }
    Ok(false)
}

/// Whether one of these hashes, made as for `shared/crime.bin`, is on the list of the app.
pub fn lists(marks: &[[u8; 5]]) -> bool {
    let Some(mut list) = find().and_then(|(home, _)| File::open(home.join("defs/sites.bin")).ok()) else { return false };
    marks.iter().any(|m| has(&mut list, m).unwrap_or(false))
}

/// How the app wants sites to be scanned. A change counts at once, and versions that have no rules give none.
pub fn rules() -> Option<Rc<Rules>> {
    let file = find()?.0.join("web.json");
    let time = file.metadata().ok()?.modified().ok()?;
    RULES.with_borrow_mut(|last| {
        if last.as_ref().is_none_or(|(t, _)| *t != time) {
            *last = Some((time, Rc::new(serde_json::from_slice(&std::fs::read(file).ok()?).ok()?)));
        }
        last.as_ref().map(|(_, rules)| rules.clone())
    })
}

pub fn is_ready() -> bool {
    find().is_some()
}

/// What the app says about a file: "clean", "suspicious NAME", "threat NAME", "taken NAME" when it is in quarantine now,
/// or nothing when it could not look at it. This takes a moment.
pub fn check(file: &Path) -> String {
    let Some((_, program)) = find() else { return String::new() };
    let mut command = Command::new(program);
    command.args(["--check", "--take"]).arg(file).stdin(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // CREATE_NO_WINDOW
    match command.output() {
        Ok(done) => verdict(&done.stdout),
        Err(e) => {
            eprintln!("could not start IngUn Antivirus: {e}");
            String::new()
        }
    }
}

fn verdict(answer: &[u8]) -> String {
    let line = answer.split(|b| *b == b'\n').next().unwrap_or_default();
    let said: Value = serde_json::from_slice(line).unwrap_or_default();
    let name = said["name"].as_str().unwrap_or_default();
    match said["result"].as_str() {
        Some("clean") => "clean".into(),
        Some("threat") if said["taken"] == Value::Bool(true) => format!("taken {name}"),
        Some(level @ ("threat" | "suspicious")) => format!("{level} {name}"),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn finds_every_mark() {
        let marks: Vec<[u8; 5]> = (0..9u8).map(|n| [n, 0, 7, 0, n]).collect();
        for length in 0..marks.len() {
            let mut list = Cursor::new(marks[..length].concat());
            for (i, mark) in marks.iter().enumerate() {
                assert_eq!(has(&mut list, mark).unwrap(), i < length);
            }
            assert!(!has(&mut list, &[3, 0, 7, 0, 4]).unwrap());
        }
    }

    #[test]
    fn reads_answers() {
        assert_eq!(verdict(b"{\"result\":\"clean\"}\n"), "clean");
        assert_eq!(verdict(b"{\"result\":\"threat\",\"name\":\"Win.X\",\"taken\":true}\r\n"), "taken Win.X");
        assert_eq!(verdict(b"{\"result\":\"suspicious\",\"name\":\"DoubleEnding\",\"taken\":false}"), "suspicious DoubleEnding");
        assert_eq!(verdict(b"{\"result\":\"error\"}"), "");
        assert_eq!(verdict(b"no"), "");
    }
}
