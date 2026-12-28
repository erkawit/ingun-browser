//! Hands a job to IngUn Downloader and hears what became of it. The words both sides use are written down in
//! `docs/browser-contract.md` of the ingun-downloader repository.

use serde_json::Value;
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, PoisonError, mpsc},
    time::Duration,
};

/// How long the app may take to say that it is asking the user. The user may take as long as they like.
const PATIENCE: Duration = Duration::from_secs(5);
const LONGEST_JOB: usize = 256 * 1024;

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The app has the file. It may give the browser a token, so that it need not ask again.
    Accepted(Option<String>),
    /// The browser goes on by itself.
    Browser,
    /// The user does not want the file at all.
    Cancelled,
}

/// The process between the browser and the app. Dropping it takes an open question back.
pub struct Messenger(Arc<Mutex<Option<Child>>>);

fn take(child: &Mutex<Option<Child>>) -> Option<Child> {
    child.lock().unwrap_or_else(PoisonError::into_inner).take()
}

fn end(child: &Mutex<Option<Child>>) {
    if let Some(mut child) = take(child) {
        let _ = child.kill();
        let _ = child.wait();
    }
}

impl Drop for Messenger {
    fn drop(&mut self) {
        end(&self.0);
    }
}

/// The program itself, because the answer comes back on its output. macOS knows the app by its bundle.
fn program(app: &Path) -> PathBuf {
    if cfg!(target_os = "macos") { app.join("Contents/MacOS/ingun-downloader") } else { app.into() }
}

/// Nothing secret goes on the command line, which other programs can read.
pub fn give(app: &Path, job: &Value, done: impl FnOnce(Outcome) + Send + 'static) -> Option<Messenger> {
    let mut line = job.to_string();
    line.push('\n');
    if line.len() > LONGEST_JOB {
        return None;
    }
    let program = program(app);
    let mut command = Command::new(&program);
    command.args(["--add", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // CREATE_NO_WINDOW
    let mut child = command.spawn().inspect_err(|e| eprintln!("could not start {}: {e}", program.display())).ok()?;
    let (mut input, output) = (child.stdin.take()?, child.stdout.take()?);
    let child = Arc::new(Mutex::new(Some(child)));
    let (heard, first) = mpsc::channel::<()>();
    let slow = child.clone();
    std::thread::spawn(move || {
        if first.recv_timeout(PATIENCE) == Err(mpsc::RecvTimeoutError::Timeout) {
            end(&slow);
        }
    });
    let ours = child.clone();
    std::thread::spawn(move || {
        let _ = input.write_all(line.as_bytes());
        drop(input);
        let mut lines = BufReader::new(output.take(64 * 1024)).lines().map_while(Result::ok);
        let outcome = loop {
            let Some(said) = lines.next().and_then(|l| serde_json::from_str::<Value>(&l).ok()) else { break None };
            if said["state"] != "asking" {
                break outcome(&said);
            }
            let _ = heard.send(());
        };
        drop(heard);
        let last = if outcome.is_some() { take(&ours) } else { None };
        end(&ours);
        done(outcome.unwrap_or(Outcome::Browser));
        // It ends by itself. Waiting for that keeps no trace of it in the list of processes.
        if let Some(mut child) = last {
            let _ = child.wait();
        }
    });
    Some(Messenger(child))
}

fn outcome(said: &Value) -> Option<Outcome> {
    match said["state"].as_str()? {
        "accepted" => Some(Outcome::Accepted(said["token"].as_str().filter(|t| !t.is_empty() && t.len() <= 1024).map(str::to_owned))),
        "browser" => Some(Outcome::Browser),
        "cancelled" => Some(Outcome::Cancelled),
        _ => None,
    }
}

/// Where the app leaves the wish to become the default. The browser only asks the user because of it.
fn wish() -> Option<PathBuf> {
    let home = if cfg!(feature = "testing") { Path::new(&std::env::var_os("INGUN_ADDONS")?).join("downloader-home") } else { dirs::data_local_dir()?.join("IngUn Downloader") };
    Some(home.join("browser.json"))
}

/// Whether the user pressed the button for that in the app a moment ago. The wish counts once.
pub fn is_wished(now: u64) -> bool {
    let Some(file) = wish() else { return false };
    let Ok(text) = std::fs::read(&file) else { return false };
    let _ = std::fs::remove_file(file);
    let wish: Value = serde_json::from_slice(&text).unwrap_or_default();
    wish["wants"] == "default" && wish["at"].as_u64().is_some_and(|at| now.abs_diff(at) <= 600)
}

/// The address of the page, as an engine tells it to a site: only the origin to other sites, and nothing without encryption
/// after a page with it.
pub fn referrer(page: &str, target: &str) -> String {
    let (Ok(mut page), Ok(target)) = (url::Url::parse(page), url::Url::parse(target)) else { return String::new() };
    if !matches!(page.scheme(), "http" | "https") || page.scheme() == "https" && target.scheme() != "https" {
        return String::new();
    }
    if page.origin() != target.origin() {
        return page.origin().ascii_serialization() + "/";
    }
    page.set_fragment(None);
    let _ = page.set_username("");
    let _ = page.set_password(None);
    page.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_the_last_line() {
        assert_eq!(outcome(&json!({"v": 1, "state": "accepted"})), Some(Outcome::Accepted(None)));
        assert_eq!(outcome(&json!({"v": 1, "state": "accepted", "token": "abc"})), Some(Outcome::Accepted(Some("abc".into()))));
        assert_eq!(outcome(&json!({"v": 1, "state": "accepted", "token": ""})), Some(Outcome::Accepted(None)));
        assert_eq!(outcome(&json!({"state": "browser"})), Some(Outcome::Browser));
        assert_eq!(outcome(&json!({"state": "cancelled"})), Some(Outcome::Cancelled));
        assert_eq!(outcome(&json!({"state": "maybe"})), None);
        assert_eq!(outcome(&json!("accepted")), None);
    }

    #[test]
    fn tells_other_sites_only_the_origin() {
        assert_eq!(referrer("https://a.example/x?y=1#z", "https://a.example/f.zip"), "https://a.example/x?y=1");
        assert_eq!(referrer("https://me:pw@a.example/x", "https://a.example/f.zip"), "https://a.example/x");
        assert_eq!(referrer("https://a.example/x?y=1", "https://cdn.example/f.zip"), "https://a.example/");
        assert_eq!(referrer("https://a.example/x", "http://a.example/f.zip"), "");
        assert_eq!(referrer("ingun:home", "https://a.example/f.zip"), "");
    }

    #[cfg(unix)]
    fn answers(script: &str) -> Outcome {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let app = std::env::temp_dir().join(format!("ingun-handoff-{}-{n}", std::process::id()));
        let file = program(&app);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        // Another process writes it. A program that a test next to this one starts just then would inherit the open
        // file from here, and Linux does not run a file that is open for writing.
        let write = r#"printf '#!/bin/sh\n%s\n' "$1" > "$2" && chmod 755 "$2""#;
        assert!(Command::new("sh").args(["-c", write, "sh", script]).arg(&file).status().unwrap().success());
        let (tx, rx) = mpsc::channel();
        let messenger = give(&app, &json!({"v": 1, "url": "https://a.example/"}), move |o| tx.send(o).unwrap());
        let outcome = rx.recv_timeout(Duration::from_secs(20)).unwrap();
        drop(messenger);
        let _ = std::fs::remove_file(&app);
        let _ = std::fs::remove_dir_all(&app);
        outcome
    }

    #[test]
    #[cfg(unix)]
    fn the_browser_goes_on_unless_the_app_says_otherwise() {
        let asking = r#"echo '{"v":1,"state":"asking"}'"#;
        assert_eq!(answers(&format!(r#"read job; case "$job" in *a.example*) {asking}; echo '{{"state":"accepted"}}';; esac"#)), Outcome::Accepted(None));
        assert_eq!(answers(&format!("cat >/dev/null; {asking}")), Outcome::Browser);
        assert_eq!(answers("cat >/dev/null; echo hello"), Outcome::Browser);
        assert_eq!(answers("exit 1"), Outcome::Browser);
        // It says nothing for too long.
        assert_eq!(answers("exec sleep 60"), Outcome::Browser);
    }
}
