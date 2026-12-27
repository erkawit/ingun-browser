//! The engine's own objects for downloads that are under way, to ask how far they are and to stop them.

use crate::platform::Operation;
use std::{cell::{Cell, RefCell}, collections::BTreeMap, path::{Path, PathBuf}};

pub trait Transfer {
    fn url(&self) -> String;
    /// Bytes so far and in all. The second is 0 while the size is unknown.
    fn bytes(&self) -> (u64, u64);
    fn stop(&self);
    /// The type that the site gave, if the engine tells.
    fn kind(&self) -> String {
        String::new()
    }
    /// How the engine asked for the file, if it tells.
    fn asked(&self) -> Option<Asked> {
        REQUESTS.with_borrow(|r| r.iter().rev().find(|(url, _)| *url == self.url()).map(|(_, a)| a.clone()))
    }
    /// What its file tells. `alone` is for a download whose tab the engine closed, which the engine says nothing more about.
    fn file(&self, _alone: bool) -> Look {
        Look::Busy
    }
}

#[derive(Clone, Default)]
pub struct Asked {
    /// With a form, whose contents only the engine has.
    pub posted: bool,
    pub referrer: String,
}

/// What the file of a download tells about it.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Busy,
    /// Nobody writes to it, but it is not all there.
    Broken,
    /// All there, but the engine may still hold it back.
    Whole,
}

thread_local! {
    /// The latest requests that may become downloads, for engines whose downloads do not tell this themselves.
    static REQUESTS: RefCell<Vec<(String, Asked)>> = const { RefCell::new(Vec::new()) };
    /// The number is 0 until the app has heard of the download.
    static RUNNING: RefCell<Vec<(u64, Operation)>> = const { RefCell::new(Vec::new()) };
}

/// Tells the engine where a download goes, or without a path that it is not wanted.
pub type Answer = Box<dyn FnOnce(Option<&Path>)>;

thread_local! {
    static ASK: Cell<bool> = const { Cell::new(false) };
    /// Downloads that wait for the user to choose a place, by address.
    static WAITING: RefCell<Vec<(String, Answer)>> = const { RefCell::new(Vec::new()) };
    /// Downloads that the engine reported a second time, by address.
    static AGAIN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Where each running download goes.
    static PLACES: RefCell<BTreeMap<u64, PathBuf>> = const { RefCell::new(BTreeMap::new()) };
    /// Names that the engine may delete when it ends.
    static AVOID: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
}

pub fn ask(on: bool) {
    ASK.set(on);
}

/// The development build for Linux always saves to the download folder.
pub fn asking() -> bool {
    ASK.get() && !cfg!(target_os = "linux")
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
pub fn wait(url: String, answer: Answer) {
    WAITING.with_borrow_mut(|w| w.push((url, answer)));
}

pub fn waiting(url: &str) -> Option<Answer> {
    WAITING.with_borrow_mut(|w| w.iter().position(|(u, _)| u == url).map(|i| w.remove(i).1))
}

#[cfg(windows)]
pub fn requested(url: String, asked: Asked) {
    REQUESTS.with_borrow_mut(|r| {
        r.retain(|(u, _)| *u != url);
        if r.len() >= 30 {
            r.remove(0);
        }
        r.push((url, asked));
    });
}

/// The type of a download and how the engine asked for it.
pub fn facts(id: u64) -> Option<(String, Asked)> {
    RUNNING.with_borrow(|r| r.iter().find(|(i, _)| *i == id).map(|(_, o)| (o.kind(), o.asked().unwrap_or_default())))
}

/// The engine is about to start a download.
pub fn note(operation: Operation) {
    RUNNING.with_borrow_mut(|r| r.push((0, operation)));
}

/// The engine goes on with a download after the connection broke, and reports it like a new one. It stays the same one
/// here, in the same place, which this returns. The first object stays too, because the engine reports the end to it.
#[cfg(windows)]
pub fn go_on(url: &str) -> Option<PathBuf> {
    let id = RUNNING.with_borrow(|r| r.iter().find(|(id, o)| *id != 0 && o.url() == url).map(|(id, _)| *id))?;
    let path = PLACES.with_borrow(|p| p.get(&id).cloned())?;
    AGAIN.with_borrow_mut(|a| a.push(url.to_owned()));
    Some(path)
}

/// Whether this report is about a download that only goes on.
pub fn is_again(url: &str) -> bool {
    AGAIN.with_borrow_mut(|a| a.iter().position(|u| u == url).map(|i| a.remove(i))).is_some()
}

/// Gives the oldest download of this address that has no number yet its number.
pub fn claim(id: u64, url: &str) {
    RUNNING.with_borrow_mut(|r| {
        if let Some(entry) = r.iter_mut().find(|(i, o)| *i == 0 && o.url() == url) {
            entry.0 = id;
        }
    });
}

/// Keeps later files from getting this name while the app runs.
pub fn avoid(path: PathBuf) {
    AVOID.with_borrow_mut(|a| a.push(path));
}

pub fn is_avoided(path: &Path) -> bool {
    AVOID.with_borrow(|a| a.iter().any(|p| p == path))
}

pub fn place(id: u64, path: &Path) {
    PLACES.with_borrow_mut(|p| p.insert(id, path.to_owned()));
}

pub fn forget(id: u64) {
    PLACES.with_borrow_mut(|p| p.remove(&id));
    // Dropped outside the borrow, because the engine may answer at once.
    let gone: Vec<_> = RUNNING.with_borrow_mut(|r| r.extract_if(.., |(i, _)| *i == id).collect());
    drop(gone);
}

pub fn bytes(id: u64) -> Option<(u64, u64)> {
    RUNNING.with_borrow(|r| r.iter().find(|(i, _)| *i == id).map(|(_, o)| o.bytes()))
}

pub fn file(id: u64, alone: bool) -> Look {
    RUNNING.with_borrow(|r| r.iter().find(|(i, _)| *i == id).map_or(Look::Busy, |(_, o)| o.file(alone)))
}

pub fn stop(id: u64) {
    let found = RUNNING.with_borrow(|r| r.iter().find(|(i, _)| *i == id).map(|(_, o)| o.clone()));
    if let Some(operation) = found {
        operation.stop();
    }
}
