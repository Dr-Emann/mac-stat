use std::fmt::{self, Debug};
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::{AsFd, BorrowedFd};
use std::path::Path;
use std::slice;

use super::system::read_one;
use crate::Metadata;
use crate::metadata::check::check;
use crate::metadata::layout::MaxRecordStorage;
use crate::metadata::selection::Selection;
use crate::target::{Links, Target, with_path};

/// Memory for reading one file, directory, or volume at a time.
///
/// `S` is a type declared with [`selection!`](crate::selection!).
/// The buffer is large enough for any result, usually a little over 1 KB, and holds it directly
/// rather than on the heap.
///
/// Each read overwrites the last, so one buffer can be used for any number of reads.
/// Pass it to [`metadata`] or one of the other functions that read a single object.
///
/// # Examples
///
/// ```
/// use mac_stat::{MetadataBuffer, selection};
///
/// selection! {
///     struct ObjectAttrs {
///         common { name }
///         file { data_length }
///     }
/// }
///
/// let mut buffer = MetadataBuffer::<ObjectAttrs>::new();
/// let entry = mac_stat::metadata("Cargo.toml", &mut buffer)?;
/// assert_eq!(entry.name(), Some(c"Cargo.toml"));
/// assert!(entry.file().and_then(|file| file.data_length()) > Some(0));
/// # Ok::<(), std::io::Error>(())
/// ```
// @spec READ-SINGLE-007, READ-MEM-001
pub struct MetadataBuffer<S: Selection> {
    memory: MaybeUninit<MaxRecordStorage<S>>,
}

impl<S: Selection> MetadataBuffer<S> {
    /// Creates a buffer, without clearing its memory.
    pub const fn new() -> Self {
        Self {
            memory: MaybeUninit::uninit(),
        }
    }
}

impl<S: Selection> Default for MetadataBuffer<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: Selection> Debug for MetadataBuffer<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MetadataBuffer").finish_non_exhaustive()
    }
}

/// Reads the attributes of the object at a path.
///
/// If the path ends in a symbolic link, this reads the link's target.
/// If `S` describes volumes, this reads the volume that contains the object.
///
/// # Errors
///
/// Returns the system's error if the object cannot be read.
/// It also fails if the path contains a NUL, with an error of kind
/// [`InvalidInput`](io::ErrorKind::InvalidInput), and if the system returns something this library
/// does not expect, with an error of kind [`InvalidData`](io::ErrorKind::InvalidData).
///
/// If `S` includes a path that would be longer than the system's limit of 1024 bytes for the object,
/// the whole read fails with `ENOSPC`.
/// This can happen for [`no_firmlink_path`](crate::extended::no_firmlink_path) alone, which can be
/// longer than the path used to read the object.
///
/// # Examples
///
/// ```
/// use mac_stat::{MetadataBuffer, selection};
///
/// selection! { struct Size { file { data_length } } }
///
/// let mut buffer = MetadataBuffer::<Size>::new();
/// for path in ["Cargo.toml", "README.md"] {
///     let entry = mac_stat::metadata(path, &mut buffer)?;
///     assert!(entry.file().and_then(|file| file.data_length()) > Some(0));
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
// @spec READ-SINGLE-001, READ-SINGLE-005, READ-SINGLE-006
pub fn metadata<S: Selection>(
    path: impl AsRef<Path>,
    buffer: &mut MetadataBuffer<S>,
) -> io::Result<Metadata<'_, S>> {
    read_path(None, path.as_ref(), Links::Follow, buffer)
}

/// Reads the attributes of the object at a path, without following a symbolic link at its end.
///
/// If the path ends in a symbolic link, this reads the link itself.
/// If `S` describes volumes, this reads the volume that contains the object.
///
/// # Errors
///
/// Fails as [`metadata`] does.
// @spec READ-SINGLE-002, READ-SINGLE-005, READ-SINGLE-006
pub fn symlink_metadata<S: Selection>(
    path: impl AsRef<Path>,
    buffer: &mut MetadataBuffer<S>,
) -> io::Result<Metadata<'_, S>> {
    read_path(None, path.as_ref(), Links::Itself, buffer)
}

/// Reads the attributes of the object at a path relative to an open directory.
///
/// If the path ends in a symbolic link, this reads the link's target.
/// If `S` describes volumes, this reads the volume that contains the object.
///
/// # Errors
///
/// Fails as [`metadata`] does.
// @spec READ-SINGLE-003, READ-SINGLE-005, READ-SINGLE-006
pub fn metadata_at<S: Selection>(
    directory: impl AsFd,
    path: impl AsRef<Path>,
    buffer: &mut MetadataBuffer<S>,
) -> io::Result<Metadata<'_, S>> {
    read_path(
        Some(directory.as_fd()),
        path.as_ref(),
        Links::Follow,
        buffer,
    )
}

/// Reads the attributes of the object at a path relative to an open directory, without following a
/// symbolic link at the end of the path.
///
/// If the path ends in a symbolic link, this reads the link itself.
/// If `S` describes volumes, this reads the volume that contains the object.
///
/// # Errors
///
/// Fails as [`metadata`] does.
// @spec READ-SINGLE-003, READ-SINGLE-005, READ-SINGLE-006
pub fn symlink_metadata_at<S: Selection>(
    directory: impl AsFd,
    path: impl AsRef<Path>,
    buffer: &mut MetadataBuffer<S>,
) -> io::Result<Metadata<'_, S>> {
    read_path(
        Some(directory.as_fd()),
        path.as_ref(),
        Links::Itself,
        buffer,
    )
}

/// Reads the attributes of an open file or directory.
///
/// If `S` describes volumes, this reads the volume that contains the object.
///
/// # Errors
///
/// Fails as [`metadata`] does.
// @spec READ-SINGLE-004, READ-SINGLE-005, READ-SINGLE-006
pub fn metadata_fd<S: Selection>(
    file: impl AsFd,
    buffer: &mut MetadataBuffer<S>,
) -> io::Result<Metadata<'_, S>> {
    read_target(Target::Fd(file.as_fd()), buffer)
}

fn read_path<'b, S: Selection>(
    directory: Option<BorrowedFd<'_>>,
    path: &Path,
    links: Links,
    buffer: &'b mut MetadataBuffer<S>,
) -> io::Result<Metadata<'b, S>> {
    with_path(directory, path, links, |target| read_target(target, buffer))
}

// @spec READ-MEM-003, READ-ERR-004
fn read_target<'b, S: Selection>(
    target: Target<'_>,
    buffer: &'b mut MetadataBuffer<S>,
) -> io::Result<Metadata<'b, S>> {
    // SAFETY: the memory is valid for its own size, and `MaybeUninit<u8>` allows any bytes and any
    // alignment.
    let memory = unsafe {
        slice::from_raw_parts_mut(
            buffer.memory.as_mut_ptr().cast::<MaybeUninit<u8>>(),
            size_of::<MaxRecordStorage<S>>(),
        )
    };
    let bytes = read_one::<S>(target, memory)?;
    Ok(check(bytes)?)
}
