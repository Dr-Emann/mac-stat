use std::ffi::CStr;
use std::fmt::{self, Debug};
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::slice;

use super::system::{Links, Target, metadata_or_error, read_one};
use crate::Metadata;
use crate::catalogue::constants::{ENAMETOOLONG, LONGEST_PATH};
use crate::metadata::check::ReadKind;
use crate::metadata::declaration::Declaration;

/// Memory for reading one file, directory, or volume at a time.
///
/// `D` is a type declared with [`metadata!`](crate::metadata!).
/// The buffer is large enough for any result, usually a little over 1 KB, and holds it directly
/// rather than on the heap.
///
/// Each read overwrites the last, so one buffer can be used for any number of reads.
/// If `D` describes volumes, every method reads the volume that contains the object it is given.
///
/// # Errors
///
/// The methods return the system's error if the object cannot be read.
/// They also fail if the system returns something this library does not expect, with an error of
/// kind [`InvalidData`](io::ErrorKind::InvalidData).
///
/// If `D` declares a path that would be longer than the system's limit of 1024 bytes for the object,
/// the whole read fails with `ENOSPC`.
/// This can happen for [`no_firmlink_path`](crate::extended::no_firmlink_path) alone, which can be
/// longer than the path used to read the object.
///
/// # Examples
///
/// ```
/// use mac_stat::{Buffer, metadata};
///
/// metadata! {
///     struct Entry {
///         common { name }
///         file { data_length }
///     }
/// }
///
/// let mut buffer = Buffer::<Entry>::new();
/// let entry = buffer.read("Cargo.toml")?;
/// assert_eq!(entry.name(), Some(c"Cargo.toml"));
/// assert!(entry.file().and_then(|file| file.data_length()) > Some(0));
/// # Ok::<(), std::io::Error>(())
/// ```
// @spec READ-SINGLE-007, READ-MEM-001
pub struct Buffer<D: Declaration> {
    memory: MaybeUninit<D::Largest>,
}

impl<D: Declaration> Buffer<D> {
    /// Creates a buffer, without clearing its memory.
    pub const fn new() -> Self {
        Self {
            memory: MaybeUninit::uninit(),
        }
    }

    /// Reads the object at a path.
    ///
    /// If the path ends in a symbolic link, this reads the link's target.
    // @spec READ-SINGLE-001, READ-SINGLE-005, READ-SINGLE-006
    pub fn read(&mut self, path: impl AsRef<Path>) -> io::Result<Metadata<'_, D>> {
        self.read_path(None, path.as_ref(), Links::Follow)
    }

    /// Reads the object at a path.
    ///
    /// If the path ends in a symbolic link, this reads the link itself.
    // @spec READ-SINGLE-002, READ-SINGLE-005, READ-SINGLE-006
    pub fn read_symlink(&mut self, path: impl AsRef<Path>) -> io::Result<Metadata<'_, D>> {
        self.read_path(None, path.as_ref(), Links::Read)
    }

    /// Reads the object at a path relative to an open directory.
    ///
    /// If the path ends in a symbolic link, this reads the link's target.
    // @spec READ-SINGLE-003, READ-SINGLE-005, READ-SINGLE-006
    pub fn read_at(
        &mut self,
        directory: impl AsFd,
        path: impl AsRef<Path>,
    ) -> io::Result<Metadata<'_, D>> {
        self.read_path(Some(directory.as_fd()), path.as_ref(), Links::Follow)
    }

    /// Reads the object at a path relative to an open directory.
    ///
    /// If the path ends in a symbolic link, this reads the link itself.
    // @spec READ-SINGLE-003, READ-SINGLE-005, READ-SINGLE-006
    pub fn read_symlink_at(
        &mut self,
        directory: impl AsFd,
        path: impl AsRef<Path>,
    ) -> io::Result<Metadata<'_, D>> {
        self.read_path(Some(directory.as_fd()), path.as_ref(), Links::Read)
    }

    /// Reads an open file or directory.
    // @spec READ-SINGLE-004, READ-SINGLE-005, READ-SINGLE-006
    pub fn read_file(&mut self, file: impl AsFd) -> io::Result<Metadata<'_, D>> {
        self.read_target(Target::File(file.as_fd()))
    }

    // @spec READ-ERR-002, READ-ERR-003
    fn read_path(
        &mut self,
        directory: Option<BorrowedFd<'_>>,
        path: &Path,
        links: Links,
    ) -> io::Result<Metadata<'_, D>> {
        let path = path.as_os_str().as_bytes();
        if path.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the path contains a NUL",
            ));
        }
        let mut with_nul = [0; LONGEST_PATH];
        let Some((start, _nul)) = with_nul
            .get_mut(..=path.len())
            .and_then(|with_nul| with_nul.split_at_mut_checked(path.len()))
        else {
            return Err(io::Error::from_raw_os_error(ENAMETOOLONG));
        };
        start.copy_from_slice(path);
        let Ok(path) = CStr::from_bytes_until_nul(&with_nul) else {
            return Err(io::Error::from_raw_os_error(ENAMETOOLONG));
        };
        self.read_target(Target::Path {
            directory,
            path,
            links,
        })
    }

    // @spec READ-MEM-003
    fn read_target(&mut self, target: Target<'_>) -> io::Result<Metadata<'_, D>> {
        // SAFETY: the memory is valid for its own size, and `MaybeUninit<u8>` allows any bytes and
        // any alignment.
        let memory = unsafe {
            slice::from_raw_parts_mut(
                self.memory.as_mut_ptr().cast::<MaybeUninit<u8>>(),
                size_of::<D::Largest>(),
            )
        };
        metadata_or_error(read_one::<D>(target, memory)?, ReadKind::Single)
    }
}

impl<D: Declaration> Default for Buffer<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D: Declaration> Debug for Buffer<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Buffer").finish_non_exhaustive()
    }
}
