use std::error::Error;
use std::ffi::{CStr, CString};
use std::fmt::{self, Debug};
use std::io;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::mem::{self, MaybeUninit};
use std::os::fd::{AsFd, BorrowedFd};

use super::system::{metadata_or_error, read_many};
use crate::metadata::check::ReadKind;
use crate::metadata::error_code;
use crate::{BulkReadable, Metadata};

const DEFAULT_CAPACITY: usize = 32 * 1024;
/// The kernel pads each entry of a bulk read to a multiple of this.
const ENTRY_ALIGNMENT: usize = 8;

/// Memory for reading the entries of directories, many at a time.
///
/// `D` is a type declared with [`metadata!`](crate::metadata!).
/// It must declare [`name`](crate::common::name), and only attributes that are allowed in bulk
/// reads.
///
/// The memory is on the heap, and one buffer can be used for any number of directories.
///
/// # Examples
///
/// ```
/// use std::fs::File;
///
/// use mac_stat::{BulkBuffer, metadata};
///
/// metadata! {
///     struct Entry {
///         common { name }
///         file { data_length }
///     }
/// }
///
/// let mut buffer = BulkBuffer::<Entry>::new();
/// let mut total = 0;
/// for path in ["src", "tests"] {
///     let directory = File::open(path)?;
///     let mut entries = buffer.read_directory(&directory);
///     while let Some(batch) = entries.next_batch()? {
///         for entry in batch {
///             let entry = entry?;
///             total += entry.file().and_then(|file| file.data_length()).unwrap_or(0);
///         }
///     }
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
// @spec READ-BULK-001, READ-MEM-001
pub struct BulkBuffer<D: BulkReadable> {
    memory: Box<[MaybeUninit<u8>]>,
    declaration: PhantomData<fn() -> D>,
}

impl<D: BulkReadable> BulkBuffer<D> {
    /// Creates a buffer of 32 KB, without clearing its memory.
    // @spec READ-BULK-006
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    /// Creates a buffer of a number of bytes, without clearing its memory.
    ///
    /// If `capacity` is too small for the largest entry `D` can have, the buffer is made large
    /// enough for one.
    // @spec READ-BULK-007
    pub fn with_capacity(capacity: usize) -> Self {
        let largest_entry = size_of::<D::Largest>().next_multiple_of(ENTRY_ALIGNMENT);
        Self {
            memory: Box::new_uninit_slice(capacity.max(largest_entry)),
            declaration: PhantomData,
        }
    }

    /// Starts reading the entries of an open directory.
    ///
    /// Reading starts from the directory's current position, which is its beginning if it has just
    /// been opened, and moves that position.
    ///
    /// The entry for a symbolic link describes the link itself.
    /// The entry for a mount point describes the directory underneath the mounted volume, unlike a
    /// read of the same path with a [`Buffer`](crate::Buffer).
    // @spec READ-BULK-002, READ-BULK-004, READ-BULK-014, READ-API-002
    pub fn read_directory<'a>(&'a mut self, directory: &'a impl AsFd) -> Entries<'a, D> {
        Entries {
            memory: &mut self.memory,
            directory: directory.as_fd(),
            declaration: PhantomData,
        }
    }
}

impl<D: BulkReadable> Default for BulkBuffer<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D: BulkReadable> Debug for BulkBuffer<D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BulkBuffer")
            .field("capacity", &self.memory.len())
            .finish_non_exhaustive()
    }
}

/// The entries of a directory, read in batches.
///
/// This is created by [`BulkBuffer::read_directory`](crate::BulkBuffer::read_directory).
/// The entries are in the filesystem's order, and do not include `.` and `..`.
pub struct Entries<'a, D: BulkReadable> {
    memory: &'a mut [MaybeUninit<u8>],
    directory: BorrowedFd<'a>,
    declaration: PhantomData<fn() -> D>,
}

impl<D: BulkReadable> Entries<'_, D> {
    /// Reads as many of the remaining entries as fit in the buffer.
    ///
    /// Returns [`None`] when there are no more.
    ///
    /// Dropping a batch before its end skips the rest of its entries.
    ///
    /// # Errors
    ///
    /// Returns the system's error if the directory cannot be read.
    /// Calling this again tries again from the same position.
    // @spec READ-BULK-003, READ-BULK-013, READ-BULK-015, READ-MEM-003
    pub fn next_batch(&mut self) -> io::Result<Option<Batch<'_, D>>> {
        let remaining = read_many::<D>(self.directory, self.memory)?;
        if remaining == 0 {
            return Ok(None);
        }
        // SAFETY: this is what `read_many` provides.
        Ok(Some(unsafe { Batch::new(self.memory, remaining) }))
    }
}

impl<D: BulkReadable> Debug for Entries<'_, D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entries")
            .field("directory", &self.directory)
            .finish_non_exhaustive()
    }
}

/// Some of the entries of a directory.
///
/// An item is an error if the system could not read that entry, which does not affect the others.
///
/// The entries can be kept until the next batch is requested.
// @spec READ-BULK-005
pub struct Batch<'a, D: BulkReadable> {
    memory: &'a mut [MaybeUninit<u8>],
    remaining: u32,
    declaration: PhantomData<fn() -> D>,
}

impl<'a, D: BulkReadable> Batch<'a, D> {
    /// # Safety
    ///
    /// `memory` must start with `remaining` consecutive entries, each beginning with its length in
    /// 4 bytes and initialized for that length.
    /// An entry whose length is less than 4 or extends past the end of `memory` must be initialized
    /// only for its first 4 bytes, and what follows it may be anything.
    unsafe fn new(memory: &'a mut [MaybeUninit<u8>], remaining: u32) -> Self {
        Self {
            memory,
            remaining,
            declaration: PhantomData,
        }
    }

    /// Returns the bytes of the next entry, or [`None`] if its length is impossible.
    // @spec READ-MEM-002
    fn next_bytes(&mut self) -> Option<&'a mut [u8]> {
        let memory = mem::take(&mut self.memory);
        // SAFETY: there is another entry, so its length is initialized.
        let length = memory
            .first_chunk::<4>()?
            .map(|byte| unsafe { byte.assume_init() });
        let length = usize::try_from(u32::from_ne_bytes(length)).ok()?;
        if length < 4 {
            return None;
        }
        let (entry, rest) = memory.split_at_mut_checked(length)?;
        self.memory = rest;
        // SAFETY: an entry is initialized for its length, which lies within the memory.
        Some(unsafe { entry.assume_init_mut() })
    }
}

impl<'a, D: BulkReadable + 'a> Iterator for Batch<'a, D> {
    type Item = Result<Metadata<'a, D>, EntryError>;

    // @spec READ-BULK-008, READ-BULK-009, READ-BULK-010
    fn next(&mut self) -> Option<Self::Item> {
        self.remaining = self.remaining.checked_sub(1)?;
        let Some(bytes) = self.next_bytes() else {
            self.remaining = 0;
            return Some(Err(EntryError {
                name: None,
                error: io::ErrorKind::InvalidData.into(),
            }));
        };
        let entry = match metadata_or_error::<D>(bytes, ReadKind::Bulk) {
            Ok(entry) => entry,
            Err(error) => return Some(Err(EntryError { name: None, error })),
        };
        match error_code(entry) {
            None | Some(0) => Some(Ok(entry)),
            Some(code) => Some(Err(EntryError {
                name: entry.name().map(CStr::to_owned),
                error: io::Error::from_raw_os_error(code.cast_signed()),
            })),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // A malformed entry ends the batch early.
        (0, usize::try_from(self.remaining).ok())
    }
}

impl<'a, D: BulkReadable + 'a> FusedIterator for Batch<'a, D> {}

impl<D: BulkReadable> Debug for Batch<'_, D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Batch")
            .field("remaining", &self.remaining)
            .finish_non_exhaustive()
    }
}

/// Returns a batch of the entries in `bytes`.
#[cfg(test)]
pub(super) fn batch<D: BulkReadable>(bytes: &mut [u8], count: u32) -> Batch<'_, D> {
    // SAFETY: a `MaybeUninit<u8>` has the layout of a `u8`, and a batch writes only initialized
    // bytes, so `bytes` stays initialized.
    let memory = unsafe {
        std::slice::from_raw_parts_mut(bytes.as_mut_ptr().cast::<MaybeUninit<u8>>(), bytes.len())
    };
    // SAFETY: all of the memory is initialized.
    unsafe { Batch::new(memory, count) }
}

/// An entry of a directory that could not be read.
///
/// It converts to an [`io::Error`], which keeps the system's error but not the entry's name.
// @spec READ-BULK-011, READ-BULK-012
#[derive(Debug)]
pub struct EntryError {
    name: Option<CString>,
    error: io::Error,
}

impl EntryError {
    /// Returns the entry's name.
    ///
    /// Returns [`None`] if the system returned something this library does not expect, so that not
    /// even the name could be read.
    pub fn name(&self) -> Option<&CStr> {
        self.name.as_deref()
    }

    /// Returns the reason the entry could not be read.
    pub fn error(&self) -> &io::Error {
        &self.error
    }
}

impl fmt::Display for EntryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { name, error } = self;
        match name {
            Some(name) => write!(f, "{}: {error}", name.to_string_lossy()),
            None => write!(f, "an entry could not be read: {error}"),
        }
    }
}

impl Error for EntryError {}

impl From<EntryError> for io::Error {
    fn from(EntryError { name: _, error }: EntryError) -> Self {
        error
    }
}
