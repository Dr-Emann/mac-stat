use crate::bitflags::Metadata;
use crate::sys;
use crate::time::FileTime;
use std::ffi::CStr;
use std::io;
use std::mem::MaybeUninit;

/// Represents the file metadata returned by the system.
///
/// This struct provides safe access to the attributes requested in a
/// [`get_file_metadata`] call. The data is borrowed from the underlying buffer,
/// so this struct cannot outlive the buffer.
pub struct FileMetadata<'a> {
    pub(crate) returned: Metadata, // What was actually returned by the system

    // Pre-filled fields based on what's in the buffer
    pub(crate) name: MaybeUninit<&'a CStr>,
    pub(crate) full_path: MaybeUninit<&'a CStr>,
    pub(crate) error: MaybeUninit<u32>,

    // Common attributes
    pub(crate) device_id: MaybeUninit<libc::dev_t>,
    pub(crate) filesystem_id: MaybeUninit<libc::fsid_t>,
    pub(crate) object_type: MaybeUninit<sys::fsobj_type_t>,
    pub(crate) object_tag: MaybeUninit<sys::fsobj_tag_t>,
    pub(crate) object_id: MaybeUninit<sys::fsobj_id_t>,
    pub(crate) object_permanent_id: MaybeUninit<sys::fsobj_id_t>,
    pub(crate) object_parent_object_id: MaybeUninit<sys::fsobj_id_t>,
    pub(crate) script: MaybeUninit<sys::text_encoding_t>,
    pub(crate) creation_time: MaybeUninit<FileTime>,
    pub(crate) modification_time: MaybeUninit<FileTime>,
    pub(crate) change_time: MaybeUninit<FileTime>,
    pub(crate) access_time: MaybeUninit<FileTime>,
    pub(crate) backup_time: MaybeUninit<FileTime>,
    pub(crate) added_time: MaybeUninit<FileTime>,
    pub(crate) finder_info: MaybeUninit<[u8; 32]>,
    pub(crate) owner_id: MaybeUninit<libc::uid_t>,
    pub(crate) group_id: MaybeUninit<libc::gid_t>,
    pub(crate) permissions: MaybeUninit<u32>,
    pub(crate) flags: MaybeUninit<u32>,
    pub(crate) generation_count: MaybeUninit<u32>,
    pub(crate) document_id: MaybeUninit<u32>,
    pub(crate) user_access: MaybeUninit<u32>,

    // TODO: extended security type
    // pub(crate) extended_security: MaybeUninit<...>,
    pub(crate) uuid: MaybeUninit<u128>,
    pub(crate) group_uuid: MaybeUninit<u128>,

    pub(crate) file_id: MaybeUninit<u64>,
    pub(crate) parent_id: MaybeUninit<u64>,
    pub(crate) data_protect_flags: MaybeUninit<u32>,

    // File-specific attributes
    pub(crate) total_size: MaybeUninit<u64>,
    pub(crate) allocation_size: MaybeUninit<u64>,
    pub(crate) optimal_block_size: MaybeUninit<u32>,
    pub(crate) clump_size: MaybeUninit<u32>,
    pub(crate) device_type: MaybeUninit<u32>,
    pub(crate) file_type: MaybeUninit<u32>,
    pub(crate) fork_count: MaybeUninit<u32>,
    pub(crate) fork_list: MaybeUninit<&'a [u8]>,
    pub(crate) data_length: MaybeUninit<u64>,
    pub(crate) data_allocation_size: MaybeUninit<u64>,
    pub(crate) resource_length: MaybeUninit<u64>,
    pub(crate) resource_allocation_size: MaybeUninit<u64>,

    // Extended common attributes (when FSOPT_ATTR_CMN_EXTENDED is used)
    pub(crate) rel_path: MaybeUninit<&'a CStr>,
    pub(crate) private_size: MaybeUninit<u64>,
    pub(crate) link_id: MaybeUninit<u64>,
    pub(crate) no_firmlink_path: MaybeUninit<&'a CStr>,
    pub(crate) real_dev_id: MaybeUninit<libc::dev_t>,
    pub(crate) real_fs_id: MaybeUninit<libc::fsid_t>,
    pub(crate) clone_id: MaybeUninit<u64>,
    pub(crate) ext_flags: MaybeUninit<u64>,
    pub(crate) recursive_gen_count: MaybeUninit<u64>,
    pub(crate) attribution_tag: MaybeUninit<u64>,
    pub(crate) clone_ref_count: MaybeUninit<u32>,

    // Special attributes
    pub(crate) returned_attrs: MaybeUninit<crate::bitflags::Metadata>,
}

impl<'a> FileMetadata<'a> {
    /// Creates a new uninitialized [`FileMetadata`] instance.
    ///
    /// This is used internally during parsing to create a metadata struct
    /// with all fields uninitialized, which are then filled as they're parsed.
    pub(crate) fn new_uninit() -> Self {
        Self {
            returned: Metadata::empty(),
            name: MaybeUninit::uninit(),
            full_path: MaybeUninit::uninit(),
            error: MaybeUninit::uninit(),
            device_id: MaybeUninit::uninit(),
            filesystem_id: MaybeUninit::uninit(),
            object_type: MaybeUninit::uninit(),
            object_tag: MaybeUninit::uninit(),
            object_id: MaybeUninit::uninit(),
            object_permanent_id: MaybeUninit::uninit(),
            object_parent_object_id: MaybeUninit::uninit(),
            script: MaybeUninit::uninit(),
            creation_time: MaybeUninit::uninit(),
            modification_time: MaybeUninit::uninit(),
            change_time: MaybeUninit::uninit(),
            access_time: MaybeUninit::uninit(),
            backup_time: MaybeUninit::uninit(),
            added_time: MaybeUninit::uninit(),
            finder_info: MaybeUninit::uninit(),
            owner_id: MaybeUninit::uninit(),
            group_id: MaybeUninit::uninit(),
            permissions: MaybeUninit::uninit(),
            flags: MaybeUninit::uninit(),
            user_access: MaybeUninit::uninit(),
            uuid: MaybeUninit::uninit(),
            group_uuid: MaybeUninit::uninit(),
            file_id: MaybeUninit::uninit(),
            parent_id: MaybeUninit::uninit(),
            data_protect_flags: MaybeUninit::uninit(),
            generation_count: MaybeUninit::uninit(),
            document_id: MaybeUninit::uninit(),
            total_size: MaybeUninit::uninit(),
            allocation_size: MaybeUninit::uninit(),
            optimal_block_size: MaybeUninit::uninit(),
            clump_size: MaybeUninit::uninit(),
            device_type: MaybeUninit::uninit(),
            file_type: MaybeUninit::uninit(),
            fork_count: MaybeUninit::uninit(),
            fork_list: MaybeUninit::uninit(),
            data_length: MaybeUninit::uninit(),
            data_allocation_size: MaybeUninit::uninit(),
            resource_length: MaybeUninit::uninit(),
            resource_allocation_size: MaybeUninit::uninit(),
            rel_path: MaybeUninit::uninit(),
            private_size: MaybeUninit::uninit(),
            link_id: MaybeUninit::uninit(),
            no_firmlink_path: MaybeUninit::uninit(),
            real_dev_id: MaybeUninit::uninit(),
            real_fs_id: MaybeUninit::uninit(),
            clone_id: MaybeUninit::uninit(),
            ext_flags: MaybeUninit::uninit(),
            recursive_gen_count: MaybeUninit::uninit(),
            attribution_tag: MaybeUninit::uninit(),
            clone_ref_count: MaybeUninit::uninit(),
            returned_attrs: MaybeUninit::uninit(),
        }
    }

    /// Returns which attributes were actually retrieved.
    ///
    /// This tells you which attributes are available and can be safely accessed
    /// using the getter methods. This may be a subset of what was requested if
    /// some attributes are not supported by the filesystem or file type.
    pub fn available_fields(&self) -> Metadata {
        self.returned
    }

    /// Returns the file name, if requested and available.
    pub fn name(&self) -> Option<&'a CStr> {
        if self.returned.contains(Metadata::NAME) {
            Some(unsafe { self.name.assume_init() })
        } else {
            None
        }
    }

    /// Returns the full path, if requested and available.
    pub fn full_path(&self) -> Option<&'a CStr> {
        if self.returned.contains(Metadata::FULL_PATH) {
            Some(unsafe { self.full_path.assume_init() })
        } else {
            None
        }
    }

    /// Returns the error code for this directory entry, if requested and available.
    ///
    /// Only available when using getattrlistbulk operations. A non-zero value indicates
    /// an error occurred while processing this directory entry.
    pub fn error(&self) -> Option<io::Result<()>> {
        if self.returned.contains(Metadata::ERROR) {
            let error = unsafe { self.error.assume_init() };
            Some(if error != 0 {
                Err(io::Error::from_raw_os_error(error as _))
            } else {
                Ok(())
            })
        } else {
            None
        }
    }

    /// Returns the file size in bytes, if requested and available.
    ///
    /// This will return the total size if available, otherwise the data length.
    pub fn size(&self) -> Option<u64> {
        if self.returned.contains(Metadata::TOTAL_SIZE) {
            Some(unsafe { self.total_size.assume_init() })
        } else if self.returned.contains(Metadata::DATA_LENGTH) {
            Some(unsafe { self.data_length.assume_init() })
        } else {
            None
        }
    }

    /// Returns the total file size, if requested and available.
    pub fn total_size(&self) -> Option<u64> {
        if self.returned.contains(Metadata::TOTAL_SIZE) {
            Some(unsafe { self.total_size.assume_init() })
        } else {
            None
        }
    }

    /// Returns the data fork length, if requested and available.
    pub fn data_length(&self) -> Option<u64> {
        if self.returned.contains(Metadata::DATA_LENGTH) {
            Some(unsafe { self.data_length.assume_init() })
        } else {
            None
        }
    }

    /// Returns the creation time, if requested and available.
    pub fn creation_time(&self) -> Option<FileTime> {
        if self.returned.contains(Metadata::CREATION_TIME) {
            Some(unsafe { self.creation_time.assume_init() })
        } else {
            None
        }
    }

    /// Returns the modification time, if requested and available.
    pub fn modification_time(&self) -> Option<FileTime> {
        if self.returned.contains(Metadata::MODIFICATION_TIME) {
            Some(unsafe { self.modification_time.assume_init() })
        } else {
            None
        }
    }

    /// Returns the change time (when metadata was last modified), if requested and available.
    pub fn change_time(&self) -> Option<FileTime> {
        if self.returned.contains(Metadata::CHANGE_TIME) {
            Some(unsafe { self.change_time.assume_init() })
        } else {
            None
        }
    }

    /// Returns the access time, if requested and available.
    pub fn access_time(&self) -> Option<FileTime> {
        if self.returned.contains(Metadata::ACCESS_TIME) {
            Some(unsafe { self.access_time.assume_init() })
        } else {
            None
        }
    }

    /// Returns the backup time, if requested and available.
    pub fn backup_time(&self) -> Option<FileTime> {
        if self.returned.contains(Metadata::BACKUP_TIME) {
            Some(unsafe { self.backup_time.assume_init() })
        } else {
            None
        }
    }

    /// Returns the time the file was added to its directory, if requested and available.
    pub fn added_time(&self) -> Option<FileTime> {
        if self.returned.contains(Metadata::ADDED_TIME) {
            Some(unsafe { self.added_time.assume_init() })
        } else {
            None
        }
    }

    /// Returns the file permissions, if requested and available.
    pub fn permissions(&self) -> Option<u32> {
        if self.returned.contains(Metadata::PERMISSIONS) {
            Some(unsafe { self.permissions.assume_init() })
        } else {
            None
        }
    }

    /// Returns the owner user ID, if requested and available.
    pub fn owner_id(&self) -> Option<u32> {
        if self.returned.contains(Metadata::OWNER_ID) {
            Some(unsafe { self.owner_id.assume_init() })
        } else {
            None
        }
    }

    /// Returns the group ID, if requested and available.
    pub fn group_id(&self) -> Option<u32> {
        if self.returned.contains(Metadata::GROUP_ID) {
            Some(unsafe { self.group_id.assume_init() })
        } else {
            None
        }
    }

    /// Returns the file flags, if requested and available.
    pub fn flags(&self) -> Option<u32> {
        if self.returned.contains(Metadata::FLAGS) {
            Some(unsafe { self.flags.assume_init() })
        } else {
            None
        }
    }

    /// Returns the effective user access permissions, if requested and available.
    pub fn user_access(&self) -> Option<u32> {
        if self.returned.contains(Metadata::USER_ACCESS) {
            Some(unsafe { self.user_access.assume_init() })
        } else {
            None
        }
    }

    /// Returns the file ID, if requested and available.
    pub fn file_id(&self) -> Option<u64> {
        if self.returned.contains(Metadata::FILE_ID) {
            Some(unsafe { self.file_id.assume_init() })
        } else {
            None
        }
    }

    /// Returns the parent directory ID, if requested and available.
    pub fn parent_id(&self) -> Option<u64> {
        if self.returned.contains(Metadata::PARENT_ID) {
            Some(unsafe { self.parent_id.assume_init() })
        } else {
            None
        }
    }

    /// Returns the device ID, if requested and available.
    pub fn device_id(&self) -> Option<libc::dev_t> {
        if self.returned.contains(Metadata::DEVICE_ID) {
            Some(unsafe { self.device_id.assume_init() })
        } else {
            None
        }
    }

    /// Returns the filesystem ID, if requested and available.
    pub fn filesystem_id(&self) -> Option<libc::fsid_t> {
        if self.returned.contains(Metadata::FILESYSTEM_ID) {
            Some(unsafe { self.filesystem_id.assume_init() })
        } else {
            None
        }
    }

    /// Returns the object type, if requested and available.
    pub fn object_type(&self) -> Option<u32> {
        if self.returned.contains(Metadata::OBJECT_TYPE) {
            Some(unsafe { self.object_type.assume_init() })
        } else {
            None
        }
    }

    /// Returns the 32-byte Finder info, if requested and available.
    pub fn finder_info(&self) -> Option<&[u8; 32]> {
        if self.returned.contains(Metadata::FINDER_INFO) {
            Some(unsafe { self.finder_info.assume_init_ref() })
        } else {
            None
        }
    }

    /// Returns the generation count, if requested and available.
    ///
    /// This tracks the number of times the data in a file has been modified.
    pub fn generation_count(&self) -> Option<u32> {
        if self.returned.contains(Metadata::GENERATION_COUNT) {
            Some(unsafe { self.generation_count.assume_init() })
        } else {
            None
        }
    }

    /// Returns the document ID, if requested and available.
    ///
    /// This is a value assigned by the kernel to track the data regardless
    /// of where it gets moved.
    pub fn document_id(&self) -> Option<u32> {
        if self.returned.contains(Metadata::DOCUMENT_ID) {
            Some(unsafe { self.document_id.assume_init() })
        } else {
            None
        }
    }

    /// Returns the data protection flags, if requested and available.
    pub fn data_protect_flags(&self) -> Option<u32> {
        if self.returned.contains(Metadata::DATA_PROTECT_FLAGS) {
            Some(unsafe { self.data_protect_flags.assume_init() })
        } else {
            None
        }
    }

    /// Returns the allocation size (physical size of all forks), if requested and available.
    pub fn allocation_size(&self) -> Option<u64> {
        if self.returned.contains(Metadata::ALLOCATION_SIZE) {
            Some(unsafe { self.allocation_size.assume_init() })
        } else {
            None
        }
    }

    /// Returns the optimal block size for reading/writing, if requested and available.
    pub fn optimal_block_size(&self) -> Option<u32> {
        if self.returned.contains(Metadata::OPTIMAL_BLOCK_SIZE) {
            Some(unsafe { self.optimal_block_size.assume_init() })
        } else {
            None
        }
    }

    /// Returns the allocation clump size for this file, if requested and available.
    pub fn clump_size(&self) -> Option<u32> {
        if self.returned.contains(Metadata::CLUMP_SIZE) {
            Some(unsafe { self.clump_size.assume_init() })
        } else {
            None
        }
    }

    /// Returns the device type for special device files, if requested and available.
    pub fn device_type(&self) -> Option<u32> {
        if self.returned.contains(Metadata::DEVICE_TYPE) {
            Some(unsafe { self.device_type.assume_init() })
        } else {
            None
        }
    }

    /// Returns the file type (deprecated), if requested and available.
    pub fn file_type(&self) -> Option<u32> {
        if self.returned.contains(Metadata::FILE_TYPE) {
            Some(unsafe { self.file_type.assume_init() })
        } else {
            None
        }
    }

    /// Returns the number of forks in the file, if requested and available.
    pub fn fork_count(&self) -> Option<u32> {
        if self.returned.contains(Metadata::FORK_COUNT) {
            Some(unsafe { self.fork_count.assume_init() })
        } else {
            None
        }
    }

    /// Returns the data allocation size (physical size of data fork), if requested and available.
    pub fn data_allocation_size(&self) -> Option<u64> {
        if self.returned.contains(Metadata::DATA_ALLOCATION_SIZE) {
            Some(unsafe { self.data_allocation_size.assume_init() })
        } else {
            None
        }
    }

    /// Returns the resource fork length, if requested and available.
    pub fn resource_length(&self) -> Option<u64> {
        if self.returned.contains(Metadata::RESOURCE_LENGTH) {
            Some(unsafe { self.resource_length.assume_init() })
        } else {
            None
        }
    }

    /// Returns the resource fork allocation size, if requested and available.
    pub fn resource_allocation_size(&self) -> Option<u64> {
        if self.returned.contains(Metadata::RESOURCE_ALLOCATION_SIZE) {
            Some(unsafe { self.resource_allocation_size.assume_init() })
        } else {
            None
        }
    }

    /// Returns the returned attributes information, if requested and available.
    ///
    /// This tells you which attributes were actually returned by the system.
    pub fn returned_attrs(&self) -> Option<crate::bitflags::Metadata> {
        if self.returned.contains(Metadata::RETURNED_ATTRS) {
            Some(unsafe { self.returned_attrs.assume_init() })
        } else {
            None
        }
    }
}
