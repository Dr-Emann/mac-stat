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
        const NAME = 1 << 0;
        const DEVICE_ID = 1 << 1;
        const FILESYSTEM_ID = 1 << 2;
        const OBJECT_TYPE = 1 << 3;
        const OBJECT_TAG = 1 << 4;
        const OBJECT_ID = 1 << 5;
        const PERMANENT_OBJECT_ID = 1 << 6;
        const PARENT_OBJECT_ID = 1 << 7;
        const SCRIPT = 1 << 8;
        const CREATION_TIME = 1 << 9;
        const MODIFICATION_TIME = 1 << 10;
        const CHANGE_TIME = 1 << 11;
        const ACCESS_TIME = 1 << 12;
        const BACKUP_TIME = 1 << 13;
        const FINDER_INFO = 1 << 14;
        const OWNER_ID = 1 << 15;
        const GROUP_ID = 1 << 16;
        const PERMISSIONS = 1 << 17;
        const FLAGS = 1 << 18;
        const USER_ACCESS = 1 << 19;
        const EXTENDED_SECURITY = 1 << 20;
        const UUID = 1 << 21;
        const GROUP_UUID = 1 << 22;
        const FILE_ID = 1 << 23;
        const PARENT_ID = 1 << 24;
        const FULL_PATH = 1 << 25;
        const ADDED_TIME = 1 << 26;
        const DATA_PROTECT_FLAGS = 1 << 27;

        // Extended common attributes (enabled by FSOPT_ATTR_CMN_EXTENDED)
        const GENERATION_COUNT = 1 << 32;
        const DOCUMENT_ID = 1 << 33;

        // File-specific attributes
        const LINK_COUNT = 1 << 40;
        const TOTAL_SIZE = 1 << 41;
        const ALLOCATION_SIZE = 1 << 42;
        const OPTIMAL_BLOCK_SIZE = 1 << 43;
        const DEVICE_TYPE = 1 << 44;
        const DATA_LENGTH = 1 << 45;
        const DATA_ALLOCATION_SIZE = 1 << 46;
        const RESOURCE_LENGTH = 1 << 47;
        const RESOURCE_ALLOCATION_SIZE = 1 << 48;

        // Directory-specific attributes
        const DIR_LINK_COUNT = 1 << 50;
        const DIR_ENTRY_COUNT = 1 << 51;
        const DIR_MOUNT_STATUS = 1 << 52;
        const DIR_ALLOCATION_SIZE = 1 << 53;
        const DIR_OPTIMAL_BLOCK_SIZE = 1 << 54;
        const DIR_DATA_LENGTH = 1 << 55;

        // Convenience groupings
        const BASIC = Self::NAME.bits() | Self::TOTAL_SIZE.bits() | Self::OBJECT_TYPE.bits();
        const TIMES = Self::CREATION_TIME.bits() | Self::MODIFICATION_TIME.bits() | Self::ACCESS_TIME.bits();
        const OWNERSHIP = Self::OWNER_ID.bits() | Self::GROUP_ID.bits() | Self::PERMISSIONS.bits();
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
        const FILESYSTEM_TYPE = 1 << 0;
        const SIGNATURE = 1 << 1;
        const SIZE = 1 << 2;
        const FREE_SPACE = 1 << 3;
        const AVAILABLE_SPACE = 1 << 4;
        const MIN_ALLOCATION = 1 << 5;
        const ALLOCATION_CLUMP = 1 << 6;
        const OPTIMAL_BLOCK_SIZE = 1 << 7;
        const OBJECT_COUNT = 1 << 8;
        const FILE_COUNT = 1 << 9;
        const DIRECTORY_COUNT = 1 << 10;
        const MAX_OBJECT_COUNT = 1 << 11;
        const MOUNT_POINT = 1 << 12;
        const NAME = 1 << 13;
        const MOUNT_FLAGS = 1 << 14;
        const MOUNTED_DEVICE = 1 << 15;
        const ENCODINGS_USED = 1 << 16;
        const CAPABILITIES = 1 << 17;
        const UUID = 1 << 18;
        const QUOTA_SIZE = 1 << 19;
        const RESERVED_SIZE = 1 << 20;
        const ATTRIBUTES = 1 << 21;

        // Convenience groupings
        const BASIC = Self::NAME.bits() | Self::SIZE.bits() | Self::FREE_SPACE.bits();
    }
}
