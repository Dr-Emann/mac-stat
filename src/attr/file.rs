use crate::attr::AttributeId;
use crate::parse;

super::impl_attributes! {
    /// Number of hard links to this file
    pub struct LinkCount(parse::direct => u32) = AttributeId::file(libc::ATTR_FILE_LINKCOUNT);

    /// Total number of bytes in all forks of the file (logical size)
    pub struct TotalSize(parse::off_t_as_u64 => u64) = AttributeId::file(libc::ATTR_FILE_TOTALSIZE);

    /// Count of bytes on disk used by all of the file's forks (physical size)
    pub struct AllocationSize(parse::off_t_as_u64 => u64) = AttributeId::file(libc::ATTR_FILE_ALLOCSIZE);

    /// Optimal block size when reading or writing this file's data
    pub struct IoBlockSize(parse::direct => u32) = AttributeId::file(libc::ATTR_FILE_IOBLOCKSIZE);

    /// Allocation clump size for this file in bytes
    ///
    /// As file is extended, file system attempts to allocate this much space each time to reduce fragmentation. Applies to data fork.
    pub struct ClumpSize(parse::direct => u32) = AttributeId::file(crate::sys::ATTR_FILE_CLUMPSIZE);

    /// Device type for a special device file
    pub struct DeviceType(parse::direct => u32) = AttributeId::file(libc::ATTR_FILE_DEVTYPE);

    /// Value is reserved; clients should ignore
    ///
    /// New volume format implementations should not support this attribute.
    pub struct FileType(parse::direct => u32) = AttributeId::file(crate::sys::ATTR_FILE_FILETYPE);

    /// Number of forks in the file
    ///
    /// No built-in file systems on Mac OS X currently support forks other than data and resource fork.
    pub struct ForkCount(parse::direct => u32) = AttributeId::file(libc::ATTR_FILE_FORKCOUNT);

    /// List of named forks of the file
    ///
    /// No built-in file systems on Mac OS X currently support forks other than data and resource fork. Structure of this attribute's value is not yet defined.
    pub struct ForkList(parse::attrref => &'a [u8]) = AttributeId::file(libc::ATTR_FILE_FORKLIST);

    /// Length of the data fork in bytes (logical size)
    pub struct DataForkLength(parse::off_t_as_u64 => u64) = AttributeId::file(libc::ATTR_FILE_DATALENGTH);

    /// Count of bytes on disk used by the data fork (physical size)
    pub struct DataForkAllocationSize(parse::off_t_as_u64 => u64) = AttributeId::file(libc::ATTR_FILE_DATAALLOCSIZE);

    /// Array of eight `diskextent` structures representing first eight extents of data fork
    ///
    /// Exists for compatibility reasons. New clients should use `F_LOG2PHYS` command in `fcntl(2)`. Value may not be entirely accurate in current implementations.
    pub struct DataForkExtents(parse::direct => crate::sys::ExtentRecord) = AttributeId::file(crate::sys::ATTR_FILE_DATAEXTENTS);

    /// Length of the resource fork in bytes (logical size)
    pub struct ResourceForkLength(parse::off_t_as_u64 => u64) = AttributeId::file(libc::ATTR_FILE_RSRCLENGTH);

    /// Count of bytes on disk used by the resource fork (physical size)
    pub struct ResourceForkAllocationSize(parse::off_t_as_u64 => u64) = AttributeId::file(libc::ATTR_FILE_RSRCALLOCSIZE);

    /// Array of eight `diskextent` structures representing first eight extents of resource fork
    ///
    /// See `ATTR_FILE_DATAEXTENTS`.
    pub struct ResourceForkExtents(parse::direct => crate::sys::ExtentRecord) = AttributeId::file(crate::sys::ATTR_FILE_RSRCEXTENTS);

}
