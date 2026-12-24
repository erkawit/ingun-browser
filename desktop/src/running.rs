//! The engine's own objects for downloads that are under way, to ask how far they are and to stop them.

use crate::platform::Operation;
use std::cell::RefCell;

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
