use crate::attr::AttributeSet;
use crate::metadata::Metadata;
use crate::sys::{
    convert_returned_attrs, metadata_to_attrlist, safe_fgetattrlist, safe_getattrlist,
};
use std::ffi::CStr;
use std::io;
use std::mem::{MaybeUninit, size_of};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::path::Path;

/// Gets metadata for a single file using a path.
pub fn get_metadata<P: AsRef<Path>>(
    buffer: &mut [MaybeUninit<u8>],
    path: P,
    request: AttributeSet,
) -> io::Result<Metadata<'_>> {
    let path_cstr = path_to_cstring(path.as_ref())?;
    get_metadata_cstr(buffer, &path_cstr, request)
}

/// Gets metadata for a single file using a [`CStr`] path.
///
/// This is more efficient if you already have a [`CStr`].
pub fn get_metadata_cstr<'a>(
    buffer: &'a mut [MaybeUninit<u8>],
    path: &CStr,
    request: AttributeSet,
) -> io::Result<Metadata<'a>> {
    let aligned_buffer = ensure_alignment(buffer)?;
    let attrlist = metadata_to_attrlist(request);

    match safe_getattrlist(path, &attrlist, aligned_buffer) {
        Ok(()) => {
            let (metadata, _) = unsafe {
                parse_file_metadata(aligned_buffer).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Failed to parse attribute buffer",
                    )
                })?
            };
            Ok(metadata)
        }
        Err(e) if e.raw_os_error() == Some(libc::E2BIG) => Err(io::Error::new(
            io::ErrorKind::OutOfMemory,
            "Buffer size is insufficient",
        )),
        Err(e) => Err(e),
    }
}

/// Gets metadata for a single file using a file descriptor.
pub fn get_metadata_fd<F: AsFd>(
    buffer: &mut [MaybeUninit<u8>],
    fd: F,
    request: AttributeSet,
) -> io::Result<Metadata<'_>> {
    get_metadata_fd_raw(buffer, fd.as_fd(), request)
}

pub fn get_metadata_fd_raw<'a>(
    buffer: &'a mut [MaybeUninit<u8>],
    borrowed_fd: BorrowedFd<'_>,
    request: AttributeSet,
) -> io::Result<Metadata<'a>> {
    let aligned_buffer = ensure_alignment(buffer)?;
    let raw_fd = borrowed_fd.as_raw_fd();
    let attrlist = metadata_to_attrlist(request);

    match safe_fgetattrlist(raw_fd, &attrlist, aligned_buffer) {
        Ok(()) => {
            let (metadata, _) = unsafe {
                parse_file_metadata(aligned_buffer).ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Failed to parse attribute buffer",
                    )
                })?
            };
            Ok(metadata)
        }
        Err(e) if e.raw_os_error() == Some(libc::E2BIG) => Err(io::Error::new(
            io::ErrorKind::OutOfMemory,
            "Buffer size is insufficient",
        )),
        Err(e) => Err(e),
    }
}

/// Ensures the buffer has proper 4-byte alignment for attribute operations.
///
/// Returns a slice that starts at the first 4-byte aligned address within the buffer.
/// If the buffer is too small to accommodate alignment, returns an error.
fn ensure_alignment(buffer: &mut [MaybeUninit<u8>]) -> io::Result<&mut [MaybeUninit<u8>]> {
    let add_align = buffer.as_ptr().align_offset(4);
    if buffer.len() < add_align {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Buffer too small to accommodate alignment requirements",
        ));
    }

    // Return slice starting at aligned address
    Ok(&mut buffer[add_align..])
}

/// Parses a single file metadata entry from the buffer.
///
/// Returns the parsed metadata and the remaining buffer slice.
/// The function is unsafe because it reads from potentially uninitialized memory
/// that should have been filled by the kernel.
unsafe fn parse_file_metadata(
    mut buf: &[MaybeUninit<u8>],
) -> Option<(Metadata<'_>, &[MaybeUninit<u8>])> {
    debug_assert!(buf.as_ptr().cast::<u32>().is_aligned());
    // Read entry length from first 4 bytes
    let length_bytes = buf.split_off(..size_of::<u32>())?;
    let length = usize::try_from(unsafe { read_u32_from_uninit(length_bytes)? }).ok()?;
    let length_excluding_header = length.checked_sub(size_of::<u32>())?;
    let (entry, rest) = buf.split_at_checked(length_excluding_header)?;

    // Reinterpret as &[u8] for parsing - the kernel has filled this data
    let entry_bytes: &[u8] =
        unsafe { std::slice::from_raw_parts(entry.as_ptr().cast::<u8>(), entry.len()) };

    let metadata = parse_single_entry(entry_bytes)?;

    Some((metadata, rest))
}

/// Helper function to read a value of type T from the buffer.
///
/// This handles both aligned and unaligned reads based on the type's alignment requirements.
/// For types with alignment <= 4, we can read directly. For types with higher alignment
/// requirements, we use unaligned reads to avoid potential crashes.
pub(crate) unsafe fn split_off_read<T: Copy + 'static>(bytes: &mut &[u8]) -> Option<T> {
    let t_bytes = bytes.split_off(..size_of::<T>())?;
    debug_assert!(t_bytes.as_ptr().cast::<u32>().is_aligned());

    let t: *const T = t_bytes.as_ptr().cast();
    let res = if std::mem::align_of::<T>() <= 4 {
        unsafe { t.read() }
    } else {
        unsafe { t.read_unaligned() }
    };
    Some(res)
}

/// Parses a single metadata entry from initialized bytes.
fn parse_single_entry(mut bytes: &[u8]) -> Option<Metadata<'_>> {
    // Always parse ATTR_CMN_RETURNED_ATTRS first to know what's available
    let returned = unsafe { split_off_read::<libc::attribute_set_t>(&mut bytes) }?;
    Metadata::load(convert_returned_attrs(&returned), bytes)
}

/// Helper functions for parsing different data types
unsafe fn read_u32_from_uninit(slice: &[MaybeUninit<u8>]) -> Option<u32> {
    if slice.len() < 4 {
        return None;
    }
    let bytes = unsafe {
        [
            slice[0].assume_init(),
            slice[1].assume_init(),
            slice[2].assume_init(),
            slice[3].assume_init(),
        ]
    };
    Some(u32::from_ne_bytes(bytes))
}

/// Converts a [`Path`] to a [`std::ffi::CString`], handling the conversion safely.
fn path_to_cstring(path: &Path) -> io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;

    let bytes = path.as_os_str().as_bytes();
    std::ffi::CString::new(bytes).map_err(Into::into)
}

/// Creates an iterator for efficiently retrieving metadata for all entries in a directory.
///
/// This function provides a high-performance interface to the `getattrlistbulk` system call,
/// which retrieves attributes for multiple directory entries in a single system call.
///
/// # Two-Level Iteration Model
///
/// The returned [`DirMetadataIter`] provides a two-level iteration interface:
///
/// 1. **Chunk Level**: Call [`DirMetadataIter::next_entries`] to fill a buffer with multiple
///    directory entries. This makes a single system call.
/// 2. **Entry Level**: Iterate over the returned [`MetadataChunk`] to process individual entries
///    from that buffer.
///
/// This design allows efficient batch processing while maintaining clear ownership of buffers.
///
/// # Arguments
///
/// * `fd` - A file descriptor referencing an open directory
/// * `request` - The set of attributes to retrieve for each entry
///
/// # Automatic Attributes
///
/// The following attributes are automatically added to your request:
/// - [`crate::attr::cmn::NAME`] - Required by the system call
/// - [`crate::attr::cmn::RETURNED_ATTRS`] - To know which attributes were actually returned
/// - [`crate::attr::cmn::ERROR`] - To detect per-entry errors
///
/// # Errors
///
/// Returns an error if:
/// - `fd` does not reference a valid directory
/// - Permission denied for reading the directory
///
/// # Example
///
/// ```no_run
/// use mac_stat::{attr, get_children_metadata};
/// use std::fs::File;
/// use std::mem::MaybeUninit;
///
/// # fn main() -> std::io::Result<()> {
/// let dir = File::open(".")?;
/// let request = attr::cmn::NAME | attr::cmn::OBJTYPE | attr::file::TOTALSIZE;
///
/// let mut iter = get_children_metadata(&dir, request)?;
/// let mut buffer = vec![MaybeUninit::uninit(); 64 * 1024]; // 64KB buffer
///
/// // Iterate over chunks
/// while let Some(chunk) = iter.next_entries(&mut buffer)? {
///     // Iterate over entries in this chunk
///     for result in chunk {
///         let metadata = result?;
///         println!("Entry: {:?}", metadata.name());
///     }
/// }
/// # Ok(())
/// # }
/// ```
pub fn iter_dir_metadata<F>(fd: &F, mut request: AttributeSet) -> io::Result<DirMetadataIter<'_>>
where
    F: AsFd,
{
    // getattrlistbulk will error if requesting volume info, so just remove that, the resulting
    // metadata will have nothing for those fields.
    request.0.volattr = 0;
    Ok(DirMetadataIter {
        fd: fd.as_fd(),
        request,
        exhausted: false,
    })
}

/// An iterator over directory entries that retrieves metadata in batches.
///
/// This type manages the directory file descriptor and makes system calls to retrieve
/// batches of directory entries. Each call to [`next_entries`](Self::next_entries)
/// fills a user-provided buffer with multiple entries.
///
/// Created by [`get_children_metadata`](crate::get_children_metadata).
#[derive(Debug)]
pub struct DirMetadataIter<'a> {
    fd: BorrowedFd<'a>,
    request: AttributeSet,
    exhausted: bool,
}

impl DirMetadataIter<'_> {
    /// Retrieves the next batch of directory entries into the provided buffer.
    ///
    /// This method makes a single `getattrlistbulk` system call to fill the buffer with
    /// multiple directory entries. The returned [`MetadataChunk`] can be iterated to
    /// process each entry.
    ///
    /// # Arguments
    ///
    /// * `buffer` - A mutable buffer to hold the retrieved entries. Larger buffers reduce
    ///   the number of system calls needed. 64KB is a reasonable default size.
    ///
    /// # Returns
    ///
    /// * `Ok(Some(chunk))` - A chunk of entries was retrieved successfully
    /// * `Ok(None)` - The directory has been fully iterated
    /// * `Err(e)` - An error occurred
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The buffer is too small to hold even a single entry ([`io::ErrorKind::OutOfMemory`])
    /// - An I/O error occurs while reading the directory
    ///
    /// # Buffer Reuse
    ///
    /// The buffer is borrowed mutably, which means the previous [`MetadataChunk`] must be
    /// dropped before calling this method again. This ensures entries from different chunks
    /// don't interfere with each other.
    pub fn next_entries<'buf>(
        &mut self,
        buffer: &'buf mut [MaybeUninit<u8>],
    ) -> io::Result<Option<MetadataChunk<'buf>>> {
        if self.exhausted {
            return Ok(None);
        }

        let aligned_buffer = ensure_alignment(buffer)?;

        // Prepare attribute list with required attributes
        let mut request = self.request;
        request.insert(crate::attr::cmn::NAME);
        request.insert(crate::attr::cmn::RETURNED_ATTRS);
        request.insert(crate::attr::cmn::ERROR);
        let attrlist = metadata_to_attrlist(request);

        let count =
            crate::sys::safe_getattrlistbulk(self.fd.as_raw_fd(), &attrlist, aligned_buffer)?;

        if count == 0 {
            self.exhausted = true;
            return Ok(None);
        }

        Ok(Some(MetadataChunk {
            buffer: aligned_buffer,
            entries_remaining: count,
        }))
    }

    /// Rewinds the directory iterator to the beginning.
    ///
    /// This resets the directory file position to the start, allowing iteration to begin
    /// again from the first entry. After calling this method, subsequent calls to
    /// [`next_entries`](Self::next_entries) will return entries from the beginning of the
    /// directory.
    ///
    /// This method works even after the iterator has been exhausted (when
    /// [`next_entries`](Self::next_entries) returned `None`), allowing you to iterate
    /// through the directory multiple times.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying `lseek` system call fails.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use mac_stat::{attr, get_children_metadata};
    /// use std::fs::File;
    /// use std::mem::MaybeUninit;
    ///
    /// # fn main() -> std::io::Result<()> {
    /// let dir = File::open(".")?;
    /// let request = attr::cmn::NAME | attr::cmn::OBJTYPE;
    ///
    /// let mut iter = get_children_metadata(&dir, request)?;
    /// let mut buffer = vec![MaybeUninit::uninit(); 64 * 1024];
    ///
    /// // First iteration
    /// while let Some(chunk) = iter.next_entries(&mut buffer)? {
    ///     for result in chunk {
    ///         let metadata = result?;
    ///         println!("First pass: {:?}", metadata.name());
    ///     }
    /// }
    ///
    /// // Rewind and iterate again
    /// iter.rewind()?;
    /// while let Some(chunk) = iter.next_entries(&mut buffer)? {
    ///     for result in chunk {
    ///         let metadata = result?;
    ///         println!("Second pass: {:?}", metadata.name());
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn rewind(&mut self) -> io::Result<()> {
        let result = unsafe { libc::lseek(self.fd.as_raw_fd(), 0, libc::SEEK_SET) };

        if result == -1 {
            Err(io::Error::last_os_error())
        } else {
            // Reset the exhausted flag to allow iteration again
            self.exhausted = false;
            Ok(())
        }
    }
}

/// A chunk of directory entries retrieved in a single system call.
///
/// This iterator yields [`Metadata`] for each entry in the chunk. The entries reference
/// the buffer that was passed to [`DirMetadataIter::next_entries`], so they remain valid
/// until the next call to `next_entries`.
///
/// Implements [`Iterator`] with `Item = io::Result<Metadata<'buf>>`.
pub struct MetadataChunk<'buf> {
    buffer: &'buf [MaybeUninit<u8>],
    entries_remaining: usize,
}

impl std::fmt::Debug for MetadataChunk<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MetadataChunk")
            .field("entries_remaining", &self.entries_remaining)
            .field("buffer_size", &self.buffer.len())
            .finish_non_exhaustive()
    }
}

impl<'buf> Iterator for MetadataChunk<'buf> {
    type Item = io::Result<Metadata<'buf>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.entries_remaining == 0 {
            return None;
        }

        // Parse the next entry from the buffer
        // Safety: getattrlistbulk has initialized the buffer with valid entry data
        let (metadata, remaining) = unsafe {
            if let Some((meta, rest)) = parse_file_metadata(self.buffer) {
                (meta, rest)
            } else {
                // Should not happen if entries_remaining is correct
                self.entries_remaining -= 0;
                return Some(Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Failed to parse directory entry",
                )));
            }
        };

        // Update buffer to point to remaining entries and decrement count
        self.buffer = remaining;
        self.entries_remaining -= 1;

        // Check for per-entry error
        if let Some(error_code) = metadata.cmn_error() {
            let raw_os_err = io::Error::from_raw_os_error(error_code as i32);
            return Some(Err(raw_os_err));
        }

        Some(Ok(metadata))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.entries_remaining, Some(self.entries_remaining))
    }
}
