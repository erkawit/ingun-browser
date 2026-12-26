//! The engine's own objects for downloads that are under way, to ask how far they are and to stop them.

use crate::platform::Operation;
use std::{cell::{Cell, RefCell}, collections::BTreeMap, path::{Path, PathBuf}};

pub trait Transfer {
    fn url(&self) -> String;
    /// Bytes so far and in all. The second is 0 while the size is unknown.
    fn bytes(&self) -> (u64, u64);
    fn stop(&self);
    /// How it ended, from the file it writes, or nothing while it is still written to. This is for downloads
    /// whose tab the engine closed, because the engine says nothing more about them.
    fn ended(&self) -> Option<bool> {
        None
    }
}

thread_local! {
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

/// The engine is about to start a download.
pub fn note(operation: Operation) {
    RUNNING.with_borrow_mut(|r| r.push((0, operation)));
}

/// The engine goes on with a download after the connection broke, and reports it like a new one. It stays the same one
/// here, in the same place, which this returns.
#[cfg(windows)]
pub fn go_on(url: &str, operation: &Operation) -> Option<PathBuf> {
    let path = RUNNING.with_borrow_mut(|r| {
        let entry = r.iter_mut().find(|(id, o)| *id != 0 && o.url() == url)?;
        entry.1 = operation.clone();
        PLACES.with_borrow(|p| p.get(&entry.0).cloned())
    })?;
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

pub fn ended(id: u64) -> Option<bool> {
    RUNNING.with_borrow(|r| r.iter().find(|(i, _)| *i == id).and_then(|(_, o)| o.ended()))
}

pub fn stop(id: u64) {
    let found = RUNNING.with_borrow(|r| r.iter().find(|(i, _)| *i == id).map(|(_, o)| o.clone()));
    if let Some(operation) = found {
        operation.stop();
    }
}
