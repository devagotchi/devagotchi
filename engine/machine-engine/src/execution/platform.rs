//! Native ownership of one root's process tree: the Linux root's inherited
//! process group, or a Windows Job Object. Each provider implements the same
//! `OwnedTree` API and the detail text recorded on its operations. `bounded` runs one child
//! under a memory cap and a deadline, on both.

pub(crate) mod bounded;
pub(crate) mod file_identity;
pub(crate) mod file_path;
pub(crate) mod git_bash;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(crate) use linux::*;
#[cfg(windows)]
pub(crate) use windows::*;
