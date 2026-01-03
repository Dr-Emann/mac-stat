use crate::attr::AttributeId;
use crate::parse;

super::impl_attributes! {
    /// File system type
    ///
    /// Generally not a useful value.
    pub struct FilesystemType(parse::direct => u32) = AttributeId::vol(libc::ATTR_VOL_FSTYPE);

    /// Volume signature word unique within a given file system type
    ///
    /// Lets you distinguish between different volume formats handled by the same file system.
    pub struct Signature(parse::direct => u32) = AttributeId::vol(libc::ATTR_VOL_SIGNATURE);

    /// Total size of the volume in bytes
    pub struct Size(parse::off_t_as_u64 => u64) = AttributeId::vol(libc::ATTR_VOL_SIZE);

    /// Free space on the volume in bytes
    pub struct SpaceFree(parse::off_t_as_u64 => u64) = AttributeId::vol(libc::ATTR_VOL_SPACEFREE);

    /// Space on the volume available to non-privileged processes in bytes
    ///
    /// Free space minus space reserved by system to prevent critical disk exhaustion. Non-privileged programs should use this value to display space available to user. Analogous to `f_bavail` vs `f_bfree` in `statfs(2)`.
    pub struct SpaceAvailable(parse::off_t_as_u64 => u64) = AttributeId::vol(libc::ATTR_VOL_SPACEAVAIL);

    /// Total space used on the volume in bytes
    ///
    /// On space sharing volumes, may not be identical to difference between volume size and free space.
    pub struct SpaceUsed(parse::off_t_as_u64 => u64) = AttributeId::vol(crate::sys::ATTR_VOL_SPACEUSED);

    /// Minimum allocation size on the volume in bytes
    ///
    /// A one-byte file will consume this much space.
    pub struct MinimumAllocation(parse::off_t_as_u64 => u64) = AttributeId::vol(libc::ATTR_VOL_MINALLOCATION);

    /// Allocation clump size on the volume in bytes
    ///
    /// As file is extended, file system attempts to allocate this much space each time to reduce fragmentation.
    pub struct AllocationClump(parse::off_t_as_u64 => u64) = AttributeId::vol(libc::ATTR_VOL_ALLOCATIONCLUMP);

    /// Optimal block size when reading or writing data
    pub struct IoBlockSize(parse::direct => u32) = AttributeId::vol(libc::ATTR_VOL_IOBLOCKSIZE);

    /// Number of file system objects on the volume
    pub struct ObjectCount(parse::direct => u32) = AttributeId::vol(libc::ATTR_VOL_OBJCOUNT);

    /// Number of files on the volume
    pub struct FileCount(parse::direct => u32) = AttributeId::vol(libc::ATTR_VOL_FILECOUNT);

    /// Number of directories on the volume
    pub struct DirectoryCount(parse::direct => u32) = AttributeId::vol(libc::ATTR_VOL_DIRCOUNT);

    /// Maximum number of file system objects that can be stored on the volume
    pub struct MaximumObjectCount(parse::direct => u32) = AttributeId::vol(libc::ATTR_VOL_MAXOBJCOUNT);

    /// Path to the volume's mount point as UTF-8 encoded, null terminated C string
    ///
    /// Data length will not be greater than `MAXPATHLEN`.
    pub struct MountPoint(parse::attrref_cstr => &'a std::ffi::CStr) = AttributeId::vol(libc::ATTR_VOL_MOUNTPOINT);

    /// Name of the volume as UTF-8 encoded, null terminated C string
    ///
    /// Data length will not be greater than `NAME_MAX + 1`. Only read/write if `VOL_CAP_INT_VOL_RENAME` bit is set in volume capabilities.
    pub struct Name(parse::attrref_cstr => &'a std::ffi::CStr) = AttributeId::vol(libc::ATTR_VOL_NAME);

    /// Volume mount flags
    ///
    /// Copy of value passed to flags parameter of `mount(2)` when volume was mounted.
    pub struct MountFlags(parse::direct => u32) = AttributeId::vol(libc::ATTR_VOL_MOUNTFLAGS);

    /// For local volumes: path to device; for network volumes: unique mount identifier
    ///
    /// UTF-8 encoded, null terminated C string. Data length will not be greater than `MAXPATHLEN`.
    pub struct MountedDevice(parse::attrref_cstr => &'a std::ffi::CStr) = AttributeId::vol(libc::ATTR_VOL_MOUNTEDDEVICE);

    /// Bitmap of text encodings used on this volume
    ///
    /// See discussion of `encodingsBitmap` in DTS Technote 1150 'HFS Plus Volume Format'.
    pub struct EncodingsUsed(parse::direct => u64) = AttributeId::vol(libc::ATTR_VOL_ENCODINGSUSED);

    /// Structure describing optional features supported by this volume
    pub struct Capabilities(parse::direct => libc::vol_capabilities_attr_t) = AttributeId::vol(libc::ATTR_VOL_CAPABILITIES);

    /// File system UUID (typically version 5 UUID)
    pub struct Uuid(parse::direct => libc::uuid_t) = AttributeId::vol(libc::ATTR_VOL_UUID);

    /// Maximum size of the volume in bytes
    pub struct QuotaSize(parse::off_t_as_u64 => u64) = AttributeId::vol(libc::ATTR_VOL_QUOTA_SIZE);

    /// Minimum size of the volume in bytes
    pub struct ReservedSize(parse::off_t_as_u64 => u64) = AttributeId::vol(libc::ATTR_VOL_RESERVED_SIZE);

    /// Structure describing attributes supported by this volume
    pub struct Attributes(parse::direct => libc::vol_attributes_attr_t) = AttributeId::vol(libc::ATTR_VOL_ATTRIBUTES);

    /// File system type name as UTF-8 encoded, null terminated C string
    ///
    /// Data length will not be greater than `MFSTYPENAMELEN`.
    pub struct FilesystemTypeName(parse::attrref_cstr => &'a std::ffi::CStr) = AttributeId::vol(crate::sys::ATTR_VOL_FSTYPENAME);

    /// File system subtype
    pub struct FilesystemSubtype(parse::direct => u32) = AttributeId::vol(crate::sys::ATTR_VOL_FSSUBTYPE);

}
