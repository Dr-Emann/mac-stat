//! The object that a system call reads or changes.

use std::ffi::CStr;
use std::io;
use std::os::fd::BorrowedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::catalogue::constants::{ENAMETOOLONG, LONGEST_PATH};

/// Whether a path that ends in a symbolic link stands for the link or its target.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Links {
    Follow,
    Itself,
}

/// The object to read or change.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Target<'a> {
    Path {
        /// The directory a relative path starts from, or [`None`] for the working directory.
        directory: Option<BorrowedFd<'a>>,
        path: &'a CStr,
        links: Links,
    },
    File(BorrowedFd<'a>),
}

/// Calls `action` with the object at a path.
// @spec READ-ERR-002, READ-ERR-003, WRITE-ERR-002
pub(crate) fn with_path<R>(
    directory: Option<BorrowedFd<'_>>,
    path: &Path,
    links: Links,
    action: impl FnOnce(Target<'_>) -> io::Result<R>,
) -> io::Result<R> {
    let path = path.as_os_str().as_bytes();
    if path.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the path contains a NUL",
        ));
    }
    let mut with_nul = [0; LONGEST_PATH];
    let Some((start, _)) = with_nul.split_at_mut_checked(path.len()) else {
        return Err(io::Error::from_raw_os_error(ENAMETOOLONG));
    };
    start.copy_from_slice(path);
    // A path that fills the array leaves no room for the NUL.
    let Ok(path) = CStr::from_bytes_until_nul(&with_nul) else {
        return Err(io::Error::from_raw_os_error(ENAMETOOLONG));
    };
    action(Target::Path {
        directory,
        path,
        links,
    })
}
