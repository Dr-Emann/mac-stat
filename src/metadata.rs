use crate::bitflags::Metadata;
use crate::sys;
use crate::time::FileTime;
use std::ffi::CStr;
use std::mem::MaybeUninit;

macro_rules! define_file_metadata {
    (
        $(
            $(#[$field_attr:meta])*
            $field_name:ident: $field_type:ty, $flag:expr, $getter_doc:literal
        ),* $(,)?
    ) => {
        /// Represents the file metadata returned by the system.
        ///
        /// This struct provides safe access to the attributes requested in a
        /// [`get_file_metadata`] call. The data is borrowed from the underlying buffer,
        /// so this struct cannot outlive the buffer.
        pub struct FileMetadata<'a> {
            pub(crate) returned: Metadata, // What was actually returned by the system
            $(
                $(#[$field_attr])*
                pub(crate) $field_name: MaybeUninit<$field_type>,
            )*
        }

        impl<'a> FileMetadata<'a> {
            /// Creates a new uninitialized [`FileMetadata`] instance.
            ///
            /// This is used internally during parsing to create a metadata struct
            /// with all fields uninitialized, which are then filled as they're parsed.
            pub(crate) fn new_uninit() -> Self {
                Self {
                    returned: Metadata::empty(),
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

        impl<'a> ::core::fmt::Debug for FileMetadata<'a> {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.debug_struct("FileMetadata")
                    $(
                        .field(stringify!($field_name), &self.$field_name())
                    )*
                    .finish()
            }
        }

    };
}

define_file_metadata! {
    name: &'a CStr, Metadata::NAME, "Returns the file name, if requested and available.",
    full_path: &'a CStr, Metadata::FULL_PATH, "Returns the full path, if requested and available.",
    error: u32, Metadata::ERROR, "Returns the error code for this directory entry, if requested and available. Only available when using getattrlistbulk operations.",
    device_id: libc::dev_t, Metadata::DEVICE_ID, "Returns the device ID, if requested and available.",
    filesystem_id: u64, Metadata::FILESYSTEM_ID, "Returns the filesystem ID, if requested and available.",
    object_type: sys::fsobj_type_t, Metadata::OBJECT_TYPE, "Returns the object type, if requested and available.",
    object_tag: sys::fsobj_tag_t, Metadata::OBJECT_TAG, "Returns the object tag, if requested and available.",
    object_id: sys::fsobj_id_t, Metadata::OBJECT_ID, "Returns the object ID, if requested and available.",
    object_permanent_id: sys::fsobj_id_t, Metadata::PERMANENT_OBJECT_ID, "Returns the permanent object ID, if requested and available.",
    object_parent_object_id: sys::fsobj_id_t, Metadata::PARENT_OBJECT_ID, "Returns the parent object ID, if requested and available.",
    script: sys::text_encoding_t, Metadata::SCRIPT, "Returns the script encoding, if requested and available.",
    creation_time: FileTime, Metadata::CREATION_TIME, "Returns the creation time, if requested and available.",
    modification_time: FileTime, Metadata::MODIFICATION_TIME, "Returns the modification time, if requested and available.",
    change_time: FileTime, Metadata::CHANGE_TIME, "Returns the change time (when metadata was last modified), if requested and available.",
    access_time: FileTime, Metadata::ACCESS_TIME, "Returns the access time, if requested and available.",
    backup_time: FileTime, Metadata::BACKUP_TIME, "Returns the backup time, if requested and available.",
    added_time: FileTime, Metadata::ADDED_TIME, "Returns the time the file was added to its directory, if requested and available.",
    finder_info: [u8; 32], Metadata::FINDER_INFO, "Returns the 32-byte Finder info, if requested and available.",
    owner_id: libc::uid_t, Metadata::OWNER_ID, "Returns the owner user ID, if requested and available.",
    group_id: libc::gid_t, Metadata::GROUP_ID, "Returns the group ID, if requested and available.",
    permissions: u32, Metadata::PERMISSIONS, "Returns the file permissions, if requested and available.",
    flags: u32, Metadata::FLAGS, "Returns the file flags, if requested and available.",
    generation_count: u32, Metadata::GENERATION_COUNT, "Returns the generation count, if requested and available. This tracks the number of times the data in a file has been modified.",
    document_id: u32, Metadata::DOCUMENT_ID, "Returns the document ID, if requested and available. This is a value assigned by the kernel to track the data regardless of where it gets moved.",
    user_access: u32, Metadata::USER_ACCESS, "Returns the effective user access permissions, if requested and available.",
    uuid: u128, Metadata::UUID, "Returns the owner UUID, if requested and available.",
    group_uuid: u128, Metadata::GROUP_UUID, "Returns the group UUID, if requested and available.",
    file_id: u64, Metadata::FILE_ID, "Returns the file ID, if requested and available.",
    parent_id: u64, Metadata::PARENT_ID, "Returns the parent directory ID, if requested and available.",
    data_protect_flags: u32, Metadata::DATA_PROTECT_FLAGS, "Returns the data protection flags, if requested and available.",
    total_size: u64, Metadata::TOTAL_SIZE, "Returns the total file size, if requested and available.",
    allocation_size: u64, Metadata::ALLOCATION_SIZE, "Returns the allocation size (physical size of all forks), if requested and available.",
    optimal_block_size: u32, Metadata::OPTIMAL_BLOCK_SIZE, "Returns the optimal block size for reading/writing, if requested and available.",
    clump_size: u32, Metadata::CLUMP_SIZE, "Returns the allocation clump size for this file, if requested and available.",
    device_type: u32, Metadata::DEVICE_TYPE, "Returns the device type for special device files, if requested and available.",
    file_type: u32, Metadata::FILE_TYPE, "Returns the file type (deprecated), if requested and available.",
    fork_count: u32, Metadata::FORK_COUNT, "Returns the number of forks in the file, if requested and available.",
    fork_list: &'a [u8], Metadata::FORK_LIST, "Returns the fork list data, if requested and available.",
    data_length: u64, Metadata::DATA_LENGTH, "Returns the data fork length, if requested and available.",
    data_allocation_size: u64, Metadata::DATA_ALLOCATION_SIZE, "Returns the data allocation size (physical size of data fork), if requested and available.",
    resource_length: u64, Metadata::RESOURCE_LENGTH, "Returns the resource fork length, if requested and available.",
    resource_allocation_size: u64, Metadata::RESOURCE_ALLOCATION_SIZE, "Returns the resource fork allocation size, if requested and available.",
    rel_path: &'a CStr, Metadata::empty(), "Returns the mount-relative path, if requested and available (extended common attribute).",
    private_size: u64, Metadata::empty(), "Returns the private size (bytes not in clone/snapshot), if requested and available (extended common attribute).",
    link_id: u64, Metadata::empty(), "Returns the unique link ID, if requested and available (extended common attribute).",
    no_firmlink_path: &'a CStr, Metadata::empty(), "Returns the path without firmlinks, if requested and available (extended common attribute).",
    real_dev_id: libc::dev_t, Metadata::empty(), "Returns the real device ID, if requested and available (extended common attribute).",
    real_fs_id: u64, Metadata::empty(), "Returns the real filesystem ID, if requested and available (extended common attribute).",
    clone_id: u64, Metadata::empty(), "Returns the clone ID, if requested and available (extended common attribute).",
    ext_flags: u64, Metadata::empty(), "Returns the extended flags, if requested and available (extended common attribute).",
    recursive_gen_count: u64, Metadata::empty(), "Returns the recursive generation count, if requested and available (extended common attribute).",
    attribution_tag: u64, Metadata::empty(), "Returns the attribution tag, if requested and available (extended common attribute).",
    clone_ref_count: u32, Metadata::empty(), "Returns the clone reference count, if requested and available (extended common attribute).",
}

impl<'a> FileMetadata<'a> {
    /// Returns which attributes were actually retrieved.
    ///
    /// This tells you which attributes are available and can be safely accessed
    /// using the getter methods. This may be a subset of what was requested if
    /// some attributes are not supported by the filesystem or file type.
    pub fn available_fields(&self) -> Metadata {
        self.returned
    }
}
