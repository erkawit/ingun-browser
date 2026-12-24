//! The engine's own objects for downloads that are under way, to ask how far they are and to stop them.

use crate::platform::Operation;
use std::{cell::{Cell, RefCell}, path::Path};

pub trait Transfer {
    fn url(&self) -> String;
    /// Bytes so far and in all. The second is 0 while the size is unknown.
    fn bytes(&self) -> (u64, u64);
    fn stop(&self);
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

/// Gives the oldest download of this address that has no number yet its number.
pub fn claim(id: u64, url: &str) {
    RUNNING.with_borrow_mut(|r| {
        if let Some(entry) = r.iter_mut().find(|(i, o)| *i == 0 && o.url() == url) {
            entry.0 = id;
        }
    });
}

pub fn forget(id: u64) {
    // Dropped outside the borrow, because the engine may answer at once.
    let gone: Vec<_> = RUNNING.with_borrow_mut(|r| r.extract_if(.., |(i, _)| *i == id).collect());
    drop(gone);
}

pub fn bytes(id: u64) -> Option<(u64, u64)> {
    RUNNING.with_borrow(|r| r.iter().find(|(i, _)| *i == id).map(|(_, o)| o.bytes()))
}

pub fn stop(id: u64) {
    let found = RUNNING.with_borrow(|r| r.iter().find(|(i, _)| *i == id).map(|(_, o)| o.clone()));
    if let Some(operation) = found {
        operation.stop();
    }
}
