//! Directory-specific attributes.

use super::Attribute;

/// A `u_int32_t` containing the number of hard links to the directory; this does not include the historical "." and ".." entries. For file systems that do not support hard links to directories, this value will be 1.
pub const LINKCOUNT: Attribute = Attribute::dir(libc::ATTR_DIR_LINKCOUNT);

/// A `u_int32_t` containing the number of file system objects in the directory, not including any synthetic items.
///
/// The historical "." and ".." entries are also excluded from this count.
pub const ENTRYCOUNT: Attribute = Attribute::dir(libc::ATTR_DIR_ENTRYCOUNT);

/// A `u_int32_t` containing flags describing what's mounted on the directory.
///
/// Currently the only flag defined is `DIR_MNTSTATUS_MNTPOINT`, which indicates
/// that there is a file system mounted on this directory.
pub const MOUNTSTATUS: Attribute = Attribute::dir(libc::ATTR_DIR_MOUNTSTATUS);

/// An `off_t` containing the number of bytes on disk used by the directory (the physical size).
pub const ALLOCSIZE: Attribute = Attribute::dir(libc::ATTR_DIR_ALLOCSIZE);

/// A `u_int32_t` containing the optimal block size when reading or writing data.
pub const IOBLOCKSIZE: Attribute = Attribute::dir(libc::ATTR_DIR_IOBLOCKSIZE);

/// An `off_t` containing the length of the directory in bytes (the logical size).
pub const DATALENGTH: Attribute = Attribute::dir(libc::ATTR_DIR_DATALENGTH);

super::define_names![
    LINKCOUNT,
    ENTRYCOUNT,
    MOUNTSTATUS,
    ALLOCSIZE,
    IOBLOCKSIZE,
    DATALENGTH
];
