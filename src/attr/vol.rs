//! Volume-specific attributes.

use super::Attribute;

/// For historical reasons you must set `ATTR_VOL_INFO` in the volattr field if you request any other volume attributes.
pub const INFO: Attribute = Attribute::vol(libc::ATTR_VOL_INFO);

/// A `u_int32_t` containing the file system type.
///
/// Equivalent to the `f_type` field of the statfs structure returned by
/// statfs(2). Generally not a useful value.
pub const FSTYPE: Attribute = Attribute::vol(libc::ATTR_VOL_FSTYPE);

/// A `u_int32_t` containing the volume signature word.
///
/// This value is unique within a given file system type and lets you
/// distinguish between different volume formats handled by the same file
/// system.
pub const SIGNATURE: Attribute = Attribute::vol(libc::ATTR_VOL_SIGNATURE);

/// An `off_t` containing the total size of the volume in bytes.
pub const SIZE: Attribute = Attribute::vol(libc::ATTR_VOL_SIZE);

/// An `off_t` containing the free space on the volume in bytes.
pub const SPACEFREE: Attribute = Attribute::vol(libc::ATTR_VOL_SPACEFREE);

/// An `off_t` containing the space, in bytes, on the volume available to non-privileged processes.
///
/// This is the free space minus the amount of space reserved by the system to
/// prevent critical disk exhaustion errors. Non- privileged programs, like a
/// disk management tool, should use this value to display the space available
/// to the user.
pub const SPACEAVAIL: Attribute = Attribute::vol(libc::ATTR_VOL_SPACEAVAIL);

/// An `off_t` containing the total space used on the volume in bytes.
///
/// On space sharing volumes, this value may not be identical to the difference
/// between the volume's size and its free space.
pub const SPACEUSED: Attribute = Attribute::vol(libc::ATTR_VOL_SPACEUSED);

/// An `off_t` containing the minimum allocation size on the volume in bytes.
///
/// If you create a file containing one byte, it will consume this much space.
pub const MINALLOCATION: Attribute = Attribute::vol(libc::ATTR_VOL_MINALLOCATION);

/// An `off_t` containing the allocation clump size on the volume, in bytes.
///
/// As a file is extended, the file system will attempt to allocate this much
/// space each time in order to reduce fragmentation.
pub const ALLOCATIONCLUMP: Attribute = Attribute::vol(libc::ATTR_VOL_ALLOCATIONCLUMP);

/// A `u_int32_t` containing the optimal block size when reading or writing data.
///
/// Equivalent to the `f_iosize` field of the statfs structure returned by
/// statfs(2).
pub const IOBLOCKSIZE: Attribute = Attribute::vol(libc::ATTR_VOL_IOBLOCKSIZE);

/// A `u_int32_t` containing the number of file system objects on the volume.
pub const OBJCOUNT: Attribute = Attribute::vol(libc::ATTR_VOL_OBJCOUNT);

/// A `u_int32_t` containing the number of files on the volume.
pub const FILECOUNT: Attribute = Attribute::vol(libc::ATTR_VOL_FILECOUNT);

/// A `u_int32_t` containing the number of directories on the volume.
pub const DIRCOUNT: Attribute = Attribute::vol(libc::ATTR_VOL_DIRCOUNT);

/// A `u_int32_t` containing the maximum number of file system objects that can be stored on the volume.
pub const MAXOBJCOUNT: Attribute = Attribute::vol(libc::ATTR_VOL_MAXOBJCOUNT);

/// An attrreference structure containing the path to the volume's mount point as a UTF-8 encoded, null terminated C string.
///
/// The attribute data length will not be greater than MAXPATHLEN. Equivalent to
/// the `f_mntonname` field of the statfs structure returned by statfs(2).
pub const MOUNTPOINT: Attribute = Attribute::vol(libc::ATTR_VOL_MOUNTPOINT);

/// An attrreference structure containing the name of the volume as a UTF-8 encoded, null terminated C string.
///
/// The attribute data length will not be greater than `NAME_MAX` + 1.
pub const NAME: Attribute = Attribute::vol(libc::ATTR_VOL_NAME);

/// A `u_int32_t` containing the volume mount flags.
///
/// This is a copy of the value passed to the flags parameter of mount(2) when
/// the volume was mounted. Equivalent to the `f_flags` field of the statfs
/// structure returned by statfs(2).
pub const MOUNTFLAGS: Attribute = Attribute::vol(libc::ATTR_VOL_MOUNTFLAGS);

/// An attrreference structure that returns the same value as the `f_mntfromname` field of the statfs structure returned by statfs(2).
///
/// For local volumes this is the path to the device on which the volume is
/// mounted as a UTF-8 encoded, null terminated C string. For network volumes,
/// this is a unique string that identifies the mount. The attribute data length
/// will not be greater than MAXPATHLEN.
pub const MOUNTEDDEVICE: Attribute = Attribute::vol(libc::ATTR_VOL_MOUNTEDDEVICE);

/// An unsigned long long containing a bitmap of the text encodings used on this volume.
///
/// For more information about this, see the discussion of encodingsBitmap in
/// DTS Technote 1150 "HFS Plus Volume Format".
pub const ENCODINGSUSED: Attribute = Attribute::vol(libc::ATTR_VOL_ENCODINGSUSED);

/// A `vol_capabilities_attr_t` structure describing the optional features supported by this volume.
///
/// See below for a discussion of volume capabilities.
pub const CAPABILITIES: Attribute = Attribute::vol(libc::ATTR_VOL_CAPABILITIES);

/// A `uuid_t` containing the file system UUID.
///
/// Typically this will be a version 5 UUID.
pub const UUID: Attribute = Attribute::vol(libc::ATTR_VOL_UUID);

/// A `u_int32_t` containing the volume extended mount flags.
///
/// Equivalent to the `f_flags_ext` field of the statfs structure returned by
/// statfs(2).
pub const MOUNTEXTFLAGS: Attribute = Attribute::vol(crate::sys::ATTR_VOL_MOUNTEXTFLAGS);

/// An `off_t` containing the maximum size of the volume in bytes.
pub const QUOTA_SIZE: Attribute = Attribute::vol(libc::ATTR_VOL_QUOTA_SIZE);

/// An `off_t` containing the minimum size of the volume in bytes.
pub const RESERVED_SIZE: Attribute = Attribute::vol(libc::ATTR_VOL_RESERVED_SIZE);

/// A `vol_attributes_attr_t` structure describing the attributes supported by this volume.
///
/// This structure is discussed below, along with volume capabilities.
pub const ATTRIBUTES: Attribute = Attribute::vol(libc::ATTR_VOL_ATTRIBUTES);

/// An attrreference structure containing the file system type name as a UTF-8 encoded, null terminated C string.
///
/// The attribute data length will not be greater than MFSTYPENAMELEN.
pub const FSTYPENAME: Attribute = Attribute::vol(crate::sys::ATTR_VOL_FSTYPENAME);

/// A `u_int32_t` containing the file system sub- type.
///
/// Equivalent to the `f_fssubtype` field of the statfs structure returned by
/// statfs(2).
pub const FSSUBTYPE: Attribute = Attribute::vol(crate::sys::ATTR_VOL_FSSUBTYPE);

/// A `uid_t` containing the user that mounted the filesystem.
///
/// Equivalent to the `f_owner` field of the statfs structure returned by
/// statfs(2).
pub const OWNER: Attribute = Attribute::vol(crate::sys::ATTR_VOL_OWNER);

super::define_names![
    INFO,
    FSTYPE,
    SIGNATURE,
    SIZE,
    SPACEFREE,
    SPACEAVAIL,
    SPACEUSED,
    MINALLOCATION,
    ALLOCATIONCLUMP,
    IOBLOCKSIZE,
    OBJCOUNT,
    FILECOUNT,
    DIRCOUNT,
    MAXOBJCOUNT,
    MOUNTPOINT,
    NAME,
    MOUNTFLAGS,
    MOUNTEDDEVICE,
    ENCODINGSUSED,
    CAPABILITIES,
    UUID,
    MOUNTEXTFLAGS,
    QUOTA_SIZE,
    RESERVED_SIZE,
    ATTRIBUTES,
    FSTYPENAME,
    FSSUBTYPE,
    OWNER
];
