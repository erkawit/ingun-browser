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
pub use windows_pdf::{Job, PRINT_MESSAGE, PRINT_SCRIPT, Page, Shown, drop_rights, print_frame, print_in_viewer, print_viewer, take_filled, take_pdf};
#[cfg(all(windows, feature = "testing"))]
pub use windows_pdf::ask_viewer;
#[cfg(windows)]
pub use windows_print::{OWN_PRINT, make_pdf, print, print_dialog, printer, printers};
