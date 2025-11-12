//! File-specific attributes.

use super::Attribute;

/// A `u_int32_t` containing the number of hard links to this file.
///
/// Equivalent to the `st_nlink` field of the stat structure returned by stat(2).
pub const LINKCOUNT: Attribute = Attribute::file(libc::ATTR_FILE_LINKCOUNT);

/// An `off_t` containing the total number of bytes in all forks of the file (the logical size).
pub const TOTALSIZE: Attribute = Attribute::file(libc::ATTR_FILE_TOTALSIZE);

/// An `off_t` containing a count of the bytes on disk used by all of the file's forks (the physical size).
pub const ALLOCSIZE: Attribute = Attribute::file(libc::ATTR_FILE_ALLOCSIZE);

/// A `u_int32_t` containing the optimal block size when reading or writing this file's data.
pub const IOBLOCKSIZE: Attribute = Attribute::file(libc::ATTR_FILE_IOBLOCKSIZE);

/// A `u_int32_t` containing the allocation clump size for this file, in bytes.
///
/// As the file is extended, the file system will attempt to allocate this much
/// space each time in order to reduce fragmentation. This value applies to the
/// data fork.
pub const CLUMPSIZE: Attribute = Attribute::file(crate::sys::ATTR_FILE_CLUMPSIZE);

/// A `u_int32_t` containing the device type for a special device file.
///
/// Equivalent to the `st_rdev` field of the stat structure returned by stat(2).
pub const DEVTYPE: Attribute = Attribute::file(libc::ATTR_FILE_DEVTYPE);

/// A `u_int32_t` that whose value is reserved.
///
/// Clients should ignore its value. New volume format implementations should
/// not support this attribute.
#[deprecated(note = "macos says this attribute shouldn't be used")]
pub const FILETYPE: Attribute = Attribute::file(crate::sys::ATTR_FILE_FILETYPE);

/// A `u_int32_t` containing the number of forks in the file.
///
/// No built-in file systems on Mac OS X currently support forks other than the
/// data and resource fork.
pub const FORKCOUNT: Attribute = Attribute::file(libc::ATTR_FILE_FORKCOUNT);

/// An attrreference structure containing a list of named forks of the file.
///
/// No built-in file systems on Mac OS X currently support forks other than the
/// data and resource fork. Because of this, the structure of this attribute's
/// value is not yet defined.
pub const FORKLIST: Attribute = Attribute::file(libc::ATTR_FILE_FORKLIST);

/// An `off_t` containing the length of the data fork in bytes (the logical size).
pub const DATALENGTH: Attribute = Attribute::file(libc::ATTR_FILE_DATALENGTH);

/// An `off_t` containing a count of the bytes on disk used by the data fork (the physical size).
pub const DATAALLOCSIZE: Attribute = Attribute::file(libc::ATTR_FILE_DATAALLOCSIZE);

/// An extentrecord array for the data fork.
///
/// The array contains eight diskextent structures which represent the first
/// eight extents of the fork.
///
/// Clients should not use this attribute, rather they should use `F_LOG2PHYS` in fcntl
#[deprecated(note = "macos says this attribute shouldn't be used")]
pub const DATAEXTENTS: Attribute = Attribute::file(crate::sys::ATTR_FILE_DATAEXTENTS);

/// An `off_t` containing the length of the resource fork in bytes (the logical size).
pub const RSRCLENGTH: Attribute = Attribute::file(libc::ATTR_FILE_RSRCLENGTH);

/// An `off_t` containing a count of the bytes on disk used by the resource fork (the physical size).
pub const RSRCALLOCSIZE: Attribute = Attribute::file(libc::ATTR_FILE_RSRCALLOCSIZE);

/// An extentrecord array for the resource fork.
///
/// The array contains eight diskextent structures which represent the first
/// eight extents of the fork.
#[deprecated(note = "macos says this attribute shouldn't be used")]
pub const RSRCEXTENTS: Attribute = Attribute::file(crate::sys::ATTR_FILE_RSRCEXTENTS);

super::define_names![
    LINKCOUNT,
    TOTALSIZE,
    ALLOCSIZE,
    IOBLOCKSIZE,
    CLUMPSIZE,
    DEVTYPE,
    FORKCOUNT,
    FORKLIST,
    DATALENGTH,
    DATAALLOCSIZE,
    RSRCLENGTH,
    RSRCALLOCSIZE,
];
