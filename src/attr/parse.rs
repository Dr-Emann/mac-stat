//! Parse functions for extracting attribute values from system call buffers.
//!
//! These functions are used by the macro-generated parsing code to convert
//! raw bytes from getattrlist system calls into typed Rust values.

use crate::buffer::split_off_read;
use crate::time::FileTime;
use std::ffi::CStr;
use std::mem::size_of;

/// Helper function to resolve an `attrreference_t` to a `CStr`.
///
/// The macOS attribute system uses `attrreference_t` structures to point to variable-length
/// data like strings. This function follows the offset to extract the actual string data.
fn resolve_attrref(attr_ref: libc::attrreference_t, data_after_ref: &[u8]) -> Option<&[u8]> {
    let offset = usize::try_from(attr_ref.attr_dataoffset).ok()?;
    // The offset is from the start of the attr_ref, but we only have the data after it
    let offset = offset.checked_sub(size_of::<libc::attrreference_t>())?;
    let size = usize::try_from(attr_ref.attr_length).ok()?;

    data_after_ref.get(offset..)?.get(..size)
}

pub unsafe trait DirectParseable: Copy + 'static {}

unsafe impl DirectParseable for u8 {}
unsafe impl DirectParseable for u16 {}
unsafe impl DirectParseable for u32 {}
unsafe impl DirectParseable for u64 {}

unsafe impl DirectParseable for i8 {}
unsafe impl DirectParseable for i16 {}
unsafe impl DirectParseable for i32 {}
unsafe impl DirectParseable for i64 {}

unsafe impl DirectParseable for crate::sys::fsobj_id_t {}
unsafe impl DirectParseable for crate::sys::FileObjectType {}
unsafe impl DirectParseable for crate::sys::ExtFlags {}
unsafe impl DirectParseable for libc::vol_capabilities_attr_t {}
unsafe impl DirectParseable for libc::vol_attributes_attr_t {}
unsafe impl<D: DirectParseable, const N: usize> DirectParseable for [D; N] {}

/// Parse a direct value of type T from the buffer.
///
/// This is used for simple fixed-size attributes that can be read directly
/// from the buffer without any transformation.
pub fn parse_direct<T: DirectParseable>(buf: &mut &[u8]) -> Option<T> {
    unsafe { split_off_read::<T>(buf) }
}

pub fn parse_ignore(_buf: &mut &[u8]) -> Option<()> {
    Some(())
}

pub fn parse_discard<T: DirectParseable>(buf: &mut &[u8]) -> Option<()> {
    unsafe { split_off_read::<T>(buf) }?;
    Some(())
}

pub fn parse_todo<T>(_buf: &mut &[u8]) -> Option<T> {
    if cfg!(debug_assertions) {
        todo!("parsing for this type is not supported yet")
    }
    None
}

pub fn parse_attrref<'a>(buf: &mut &'a [u8]) -> Option<&'a [u8]> {
    let attr_ref = unsafe { split_off_read::<libc::attrreference_t>(buf) }?;
    resolve_attrref(attr_ref, buf)
}

/// Parse an attribute reference to get a C string.
///
/// This handles variable-length string attributes by first reading an
/// `attrreference_t` structure, then following its offset to get the actual string.
pub fn parse_attrref_cstr<'a>(buf: &mut &'a [u8]) -> Option<&'a CStr> {
    let attr_ref = unsafe { split_off_read::<libc::attrreference_t>(buf) }?;
    let bytes_including_null = resolve_attrref(attr_ref, buf)?;
    CStr::from_bytes_with_nul(bytes_including_null).ok()
}

/// Parse a timespec and convert it to `FileTime`.
///
/// The macOS attribute system returns timestamps as `libc::timespec` structures.
/// This function converts them to our `FileTime` type for consistent handling.
pub fn parse_timespec_to_filetime(buf: &mut &[u8]) -> Option<FileTime> {
    let timespec = unsafe { split_off_read::<libc::timespec>(buf) }?;
    Some(timespec.into())
}

/// Parse an `off_t` and convert it to u64.
///
/// Special helper for converting `libc::off_t` (which is i64) to u64.
pub fn parse_off_t_as_u64(buf: &mut &[u8]) -> Option<u64> {
    let value = unsafe { split_off_read::<libc::off_t>(buf) }?;
    let value = u64::try_from(value).ok()?;
    Some(value)
}
