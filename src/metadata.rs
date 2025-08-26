use crate::attr::{cmn, dir, file, AttributeSet};
use crate::sys;
use crate::time::FileTime;
use std::ffi::CStr;
use std::mem::MaybeUninit;

/// Represents the file metadata returned by the system.
///
/// This struct provides safe access to the attributes requested in a
/// metadata call. The data is borrowed from the underlying buffer,
/// so this struct cannot outlive the buffer.
pub struct Metadata<'a> {
    pub(crate) returned: AttributeSet, // What was actually returned by the system

    // Common attributes
    pub(crate) error: MaybeUninit<u32>,
    pub(crate) name: MaybeUninit<&'a CStr>,
    pub(crate) device_id: MaybeUninit<libc::dev_t>,
    pub(crate) filesystem_id: MaybeUninit<u64>,
    pub(crate) object_type: MaybeUninit<sys::fsobj_type_t>,
    pub(crate) object_tag: MaybeUninit<sys::fsobj_tag_t>,
    pub(crate) object_permanent_id: MaybeUninit<sys::fsobj_id_t>,
    pub(crate) object_parent_object_id: MaybeUninit<sys::fsobj_id_t>,
    pub(crate) script: MaybeUninit<sys::text_encoding_t>,
    pub(crate) creation_time: MaybeUninit<FileTime>,
    pub(crate) modification_time: MaybeUninit<FileTime>,
    pub(crate) change_time: MaybeUninit<FileTime>,
    pub(crate) access_time: MaybeUninit<FileTime>,
    pub(crate) backup_time: MaybeUninit<FileTime>,
    pub(crate) finder_info: MaybeUninit<[u8; 32]>,
    pub(crate) owner_id: MaybeUninit<libc::uid_t>,
    pub(crate) group_id: MaybeUninit<libc::gid_t>,
    pub(crate) permissions: MaybeUninit<u32>,
    pub(crate) flags: MaybeUninit<u32>,
    pub(crate) generation_count: MaybeUninit<u32>,
    pub(crate) document_id: MaybeUninit<u32>,
    pub(crate) user_access: MaybeUninit<u32>,
    pub(crate) uuid: MaybeUninit<u128>,
    pub(crate) group_uuid: MaybeUninit<u128>,
    pub(crate) file_id: MaybeUninit<u64>,
    pub(crate) parent_id: MaybeUninit<u64>,
    pub(crate) full_path: MaybeUninit<&'a CStr>,
    pub(crate) added_time: MaybeUninit<FileTime>,
    pub(crate) data_protect_flags: MaybeUninit<u32>,

    // Extended common attributes
    pub(crate) rel_path: MaybeUninit<&'a CStr>,
    pub(crate) private_size: MaybeUninit<u64>,
    pub(crate) link_id: MaybeUninit<u64>,
    pub(crate) no_firmlink_path: MaybeUninit<&'a CStr>,
    pub(crate) real_dev_id: MaybeUninit<libc::dev_t>,
    pub(crate) real_fs_id: MaybeUninit<u64>,
    pub(crate) clone_id: MaybeUninit<u64>,
    pub(crate) ext_flags: MaybeUninit<u64>,
    pub(crate) recursive_gen_count: MaybeUninit<u64>,

    // Directory-specific attributes
    pub(crate) dir_link_count: MaybeUninit<u32>,
    pub(crate) dir_entry_count: MaybeUninit<u32>,
    pub(crate) dir_mount_status: MaybeUninit<u32>,
    pub(crate) dir_allocation_size: MaybeUninit<libc::off_t>,
    pub(crate) dir_optimal_block_size: MaybeUninit<u32>,
    pub(crate) dir_data_length: MaybeUninit<libc::off_t>,

    // File-specific attributes (includes unused fields)
    pub(crate) _file_link_count: MaybeUninit<()>,
    pub(crate) total_size: MaybeUninit<u64>,
    pub(crate) allocation_size: MaybeUninit<u64>,
    pub(crate) optimal_block_size: MaybeUninit<u32>,
    pub(crate) clump_size: MaybeUninit<u32>,
    pub(crate) device_type: MaybeUninit<u32>,
    pub(crate) data_length: MaybeUninit<u64>,
    pub(crate) data_allocation_size: MaybeUninit<u64>,
    pub(crate) resource_length: MaybeUninit<u64>,
    pub(crate) resource_allocation_size: MaybeUninit<u64>,
}

impl<'a> Metadata<'a> {
    /// Creates a new uninitialized [`Metadata`] instance.
    ///
    /// This is used internally during parsing to create a metadata struct
    /// with all fields uninitialized, which are then filled as they're parsed.
    pub(crate) const fn new_uninit() -> Self {
        Self {
            returned: AttributeSet::empty(),
            error: MaybeUninit::uninit(),
            name: MaybeUninit::uninit(),
            device_id: MaybeUninit::uninit(),
            filesystem_id: MaybeUninit::uninit(),
            object_type: MaybeUninit::uninit(),
            object_tag: MaybeUninit::uninit(),
            object_permanent_id: MaybeUninit::uninit(),
            object_parent_object_id: MaybeUninit::uninit(),
            script: MaybeUninit::uninit(),
            creation_time: MaybeUninit::uninit(),
            modification_time: MaybeUninit::uninit(),
            change_time: MaybeUninit::uninit(),
            access_time: MaybeUninit::uninit(),
            backup_time: MaybeUninit::uninit(),
            finder_info: MaybeUninit::uninit(),
            owner_id: MaybeUninit::uninit(),
            group_id: MaybeUninit::uninit(),
            permissions: MaybeUninit::uninit(),
            flags: MaybeUninit::uninit(),
            generation_count: MaybeUninit::uninit(),
            document_id: MaybeUninit::uninit(),
            user_access: MaybeUninit::uninit(),
            uuid: MaybeUninit::uninit(),
            group_uuid: MaybeUninit::uninit(),
            file_id: MaybeUninit::uninit(),
            parent_id: MaybeUninit::uninit(),
            full_path: MaybeUninit::uninit(),
            added_time: MaybeUninit::uninit(),
            data_protect_flags: MaybeUninit::uninit(),
            rel_path: MaybeUninit::uninit(),
            private_size: MaybeUninit::uninit(),
            link_id: MaybeUninit::uninit(),
            no_firmlink_path: MaybeUninit::uninit(),
            real_dev_id: MaybeUninit::uninit(),
            real_fs_id: MaybeUninit::uninit(),
            clone_id: MaybeUninit::uninit(),
            ext_flags: MaybeUninit::uninit(),
            recursive_gen_count: MaybeUninit::uninit(),
            dir_link_count: MaybeUninit::uninit(),
            dir_entry_count: MaybeUninit::uninit(),
            dir_mount_status: MaybeUninit::uninit(),
            dir_allocation_size: MaybeUninit::uninit(),
            dir_optimal_block_size: MaybeUninit::uninit(),
            dir_data_length: MaybeUninit::uninit(),
            _file_link_count: MaybeUninit::uninit(),
            total_size: MaybeUninit::uninit(),
            allocation_size: MaybeUninit::uninit(),
            optimal_block_size: MaybeUninit::uninit(),
            clump_size: MaybeUninit::uninit(),
            device_type: MaybeUninit::uninit(),
            data_length: MaybeUninit::uninit(),
            data_allocation_size: MaybeUninit::uninit(),
            resource_length: MaybeUninit::uninit(),
            resource_allocation_size: MaybeUninit::uninit(),
        }
    }

    /// Returns which attributes were actually retrieved.
    ///
    /// This tells you which attributes are available and can be safely accessed
    /// using the getter methods. This may be a subset of what was requested if
    /// some attributes are not supported by the filesystem or file type.
    pub fn available_fields(&self) -> AttributeSet {
        self.returned
    }

    // Getter methods for all fields
    pub fn error(&self) -> Option<u32> {
        if self.returned.contains(cmn::ERROR) {
            Some(unsafe { self.error.assume_init() })
        } else {
            None
        }
    }

    pub fn name(&self) -> Option<&'a CStr> {
        if self.returned.contains(cmn::NAME) {
            Some(unsafe { self.name.assume_init() })
        } else {
            None
        }
    }

    pub fn device_id(&self) -> Option<libc::dev_t> {
        if self.returned.contains(cmn::DEVICE_ID) {
            Some(unsafe { self.device_id.assume_init() })
        } else {
            None
        }
    }

    pub fn filesystem_id(&self) -> Option<u64> {
        if self.returned.contains(cmn::FILESYSTEM_ID) {
            Some(unsafe { self.filesystem_id.assume_init() })
        } else {
            None
        }
    }

    pub fn object_type(&self) -> Option<sys::fsobj_type_t> {
        if self.returned.contains(cmn::OBJECT_TYPE) {
            Some(unsafe { self.object_type.assume_init() })
        } else {
            None
        }
    }

    pub fn object_tag(&self) -> Option<sys::fsobj_tag_t> {
        if self.returned.contains(cmn::OBJECT_TAG) {
            Some(unsafe { self.object_tag.assume_init() })
        } else {
            None
        }
    }

    pub fn object_permanent_id(&self) -> Option<sys::fsobj_id_t> {
        if self.returned.contains(cmn::PERMANENT_OBJECT_ID) {
            Some(unsafe { self.object_permanent_id.assume_init() })
        } else {
            None
        }
    }

    pub fn object_parent_object_id(&self) -> Option<sys::fsobj_id_t> {
        if self.returned.contains(cmn::PARENT_OBJECT_ID) {
            Some(unsafe { self.object_parent_object_id.assume_init() })
        } else {
            None
        }
    }

    pub fn script(&self) -> Option<sys::text_encoding_t> {
        if self.returned.contains(cmn::SCRIPT) {
            Some(unsafe { self.script.assume_init() })
        } else {
            None
        }
    }

    pub fn creation_time(&self) -> Option<FileTime> {
        if self.returned.contains(cmn::CREATION_TIME) {
            Some(unsafe { self.creation_time.assume_init() })
        } else {
            None
        }
    }

    pub fn modification_time(&self) -> Option<FileTime> {
        if self.returned.contains(cmn::MODIFICATION_TIME) {
            Some(unsafe { self.modification_time.assume_init() })
        } else {
            None
        }
    }

    pub fn change_time(&self) -> Option<FileTime> {
        if self.returned.contains(cmn::CHANGE_TIME) {
            Some(unsafe { self.change_time.assume_init() })
        } else {
            None
        }
    }

    pub fn access_time(&self) -> Option<FileTime> {
        if self.returned.contains(cmn::ACCESS_TIME) {
            Some(unsafe { self.access_time.assume_init() })
        } else {
            None
        }
    }

    pub fn backup_time(&self) -> Option<FileTime> {
        if self.returned.contains(cmn::BACKUP_TIME) {
            Some(unsafe { self.backup_time.assume_init() })
        } else {
            None
        }
    }

    pub fn finder_info(&self) -> Option<[u8; 32]> {
        if self.returned.contains(cmn::FINDER_INFO) {
            Some(unsafe { self.finder_info.assume_init() })
        } else {
            None
        }
    }

    pub fn owner_id(&self) -> Option<libc::uid_t> {
        if self.returned.contains(cmn::OWNER_ID) {
            Some(unsafe { self.owner_id.assume_init() })
        } else {
            None
        }
    }

    pub fn group_id(&self) -> Option<libc::gid_t> {
        if self.returned.contains(cmn::GROUP_ID) {
            Some(unsafe { self.group_id.assume_init() })
        } else {
            None
        }
    }

    pub fn permissions(&self) -> Option<u32> {
        if self.returned.contains(cmn::PERMISSIONS) {
            Some(unsafe { self.permissions.assume_init() })
        } else {
            None
        }
    }

    pub fn flags(&self) -> Option<u32> {
        if self.returned.contains(cmn::FLAGS) {
            Some(unsafe { self.flags.assume_init() })
        } else {
            None
        }
    }

    pub fn generation_count(&self) -> Option<u32> {
        if self.returned.contains(cmn::GENERATION_COUNT) {
            Some(unsafe { self.generation_count.assume_init() })
        } else {
            None
        }
    }

    pub fn document_id(&self) -> Option<u32> {
        if self.returned.contains(cmn::DOCUMENT_ID) {
            Some(unsafe { self.document_id.assume_init() })
        } else {
            None
        }
    }

    pub fn user_access(&self) -> Option<u32> {
        if self.returned.contains(cmn::USER_ACCESS) {
            Some(unsafe { self.user_access.assume_init() })
        } else {
            None
        }
    }

    pub fn uuid(&self) -> Option<u128> {
        if self.returned.contains(cmn::UUID) {
            Some(unsafe { self.uuid.assume_init() })
        } else {
            None
        }
    }

    pub fn group_uuid(&self) -> Option<u128> {
        if self.returned.contains(cmn::GROUP_UUID) {
            Some(unsafe { self.group_uuid.assume_init() })
        } else {
            None
        }
    }

    pub fn file_id(&self) -> Option<u64> {
        if self.returned.contains(cmn::FILE_ID) {
            Some(unsafe { self.file_id.assume_init() })
        } else {
            None
        }
    }

    pub fn parent_id(&self) -> Option<u64> {
        if self.returned.contains(cmn::PARENT_ID) {
            Some(unsafe { self.parent_id.assume_init() })
        } else {
            None
        }
    }

    pub fn full_path(&self) -> Option<&'a CStr> {
        if self.returned.contains(cmn::FULL_PATH) {
            Some(unsafe { self.full_path.assume_init() })
        } else {
            None
        }
    }

    pub fn added_time(&self) -> Option<FileTime> {
        if self.returned.contains(cmn::ADDED_TIME) {
            Some(unsafe { self.added_time.assume_init() })
        } else {
            None
        }
    }

    pub fn data_protect_flags(&self) -> Option<u32> {
        if self.returned.contains(cmn::DATA_PROTECT_FLAGS) {
            Some(unsafe { self.data_protect_flags.assume_init() })
        } else {
            None
        }
    }

    // Extended common attributes
    pub fn rel_path(&self) -> Option<&'a CStr> {
        if self.returned.contains(cmn::REL_PATH) {
            Some(unsafe { self.rel_path.assume_init() })
        } else {
            None
        }
    }

    pub fn private_size(&self) -> Option<u64> {
        if self.returned.contains(cmn::PRIVATE_SIZE) {
            Some(unsafe { self.private_size.assume_init() })
        } else {
            None
        }
    }

    pub fn link_id(&self) -> Option<u64> {
        if self.returned.contains(cmn::LINK_ID) {
            Some(unsafe { self.link_id.assume_init() })
        } else {
            None
        }
    }

    pub fn no_firmlink_path(&self) -> Option<&'a CStr> {
        if self.returned.contains(cmn::NO_FIRMLINK_PATH) {
            Some(unsafe { self.no_firmlink_path.assume_init() })
        } else {
            None
        }
    }

    pub fn real_dev_id(&self) -> Option<libc::dev_t> {
        if self.returned.contains(cmn::REAL_DEV_ID) {
            Some(unsafe { self.real_dev_id.assume_init() })
        } else {
            None
        }
    }

    pub fn real_fs_id(&self) -> Option<u64> {
        if self.returned.contains(cmn::REAL_FS_ID) {
            Some(unsafe { self.real_fs_id.assume_init() })
        } else {
            None
        }
    }

    pub fn clone_id(&self) -> Option<u64> {
        if self.returned.contains(cmn::CLONE_ID) {
            Some(unsafe { self.clone_id.assume_init() })
        } else {
            None
        }
    }

    pub fn ext_flags(&self) -> Option<u64> {
        if self.returned.contains(cmn::EXT_FLAGS) {
            Some(unsafe { self.ext_flags.assume_init() })
        } else {
            None
        }
    }

    pub fn recursive_gen_count(&self) -> Option<u64> {
        if self.returned.contains(cmn::RECURSIVE_GEN_COUNT) {
            Some(unsafe { self.recursive_gen_count.assume_init() })
        } else {
            None
        }
    }

    // Directory-specific attributes
    pub fn dir_link_count(&self) -> Option<u32> {
        if self.returned.contains(dir::LINK_COUNT) {
            Some(unsafe { self.dir_link_count.assume_init() })
        } else {
            None
        }
    }

    pub fn dir_entry_count(&self) -> Option<u32> {
        if self.returned.contains(dir::ENTRY_COUNT) {
            Some(unsafe { self.dir_entry_count.assume_init() })
        } else {
            None
        }
    }

    pub fn dir_mount_status(&self) -> Option<u32> {
        if self.returned.contains(dir::MOUNT_STATUS) {
            Some(unsafe { self.dir_mount_status.assume_init() })
        } else {
            None
        }
    }

    pub fn dir_allocation_size(&self) -> Option<libc::off_t> {
        if self.returned.contains(dir::ALLOCATION_SIZE) {
            Some(unsafe { self.dir_allocation_size.assume_init() })
        } else {
            None
        }
    }

    pub fn dir_optimal_block_size(&self) -> Option<u32> {
        if self.returned.contains(dir::OPTIMAL_BLOCK_SIZE) {
            Some(unsafe { self.dir_optimal_block_size.assume_init() })
        } else {
            None
        }
    }

    pub fn dir_data_length(&self) -> Option<libc::off_t> {
        if self.returned.contains(dir::DATA_LENGTH) {
            Some(unsafe { self.dir_data_length.assume_init() })
        } else {
            None
        }
    }

    // File-specific attributes
    pub fn total_size(&self) -> Option<u64> {
        if self.returned.contains(file::TOTAL_SIZE) {
            Some(unsafe { self.total_size.assume_init() })
        } else {
            None
        }
    }

    pub fn allocation_size(&self) -> Option<u64> {
        if self.returned.contains(file::ALLOCATION_SIZE) {
            Some(unsafe { self.allocation_size.assume_init() })
        } else {
            None
        }
    }

    pub fn optimal_block_size(&self) -> Option<u32> {
        if self.returned.contains(file::OPTIMAL_BLOCK_SIZE) {
            Some(unsafe { self.optimal_block_size.assume_init() })
        } else {
            None
        }
    }

    pub fn clump_size(&self) -> Option<u32> {
        if self.returned.contains(file::CLUMP_SIZE) {
            Some(unsafe { self.clump_size.assume_init() })
        } else {
            None
        }
    }

    pub fn device_type(&self) -> Option<u32> {
        if self.returned.contains(file::DEVICE_TYPE) {
            Some(unsafe { self.device_type.assume_init() })
        } else {
            None
        }
    }

    pub fn data_length(&self) -> Option<u64> {
        if self.returned.contains(file::DATA_LENGTH) {
            Some(unsafe { self.data_length.assume_init() })
        } else {
            None
        }
    }

    pub fn data_allocation_size(&self) -> Option<u64> {
        if self.returned.contains(file::DATA_ALLOCATION_SIZE) {
            Some(unsafe { self.data_allocation_size.assume_init() })
        } else {
            None
        }
    }

    pub fn resource_length(&self) -> Option<u64> {
        if self.returned.contains(file::RESOURCE_LENGTH) {
            Some(unsafe { self.resource_length.assume_init() })
        } else {
            None
        }
    }

    pub fn resource_allocation_size(&self) -> Option<u64> {
        if self.returned.contains(file::RESOURCE_ALLOCATION_SIZE) {
            Some(unsafe { self.resource_allocation_size.assume_init() })
        } else {
            None
        }
    }
}

impl<'a> std::fmt::Debug for Metadata<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Metadata")
            .field("error", &self.error())
            .field("name", &self.name())
            .field("device_id", &self.device_id())
            .field("filesystem_id", &self.filesystem_id())
            .field("object_type", &self.object_type())
            .field("object_tag", &self.object_tag())
            .field("object_permanent_id", &self.object_permanent_id())
            .field("object_parent_object_id", &self.object_parent_object_id())
            .field("script", &self.script())
            .field("creation_time", &self.creation_time())
            .field("modification_time", &self.modification_time())
            .field("change_time", &self.change_time())
            .field("access_time", &self.access_time())
            .field("backup_time", &self.backup_time())
            .field("finder_info", &self.finder_info())
            .field("owner_id", &self.owner_id())
            .field("group_id", &self.group_id())
            .field("permissions", &self.permissions())
            .field("flags", &self.flags())
            .field("generation_count", &self.generation_count())
            .field("document_id", &self.document_id())
            .field("user_access", &self.user_access())
            .field("uuid", &self.uuid())
            .field("group_uuid", &self.group_uuid())
            .field("file_id", &self.file_id())
            .field("parent_id", &self.parent_id())
            .field("full_path", &self.full_path())
            .field("added_time", &self.added_time())
            .field("data_protect_flags", &self.data_protect_flags())
            .field("rel_path", &self.rel_path())
            .field("private_size", &self.private_size())
            .field("link_id", &self.link_id())
            .field("no_firmlink_path", &self.no_firmlink_path())
            .field("real_dev_id", &self.real_dev_id())
            .field("real_fs_id", &self.real_fs_id())
            .field("clone_id", &self.clone_id())
            .field("ext_flags", &self.ext_flags())
            .field("recursive_gen_count", &self.recursive_gen_count())
            .field("dir_link_count", &self.dir_link_count())
            .field("dir_entry_count", &self.dir_entry_count())
            .field("dir_mount_status", &self.dir_mount_status())
            .field("dir_allocation_size", &self.dir_allocation_size())
            .field("dir_optimal_block_size", &self.dir_optimal_block_size())
            .field("dir_data_length", &self.dir_data_length())
            .field("total_size", &self.total_size())
            .field("allocation_size", &self.allocation_size())
            .field("optimal_block_size", &self.optimal_block_size())
            .field("clump_size", &self.clump_size())
            .field("device_type", &self.device_type())
            .field("data_length", &self.data_length())
            .field("data_allocation_size", &self.data_allocation_size())
            .field("resource_length", &self.resource_length())
            .field("resource_allocation_size", &self.resource_allocation_size())
            .finish()
    }
}
