use crate::time::FileTime;
use std::ffi::CStr;

/// Helper function to read a value of type T from the buffer.
///
/// This handles both aligned and unaligned reads based on the type's alignment requirements.
/// For types with alignment <= 4, we can read directly. For types with higher alignment
/// requirements, we use unaligned reads to avoid potential crashes.
unsafe fn split_off_read<T: Copy + 'static>(bytes: &mut &[u8]) -> Option<T> {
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

pub fn attrref<'a>(buf: &mut &'a [u8]) -> Option<&'a [u8]> {
    let attr_ref = unsafe { split_off_read::<libc::attrreference_t>(buf) }?;
    let data = resolve_attrref(attr_ref, buf)?;
    Some(data)
}

pub fn attrref_cstr<'a>(buf: &mut &'a [u8]) -> Option<&'a CStr> {
    let data = attrref(buf)?;
    CStr::from_bytes_with_nul(data).ok()
}
/// Parse a timespec and convert it to `FileTime`.
///
/// The macOS attribute system returns timestamps as `libc::timespec` structures.
/// This function converts them to our `FileTime` type for consistent handling.
pub fn timespec_to_filetime(buf: &mut &[u8]) -> Option<FileTime> {
    let timespec = unsafe { split_off_read::<libc::timespec>(buf) }?;
    Some(timespec.into())
}

/// Parse an `off_t` and convert it to u64.
///
/// Special helper for converting `libc::off_t` (which is i64) to u64.
pub fn off_t_as_u64(buf: &mut &[u8]) -> Option<u64> {
    let value = unsafe { split_off_read::<libc::off_t>(buf) }?;
    let value = u64::try_from(value).ok()?;
    Some(value)
}

/// Parse an error code and convert it to `io::Error`.
///
/// The macOS attribute system returns error codes as u32 values.
/// This function converts them to Rust's `io::Error` type.
pub fn u32_to_io_error(buf: &mut &[u8]) -> Option<std::io::Error> {
    let error_code = unsafe { split_off_read::<u32>(buf) }?;
    Some(std::io::Error::from_raw_os_error(error_code as i32))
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

unsafe impl DirectParseable for crate::sys::FileSystemObjectId {}
unsafe impl DirectParseable for crate::sys::FileObjectType {}
unsafe impl DirectParseable for crate::sys::ExtFlags {}
unsafe impl DirectParseable for libc::vol_capabilities_attr_t {}
unsafe impl DirectParseable for libc::vol_attributes_attr_t {}
unsafe impl DirectParseable for libc::attribute_set_t {}
unsafe impl DirectParseable for crate::sys::DiskExtent {}
unsafe impl<D: DirectParseable, const N: usize> DirectParseable for [D; N] {}

/// Parse a direct value of type T from the buffer.
///
/// This is used for simple fixed-size attributes that can be read directly
/// from the buffer without any transformation.
pub fn direct<T: DirectParseable>(buf: &mut &[u8]) -> Option<T> {
    unsafe { split_off_read::<T>(buf) }
}

/// Helper function to resolve an `attrreference_t` to a slice.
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
