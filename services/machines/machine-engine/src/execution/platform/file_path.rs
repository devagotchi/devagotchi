//! Native path of a held file handle. A checked directory must name the directory
//! that was resolved, rather than a replacement reached while opening its ancestors.
use std::fs::File;
use std::io;
use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub(crate) fn opened_path(file: &File) -> io::Result<PathBuf> {
    use std::os::fd::AsRawFd;
    std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd()))
}

/// macOS has no /proc: `fcntl(F_GETPATH)` asks the kernel for the handle's path. It answers
/// the real path, the form `realpath` (and so `canonicalize`) gives: `/private/var/...` for a
/// file reached through `/var`, `/private/tmp/...` through `/tmp`. On a case-insensitive APFS
/// volume (the default) a name that differs only in case opens the same file, and the path
/// answered carries the name the kernel holds for it, the file's own case: compared with a path
/// that is not canonical, such a name is refused as a changed file rather than followed. A
/// file with several hard links may be named by another of them, and is refused the same way.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub(crate) fn opened_path(file: &File) -> io::Result<PathBuf> {
    use std::ffi::{CStr, OsStr};
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStrExt;
    let mut buffer = [0 as libc::c_char; libc::MAXPATHLEN as usize];
    // SAFETY: F_GETPATH writes at most MAXPATHLEN bytes, the terminating NUL included, into
    // the buffer, which is that long; `file` owns the descriptor for the call.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETPATH, buffer.as_mut_ptr()) } == -1 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: fcntl succeeded, so the buffer holds a NUL-terminated path.
    let path = unsafe { CStr::from_ptr(buffer.as_ptr()) };
    Ok(PathBuf::from(OsStr::from_bytes(path.to_bytes())))
}

#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) fn opened_path(file: &File) -> io::Result<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::{ffi::OsStringExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW;
    let mut buffer = vec![0u16; 512];
    loop {
        // SAFETY: file owns a live handle; buffer has the writable length supplied.
        let length = unsafe {
            GetFinalPathNameByHandleW(
                file.as_raw_handle(),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                0,
            )
        };
        if length == 0 {
            return Err(io::Error::last_os_error());
        }
        if (length as usize) < buffer.len() {
            let path = PathBuf::from(OsString::from_wide(&buffer[..length as usize]));
            return Ok(dunce::simplified(&path).to_path_buf());
        }
        if length > 32768 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "handle path exceeds platform bound",
            ));
        }
        buffer.resize(length as usize + 1, 0);
    }
}
