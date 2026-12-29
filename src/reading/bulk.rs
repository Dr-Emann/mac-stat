use std::error::Error;
use std::ffi::{CStr, CString};
use std::fmt::{self, Debug};
use std::io;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::mem::{self, MaybeUninit};
use std::os::fd::{AsFd, BorrowedFd};

use super::system::read_many;
use crate::metadata::check::check;
use crate::metadata::error_code;
use crate::metadata::layout::MaxRecordStorage;
use crate::{BulkReadable, Metadata};

const DEFAULT_CAPACITY: usize = 32 * 1024;
/// The kernel pads each record of a bulk read to a multiple of this.
const RECORD_ALIGNMENT: usize = 8;

/// Memory for reading the entries of directories, many at a time.
///
/// `S` is a type declared with [`selection!`](crate::selection!).
/// It must include [`name`](crate::common::name), and only attributes that are allowed in bulk
/// reads.
///
/// The memory is on the heap, and one buffer can be used for any number of directories.
/// Pass it to [`read_directory`].
///
/// # Examples
///
/// ```
/// use std::fs::File;
///
/// use mac_stat::{BulkBuffer, selection};
///
/// selection! {
///     struct ListingAttrs {
///         common { name }
///         file { data_length }
///     }
/// }
///
/// let mut buffer = BulkBuffer::<ListingAttrs>::new();
/// let mut total = 0;
/// for path in ["src", "tests"] {
///     let directory = File::open(path)?;
///     let mut batches = mac_stat::read_directory(&directory, &mut buffer);
///     while let Some(batch) = batches.next_batch()? {
///         for entry in batch {
///             let entry = entry?;
///             total += entry.file().and_then(|file| file.data_length()).unwrap_or(0);
///         }
///     }
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
// @spec READ-BULK-001, READ-MEM-001
pub struct BulkBuffer<S: BulkReadable> {
    memory: Box<[MaybeUninit<u8>]>,
    selection: PhantomData<fn() -> S>,
}

impl<S: BulkReadable> BulkBuffer<S> {
    /// Creates a buffer of 32 KB, without clearing its memory.
    // @spec READ-BULK-006
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    /// Creates a buffer of a number of bytes, without clearing its memory.
    ///
    /// If `capacity` is too small for the largest record `S` can have, the buffer is made large
    /// enough for one.
    // @spec READ-BULK-007
    pub fn with_capacity(capacity: usize) -> Self {
        let largest_record = size_of::<MaxRecordStorage<S>>().next_multiple_of(RECORD_ALIGNMENT);
        Self {
            memory: Box::new_uninit_slice(capacity.max(largest_record)),
            selection: PhantomData,
        }
    }
}

impl<S: BulkReadable> Default for BulkBuffer<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: BulkReadable> Debug for BulkBuffer<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BulkBuffer")
            .field("capacity", &self.memory.len())
            .finish_non_exhaustive()
    }
}

/// Starts reading the entries of an open directory, many with each system call.
///
/// Reading starts from the directory's current position, which is its beginning if it has just been
/// opened, and moves that position.
///
/// Each hard link gets its own entry, even when several names refer to the same object.
/// The entry for a symbolic link describes the link itself.
/// The entry for a mount point describes the directory underneath the mounted volume, unlike a read
/// of the same path with [`metadata`](crate::metadata()).
///
/// # Examples
///
/// ```
/// use std::fs::File;
///
/// use mac_stat::{BulkBuffer, selection};
///
/// selection! { struct ListingAttrs { common { name } } }
///
/// let directory = File::open("src")?;
/// let mut buffer = BulkBuffer::<ListingAttrs>::new();
/// let mut batches = mac_stat::read_directory(&directory, &mut buffer);
/// while let Some(batch) = batches.next_batch()? {
///     for entry in batch {
///         println!("{:?}", entry?.name());
///     }
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
// @spec READ-BULK-002, READ-BULK-004, READ-BULK-014, READ-API-002
pub fn read_directory<'a, S: BulkReadable>(
    directory: &'a impl AsFd,
    buffer: &'a mut BulkBuffer<S>,
) -> Batches<'a, S> {
    Batches {
        memory: &mut buffer.memory,
        directory: directory.as_fd(),
        selection: PhantomData,
    }
}

/// The entries of a directory, read in batches.
///
/// This is created by [`read_directory`](crate::read_directory).
/// The entries are in the filesystem's order, and do not include `.` and `..`.
pub struct Batches<'a, S: BulkReadable> {
    memory: &'a mut [MaybeUninit<u8>],
    directory: BorrowedFd<'a>,
    selection: PhantomData<fn() -> S>,
}

impl<S: BulkReadable> Batches<'_, S> {
    /// Reads as many records for the remaining directory entries as fit in the buffer.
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
    pub fn next_batch(&mut self) -> io::Result<Option<Batch<'_, S>>> {
        let remaining = read_many::<S>(self.directory, self.memory)?;
        if remaining == 0 {
            return Ok(None);
        }
        // SAFETY: this is what `read_many` provides.
        Ok(Some(unsafe { Batch::new(self.memory, remaining) }))
    }
}

impl<S: BulkReadable> Debug for Batches<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Batches")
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
pub struct Batch<'a, S: BulkReadable> {
    memory: &'a mut [MaybeUninit<u8>],
    remaining: u32,
    selection: PhantomData<fn() -> S>,
}

impl<'a, S: BulkReadable> Batch<'a, S> {
    /// # Safety
    ///
    /// `memory` must start with `remaining` consecutive records, each beginning with its length in
    /// 4 bytes and initialized for that length.
    /// A record whose length is less than 4 or extends past the end of `memory` must be initialized
    /// only for its first 4 bytes, and what follows it may be anything.
    unsafe fn new(memory: &'a mut [MaybeUninit<u8>], remaining: u32) -> Self {
        Self {
            memory,
            remaining,
            selection: PhantomData,
        }
    }

    /// Returns the bytes of the next record, or [`None`] if its length is impossible.
    // @spec READ-MEM-002
    fn next_bytes(&mut self) -> Option<&'a mut [u8]> {
        let memory = mem::take(&mut self.memory);
        // SAFETY: there is another record, so its length is initialized.
        let length = memory
            .first_chunk::<4>()?
            .map(|byte| unsafe { byte.assume_init() });
        let length = usize::try_from(u32::from_ne_bytes(length)).ok()?;
        if length < 4 {
            return None;
        }
        let (record, rest) = memory.split_at_mut_checked(length)?;
        self.memory = rest;
        // SAFETY: a record is initialized for its length, which lies within the memory.
        Some(unsafe { record.assume_init_mut() })
    }
}

impl<'a, S: BulkReadable + 'a> Iterator for Batch<'a, S> {
    type Item = Result<Metadata<'a, S>, EntryError>;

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
        Some(decode_record(bytes))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // An impossible record length ends the batch early.
        (0, usize::try_from(self.remaining).ok())
    }
}

impl<'a, S: BulkReadable + 'a> FusedIterator for Batch<'a, S> {}

fn decode_record<S: BulkReadable>(bytes: &mut [u8]) -> Result<Metadata<'_, S>, EntryError> {
    let metadata = check::<S>(bytes).map_err(|error| EntryError {
        name: None,
        error: error.into(),
    })?;
    match error_code(metadata) {
        None | Some(0) => Ok(metadata),
        Some(code) => Err(EntryError {
            name: metadata.name().map(CStr::to_owned),
            error: io::Error::from_raw_os_error(code.cast_signed()),
        }),
    }
}

impl<S: BulkReadable> Debug for Batch<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Batch")
            .field("remaining", &self.remaining)
            .finish_non_exhaustive()
    }
}

/// Returns a batch from the records in `bytes`.
#[cfg(test)]
pub(super) fn batch<S: BulkReadable>(bytes: &mut [u8], count: u32) -> Batch<'_, S> {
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
