//! Launcher for the untrusted-media parser worker. One public API on two platforms:
//!
//! * Windows: AppContainer with no capabilities plus a Job Object (Phase 01, decisions H7, H11).
//! * Linux: Landlock plus seccomp (Phase 02, decision E5 = B; `linux-sandbox-v1.md` X1 to X8).
//!
//! The worker receives its input only as an inherited read-only descriptor and has no access to
//! the user's files, the Catalog, the object store or the network. This is the only crate of the
//! product that contains `unsafe` code. It reduces the blast radius of a parser flaw; it is not a
//! defence against a kernel exploit or an administrator, and it runs as the same user.
#![allow(unsafe_code)]

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
