use crate::attributes::{AttributeKind, AttributeSet};
use crate::metadata::FileMetadata;
use crate::sys::{self, metadata_to_attrlist, safe_fgetattrlist, safe_getattrlist};
use std::ffi::CStr;
use std::io;
use std::mem::{size_of, MaybeUninit};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::path::Path;

/// Gets metadata for a single file using a path.
pub fn get_file_metadata<'a, P: AsRef<Path>>(
    buffer: &'a mut [MaybeUninit<u8>],
    path: P,
    request: AttributeSet,
) -> io::Result<FileMetadata<'a>> {
    let path_cstr = path_to_cstring(path.as_ref())?;
    get_file_metadata_cstr(buffer, &path_cstr, request)
}

/// Gets metadata for a single file using a [`CStr`] path.
///
/// This is more efficient if you already have a [`CStr`].
pub fn get_file_metadata_cstr<'a>(
    buffer: &'a mut [MaybeUninit<u8>],
    path: &CStr,
    request: AttributeSet,
) -> io::Result<FileMetadata<'a>> {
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
pub fn get_file_metadata_fd<'a, F: AsFd>(
    buffer: &'a mut [MaybeUninit<u8>],
    fd: F,
    request: AttributeSet,
) -> io::Result<FileMetadata<'a>> {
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
fn parse_single_entry(mut bytes: &[u8]) -> Option<FileMetadata<'_>> {
    let mut metadata = FileMetadata::new_uninit();

    // Always parse ATTR_CMN_RETURNED_ATTRS first to know what's available
    let returned = unsafe { split_off_read::<libc::attribute_set_t>(&mut bytes) }?;

    // Parse ATTR_CMN_ERROR next if present (comes after RETURNED_ATTRS)
    if returned.commonattr & sys::ATTR_CMN_ERROR != 0 {
        let error_code = unsafe { split_off_read::<u32>(&mut bytes) }?;
        metadata.error.write(error_code);
    }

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

    if returned.commonattr & libc::ATTR_CMN_OBJPERMANENTID != 0 {
        metadata
            .object_permanent_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.commonattr & libc::ATTR_CMN_PAROBJID != 0 {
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

    if returned.fileattr & libc::ATTR_FILE_ALLOCSIZE != 0 {
        let size = unsafe { split_off_read::<libc::off_t>(&mut bytes)? };
        metadata.allocation_size.write(size as _);
    }

    if returned.fileattr & libc::ATTR_FILE_IOBLOCKSIZE != 0 {
        metadata
            .optimal_block_size
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.fileattr & sys::ATTR_FILE_CLUMPSIZE != 0 {
        metadata
            .clump_size
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.fileattr & libc::ATTR_FILE_DEVTYPE != 0 {
        metadata
            .device_type
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.fileattr & libc::ATTR_FILE_DATAALLOCSIZE != 0 {
        let size = unsafe { split_off_read::<libc::off_t>(&mut bytes)? };
        metadata.data_allocation_size.write(size as _);
    }

    if returned.fileattr & libc::ATTR_FILE_RSRCLENGTH != 0 {
        let size = unsafe { split_off_read::<libc::off_t>(&mut bytes)? };
        metadata.resource_length.write(size as _);
    }

    if returned.fileattr & libc::ATTR_FILE_RSRCALLOCSIZE != 0 {
        let size = unsafe { split_off_read::<libc::off_t>(&mut bytes)? };
        metadata.resource_allocation_size.write(size as _);
    }

    if returned.forkattr & libc::ATTR_CMNEXT_RELPATH != 0 {
        let attr_ref = unsafe { split_off_read::<libc::attrreference_t>(&mut bytes) }?;
        let path = resolve_attrref_to_cstr(attr_ref, bytes)?;
        metadata.rel_path.write(path);
    }

    if returned.forkattr & libc::ATTR_CMNEXT_PRIVATESIZE != 0 {
        let size = unsafe { split_off_read::<libc::off_t>(&mut bytes)? };
        metadata.private_size.write(size as _);
    }

    if returned.forkattr & libc::ATTR_CMNEXT_LINKID != 0 {
        metadata
            .link_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.forkattr & libc::ATTR_CMNEXT_NOFIRMLINKPATH != 0 {
        let attr_ref = unsafe { split_off_read::<libc::attrreference_t>(&mut bytes) }?;
        let path = resolve_attrref_to_cstr(attr_ref, bytes)?;
        metadata.no_firmlink_path.write(path);
    }

    if returned.forkattr & libc::ATTR_CMNEXT_REALDEVID != 0 {
        metadata
            .real_dev_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.forkattr & libc::ATTR_CMNEXT_REALFSID != 0 {
        metadata
            .real_fs_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.forkattr & libc::ATTR_CMNEXT_CLONEID != 0 {
        metadata
            .clone_id
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.forkattr & libc::ATTR_CMNEXT_EXT_FLAGS != 0 {
        // TODO: define a bitflags with the values specified in the man page.
        metadata
            .ext_flags
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    if returned.forkattr & libc::ATTR_CMNEXT_RECURSIVE_GENCOUNT != 0 {
        metadata
            .recursive_gen_count
            .write(unsafe { split_off_read(&mut bytes)? });
    }

    // TODO: ATTR_CMNEXT_ATTRIBUTION_TAG
    // TODO: ATTR_CMNEXT_CLONE_REFCNT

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

fn convert_returned_attrs(returned: &libc::attribute_set_t) -> AttributeSet {
    let mut metadata = AttributeSet::empty();

    // Common attributes
    if returned.commonattr & libc::ATTR_CMN_NAME != 0 {
        metadata |= AttributeKind::Name;
    }
    if returned.commonattr & sys::ATTR_CMN_ERROR != 0 {
        metadata |= AttributeKind::Error;
    }
    if returned.commonattr & libc::ATTR_CMN_DEVID != 0 {
        metadata |= AttributeKind::DeviceId;
    }
    if returned.commonattr & libc::ATTR_CMN_FSID != 0 {
        metadata |= AttributeKind::FilesystemId;
    }
    if returned.commonattr & libc::ATTR_CMN_OBJTYPE != 0 {
        metadata |= AttributeKind::ObjectType;
    }
    if returned.commonattr & libc::ATTR_CMN_OBJTAG != 0 {
        metadata |= AttributeKind::ObjectTag;
    }
    if returned.commonattr & libc::ATTR_CMN_OBJPERMANENTID != 0 {
        metadata |= AttributeKind::PermanentObjectId;
    }
    if returned.commonattr & libc::ATTR_CMN_PAROBJID != 0 {
        metadata |= AttributeKind::ParentObjectId;
    }
    if returned.commonattr & libc::ATTR_CMN_SCRIPT != 0 {
        metadata |= AttributeKind::Script;
    }
    if returned.commonattr & libc::ATTR_CMN_CRTIME != 0 {
        metadata |= AttributeKind::CreationTime;
    }
    if returned.commonattr & libc::ATTR_CMN_MODTIME != 0 {
        metadata |= AttributeKind::ModificationTime;
    }
    if returned.commonattr & libc::ATTR_CMN_CHGTIME != 0 {
        metadata |= AttributeKind::ChangeTime;
    }
    if returned.commonattr & libc::ATTR_CMN_ACCTIME != 0 {
        metadata |= AttributeKind::AccessTime;
    }
    if returned.commonattr & libc::ATTR_CMN_BKUPTIME != 0 {
        metadata |= AttributeKind::BackupTime;
    }
    if returned.commonattr & libc::ATTR_CMN_FNDRINFO != 0 {
        metadata |= AttributeKind::FinderInfo;
    }
    if returned.commonattr & libc::ATTR_CMN_OWNERID != 0 {
        metadata |= AttributeKind::OwnerId;
    }
    if returned.commonattr & libc::ATTR_CMN_GRPID != 0 {
        metadata |= AttributeKind::GroupId;
    }
    if returned.commonattr & libc::ATTR_CMN_ACCESSMASK != 0 {
        metadata |= AttributeKind::Permissions;
    }
    if returned.commonattr & libc::ATTR_CMN_FLAGS != 0 {
        metadata |= AttributeKind::Flags;
    }
    if returned.commonattr & libc::ATTR_CMN_GEN_COUNT != 0 {
        metadata |= AttributeKind::GenerationCount;
    }
    if returned.commonattr & libc::ATTR_CMN_DOCUMENT_ID != 0 {
        metadata |= AttributeKind::DocumentId;
    }
    if returned.commonattr & libc::ATTR_CMN_USERACCESS != 0 {
        metadata |= AttributeKind::UserAccess;
    }
    if returned.commonattr & libc::ATTR_CMN_UUID != 0 {
        metadata |= AttributeKind::Uuid;
    }
    if returned.commonattr & libc::ATTR_CMN_GRPUUID != 0 {
        metadata |= AttributeKind::GroupUuid;
    }
    if returned.commonattr & libc::ATTR_CMN_FILEID != 0 {
        metadata |= AttributeKind::FileId;
    }
    if returned.commonattr & libc::ATTR_CMN_PARENTID != 0 {
        metadata |= AttributeKind::ParentId;
    }
    if returned.commonattr & libc::ATTR_CMN_FULLPATH != 0 {
        metadata |= AttributeKind::FullPath;
    }
    if returned.commonattr & libc::ATTR_CMN_ADDEDTIME != 0 {
        metadata |= AttributeKind::AddedTime;
    }
    if returned.commonattr & libc::ATTR_CMN_DATA_PROTECT_FLAGS != 0 {
        metadata |= AttributeKind::DataProtectFlags;
    }

    // File attributes
    if returned.fileattr & libc::ATTR_FILE_TOTALSIZE != 0 {
        metadata |= AttributeKind::TotalSize;
    }
    if returned.fileattr & libc::ATTR_FILE_ALLOCSIZE != 0 {
        metadata |= AttributeKind::AllocationSize;
    }
    if returned.fileattr & libc::ATTR_FILE_IOBLOCKSIZE != 0 {
        metadata |= AttributeKind::OptimalBlockSize;
    }
    if returned.fileattr & sys::ATTR_FILE_CLUMPSIZE != 0 {
        metadata |= AttributeKind::ClumpSize;
    }
    if returned.fileattr & libc::ATTR_FILE_DEVTYPE != 0 {
        metadata |= AttributeKind::DeviceType;
    }
    if returned.fileattr & libc::ATTR_FILE_DATALENGTH != 0 {
        metadata |= AttributeKind::DataLength;
    }
    if returned.fileattr & libc::ATTR_FILE_DATAALLOCSIZE != 0 {
        metadata |= AttributeKind::DataAllocationSize;
    }
    if returned.fileattr & libc::ATTR_FILE_RSRCLENGTH != 0 {
        metadata |= AttributeKind::ResourceLength;
    }
    if returned.fileattr & libc::ATTR_FILE_RSRCALLOCSIZE != 0 {
        metadata |= AttributeKind::ResourceAllocationSize;
    }

    metadata
}

/// Converts a [`Path`] to a [`CString`], handling the conversion safely.
fn path_to_cstring(path: &Path) -> io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;

    let bytes = path.as_os_str().as_bytes();
    std::ffi::CString::new(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path contains null bytes"))
}
