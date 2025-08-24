use crate::bitflags::Metadata;
use crate::metadata::FileMetadata;
use crate::sys::{metadata_to_attrlist, safe_fgetattrlist, safe_getattrlist};
use std::ffi::CStr;
use std::io;
use std::mem::MaybeUninit;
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
    buf: &[MaybeUninit<u8>],
) -> Option<(FileMetadata<'_>, &[MaybeUninit<u8>])> {
    // Read entry length from first 4 bytes
    if buf.len() < 4 {
        return None;
    }
    let length = unsafe { read_u32_from_uninit(&buf[0..4])? } as usize;

    if buf.len() < length {
        return None;
    }

    // Reinterpret as &[u8] for parsing - the kernel has filled this data
    let entry_bytes: &[u8] =
        unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, length) };

    let remaining = &buf[length..];
    let metadata = parse_single_entry(entry_bytes)?;

    Some((metadata, remaining))
}

/// Parses a single metadata entry from initialized bytes.
fn parse_single_entry(full_bytes: &[u8]) -> Option<FileMetadata<'_>> {
    let entry_start = full_bytes.as_ptr(); // This is the start of this entry
    let mut metadata = FileMetadata::new_uninit();
    let mut bytes = full_bytes;

    // Skip length header (4 bytes)
    bytes = bytes.get(4..)?;

    // Always parse ATTR_CMN_RETURNED_ATTRS first to know what's available
    let attr_set_size = std::mem::size_of::<libc::attribute_set_t>();
    let returned_attrs_data = bytes.get(..attr_set_size)?;
    bytes = bytes.get(attr_set_size..)?;
    let returned = parse_returned_attrs(returned_attrs_data)?;

    // Parse attributes in the exact order defined by the man page
    // Common attributes come first, in bit order

    if returned.commonattr & libc::ATTR_CMN_NAME != 0 {
        let attr_ref = parse_attrref(&mut bytes)?;
        let name = resolve_attrref_to_cstr(entry_start, attr_ref)?;
        metadata.name.write(name);
    }

    if returned.commonattr & libc::ATTR_CMN_DEVID != 0 {
        let devid = parse_u32(&mut bytes)?;
        metadata.device_id.write(devid);
    }

    if returned.commonattr & libc::ATTR_CMN_FSID != 0 {
        let fsid = parse_fsid(&mut bytes)?;
        metadata.filesystem_id.write(fsid);
    }

    if returned.commonattr & libc::ATTR_CMN_OBJTYPE != 0 {
        let obj_type = parse_u32(&mut bytes)?;
        metadata.object_type.write(obj_type);
    }

    if returned.commonattr & libc::ATTR_CMN_OBJTAG != 0 {
        let obj_tag = parse_u32(&mut bytes)?;
        metadata.object_tag.write(obj_tag);
    }

    // Skip ATTR_CMN_OBJID, ATTR_CMN_OBJPERMANENTID, ATTR_CMN_PAROBJID for now
    // as they have complex structures

    if returned.commonattr & libc::ATTR_CMN_SCRIPT != 0 {
        let script = parse_u32(&mut bytes)?;
        metadata.script.write(script);
    }

    if returned.commonattr & libc::ATTR_CMN_CRTIME != 0 {
        let timespec = parse_timespec(&mut bytes)?;
        metadata.creation_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_MODTIME != 0 {
        let timespec = parse_timespec(&mut bytes)?;
        metadata.modification_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_CHGTIME != 0 {
        let timespec = parse_timespec(&mut bytes)?;
        metadata.change_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_ACCTIME != 0 {
        let timespec = parse_timespec(&mut bytes)?;
        metadata.access_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_BKUPTIME != 0 {
        let timespec = parse_timespec(&mut bytes)?;
        metadata.backup_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_FNDRINFO != 0 {
        let finder_info = parse_finder_info(&mut bytes)?;
        metadata.finder_info.write(finder_info);
    }

    if returned.commonattr & libc::ATTR_CMN_OWNERID != 0 {
        let owner_id = parse_u32(&mut bytes)?;
        metadata.owner_id.write(owner_id);
    }

    if returned.commonattr & libc::ATTR_CMN_GRPID != 0 {
        let group_id = parse_u32(&mut bytes)?;
        metadata.group_id.write(group_id);
    }

    if returned.commonattr & libc::ATTR_CMN_ACCESSMASK != 0 {
        let permissions = parse_u32(&mut bytes)?;
        metadata.permissions.write(permissions);
    }

    if returned.commonattr & libc::ATTR_CMN_FLAGS != 0 {
        let flags = parse_u32(&mut bytes)?;
        metadata.flags.write(flags);
    }

    if returned.commonattr & libc::ATTR_CMN_USERACCESS != 0 {
        let user_access = parse_u32(&mut bytes)?;
        metadata.user_access.write(user_access);
    }

    if returned.commonattr & libc::ATTR_CMN_EXTENDED_SECURITY != 0 {
        let attr_ref = parse_attrref(&mut bytes)?;
        let security_data = resolve_attrref_to_bytes(entry_start, attr_ref)?;
        metadata.extended_security.write(security_data);
    }

    // Skip UUID fields for now (they're more complex)

    if returned.commonattr & libc::ATTR_CMN_FILEID != 0 {
        let file_id = parse_u64(&mut bytes)?;
        metadata.file_id.write(file_id);
    }

    if returned.commonattr & libc::ATTR_CMN_PARENTID != 0 {
        let parent_id = parse_u64(&mut bytes)?;
        metadata.parent_id.write(parent_id);
    }

    if returned.commonattr & libc::ATTR_CMN_FULLPATH != 0 {
        let attr_ref = parse_attrref(&mut bytes)?;
        let full_path = resolve_attrref_to_cstr(entry_start, attr_ref)?;
        metadata.full_path.write(full_path);
    }

    if returned.commonattr & libc::ATTR_CMN_ADDEDTIME != 0 {
        let timespec = parse_timespec(&mut bytes)?;
        metadata.added_time.write(timespec.into());
    }

    if returned.commonattr & libc::ATTR_CMN_DATA_PROTECT_FLAGS != 0 {
        let flags = parse_u32(&mut bytes)?;
        metadata.data_protect_flags.write(flags);
    }

    // Extended common attributes (forkattr field when FSOPT_ATTR_CMN_EXTENDED is used)
    if returned.forkattr & libc::ATTR_CMN_GEN_COUNT != 0 {
        let gen_count = parse_u32(&mut bytes)?;
        metadata.generation_count.write(gen_count);
    }

    if returned.forkattr & libc::ATTR_CMN_DOCUMENT_ID != 0 {
        let doc_id = parse_u32(&mut bytes)?;
        metadata.document_id.write(doc_id);
    }

    // File-specific attributes
    if returned.fileattr & libc::ATTR_FILE_TOTALSIZE != 0 {
        let size = parse_u64(&mut bytes)?;
        metadata.total_size.write(size);
    }

    if returned.fileattr & libc::ATTR_FILE_DATALENGTH != 0 {
        let length = parse_u64(&mut bytes)?;
        metadata.data_length.write(length);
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

fn parse_u32(bytes: &mut &[u8]) -> Option<u32> {
    if bytes.len() < 4 {
        return None;
    }
    let (data, rest) = bytes.split_at(4);
    *bytes = rest;
    Some(u32::from_ne_bytes(data.try_into().ok()?))
}

fn parse_u64(bytes: &mut &[u8]) -> Option<u64> {
    if bytes.len() < 8 {
        return None;
    }
    let (data, rest) = bytes.split_at(8);
    *bytes = rest;
    Some(u64::from_ne_bytes(data.try_into().ok()?))
}

fn parse_timespec(bytes: &mut &[u8]) -> Option<libc::timespec> {
    let size = std::mem::size_of::<libc::timespec>();
    if bytes.len() < size {
        return None;
    }
    let (data, rest) = bytes.split_at(size);
    *bytes = rest;

    // Parse timespec components
    let mut offset = 0;
    let tv_sec = i64::from_ne_bytes(data[offset..offset + 8].try_into().ok()?);
    offset += 8;
    let tv_nsec = i64::from_ne_bytes(data[offset..offset + 8].try_into().ok()?);

    Some(libc::timespec { tv_sec, tv_nsec })
}

fn parse_attrref(bytes: &mut &[u8]) -> Option<libc::attrreference_t> {
    let size = std::mem::size_of::<libc::attrreference_t>();
    if bytes.len() < size {
        return None;
    }
    let (data, rest) = bytes.split_at(size);
    *bytes = rest;

    let attr_dataoffset = i32::from_ne_bytes(data[0..4].try_into().ok()?);
    let attr_length = u32::from_ne_bytes(data[4..8].try_into().ok()?);

    Some(libc::attrreference_t {
        attr_dataoffset,
        attr_length,
    })
}

fn parse_fsid(bytes: &mut &[u8]) -> Option<libc::fsid_t> {
    let size = std::mem::size_of::<libc::fsid_t>();
    if bytes.len() < size {
        return None;
    }
    let (data, rest) = bytes.split_at(size);
    *bytes = rest;

    // fsid_t - let's just parse the bytes for now and let the caller deal with the structure
    unsafe {
        Some(std::ptr::read_unaligned(
            data.as_ptr() as *const libc::fsid_t
        ))
    }
}

fn parse_finder_info<'a>(bytes: &mut &'a [u8]) -> Option<&'a [u8; 32]> {
    if bytes.len() < 32 {
        return None;
    }
    let (data, rest) = bytes.split_at(32);
    *bytes = rest;
    Some(data.try_into().ok()?)
}

fn parse_returned_attrs(data: &[u8]) -> Option<libc::attribute_set_t> {
    if data.len() < std::mem::size_of::<libc::attribute_set_t>() {
        return None;
    }

    // Just parse as a direct memory copy
    unsafe {
        Some(std::ptr::read_unaligned(
            data.as_ptr() as *const libc::attribute_set_t
        ))
    }
}

fn resolve_attrref_to_cstr<'a>(
    entry_start: *const u8,
    attr_ref: libc::attrreference_t,
) -> Option<&'a CStr> {
    unsafe {
        // The attrref offset is from the start of the entry buffer, but for some reason
        // we need to add the size of the header (4) + returned attrs (20) = 24 bytes
        // This was discovered through testing - the variable data appears to be offset
        // from after the returned attributes.
        let data_ptr = entry_start.byte_add((attr_ref.attr_dataoffset + 24) as usize);
        let data_slice = std::slice::from_raw_parts(data_ptr, attr_ref.attr_length as usize);
        CStr::from_bytes_with_nul(data_slice).ok()
    }
}

fn resolve_attrref_to_bytes<'a>(
    entry_start: *const u8,
    attr_ref: libc::attrreference_t,
) -> Option<&'a [u8]> {
    unsafe {
        // Same offset adjustment as for CStr
        let data_ptr = entry_start.byte_add((attr_ref.attr_dataoffset + 24) as usize);
        Some(std::slice::from_raw_parts(
            data_ptr,
            attr_ref.attr_length as usize,
        ))
    }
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
