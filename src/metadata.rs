use crate::attr::{cmn, dir, file, AttributeSet};
use crate::sys;
use crate::time::FileTime;
use std::ffi::CStr;
use std::mem::MaybeUninit;

macro_rules! define_metadata {
    (
        $(
            $(#[$field_attr:meta])*
            $field_name:ident: $field_type:ty, $flag:expr, $getter_doc:literal
        ),* $(,)?
    ) => {
        /// Represents the file metadata returned by the system.
        ///
        /// This struct provides safe access to the attributes requested in a
        /// metadata call. The data is borrowed from the underlying buffer,
        /// so this struct cannot outlive the buffer.
        pub struct Metadata<'a> {
            pub(crate) returned: AttributeSet, // What was actually returned by the system
            $(
                $(#[$field_attr])*
                pub(crate) $field_name: MaybeUninit<$field_type>,
            )*
        }

        impl<'a> Metadata<'a> {
            /// Creates a new uninitialized [`Metadata`] instance.
            ///
            /// This is used internally during parsing to create a metadata struct
            /// with all fields uninitialized, which are then filled as they're parsed.
            pub(crate) const fn new_uninit() -> Self {
                Self {
                    returned: AttributeSet::empty(),
                    $(
                        $field_name: MaybeUninit::uninit(),
                    )*
                }
            }


            $(
                #[doc = $getter_doc]
                pub fn $field_name(&self) -> Option<$field_type> {
                    if self.returned.contains($flag) {
                        Some(unsafe { self.$field_name.assume_init() })
                    } else {
                        None
                    }
                }
            )*
        }

        impl<'a> ::core::fmt::Debug for Metadata<'a> {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.debug_struct("Metadata")
                    $(
                        .field(stringify!($field_name), &self.$field_name())
                    )*
                    .finish()
            }
        }

    };
}

define_metadata! {
    name: &'a CStr, cmn::NAME, "Returns the file name, if requested and available.",
    full_path: &'a CStr, cmn::FULL_PATH, "Returns the full path, if requested and available.",
    error: u32, cmn::ERROR, "Returns the error code for this directory entry, if requested and available. Only available when using getattrlistbulk operations.",
    device_id: libc::dev_t, cmn::DEVICE_ID, "Returns the device ID, if requested and available.",
    filesystem_id: u64, cmn::FILESYSTEM_ID, "Returns the filesystem ID, if requested and available.",
    object_type: sys::fsobj_type_t, cmn::OBJECT_TYPE, "Returns the object type, if requested and available.",
    object_tag: sys::fsobj_tag_t, cmn::OBJECT_TAG, "Returns the object tag, if requested and available.",
    object_permanent_id: sys::fsobj_id_t, cmn::PERMANENT_OBJECT_ID, "Returns the permanent object ID, if requested and available.",
    object_parent_object_id: sys::fsobj_id_t, cmn::PARENT_OBJECT_ID, "Returns the parent object ID, if requested and available.",
    script: sys::text_encoding_t, cmn::SCRIPT, "Returns the script encoding, if requested and available.",
    creation_time: FileTime, cmn::CREATION_TIME, "Returns the creation time, if requested and available.",
    modification_time: FileTime, cmn::MODIFICATION_TIME, "Returns the modification time, if requested and available.",
    change_time: FileTime, cmn::CHANGE_TIME, "Returns the change time (when metadata was last modified), if requested and available.",
    access_time: FileTime, cmn::ACCESS_TIME, "Returns the access time, if requested and available.",
    backup_time: FileTime, cmn::BACKUP_TIME, "Returns the backup time, if requested and available.",
    added_time: FileTime, cmn::ADDED_TIME, "Returns the time the file was added to its directory, if requested and available.",
    finder_info: [u8; 32], cmn::FINDER_INFO, "Returns the 32-byte Finder info, if requested and available.",
    owner_id: libc::uid_t, cmn::OWNER_ID, "Returns the owner user ID, if requested and available.",
    group_id: libc::gid_t, cmn::GROUP_ID, "Returns the group ID, if requested and available.",
    permissions: u32, cmn::PERMISSIONS, "Returns the file permissions, if requested and available.",
    flags: u32, cmn::FLAGS, "Returns the file flags, if requested and available.",
    generation_count: u32, cmn::GENERATION_COUNT, "Returns the generation count, if requested and available. This tracks the number of times the data in a file has been modified.",
    document_id: u32, cmn::DOCUMENT_ID, "Returns the document ID, if requested and available. This is a value assigned by the kernel to track the data regardless of where it gets moved.",
    user_access: u32, cmn::USER_ACCESS, "Returns the effective user access permissions, if requested and available.",
    uuid: u128, cmn::UUID, "Returns the owner UUID, if requested and available.",
    group_uuid: u128, cmn::GROUP_UUID, "Returns the group UUID, if requested and available.",
    file_id: u64, cmn::FILE_ID, "Returns the file ID, if requested and available.",
    parent_id: u64, cmn::PARENT_ID, "Returns the parent directory ID, if requested and available.",
    data_protect_flags: u32, cmn::DATA_PROTECT_FLAGS, "Returns the data protection flags, if requested and available.",
    total_size: u64, file::TOTAL_SIZE, "Returns the total file size, if requested and available.",
    allocation_size: u64, file::ALLOCATION_SIZE, "Returns the allocation size (physical size of all forks), if requested and available.",
    optimal_block_size: u32, file::OPTIMAL_BLOCK_SIZE, "Returns the optimal block size for reading/writing, if requested and available.",
    clump_size: u32, file::CLUMP_SIZE, "Returns the allocation clump size for this file, if requested and available.",
    device_type: u32, file::DEVICE_TYPE, "Returns the device type for special device files, if requested and available.",
    data_length: u64, file::DATA_LENGTH, "Returns the data fork length, if requested and available.",
    data_allocation_size: u64, file::DATA_ALLOCATION_SIZE, "Returns the data allocation size (physical size of data fork), if requested and available.",
    resource_length: u64, file::RESOURCE_LENGTH, "Returns the resource fork length, if requested and available.",
    resource_allocation_size: u64, file::RESOURCE_ALLOCATION_SIZE, "Returns the resource fork allocation size, if requested and available.",
    rel_path: &'a CStr, cmn::REL_PATH, "Returns the mount-relative path, if requested and available (extended common attribute).",
    private_size: u64, cmn::PRIVATE_SIZE, "Returns the private size (bytes not in clone/snapshot), if requested and available (extended common attribute).",
    link_id: u64, cmn::LINK_ID, "Returns the unique link ID, if requested and available (extended common attribute).",
    no_firmlink_path: &'a CStr, cmn::NO_FIRMLINK_PATH, "Returns the path without firmlinks, if requested and available (extended common attribute).",
    real_dev_id: libc::dev_t, cmn::REAL_DEV_ID, "Returns the real device ID, if requested and available (extended common attribute).",
    real_fs_id: u64, cmn::REAL_FS_ID, "Returns the real filesystem ID, if requested and available (extended common attribute).",
    clone_id: u64, cmn::CLONE_ID, "Returns the clone ID, if requested and available (extended common attribute).",
    ext_flags: u64, cmn::EXT_FLAGS, "Returns the extended flags, if requested and available (extended common attribute).",
    recursive_gen_count: u64, cmn::RECURSIVE_GEN_COUNT, "Returns the recursive generation count, if requested and available (extended common attribute).",
    attribution_tag: u64, cmn::ATTRIBUTION_TAG, "Returns the attribution tag, if requested and available (extended common attribute).",
    clone_ref_count: u32, cmn::CLONE_REF_COUNT, "Returns the clone reference count, if requested and available (extended common attribute).",
    dir_link_count: u32, dir::LINK_COUNT, "Returns the number of hard links to the directory, if requested and available (directory attribute).",
    dir_entry_count: u32, dir::ENTRY_COUNT, "Returns the number of file system objects in the directory, if requested and available (directory attribute).",
    dir_mount_status: u32, dir::MOUNT_STATUS, "Returns flags describing what's mounted on the directory, if requested and available (directory attribute).",
    dir_allocation_size: libc::off_t, dir::ALLOCATION_SIZE, "Returns the number of bytes on disk used by the directory, if requested and available (directory attribute).",
    dir_optimal_block_size: u32, dir::OPTIMAL_BLOCK_SIZE, "Returns the optimal block size when reading or writing directory data, if requested and available (directory attribute).",
    dir_data_length: libc::off_t, dir::DATA_LENGTH, "Returns the length of the directory in bytes, if requested and available (directory attribute).",
}

impl<'a> Metadata<'a> {
    /// Returns which attributes were actually retrieved.
    ///
    /// This tells you which attributes are available and can be safely accessed
    /// using the getter methods. This may be a subset of what was requested if
    /// some attributes are not supported by the filesystem or file type.
    pub fn available_fields(&self) -> AttributeSet {
        self.returned
    }
}
