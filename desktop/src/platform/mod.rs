//! What `wry` does not cover, behind one set of functions per system.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_pdf;
#[cfg(windows)]
mod windows_print;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(windows)]
pub use windows::*;
#[cfg(windows)]
pub use windows_pdf::{Job, drop_rights, take_filled, take_pdf};
#[cfg(windows)]
pub use windows_print::{OWN_PRINT, make_pdf, print, print_dialog, printer, printers};
