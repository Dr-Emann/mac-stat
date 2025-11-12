//! Extended common attributes.

use super::Attribute;

/// An attrreference structure containing the mount-relative path of the file system object as a UTF-8 encoded, null terminated C string.
///
/// The attribute data length will not be greater than `PATH_MAX`. Inconsistent
/// behavior may be observed when this attribute is requested on hard- linked
/// items, particularly when the file system does not support `ATTR_CMN_PARENTID`
/// natively. Callers should be aware of this when requesting the relative path
/// of a hard-linked item.
pub const RELPATH: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_RELPATH);

/// An `off_t` containing the number of bytes that are not trapped inside a clone or snapshot, and which would be freed immediately if the file were deleted.
pub const PRIVATESIZE: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_PRIVATESIZE);

/// A `u_int64_t` that uniquely identifies the file system object within a mounted volume for the duration of its mount.
pub const LINKID: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_LINKID);

/// An attrreference structure containing a path that does not have firmlinks of the file system object as a UTF-8 encoded, null terminated C string.
///
/// The attribute data length will not be greater than `PATH_MAX`. Inconsistent
/// behavior may be observed when this attribute is requested on hard-linked
/// items, particularly when the file system does not support
pub const NOFIRMLINKPATH: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_NOFIRMLINKPATH);

/// A `dev_t` containing the real device number of the device on which this file system object's volume is mounted.
///
/// Equivalent to the `st_dev` field of the stat structure returned by stat(2).
pub const REALDEVID: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_REALDEVID);

/// An `fsid_t` structure containing the real file system identifier for the volume on which the file system object resides.
///
/// Equivalent to the `f_fsid` field of the statfs structure returned by
/// statfs(2).
pub const REALFSID: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_REALFSID);

/// A `u_int64_t` that uniquely identifies the data stream associated with the file system object.
///
/// Useful for finding which files are pure clones of each other (as they will
/// have the same clone-id).
pub const CLONEID: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_CLONEID);

/// A `u_int64_t` that contains additional flags with information about the file.
///
/// The flags are:
pub const EXT_FLAGS: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_EXT_FLAGS);

/// A `u_int64_t` that represents the recursive generation count of a directory that has been marked as maintain-dir-stats in an apfs file system.
///
/// This gencount is updated any time any child is modified (as part of the
/// contract that a maintain- dir-stats directory manages). If the directory is
/// not marked maintain-dir- stats, a zero is returned.
pub const RECURSIVE_GENCOUNT: Attribute = Attribute::cmn_ext(libc::ATTR_CMNEXT_RECURSIVE_GENCOUNT);

/// An optional `u_int64_t` id that represents the bundle id (owner) assoicated with the file (zero means the file isn't attributed yet)
pub const ATTRIBUTION_TAG: Attribute = Attribute::cmn_ext(crate::sys::ATTR_CMNEXT_ATTRIBUTION_TAG);

/// A `u_int32_t` that represents the number of full clones (each shares all of its blocks with this file).
pub const CLONE_REFCNT: Attribute = Attribute::cmn_ext(crate::sys::ATTR_CMNEXT_CLONE_REFCNT);

super::define_names![
    RELPATH,
    PRIVATESIZE,
    LINKID,
    NOFIRMLINKPATH,
    REALDEVID,
    REALFSID,
    CLONEID,
    EXT_FLAGS,
    RECURSIVE_GENCOUNT,
    ATTRIBUTION_TAG,
    CLONE_REFCNT
];
