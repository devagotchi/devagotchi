//! Native ownership of one root's process tree: the root's inherited process group on Linux
//! and macOS (their POSIX core in `posix/`, each system's way of waiting and looking in
//! `linux.rs` and `macos/`), or a Windows Job Object. Each provider implements the same
//! `OwnedTree` API and the detail text recorded on its operations. `bounded` runs one child
//! under a memory cap and a deadline, on all three. `shells` is each OS's table of the shells a
//! command line runs in.

pub(crate) mod bounded;
pub(crate) mod file_identity;
pub(crate) mod file_path;
pub(crate) mod git_bash;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod posix;
pub(crate) mod shells;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::*;
#[cfg(target_os = "macos")]
pub(crate) use macos::*;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) use posix::*;
#[cfg(windows)]
pub(crate) use windows::*;
