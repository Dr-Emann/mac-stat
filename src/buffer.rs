use crate::attr::{cmn, AttributeSet};
use crate::metadata::Metadata;
use crate::sys::{
    self, convert_returned_attrs, metadata_to_attrlist, safe_fgetattrlist, safe_getattrlist,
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
    let aligned_buffer = ensure_alignment(buffer)?;
    let borrowed_fd: BorrowedFd = fd.as_fd();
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
fn ensure_alignment<'a>(
    buffer: &'a mut [MaybeUninit<u8>],
) -> io::Result<&'a mut [MaybeUninit<u8>]> {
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

unsafe fn split_off_read<T: Copy + 'static>(bytes: &mut &[u8]) -> Option<T> {
    let t_bytes = bytes.split_off(..size_of::<T>())?;
    let t: *const T = t_bytes.as_ptr().cast();
    let res = if align_of::<T>() <= 4 {
        unsafe { t.read() }
    } else {
        unsafe { t.read_unaligned() }
    };
    Some(res)
}

/// Parses a single metadata entry from initialized bytes.
fn parse_single_entry(mut bytes: &[u8]) -> Option<Metadata<'_>> {
    let mut metadata = Metadata::new_uninit();

    // Always parse ATTR_CMN_RETURNED_ATTRS first to know what's available
    let returned = unsafe { split_off_read::<libc::attribute_set_t>(&mut bytes) }?;

    if returned.fileattr != 0 && returned.dirattr != 0 {
        // getattrlist should never return both file and directory attributes
        return None;
    }

    // Convert libc::attribute_set_t to our AttributeSet to get proper ordering
    let returned_attrs = convert_returned_attrs(&returned);

    // Handle special case: ATTR_CMN_ERROR comes immediately after RETURNED_ATTRS if present
    if returned.commonattr & sys::ATTR_CMN_ERROR != 0 {
        let error_code = unsafe { split_off_read::<u32>(&mut bytes) }?;
        metadata.error.write(error_code);
    }

    // Parse attributes in enum order using the AttributeSet iterator
    // This ensures attributes are processed in the correct order as they appear in the buffer
    for attr in returned_attrs {
        // Skip ERROR since we handled it specially above
        if returned_attrs.contains(cmn::ERROR) && attr == cmn::ERROR {
            continue;
        }

        // Use the AttributeKind's parse_from_buffer method to handle this attribute
        attr.parse_from_buffer(&mut bytes, &mut metadata)?;
    }

    // Set what was actually returned
    metadata.returned = returned_attrs;
    Some(metadata)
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
