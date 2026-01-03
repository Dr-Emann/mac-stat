use std::mem::MaybeUninit;

/// Extracts the populated metadata entry from a buffer
///
/// # Safety
///
/// The caller must ensure:
/// - The buffer pointer is aligned to a 4-byte (u32) boundary
/// - The prefix of the buffer has been populated with the format specified by the kernel for the
///   `getattrlist` system call
pub(crate) unsafe fn read_populated_buffer(
    mut buf: &[MaybeUninit<u8>],
) -> Option<(&[u8], &[MaybeUninit<u8>])> {
    debug_assert!(buf.as_ptr().cast::<u32>().is_aligned());
    let length_bytes = buf.split_off(..size_of::<u32>())?;
    let length_with_header =
        usize::try_from(unsafe { length_bytes.as_ptr().cast::<u32>().read() }).ok()?;
    let remaining_length = length_with_header.checked_sub(size_of::<u32>())?;

    let (entry, rest) = buf.split_at_checked(remaining_length)?;

    // Reinterpret as &[u8] for parsing - the kernel has filled this data
    let entry_bytes: &[u8] =
        unsafe { std::slice::from_raw_parts(entry.as_ptr().cast::<u8>(), entry.len()) };
    Some((entry_bytes, rest))
}

/// Ensures the buffer has proper 4-byte alignment for attribute operations.
///
/// Returns a slice that starts at the first 4-byte aligned address within the buffer.
/// If the buffer is too small to accommodate alignment, returns an error.
pub(crate) fn ensure_alignment<const ALIGN: usize>(
    buffer: &mut [MaybeUninit<u8>],
) -> Option<&mut [MaybeUninit<u8>]> {
    let add_align = buffer.as_ptr().align_offset(ALIGN);
    let result = buffer.get_mut(add_align..)?;

    debug_assert_eq!(result.as_ptr().addr() % ALIGN, 0);
    Some(result)
}
