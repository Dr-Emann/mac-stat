use crate::bitflags::Metadata;
use crate::metadata::FileMetadata;
use crate::sys::{metadata_to_attrlist, safe_fgetattrlist, safe_getattrlist};
use std::ffi::CStr;
use std::io;
use std::mem::{size_of, MaybeUninit};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::path::Path;

/// Aligned buffer storage for attribute operations.
#[repr(align(4))]
struct AlignedBuffer<const SIZE: usize>([MaybeUninit<u8>; SIZE]);

/// A reusable buffer for attribute operations.
///
/// This buffer can be used across multiple [`get_file_metadata`] calls for efficiency.
/// The buffer is properly aligned for kernel requirements and uses [`MaybeUninit<u8>`]
/// to avoid unnecessary zeroing overhead.
pub struct AttributeBuffer<const SIZE: usize = 4096> {
    buffer: Box<AlignedBuffer<SIZE>>,
}

impl<const SIZE: usize> AttributeBuffer<SIZE> {
    /// Creates a new [`AttributeBuffer`] with the specified size.
    pub fn new() -> Self {
        Self {
            buffer: Box::new(AlignedBuffer([MaybeUninit::uninit(); SIZE])),
        }
    }

    /// Returns a mutable slice to the buffer's uninitialized bytes.
    pub fn as_slice_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        &mut self.buffer.0
    }

    /// Gets metadata for a single file using a path.
    pub fn get_file_metadata<P: AsRef<Path>>(
        &mut self,
        path: P,
        request: Metadata,
    ) -> io::Result<FileMetadata<'_>> {
        let path_cstr = path_to_cstring(path.as_ref())?;
        self.get_file_metadata_cstr(&path_cstr, request)
    }

    /// Gets metadata for a single file using a [`CStr`] path.
    ///
    /// This is more efficient if you already have a [`CStr`].
    pub fn get_file_metadata_cstr(
        &mut self,
        path: &CStr,
        request: Metadata,
    ) -> io::Result<FileMetadata<'_>> {
        let attrlist = metadata_to_attrlist(request);

        // Try with current buffer size, grow if needed
        loop {
            match safe_getattrlist(path, &attrlist, self.as_slice_mut()) {
                Ok(()) => {
                    let (metadata, _) = unsafe {
                        parse_file_metadata(self.as_slice_mut()).ok_or_else(|| {
                            io::Error::new(
                                io::ErrorKind::InvalidData,
                                "Failed to parse attribute buffer",
                            )
                        })?
                    };
                    return Ok(metadata);
                }
                Err(e) if e.raw_os_error() == Some(libc::E2BIG) => {
                    return Err(io::Error::new(
                        io::ErrorKind::OutOfMemory,
                        "Buffer size is insufficient and cannot be grown at compile time",
                    ));
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Gets metadata for a single file using a file descriptor.
    pub fn get_file_metadata_fd<F: AsFd>(
        &mut self,
        fd: F,
        request: Metadata,
    ) -> io::Result<FileMetadata<'_>> {
        let borrowed_fd: BorrowedFd = fd.as_fd();
        let raw_fd = borrowed_fd.as_raw_fd();
        let attrlist = metadata_to_attrlist(request);

        // Try with current buffer size
        loop {
            match safe_fgetattrlist(raw_fd, &attrlist, self.as_slice_mut()) {
                Ok(()) => {
                    let (metadata, _) = unsafe {
                        parse_file_metadata(self.as_slice_mut()).ok_or_else(|| {
                            io::Error::new(
                                io::ErrorKind::InvalidData,
                                "Failed to parse attribute buffer",
                            )
                        })?
                    };
                    return Ok(metadata);
                }
                Err(e) if e.raw_os_error() == Some(libc::E2BIG) => {
                    return Err(io::Error::new(
                        io::ErrorKind::OutOfMemory,
                        "Buffer size is insufficient and cannot be grown at compile time",
                    ));
                }
                Err(e) => return Err(e),
            }
        }
    }
}

impl<const SIZE: usize> Default for AttributeBuffer<SIZE> {
    fn default() -> Self {
        Self::new()
    }
}

/// Parses a single file metadata entry from the buffer.
///
/// Returns the parsed metadata and the remaining buffer slice.
/// The function is unsafe because it reads from potentially uninitialized memory
/// that should have been filled by the kernel.
unsafe fn parse_file_metadata(
    mut buf: &[MaybeUninit<u8>],
) -> Option<(FileMetadata<'_>, &[MaybeUninit<u8>])> {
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
    let t_bytes = bytes.split_off(..std::mem::size_of::<T>())?;
    let t: *const T = t_bytes.as_ptr().cast();
    debug_assert!(t.is_aligned());
    Some(unsafe { t.read() })
}

/// Parses a single metadata entry from initialized bytes.
fn parse_single_entry(mut bytes: &[u8]) -> Option<FileMetadata<'_>> {
    let mut metadata = FileMetadata::new_uninit();

    // Always parse ATTR_CMN_RETURNED_ATTRS first to know what's available
    let returned = unsafe { split_off_read::<libc::attribute_set_t>(&mut bytes) }?;

    // Parse attributes in the exact order defined by the man page
    if returned.commonattr & libc::ATTR_CMN_NAME != 0 {
        let attr_ref = unsafe { split_off_read::<libc::attrreference_t>(&mut bytes) }?;
        let name = resolve_attrref_to_cstr(attr_ref, bytes)?;
        metadata.name.write(name);
    }

    if returned.commonattr & libc::ATTR_CMN_DEVID != 0 {
        metadata
            .device_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_FSID != 0 {
        metadata
            .filesystem_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_OBJTYPE != 0 {
        metadata
            .object_type
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_OBJTAG != 0 {
        metadata
            .object_tag
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_OBJID != 0 {
        metadata
            .object_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_OBJPERMANENTID != 0 {
        metadata
            .object_permanent_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_PARENTID != 0 {
        metadata
            .object_parent_object_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_SCRIPT != 0 {
        metadata
            .script
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_CRTIME != 0 {
        let timespec = unsafe { split_off_read::<libc::timespec>(&mut bytes)? };
        metadata.creation_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_MODTIME != 0 {
        let timespec = unsafe { split_off_read::<libc::timespec>(&mut bytes)? };
        metadata.modification_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_CHGTIME != 0 {
        let timespec = unsafe { split_off_read::<libc::timespec>(&mut bytes)? };
        metadata.change_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_ACCTIME != 0 {
        let timespec = unsafe { split_off_read::<libc::timespec>(&mut bytes)? };
        metadata.access_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_BKUPTIME != 0 {
        let timespec = unsafe { split_off_read::<libc::timespec>(&mut bytes)? };
        metadata.backup_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_FNDRINFO != 0 {
        metadata
            .finder_info
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_OWNERID != 0 {
        metadata
            .owner_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_GRPID != 0 {
        metadata
            .group_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_ACCESSMASK != 0 {
        metadata
            .permissions
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_FLAGS != 0 {
        metadata.flags.write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_GEN_COUNT != 0 {
        metadata
            .generation_count
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_DOCUMENT_ID != 0 {
        metadata
            .document_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_USERACCESS != 0 {
        metadata
            .user_access
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_EXTENDED_SECURITY != 0 {
        todo!();
    }

    if returned.commonattr & libc::ATTR_CMN_UUID != 0 {
        metadata.uuid.write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_GRPUUID != 0 {
        metadata
            .group_uuid
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_FILEID != 0 {
        metadata
            .file_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_PARENTID != 0 {
        metadata
            .parent_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_FULLPATH != 0 {
        let attr_ref = unsafe { split_off_read::<libc::attrreference_t>(&mut bytes) }?;
        let full_path = resolve_attrref_to_cstr(attr_ref, bytes)?;
        metadata.full_path.write(full_path);
    }

    if returned.commonattr & libc::ATTR_CMN_ADDEDTIME != 0 {
        let timespec = unsafe { split_off_read::<libc::timespec>(&mut bytes)? };
        metadata.added_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_DATA_PROTECT_FLAGS != 0 {
        metadata
            .data_protect_flags
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    // File-specific attributes
    if returned.fileattr & libc::ATTR_FILE_TOTALSIZE != 0 {
        let size = unsafe { split_off_read::<libc::off_t>(&mut bytes)? };
        metadata.total_size.write(size as _);
    }

    if returned.fileattr & libc::ATTR_FILE_DATALENGTH != 0 {
        let size = unsafe { split_off_read::<libc::off_t>(&mut bytes)? };
        metadata.data_length.write(size as _);
    }

    // Convert libc::attribute_set_t to our Metadata flags
    metadata.returned = convert_returned_attrs(&returned);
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

fn resolve_attrref_to_bytes(
    attr_ref: libc::attrreference_t,
    data_after_ref: &[u8],
) -> Option<&[u8]> {
    let offset = usize::try_from(attr_ref.attr_dataoffset).ok()?;
    // The offset is from the start of the attr_ref, but we only have the data after it
    let offset = offset.checked_sub(size_of::<libc::attrreference_t>())?;
    let size = usize::try_from(attr_ref.attr_length).ok()?;
    data_after_ref.get(offset..)?.get(..size)
}

fn convert_returned_attrs(returned: &libc::attribute_set_t) -> Metadata {
    let mut metadata = Metadata::empty();

    if returned.commonattr & libc::ATTR_CMN_NAME != 0 {
        metadata |= Metadata::NAME;
    }
    if returned.fileattr & libc::ATTR_FILE_TOTALSIZE != 0 {
        metadata |= Metadata::TOTAL_SIZE;
    }
    if returned.fileattr & libc::ATTR_FILE_DATALENGTH != 0 {
        metadata |= Metadata::DATA_LENGTH;
    }
    if returned.commonattr & libc::ATTR_CMN_CRTIME != 0 {
        metadata |= Metadata::CREATION_TIME;
    }
    if returned.commonattr & libc::ATTR_CMN_MODTIME != 0 {
        metadata |= Metadata::MODIFICATION_TIME;
    }
    // Add more conversions as needed

    metadata
}

/// Converts a [`Path`] to a [`CString`], handling the conversion safely.
fn path_to_cstring(path: &Path) -> io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;

    let bytes = path.as_os_str().as_bytes();
    std::ffi::CString::new(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path contains null bytes"))
}
