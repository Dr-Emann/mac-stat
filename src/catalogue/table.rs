/// Passes every attribute, in the order the kernel packs them, to another macro.
///
/// `catalogue!(callback)` invokes `callback!` with one group of rows per section.
/// Each group starts with the module name and the `Section` variant.
/// Each row is `name: CONSTANT => {value type} [marks];`, where the marks are `settable`, `bulk`
/// (allowed in bulk reads), and `volumes` (allowed for volumes), in any order.
/// A row for an attribute stored by reference includes `data: BOUND` after its marks.
/// The row of a string starts with `name / name_bytes:` instead, which also names the accessor for
/// its bytes.
/// The braces let a macro tell one value type from another.
///
/// The order of the rows decides where values are read from, and is not always the order of the
/// constants' bits.
// @spec CAT-TABLE-001, CAT-TABLE-002, CAT-TABLE-003, CAT-TABLE-004, CAT-TABLE-006, CAT-TABLE-009
// @spec CAT-TABLE-010, CAT-TABLE-014, CAT-DEPR-002
macro_rules! catalogue {
    ($callback:ident) => { $callback! {
        common Common {
            /// The object's name, without its path.
            ///
            /// Corresponds to `ATTR_CMN_NAME`.
            ///
            /// A volume selection cannot include this attribute because a bug in macOS can fault
            /// the kernel on a volume request made outside the volume's root.
            /// Read a volume's own name through [`volume::name`](crate::volume::name).
            name / name_bytes: ATTR_CMN_NAME => {::core::ffi::CStr} [bulk] data: LONGEST_OBJECT_NAME;
            /// The device number of the device the object's volume is mounted on.
            ///
            /// Corresponds to `ATTR_CMN_DEVID`, and to `st_dev` in the result of `stat`.
            device_id: ATTR_CMN_DEVID => {i32} [bulk volumes];
            /// The identifier of the filesystem that contains the object.
            ///
            /// Corresponds to `ATTR_CMN_FSID`, and to `f_fsid` in the result of `statfs`.
            file_system_id: ATTR_CMN_FSID => {$crate::types::FileSystemId} [bulk volumes];
            /// The kind of object, such as a regular file or a directory.
            ///
            /// Corresponds to `ATTR_CMN_OBJTYPE`.
            ///
            /// Cannot be read for a volume.
            object_type: ATTR_CMN_OBJTYPE => {$crate::types::ObjectType} [bulk];
            /// The kernel's code for the type of filesystem that contains the object.
            ///
            /// Corresponds to `ATTR_CMN_OBJTAG`.
            /// The codes are the values of `enum vtagtype` in `<sys/vnode.h>`.
            object_tag: ATTR_CMN_OBJTAG => {u32} [bulk volumes];
            /// The time the object was created.
            ///
            /// Corresponds to `ATTR_CMN_CRTIME`.
            ///
            /// Can be set.
            created_time: ATTR_CMN_CRTIME => {$crate::types::Timespec} [settable bulk volumes];
            /// The time the object's contents were last modified.
            ///
            /// Corresponds to `ATTR_CMN_MODTIME`, and to `st_mtimespec` in the result of `stat`.
            ///
            /// Can be set.
            /// Setting a time before the object's creation also changes
            /// [`created_time`](crate::common::created_time) to the same time, unless both are set
            /// together.
            // @spec CAT-SET-003
            modified_time: ATTR_CMN_MODTIME => {$crate::types::Timespec} [settable bulk volumes];
            /// The time the object's attributes were last changed.
            ///
            /// Corresponds to `ATTR_CMN_CHGTIME`, and to `st_ctimespec` in the result of `stat`.
            ///
            /// Setting this currently has no effect: macOS accepts a value, ignores it, and reports
            /// success.
            ///
            /// Cannot be read for a volume.
            // @spec CAT-CHANGED-001
            changed_time: ATTR_CMN_CHGTIME => {$crate::types::Timespec} [settable bulk];
            /// The time the object was last accessed.
            ///
            /// Corresponds to `ATTR_CMN_ACCTIME`, and to `st_atimespec` in the result of `stat`.
            ///
            /// Can be set.
            accessed_time: ATTR_CMN_ACCTIME => {$crate::types::Timespec} [settable bulk volumes];
            /// The time the object was last backed up, as recorded by backup software.
            ///
            /// Corresponds to `ATTR_CMN_BKUPTIME`.
            /// APFS does not store it: setting it succeeds but has no effect, and it is always the start
            /// of 1970.
            ///
            /// Can be set.
            // @spec CAT-SET-002
            backed_up_time: ATTR_CMN_BKUPTIME => {$crate::types::Timespec} [settable bulk volumes];
            /// Data the Finder keeps about the object.
            ///
            /// Corresponds to `ATTR_CMN_FNDRINFO`.
            /// Numbers within it are always big-endian.
            ///
            /// For an object with no Finder information, the system normally returns 32 zero bytes.
            /// If the system leaves this attribute out of its report, the accessor returns [`None`].
            /// Other reported attributes remain available when the system leaves the slot zero-filled.
            ///
            /// A macOS bug can cause the system to skip the slot when reading Finder information
            /// fails, shifting later values. Whenever you select `finder_info`,
            /// the library also requests [`access_mask`](crate::common::access_mask)
            /// so it can detect the shift.
            ///
            /// When the library detects a skipped slot, all attributes packed after it return
            /// [`None`]. These are all directory, file, and extended attributes and all common
            /// attributes except `name`, `device_id`, `file_system_id`, `object_type`, `object_tag`,
            /// `created_time`, `modified_time`, `changed_time`, `accessed_time`, `backed_up_time`,
            /// and `finder_info` itself. You can request the affected attributes together in a
            /// separate read without `finder_info`.
            ///
            /// Can be set.
            /// It includes whether the object is hidden, as [`flags`](crate::common::flags) does, so
            /// setting one changes the other.
            /// If both are set together and disagree, this one decides.
            /// Cannot be read for a volume.
            // @spec CAT-SET-004, CAT-VALUE-007
            finder_info: ATTR_CMN_FNDRINFO => {[u8; 32]} [settable bulk];
            /// The user ID of the object's owner.
            ///
            /// Corresponds to `ATTR_CMN_OWNERID`, and to `st_uid` in the result of `stat`.
            ///
            /// Can be set, but only root can change the owner.
            owner_id: ATTR_CMN_OWNERID => {u32} [settable bulk volumes];
            /// The group ID of the object's group.
            ///
            /// Corresponds to `ATTR_CMN_GRPID`, and to `st_gid` in the result of `stat`.
            ///
            /// Can be set.
            group_id: ATTR_CMN_GRPID => {u32} [settable bulk volumes];
            /// The object's permissions.
            ///
            /// Corresponds to `ATTR_CMN_ACCESSMASK`, and to `st_mode` in the result of `stat`.
            ///
            /// The value also includes the object's file type.
            /// Mask it with [`AccessMask::ACCESSPERMS`](crate::types::AccessMask::ACCESSPERMS) before
            /// comparing permissions with `==`.
            ///
            /// Can be set, which ignores the file type.
            // @spec CAT-FLAG-008, CAT-SET-001
            access_mask: ATTR_CMN_ACCESSMASK => {$crate::types::AccessMask} [settable bulk volumes];
            /// The object's flags, such as whether it is hidden or locked.
            ///
            /// Corresponds to `ATTR_CMN_FLAGS`, and to `st_flags` in the result of `stat`.
            ///
            /// Can be set, which replaces all of the object's flags.
            /// An object that is locked can be unlocked together with changes to its other
            /// attributes, which would fail on their own.
            /// They include whether the object is hidden, as
            /// [`finder_info`](crate::common::finder_info) does, so setting one changes the other.
            /// If both are set together and disagree, `finder_info` decides.
            // @spec CAT-SET-004, CAT-SET-005
            flags: ATTR_CMN_FLAGS => {$crate::types::FileFlags} [settable bulk volumes];
            /// A count that increases each time the object's data is modified.
            ///
            /// Corresponds to `ATTR_CMN_GEN_COUNT`.
            ///
            /// Two equal, nonzero counts for the same object mean its data has not changed.
            /// Zero means the count is unavailable, as it is while a file is memory-mapped.
            ///
            /// Cannot be read for a volume.
            generation_count: ATTR_CMN_GEN_COUNT => {u32} [bulk];
            /// An identifier for the document at the object's path.
            ///
            /// Corresponds to `ATTR_CMN_DOCUMENT_ID`.
            ///
            /// The identifier is kept when an application replaces the file as part of saving it.
            /// Zero means the object has none.
            ///
            /// Cannot be read for a volume.
            document_id: ATTR_CMN_DOCUMENT_ID => {u32} [bulk];
            /// What the calling process is allowed to do with the object.
            ///
            /// Corresponds to `ATTR_CMN_USERACCESS`, and gives the same answers as `access`.
            user_access: ATTR_CMN_USERACCESS => {$crate::types::UserAccess} [bulk volumes];
            /// The object's access control list, as the bytes of the system's `kauth_filesec`
            /// structure.
            ///
            /// Corresponds to `ATTR_CMN_EXTENDED_SECURITY`.
            /// Not returned for an object that has no list.
            ///
            /// Cannot be read for a volume.
            access_control_list: ATTR_CMN_EXTENDED_SECURITY =>
                {[u8]} [bulk] data: LARGEST_ACCESS_CONTROL_LIST;
            /// The UUID of the object's owner.
            ///
            /// Corresponds to `ATTR_CMN_UUID`.
            /// All zeros when no UUID has been set, even though the object has an owner.
            ///
            /// Can be set.
            /// Cannot be read for a volume.
            owner_uuid: ATTR_CMN_UUID => {[u8; 16]} [settable bulk];
            /// The UUID of the object's group.
            ///
            /// Corresponds to `ATTR_CMN_GRPUUID`.
            /// All zeros when no UUID has been set, even though the object has a group.
            ///
            /// Can be set.
            /// Cannot be read for a volume.
            group_uuid: ATTR_CMN_GRPUUID => {[u8; 16]} [settable bulk];
            /// A number that identifies the object within its volume.
            ///
            /// Corresponds to `ATTR_CMN_FILEID`, and to `st_ino` in the result of `stat`.
            /// Hard links to the same file have the same number.
            ///
            /// Cannot be read for a volume.
            file_id: ATTR_CMN_FILEID => {u64} [bulk];
            /// The [`file_id`](crate::common::file_id) of the directory that contains the object.
            ///
            /// Corresponds to `ATTR_CMN_PARENTID`.
            ///
            /// Cannot be read for a volume.
            parent_id: ATTR_CMN_PARENTID => {u64} [bulk];
            /// The object's full path, with symbolic links resolved.
            ///
            /// Corresponds to `ATTR_CMN_FULLPATH`.
            /// For a file with several hard links, this may be the path of any of them.
            ///
            /// Not available in bulk reads.
            /// Cannot be read for a volume.
            full_path / full_path_bytes: ATTR_CMN_FULLPATH =>
                {::core::ffi::CStr} [] data: LONGEST_PATH;
            /// The time the object was created in, or moved into, its directory.
            ///
            /// Corresponds to `ATTR_CMN_ADDEDTIME`.
            /// The value may be inconsistent for a file with several hard links.
            ///
            /// Can be set.
            /// Cannot be read for a volume.
            added_time: ATTR_CMN_ADDEDTIME => {$crate::types::Timespec} [settable bulk];
            /// The code for the object's data protection class.
            ///
            /// Corresponds to `ATTR_CMN_DATA_PROTECT_FLAGS`.
            /// This is a code rather than a set of flags, despite the constant's name.
            ///
            /// Can be set, but a volume without data protection refuses some classes.
            /// [`MNT_CPROTECT`](crate::types::MountFlags::MNT_CPROTECT) in the volume's
            /// [`mount_flags`](crate::volume::mount_flags) shows whether it has data protection.
            ///
            /// Cannot be read for a volume.
            // @spec CAT-SET-006
            data_protection_class: ATTR_CMN_DATA_PROTECT_FLAGS => {u32} [settable bulk];
        }
        directory Directory {
            /// The number of hard links to the directory.
            ///
            /// Corresponds to `ATTR_DIR_LINKCOUNT`.
            /// Does not count the entries `.` and `..`, unlike `st_nlink` in the result of `stat`.
            link_count: ATTR_DIR_LINKCOUNT => {u32} [bulk];
            /// The number of objects in the directory, not counting `.` and `..`.
            ///
            /// Corresponds to `ATTR_DIR_ENTRYCOUNT`.
            entry_count: ATTR_DIR_ENTRYCOUNT => {u32} [bulk];
            /// Whether a volume is, or could be, mounted on the directory.
            ///
            /// Corresponds to `ATTR_DIR_MOUNTSTATUS`.
            mount_status: ATTR_DIR_MOUNTSTATUS => {$crate::types::MountStatus} [bulk];
            /// The space the directory uses on disk, in bytes.
            ///
            /// Corresponds to `ATTR_DIR_ALLOCSIZE`.
            allocated_size: ATTR_DIR_ALLOCSIZE => {i64} [bulk];
            /// The best block size for reading or writing the directory, in bytes.
            ///
            /// Corresponds to `ATTR_DIR_IOBLOCKSIZE`.
            io_block_size: ATTR_DIR_IOBLOCKSIZE => {u32} [bulk];
            /// The length of the directory itself, in bytes.
            ///
            /// Corresponds to `ATTR_DIR_DATALENGTH`.
            data_length: ATTR_DIR_DATALENGTH => {i64} [bulk];
        }
        file File {
            /// The number of hard links to the file.
            ///
            /// Corresponds to `ATTR_FILE_LINKCOUNT`, and to `st_nlink` in the result of `stat`.
            link_count: ATTR_FILE_LINKCOUNT => {u32} [bulk];
            /// The length of the file, including its resource fork, in bytes.
            ///
            /// Corresponds to `ATTR_FILE_TOTALSIZE`.
            total_size: ATTR_FILE_TOTALSIZE => {i64} [bulk];
            /// The space the file uses on disk, including its resource fork, in bytes.
            ///
            /// Corresponds to `ATTR_FILE_ALLOCSIZE`.
            allocated_size: ATTR_FILE_ALLOCSIZE => {i64} [bulk];
            /// The best block size for reading or writing the file, in bytes.
            ///
            /// Corresponds to `ATTR_FILE_IOBLOCKSIZE`.
            io_block_size: ATTR_FILE_IOBLOCKSIZE => {u32} [bulk];
            /// The device number of a block or character device.
            ///
            /// Corresponds to `ATTR_FILE_DEVTYPE`, and to `st_rdev` in the result of `stat`.
            device_type: ATTR_FILE_DEVTYPE => {u32} [bulk];
            /// The length of the file's contents, in bytes.
            ///
            /// Corresponds to `ATTR_FILE_DATALENGTH`, and to `st_size` in the result of `stat`.
            /// Does not include the file's resource fork.
            data_length: ATTR_FILE_DATALENGTH => {i64} [bulk];
            /// The space the file's contents use on disk, in bytes.
            ///
            /// Corresponds to `ATTR_FILE_DATAALLOCSIZE`.
            /// Does not include the file's resource fork.
            data_allocated_size: ATTR_FILE_DATAALLOCSIZE => {i64} [bulk];
        }
        extended Extended {
            /// The object's path relative to the root of its volume.
            ///
            /// Corresponds to `ATTR_CMNEXT_RELPATH`.
            /// For a file with several hard links, this may be the path of any of them.
            ///
            /// Not available in bulk reads.
            relative_path / relative_path_bytes: ATTR_CMNEXT_RELPATH =>
                {::core::ffi::CStr} [] data: LONGEST_PATH;
            /// The space that would be freed at once by deleting the object, in bytes.
            ///
            /// Corresponds to `ATTR_CMNEXT_PRIVATESIZE`.
            /// Does not include space shared with a clone or a snapshot.
            private_size: ATTR_CMNEXT_PRIVATESIZE => {i64} [bulk];
            /// A number that identifies this hard link to the object within its volume.
            ///
            /// Corresponds to `ATTR_CMNEXT_LINKID`.
            /// Unlike [`file_id`](crate::common::file_id), it differs between hard links to the
            /// same file.
            ///
            /// Where the filesystem has no such numbers, such as `/dev`, this is the same as the file
            /// ID if that is requested as well, and zero if not.
            link_id: ATTR_CMNEXT_LINKID => {u64} [bulk];
            /// The object's full path without firmlinks, which join the system and data volumes.
            ///
            /// Corresponds to `ATTR_CMNEXT_NOFIRMLINKPATH`.
            /// For a file with several hard links, this may be the path of any of them.
            ///
            /// Not available in bulk reads.
            no_firmlink_path / no_firmlink_path_bytes: ATTR_CMNEXT_NOFIRMLINKPATH =>
                {::core::ffi::CStr} [] data: LONGEST_PATH;
            /// The device number of the volume that really contains the object.
            ///
            /// Corresponds to `ATTR_CMNEXT_REALDEVID`.
            /// Differs from [`device_id`](crate::common::device_id) where the system presents
            /// several volumes as one.
            real_device_id: ATTR_CMNEXT_REALDEVID => {i32} [bulk];
            /// The identifier of the filesystem that really contains the object.
            ///
            /// Corresponds to `ATTR_CMNEXT_REALFSID`.
            /// Differs from [`file_system_id`](crate::common::file_system_id) where the system
            /// presents several volumes as one.
            real_file_system_id: ATTR_CMNEXT_REALFSID => {$crate::types::FileSystemId} [bulk];
            /// A number that identifies the object's data.
            ///
            /// Corresponds to `ATTR_CMNEXT_CLONEID`.
            /// Files that are full clones of each other have the same number.
            clone_id: ATTR_CMNEXT_CLONEID => {u64} [bulk];
            /// Further flags about how the object is stored.
            ///
            /// Corresponds to `ATTR_CMNEXT_EXT_FLAGS`.
            extended_flags: ATTR_CMNEXT_EXT_FLAGS => {$crate::types::ExtendedFlags} [bulk];
            /// A count that changes whenever anything inside the directory is modified.
            ///
            /// Corresponds to `ATTR_CMNEXT_RECURSIVE_GENCOUNT`.
            /// Zero unless the directory is on APFS and is marked to maintain statistics about its
            /// contents.
            recursive_generation_count: ATTR_CMNEXT_RECURSIVE_GENCOUNT => {u64} [bulk];
            /// An identifier for the application the file is attributed to.
            ///
            /// Corresponds to `ATTR_CMNEXT_ATTRIBUTION_TAG`.
            /// Zero means the file has not been attributed.
            attribution_tag: ATTR_CMNEXT_ATTRIBUTION_TAG => {u64} [bulk];
            /// The number of full clones that share all their data with the file.
            ///
            /// Corresponds to `ATTR_CMNEXT_CLONE_REFCNT`.
            clone_reference_count: ATTR_CMNEXT_CLONE_REFCNT => {u32} [bulk];
        }
        volume Volume {
            /// The number the system assigned to the volume's type of filesystem.
            ///
            /// Corresponds to `ATTR_VOL_FSTYPE`, and to `f_type` in the result of `statfs`.
            /// [`file_system_type_name`](crate::volume::file_system_type_name) is usually more
            /// useful.
            file_system_type: ATTR_VOL_FSTYPE => {u32} [volumes];
            /// A code that tells apart volume formats handled by the same filesystem.
            ///
            /// Corresponds to `ATTR_VOL_SIGNATURE`.
            signature: ATTR_VOL_SIGNATURE => {u32} [volumes];
            /// The total size of the volume, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_SIZE`.
            size: ATTR_VOL_SIZE => {i64} [volumes];
            /// The free space on the volume, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_SPACEFREE`.
            /// Includes space reserved for the system; see
            /// [`space_available`](crate::volume::space_available).
            space_free: ATTR_VOL_SPACEFREE => {i64} [volumes];
            /// The free space that ordinary processes can use, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_SPACEAVAIL`.
            /// This is the value to show to a user.
            space_available: ATTR_VOL_SPACEAVAIL => {i64} [volumes];
            /// The space used on the volume, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_SPACEUSED`.
            /// Where volumes share space, this is not the difference between the volume's size and
            /// its free space.
            space_used: ATTR_VOL_SPACEUSED => {i64} [volumes];
            /// The least space that a file with any contents uses, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_MINALLOCATION`.
            minimum_allocation: ATTR_VOL_MINALLOCATION => {i64} [volumes];
            /// The space the filesystem tries to add each time a file grows, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_ALLOCATIONCLUMP`.
            allocation_clump: ATTR_VOL_ALLOCATIONCLUMP => {i64} [volumes];
            /// The best block size for reading or writing data on the volume, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_IOBLOCKSIZE`, and to `f_iosize` in the result of `statfs`.
            io_block_size: ATTR_VOL_IOBLOCKSIZE => {u32} [volumes];
            /// The number of objects on the volume.
            ///
            /// Corresponds to `ATTR_VOL_OBJCOUNT`.
            object_count: ATTR_VOL_OBJCOUNT => {u32} [volumes];
            /// The number of files on the volume.
            ///
            /// Corresponds to `ATTR_VOL_FILECOUNT`.
            file_count: ATTR_VOL_FILECOUNT => {u32} [volumes];
            /// The number of directories on the volume.
            ///
            /// Corresponds to `ATTR_VOL_DIRCOUNT`.
            directory_count: ATTR_VOL_DIRCOUNT => {u32} [volumes];
            /// The largest number of objects the volume can hold.
            ///
            /// Corresponds to `ATTR_VOL_MAXOBJCOUNT`.
            maximum_object_count: ATTR_VOL_MAXOBJCOUNT => {u32} [volumes];
            /// The path the volume is mounted on.
            ///
            /// Corresponds to `ATTR_VOL_MOUNTPOINT`, and to `f_mntonname` in the result of
            /// `statfs`.
            mount_point / mount_point_bytes: ATTR_VOL_MOUNTPOINT =>
                {::core::ffi::CStr} [volumes] data: LONGEST_PATH;
            /// The volume's name.
            ///
            /// Corresponds to `ATTR_VOL_NAME`.
            name / name_bytes: ATTR_VOL_NAME =>
                {::core::ffi::CStr} [volumes] data: LONGEST_VOLUME_NAME;
            /// The options the volume was mounted with.
            ///
            /// Corresponds to `ATTR_VOL_MOUNTFLAGS`, and to `f_flags` in the result of `statfs`.
            mount_flags: ATTR_VOL_MOUNTFLAGS => {$crate::types::MountFlags} [volumes];
            /// The path of the device that holds the volume, or a string identifying a network
            /// volume.
            ///
            /// Corresponds to `ATTR_VOL_MOUNTEDDEVICE`, and to `f_mntfromname` in the result of
            /// `statfs`.
            mounted_device / mounted_device_bytes: ATTR_VOL_MOUNTEDDEVICE =>
                {::core::ffi::CStr} [volumes] data: LONGEST_PATH;
            /// The optional features the volume supports.
            ///
            /// Corresponds to `ATTR_VOL_CAPABILITIES`.
            capabilities: ATTR_VOL_CAPABILITIES => {$crate::types::VolumeCapabilities} [volumes];
            /// The volume's UUID.
            ///
            /// Corresponds to `ATTR_VOL_UUID`.
            uuid: ATTR_VOL_UUID => {[u8; 16]} [volumes];
            /// Further options the volume was mounted with.
            ///
            /// Corresponds to `ATTR_VOL_MOUNTEXTFLAGS`, and to `f_flags_ext` in the result of
            /// `statfs`.
            extended_mount_flags: ATTR_VOL_MOUNTEXTFLAGS => {$crate::types::ExtendedMountFlags} [volumes];
            /// The largest size the volume may grow to, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_QUOTA_SIZE`.
            quota_size: ATTR_VOL_QUOTA_SIZE => {i64} [volumes];
            /// The space set aside for the volume, in bytes.
            ///
            /// Corresponds to `ATTR_VOL_RESERVED_SIZE`.
            reserved_size: ATTR_VOL_RESERVED_SIZE => {i64} [volumes];
            /// The attributes the volume reports that it supports.
            ///
            /// Corresponds to `ATTR_VOL_ATTRIBUTES`.
            attributes: ATTR_VOL_ATTRIBUTES => {$crate::types::SupportedAttributes} [volumes];
            /// The name of the volume's type of filesystem, such as `apfs`.
            ///
            /// Corresponds to `ATTR_VOL_FSTYPENAME`, and to `f_fstypename` in the result of
            /// `statfs`.
            file_system_type_name / file_system_type_name_bytes: ATTR_VOL_FSTYPENAME =>
                {::core::ffi::CStr} [volumes] data: MFSTYPENAMELEN;
            /// A number for the variant of the volume's filesystem.
            ///
            /// Corresponds to `ATTR_VOL_FSSUBTYPE`, and to `f_fssubtype` in the result of
            /// `statfs`.
            file_system_subtype: ATTR_VOL_FSSUBTYPE => {u32} [volumes];
            /// The user ID of the user who mounted the volume.
            ///
            /// Corresponds to `ATTR_VOL_OWNER`, and to `f_owner` in the result of `statfs`.
            owner: ATTR_VOL_OWNER => {u32} [volumes];
        }
    } };
}

pub(crate) use catalogue;

/// Expands the first group of tokens when the row contains the requested mark, or the second
/// group when it is absent.
// @spec CAT-TABLE-016
macro_rules! if_marked {
    (settable [settable $($rest:ident)*] { $($yes:tt)* } $no:tt) => { $($yes)* };
    (bulk [bulk $($rest:ident)*] { $($yes:tt)* } $no:tt) => { $($yes)* };
    (volumes [volumes $($rest:ident)*] { $($yes:tt)* } $no:tt) => { $($yes)* };
    ($mark:ident [$other:ident $($rest:ident)*] $yes:tt $no:tt) => {
        $crate::catalogue::table::if_marked! { $mark [$($rest)*] $yes $no }
    };
    ($mark:ident [] $yes:tt { $($no:tt)* }) => { $($no)* };
}
pub(crate) use if_marked;
