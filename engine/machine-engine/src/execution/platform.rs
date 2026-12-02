//! Native ownership of one root's process tree: the root's inherited process group on Linux
//! (its POSIX core in `posix/`, the kernel's way of waiting and looking in `linux.rs`), or a
//! Windows Job Object. Each provider implements the same `OwnedTree` API and the detail text
//! recorded on its operations. `bounded` runs one child under a memory cap and a deadline, on
//! both.

pub(crate) mod bounded;
pub(crate) mod file_identity;
pub(crate) mod file_path;
pub(crate) mod git_bash;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod posix;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::*;
#[cfg(target_os = "linux")]
pub(crate) use posix::*;
#[cfg(windows)]
pub(crate) use windows::*;
