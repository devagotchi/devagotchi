use super::*;

#[test]
fn only_a_held_file_counts_as_busy() {
    assert!(!held(&io::Error::from(io::ErrorKind::PermissionDenied)));
    assert!(!held(&io::Error::from(io::ErrorKind::NotFound)));
    #[cfg(windows)]
    {
        for code in [32, 33, 303] {
            assert!(held(&io::Error::from_raw_os_error(code)), "{code}");
        }
        // Access denied alone is not proof another program holds the file.
        assert!(!held(&io::Error::from_raw_os_error(5)));
    }
}

/// A step that fails with `code` for its first `failures` calls, then succeeds.
fn flaky(code: i32, failures: usize, calls: &mut usize) -> io::Result<()> {
    *calls += 1;
    if *calls <= failures {
        Err(io::Error::from_raw_os_error(code))
    } else {
        Ok(())
    }
}

#[cfg(windows)]
#[test]
fn a_transient_windows_error_is_tried_again_until_it_clears() {
    let path = Path::new("never-opened");
    for code in TRANSIENT {
        let mut calls = 0;
        retry_after(Op::Replace, path, &[0, 0, 0], || flaky(code, 2, &mut calls)).unwrap();
        assert_eq!(calls, 3, "{code}");
    }
}

#[cfg(windows)]
#[test]
fn the_retries_are_bounded_and_the_last_error_comes_back() {
    let mut calls = 0;
    let error = retry_after(Op::Delete, Path::new("never-opened"), &[0, 0], || {
        flaky(32, usize::MAX, &mut calls)
    })
    .unwrap_err();
    assert_eq!((calls, error.raw_os_error()), (3, Some(32)));
    // A refusal that is not transient is never tried again.
    let mut calls = 0;
    let error = retry_after(Op::Replace, Path::new("never-opened"), &[0, 0], || {
        flaky(2, usize::MAX, &mut calls)
    })
    .unwrap_err();
    assert_eq!((calls, error.raw_os_error()), (1, Some(2)));
    // The whole budget stays well under the broker's wait for the mutation gate (3 s) and
    // the file IO deadline.
    let budget: u64 = DELAYS_MS.iter().sum();
    assert!(budget < 1000 && budget < super::super::checksum::IO_BUDGET.as_millis() as u64 / 3);
}

#[cfg(not(windows))]
#[test]
fn elsewhere_a_step_runs_once() {
    let mut calls = 0;
    let error = retry(Op::Replace, Path::new("never-opened"), || {
        flaky(16, 1, &mut calls)
    })
    .unwrap_err();
    assert_eq!((calls, error.raw_os_error()), (1, Some(16)));
}

/// Another program's handle, opened the way one that blocks a replace is: sharing reading and
/// writing, not deletion.
#[cfg(windows)]
fn hold(path: &Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0x1 | 0x2)
        .open(path)
        .unwrap()
}

#[cfg(windows)]
#[test]
fn a_rename_onto_a_held_file_lands_once_the_holder_lets_go() {
    let directory = tempfile::tempdir().unwrap();
    let (source, target) = (directory.path().join("new"), directory.path().join("old"));
    std::fs::write(&source, "new").unwrap();
    std::fs::write(&target, "old").unwrap();
    let holder = hold(&target);
    let release = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(60));
        drop(holder);
    });
    retry(Op::Replace, &target, || std::fs::rename(&source, &target)).unwrap();
    release.join().unwrap();
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");
}

#[cfg(windows)]
#[test]
fn a_file_held_throughout_is_reported_as_held_not_as_denied() {
    let directory = tempfile::tempdir().unwrap();
    let (source, target) = (directory.path().join("new"), directory.path().join("old"));
    std::fs::write(&source, "new").unwrap();
    std::fs::write(&target, "old").unwrap();
    let _holder = hold(&target);
    // std's rename reports access denied here; the probe finds the sharing violation.
    assert_eq!(
        std::fs::rename(&source, &target)
            .unwrap_err()
            .raw_os_error(),
        Some(5)
    );
    let error = retry_after(Op::Replace, &target, &[1, 1], || {
        std::fs::rename(&source, &target)
    })
    .unwrap_err();
    assert_eq!(error.raw_os_error(), Some(32));
    assert!(held(&error));
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "old");
}

#[cfg(windows)]
#[test]
fn a_read_only_file_stays_access_denied() {
    let directory = tempfile::tempdir().unwrap();
    let (source, target) = (directory.path().join("new"), directory.path().join("old"));
    std::fs::write(&source, "new").unwrap();
    std::fs::write(&target, "old").unwrap();
    let mut permissions = std::fs::metadata(&target).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&target, permissions.clone()).unwrap();
    let error = retry_after(Op::Replace, &target, &[1], || {
        std::fs::rename(&source, &target)
    })
    .unwrap_err();
    assert_eq!(error.raw_os_error(), Some(5));
    assert!(!held(&error));
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    std::fs::set_permissions(&target, permissions).unwrap();
}
