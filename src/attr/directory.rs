use crate::attr::AttributeId;
use crate::parse;

super::impl_attributes! {
    /// Number of hard links to the directory
    ///
    /// Does not include historical `.` and `..` entries. For file systems that do not support hard links to directories, value will be `1`.
    pub struct LinkCount(parse::direct => u32) = AttributeId::dir(libc::ATTR_DIR_LINKCOUNT);

    /// Number of file system objects in the directory
    ///
    /// Does not include synthetic items or historical `.` and `..` entries.
    pub struct EntryCount(parse::direct => u32) = AttributeId::dir(libc::ATTR_DIR_ENTRYCOUNT);

    /// Flags describing what's mounted on the directory
    ///
    /// Currently only `DIR_MNTSTATUS_MNTPOINT` flag is defined, which indicates a file system is mounted on this directory.
    pub struct MountStatus(parse::direct => u32) = AttributeId::dir(libc::ATTR_DIR_MOUNTSTATUS);

    /// Number of bytes on disk used by the directory (physical size)
    pub struct AllocationSize(parse::off_t_as_u64 => u64) = AttributeId::dir(libc::ATTR_DIR_ALLOCSIZE);

    /// Optimal block size when reading or writing data
    pub struct IoBlockSize(parse::direct => u32) = AttributeId::dir(libc::ATTR_DIR_IOBLOCKSIZE);

    /// Length of the directory in bytes (logical size)
    pub struct DataLength(parse::off_t_as_u64 => u64) = AttributeId::dir(libc::ATTR_DIR_DATALENGTH);

}
