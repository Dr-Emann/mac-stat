use bitflags::bitflags;

bitflags! {
    /// File and directory metadata attributes that can be requested.
    ///
    /// These flags specify which attributes to retrieve when calling
    /// `get_file_metadata` or `iter_dir_metadata`. Multiple attributes
    /// can be combined using the `|` operator.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Metadata: u64 {
        // Common attributes (work for files and directories)

        /// The name of the file system object.
        ///
        /// UTF-8 encoded, null terminated C string. The attribute data length will not be
        /// greater than NAME_MAX + 1 characters, which is NAME_MAX * 3 + 1 bytes (as one
        /// UTF-8-encoded character may take up to three bytes).
        const NAME = 1 << 0;

        /// The device number of the device on which this file system object's volume is mounted.
        ///
        /// Equivalent to the st_dev field of the stat structure returned by stat(2).
        const DEVICE_ID = 1 << 1;

        /// The file system identifier for the volume on which the file system object resides.
        ///
        /// Equivalent to the f_fsid field of the statfs structure returned by statfs(2).
        const FILESYSTEM_ID = 1 << 2;

        /// Identifies the type of file system object. The values are taken from enum vtype
        /// in <sys/vnode.h>.
        const OBJECT_TYPE = 1 << 3;

        /// Identifies the type of file system containing the object. The values are taken
        /// from enum vtagtype in <sys/vnode.h>.
        const OBJECT_TAG = 1 << 4;

        /// A structure that uniquely identifies the file system object within a mounted
        /// volume for the duration of its mount; this identifier is not guaranteed to be
        /// persistent for the volume and may change every time the volume is mounted.
        /// **Note**: This attribute is deprecated starting with macOS 10.13.
        const OBJECT_ID = 1 << 5;

        /// A structure that uniquely and persistently identifies the file system object
        /// within its volume; persistence implies that this attribute is unaffected by
        /// mount/unmount operations on the volume.
        const PERMANENT_OBJECT_ID = 1 << 6;

        /// A structure that uniquely identifies the parent directory of the file system
        /// object within a mounted volume, for the duration of the volume mount. If a file
        /// system object is hard linked from multiple directories, the parent directory
        /// returned for this attribute is non-deterministic.
        const PARENT_OBJECT_ID = 1 << 7;

        /// (read/write) A text encoding hint for the file system object's name. It is
        /// included to facilitate the lossless round trip conversion of names between
        /// Unicode and traditional Mac OS script encodings.
        const SCRIPT = 1 << 8;

        /// (read/write) The time that the file system object was created.
        const CREATION_TIME = 1 << 9;

        /// (read/write) The time that the file system object was last modified.
        ///
        /// Equivalent to the st_mtimespec field of the stat structure returned by stat(2).
        const MODIFICATION_TIME = 1 << 10;

        /// The time that the file system object's attributes were last modified.
        ///
        /// Equivalent to the st_ctimespec field of the stat structure returned by stat(2).
        const CHANGE_TIME = 1 << 11;

        /// (read/write) The time that the file system object was last accessed.
        ///
        /// Equivalent to the st_atimespec field of the stat structure returned by stat(2).
        const ACCESS_TIME = 1 << 12;

        /// (read/write) The time that the file system object was last backed up.
        ///
        /// This value is for use by backup utilities. The file system stores but does not
        /// interpret the value.
        const BACKUP_TIME = 1 << 13;

        /// (read/write) 32 bytes of data for use by the Finder.
        ///
        /// Equivalent to the concatenation of a FileInfo structure and an ExtendedFileInfo
        /// structure (or, for directories, a FolderInfo structure and an ExtendedFolderInfo
        /// structure). This attribute is not byte swapped by the file system.
        const FINDER_INFO = 1 << 14;

        /// (read/write) The owner of the file system object.
        ///
        /// Equivalent to the st_uid field of the stat structure returned by stat(2).
        const OWNER_ID = 1 << 15;

        /// (read/write) The group of the file system object.
        ///
        /// Equivalent to the st_gid field of the stat structure returned by stat(2).
        const GROUP_ID = 1 << 16;

        /// (read/write) The access permissions of the file system object.
        ///
        /// Equivalent to the st_mode field of the stat structure returned by stat(2).
        /// Only the permission bits of st_mode are valid; other bits should be ignored.
        const PERMISSIONS = 1 << 17;

        /// (read/write) File flags.
        ///
        /// Equivalent to the st_flags field of the stat structure returned by stat(2).
        /// For more information about these flags, see chflags(2).
        const FLAGS = 1 << 18;

        /// The effective permissions of the current user for this file system object.
        ///
        /// The current user is the calling process's effective UID. You can test for read,
        /// write, and execute permission using R_OK, W_OK, and X_OK, respectively.
        const USER_ACCESS = 1 << 19;

        /*
        TODO: Implement extended security attributes
        /// A variable-length object containing a kauth_filesec structure, of which only the
        /// ACL entry is used.
        const EXTENDED_SECURITY = 1 << 20;
         */

        /// Returned attributes information.
        ///
        /// Reports which of the requested attributes were actually returned. This attribute,
        /// when requested, will always be the first attribute returned. Unsupported attributes
        /// are skipped by default unless FSOPT_PACK_INVAL_ATTRS is used.
        const RETURNED_ATTRS = 1 << 28;

        /// Error code for directory entry processing.
        ///
        /// When used with getattrlistbulk, this provides error information for individual
        /// directory entries. If non-zero, indicates an error occurred while processing
        /// this particular entry. Only available with getattrlistbulk operations.
        const ERROR = 1 << 29;

        /// A GUID of the owner of the file system object. Analogous to OWNER_ID.
        const UUID = 1 << 21;

        /// A GUID of the group to which the file system object belongs. Analogous to GROUP_ID.
        const GROUP_UUID = 1 << 22;

        /// A unique identifier for the file system object within its mounted volume.
        /// Equivalent to st_ino field of the stat structure returned by stat(2).
        const FILE_ID = 1 << 23;

        /// An identifier that identifies the parent directory of the file system object.
        const PARENT_ID = 1 << 24;

        /// The full path (resolving all symlinks) to the file system object as a UTF-8 encoded,
        /// null terminated C string. The attribute data length will not be greater than PATH_MAX.
        /// Inconsistent behavior may be observed when this attribute is requested on hard-linked items.
        const FULL_PATH = 1 << 25;

        /// The time that the file system object was created or renamed into its containing
        /// directory. Note that inconsistent behavior may be observed when this attribute is
        /// requested on hard-linked items.
        const ADDED_TIME = 1 << 26;

        /// The file or directory's data protection class.
        const DATA_PROTECT_FLAGS = 1 << 27;

        // Extended common attributes (enabled by FSOPT_ATTR_CMN_EXTENDED)

        /// A non-zero monotonically increasing generation count for this file system object.
        /// The generation count tracks the number of times the data in a file system object has
        /// been modified. No meaning can be implied from its value. A generation count value of
        /// 0 is invalid and cannot be used to determine data change. The generation count is
        /// invalid while a file is mmap'ed.
        const GENERATION_COUNT = 1 << 32;

        /// The document id. The document id is a value assigned by the kernel to a document
        /// (which can be a file or directory) and is used to track the data regardless of
        /// where it gets moved. The document id survives safe saves; i.e it is sticky to the
        /// path it was assigned to. A document id of 0 is invalid.
        const DOCUMENT_ID = 1 << 33;

        // File-specific attributes

        /// The number of hard links to this file. Equivalent to the st_nlink field
        /// of the stat structure returned by stat(2).
        const LINK_COUNT = 1 << 40;

        /// The total number of bytes in all forks of the file (the logical size).
        const TOTAL_SIZE = 1 << 41;

        /// A count of the bytes on disk used by all of the file's forks (the physical size).
        const ALLOCATION_SIZE = 1 << 42;

        /// The optimal block size when reading or writing this file's data.
        const OPTIMAL_BLOCK_SIZE = 1 << 43;

        /// The allocation clump size for this file, in bytes.
        ///
        /// As the file is extended, the file system will attempt to allocate this much
        /// space each time in order to reduce fragmentation. This value applies to the data fork.
        const CLUMP_SIZE = 1 << 44;

        /// (read/write) The device type for a special device file. Equivalent to the st_rdev
        /// field of the stat structure returned by stat(2).
        const DEVICE_TYPE = 1 << 45;

        /// The length of the data fork in bytes (the logical size).
        const DATA_LENGTH = 1 << 46;

        /// A count of the bytes on disk used by the data fork (the physical size).
        const DATA_ALLOCATION_SIZE = 1 << 47;

        /// The length of the resource fork in bytes (the logical size).
        const RESOURCE_LENGTH = 1 << 48;

        /// A count of the bytes on disk used by the resource fork (the physical size).
        const RESOURCE_ALLOCATION_SIZE = 1 << 49;

        /// The file type (deprecated - value should be ignored).
        ///
        /// Clients should ignore this value. New volume format implementations should not support this attribute.
        const FILE_TYPE = 1 << 34;

        /// The number of forks in the file.
        ///
        /// No built-in file systems on macOS currently support forks other than the data and resource fork.
        const FORK_COUNT = 1 << 35;

        /// A list of named forks of the file.
        ///
        /// No built-in file systems on macOS currently support forks other than the data and resource fork.
        /// The structure of this attribute's value is not yet defined.
        const FORK_LIST = 1 << 36;

        // Directory-specific attributes

        /// The number of hard links to the directory; this does not include the historical
        /// "." and ".." entries. For file systems that do not support hard links to directories,
        /// this value will be 1.
        const DIR_LINK_COUNT = 1 << 50;

        /// The number of file system objects in the directory, not including any synthetic items.
        /// The historical "." and ".." entries are also excluded from this count.
        const DIR_ENTRY_COUNT = 1 << 51;

        /// Flags describing what's mounted on the directory. Currently the only flag defined
        /// is DIR_MNTSTATUS_MNTPOINT, which indicates that there is a file system mounted on
        /// this directory.
        const DIR_MOUNT_STATUS = 1 << 52;

        /// The number of bytes on disk used by the directory (the physical size).
        const DIR_ALLOCATION_SIZE = 1 << 53;

        /// The optimal block size when reading or writing data.
        const DIR_OPTIMAL_BLOCK_SIZE = 1 << 54;

        /// The length of the directory in bytes (the logical size).
        const DIR_DATA_LENGTH = 1 << 55;

        // Convenience groupings

        /// Basic file information: name, size, and object type.
        const BASIC = Self::NAME.bits() | Self::TOTAL_SIZE.bits() | Self::OBJECT_TYPE.bits();

        /// Time-related attributes: creation, modification, change, access, backup, and added times.
        const TIMES = Self::CREATION_TIME.bits()
            | Self::MODIFICATION_TIME.bits()
            | Self::CHANGE_TIME.bits()
            | Self::ACCESS_TIME.bits()
            | Self::BACKUP_TIME.bits()
            | Self::ADDED_TIME.bits();

        /// Ownership and permissions: owner ID, group ID, and permission bits.
        const OWNERSHIP = Self::OWNER_ID.bits() | Self::GROUP_ID.bits() | Self::PERMISSIONS.bits();
    }
}

bitflags! {
    /// Extended common attributes that can be requested.
    ///
    /// These attributes are set in the forkattr field and can only be used if the
    /// FSOPT_ATTR_CMN_EXTENDED option is given. Use of these attributes is mutually
    /// exclusive with fork attributes.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct ExtendedCommonAttributes: u32 {
        /// Mount-relative path of the file system object.
        ///
        /// UTF-8 encoded, null terminated C string. The attribute data length will not
        /// be greater than PATH_MAX. Inconsistent behavior may be observed when this
        /// attribute is requested on hard-linked items.
        const REL_PATH = 1 << 0;

        /// The number of bytes that are not trapped inside a clone or snapshot.
        ///
        /// These bytes would be freed immediately if the file were deleted.
        const PRIVATE_SIZE = 1 << 1;

        /// Unique identifier for the file system object within a mounted volume.
        ///
        /// This is the replacement for the deprecated ATTR_CMN_OBJID attribute.
        /// On HFS+ and APFS volumes, this is distinct for hard links to the same file.
        const LINK_ID = 1 << 2;

        /// Path that does not have firmlinks.
        ///
        /// UTF-8 encoded, null terminated C string. The attribute data length will not
        /// be greater than PATH_MAX.
        const NO_FIRMLINK_PATH = 1 << 3;

        /// Real device number of the device on which this file system object's volume is mounted.
        ///
        /// Equivalent to the st_dev field of the stat structure returned by stat(2).
        const REAL_DEV_ID = 1 << 4;

        /// Real file system identifier for the volume.
        ///
        /// Equivalent to the f_fsid field of the statfs structure returned by statfs(2).
        const REAL_FS_ID = 1 << 5;

        /// Unique identifier for the data stream associated with the file system object.
        ///
        /// Useful for finding which files are pure clones of each other (same clone-id).
        const CLONE_ID = 1 << 6;

        /// Additional flags with information about the file.
        ///
        /// Includes flags like EF_MAY_SHARE_BLOCKS and EF_SHARES_ALL_BLOCKS.
        const EXT_FLAGS = 1 << 7;

        /// Recursive generation count of a directory marked as maintain-dir-stats.
        ///
        /// Updated any time any child is modified. Returns zero if directory is not
        /// marked maintain-dir-stats.
        const RECURSIVE_GEN_COUNT = 1 << 8;

        /// Optional bundle ID (owner) associated with the file.
        ///
        /// Zero means the file isn't attributed yet.
        const ATTRIBUTION_TAG = 1 << 9;

        /// Number of full clones that share all blocks with this file.
        const CLONE_REF_COUNT = 1 << 10;
    }
}

bitflags! {
    /// Volume metadata attributes that can be requested.
    ///
    /// These flags specify which volume attributes to retrieve when calling
    /// `get_volume_info`. Volume attributes cannot be mixed with file/directory
    /// attributes in the same request.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VolumeInfo: u32 {
        /// The file system type. Equivalent to the f_type field of the statfs structure
        /// returned by statfs(2). Generally not a useful value.
        const FILESYSTEM_TYPE = 1 << 0;

        /// The volume signature word. This value is unique within a given file system type
        /// and lets you distinguish between different volume formats handled by the same file system.
        const SIGNATURE = 1 << 1;

        /// The total size of the volume in bytes.
        const SIZE = 1 << 2;

        /// The free space on the volume in bytes.
        const FREE_SPACE = 1 << 3;

        /// The space, in bytes, on the volume available to non-privileged processes. This is
        /// the free space minus the amount of space reserved by the system to prevent critical
        /// disk exhaustion errors.
        const AVAILABLE_SPACE = 1 << 4;

        /// The minimum allocation size on the volume in bytes. If you create a file containing
        /// one byte, it will consume this much space.
        const MIN_ALLOCATION = 1 << 5;

        /// The allocation clump size on the volume, in bytes. As a file is extended, the file
        /// system will attempt to allocate this much space each time in order to reduce fragmentation.
        const ALLOCATION_CLUMP = 1 << 6;

        /// The optimal block size when reading or writing data. Equivalent to the f_iosize
        /// field of the statfs structure returned by statfs(2).
        const OPTIMAL_BLOCK_SIZE = 1 << 7;

        /// The number of file system objects on the volume.
        const OBJECT_COUNT = 1 << 8;

        /// The number of files on the volume.
        const FILE_COUNT = 1 << 9;

        /// The number of directories on the volume.
        const DIRECTORY_COUNT = 1 << 10;

        /// The maximum number of file system objects that can be stored on the volume.
        const MAX_OBJECT_COUNT = 1 << 11;

        /// The path to the volume's mount point as a UTF-8 encoded, null terminated C string.
        /// Equivalent to the f_mntonname field of the statfs structure returned by statfs(2).
        const MOUNT_POINT = 1 << 12;

        /// (read/write) The name of the volume as a UTF-8 encoded, null terminated C string.
        /// This attribute is only read/write if the VOL_CAP_INT_VOL_RENAME bit is set in the
        /// volume capabilities.
        const NAME = 1 << 13;

        /// The volume mount flags. This is a copy of the value passed to the flags parameter
        /// of mount(2) when the volume was mounted. Equivalent to the f_flags field of the
        /// statfs structure returned by statfs(2).
        const MOUNT_FLAGS = 1 << 14;

        /// Returns the same value as the f_mntfromname field of the statfs structure returned
        /// by statfs(2). For local volumes this is the path to the device on which the volume
        /// is mounted. For network volumes, this is a unique string that identifies the mount.
        const MOUNTED_DEVICE = 1 << 15;

        /// A bitmap of the text encodings used on this volume. For more information about this,
        /// see the discussion of encodingsBitmap in DTS Technote 1150 "HFS Plus Volume Format".
        const ENCODINGS_USED = 1 << 16;

        /// A vol_capabilities_attr_t structure describing the optional features supported by this volume.
        const CAPABILITIES = 1 << 17;

        /// The file system UUID. Typically this will be a version 5 UUID.
        const UUID = 1 << 18;

        /// The maximum size of the volume in bytes.
        const QUOTA_SIZE = 1 << 19;

        /// The minimum size of the volume in bytes.
        const RESERVED_SIZE = 1 << 20;

        /// A vol_attributes_attr_t structure describing the attributes supported by this volume.
        const ATTRIBUTES = 1 << 21;

        /// The total space used on the volume in bytes.
        ///
        /// On space sharing volumes, this value may not be identical to the difference
        /// between the volume's size and its free space.
        const SPACE_USED = 1 << 22;

        /// The volume extended mount flags.
        ///
        /// Equivalent to the f_flags_ext field of the statfs structure returned by statfs(2).
        const MOUNT_EXT_FLAGS = 1 << 23;

        /// The file system type name as a UTF-8 encoded, null terminated C string.
        ///
        /// The attribute data length will not be greater than MFSTYPENAMELEN.
        const FILESYSTEM_TYPE_NAME = 1 << 24;

        /// The file system sub-type.
        ///
        /// Equivalent to the f_fssubtype field of the statfs structure returned by statfs(2).
        const FILESYSTEM_SUBTYPE = 1 << 25;

        /// The user that mounted the filesystem.
        ///
        /// Equivalent to the f_owner field of the statfs structure returned by statfs(2).
        const OWNER = 1 << 26;

        // Convenience groupings

        /// Basic volume information: name, total size, and free space.
        const BASIC = Self::NAME.bits() | Self::SIZE.bits() | Self::FREE_SPACE.bits();
    }
}
