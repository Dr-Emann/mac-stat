//! Parse functions for extracting attribute values from system call buffers.
//!
//! These functions are used by the macro-generated parsing code to convert
//! raw bytes from getattrlist system calls into typed Rust values.

use crate::time::FileTime;
use std::ffi::CStr;
use std::mem::size_of;

/// Helper function to read a value of type T from the buffer.
///
/// This handles both aligned and unaligned reads based on the type's alignment requirements.
/// For types with alignment <= 4, we can read directly. For types with higher alignment
/// requirements, we use unaligned reads to avoid potential crashes.
pub(super) fn split_off_read<T: Copy + 'static>(bytes: &mut &[u8]) -> Option<T> {
    let t_bytes = bytes.split_off(..size_of::<T>())?;
    let t: *const T = t_bytes.as_ptr().cast();
    let res = if std::mem::align_of::<T>() <= 4 {
        unsafe { t.read() }
    } else {
        unsafe { t.read_unaligned() }
    };
    Some(res)
}

/// Helper function to resolve an attrreference_t to a CStr.
///
/// The macOS attribute system uses attrreference_t structures to point to variable-length
/// data like strings. This function follows the offset to extract the actual string data.
fn resolve_attrref_to_cstr(
    attr_ref: libc::attrreference_t,
    data_after_ref: &[u8],
) -> Option<&CStr> {
    let offset = usize::try_from(attr_ref.attr_dataoffset).ok()?;
    // The offset is from the start of the attr_ref, but we only have the data after it
    let offset = offset.checked_sub(size_of::<libc::attrreference_t>())?;
    let size = usize::try_from(attr_ref.attr_length).ok()?;

    let str_including_nul = data_after_ref.get(offset..)?.get(..size)?;
    CStr::from_bytes_with_nul(str_including_nul).ok()
}

/// Parse a direct value of type T from the buffer.
///
/// This is used for simple fixed-size attributes that can be read directly
/// from the buffer without any transformation.
pub(super) fn parse_direct<T: Copy + 'static>(buf: &mut &[u8]) -> Option<T> {
    split_off_read::<T>(buf)
}

/// Parse an attribute reference to get a C string.
///
/// This handles variable-length string attributes by first reading an
/// attrreference_t structure, then following its offset to get the actual string.
pub(super) fn parse_attrref_cstr<'a>(buf: &mut &'a [u8]) -> Option<&'a CStr> {
    let attr_ref = split_off_read::<libc::attrreference_t>(buf)?;
    resolve_attrref_to_cstr(attr_ref, buf)
}

/// Parse a timespec and convert it to FileTime.
///
/// The macOS attribute system returns timestamps as libc::timespec structures.
/// This function converts them to our FileTime type for consistent handling.
pub(super) fn parse_timespec_to_filetime(buf: &mut &[u8]) -> Option<FileTime> {
    let timespec = split_off_read::<libc::timespec>(buf)?;
    Some(timespec.into())
}

/// Parse and consume data from the buffer without storing it.
///
/// This is used for attributes that the system returns but we don't currently
/// expose in our Metadata struct (like FileLinkCount). We still need to consume
/// the bytes to keep buffer parsing aligned.
pub(super) fn parse_consume<T: Copy + 'static>(buf: &mut &[u8]) -> Option<()> {
    split_off_read::<T>(buf)?;
    Some(())
}

/// Parse an off_t and convert it to u64.
///
/// Special helper for converting libc::off_t (which is i64) to u64.
/// We handle the conversion safely by treating negative values as 0.
pub(super) fn parse_off_t_as_u64(buf: &mut &[u8]) -> Option<u64> {
    let value = split_off_read::<libc::off_t>(buf)?;
    Some(if value < 0 { 0 } else { value as u64 })
}
