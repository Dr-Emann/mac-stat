use crate::attr::AttributeSet;
use crate::metadata::Metadata;
use crate::sys::{
    convert_returned_attrs, metadata_to_attrlist, safe_fgetattrlist, safe_getattrlist,
};
use std::ffi::CStr;
use std::io;
use std::mem::{size_of, MaybeUninit};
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
