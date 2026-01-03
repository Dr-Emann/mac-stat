use crate::attr::AttributeId;
use crate::parse;

super::impl_attributes! {
    /// Mount-relative path of the file system object as UTF-8 encoded, null terminated C string
    ///
    /// Data length will not be greater than `PATH_MAX`. Inconsistent behavior may be observed for hard-linked items, particularly when file system does not support `ATTR_CMN_PARENTID` natively. Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct RelativePath(parse::attrref_cstr => &'a std::ffi::CStr) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_RELPATH);

    /// Number of bytes not trapped inside a clone or snapshot
    ///
    /// Bytes that would be freed immediately if file were deleted. Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct PrivateSize(parse::off_t_as_u64 => u64) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_PRIVATESIZE);

    /// Uniquely identifies the file system object within a mounted volume for duration of mount
    ///
    /// On HFS+ and APFS volumes, distinct from `ATTR_CMNEXT_LINKID` of hard links. Although may appear similar to `ATTR_CMN_FILEID`, no relation between the two should be implied. Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct LinkId(parse::direct => u64) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_LINKID);

    /// Path without firmlinks as UTF-8 encoded, null terminated C string
    ///
    /// Data length will not be greater than `PATH_MAX`. Inconsistent behavior may be observed for hard-linked items, particularly when file system does not support `ATTR_CMN_PARENTID` natively. Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct NoFirmlinkPath(parse::attrref_cstr => &'a std::ffi::CStr) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_NOFIRMLINKPATH);

    /// Real device number of the device on which this volume is mounted
    ///
    /// Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct RealDeviceId(parse::direct => libc::dev_t) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_REALDEVID);

    /// Real file system identifier for the volume
    ///
    /// Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct RealFilesystemId(parse::direct => crate::sys::fsid_t) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_REALFSID);

    /// Uniquely identifies the data stream associated with the file system object
    ///
    /// Useful for finding which files are pure clones of each other (same clone-id). Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct CloneId(parse::direct => u64) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_CLONEID);

    /// Additional flags with information about the file
    ///
    /// Flags include: `EF_MAY_SHARE_BLOCKS` (may share blocks with another file), `EF_NO_XATTRS` (has no extended attributes), `EF_IS_SYNC_ROOT` (directory is sync root), `EF_IS_PURGEABLE` (can be deleted when freeing space), `EF_IS_SPARSE` (has sparse regions), `EF_IS_SYNTHETIC` (synthetic directory/symlink), `EF_SHARES_ALL_BLOCKS` (shares all blocks, full clone). Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct ExtendedFlags(parse::direct => crate::sys::ExtFlags) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_EXT_FLAGS);

    /// Recursive generation count of a maintain-dir-stats directory in APFS
    ///
    /// Updated when any child is modified as part of maintain-dir-stats contract. Returns zero if directory is not marked maintain-dir-stats. Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct RecursiveGenerationCount(parse::direct => u64) = AttributeId::cmn_ext(libc::ATTR_CMNEXT_RECURSIVE_GENCOUNT);

    /// Optional bundle id (owner) associated with the file
    ///
    /// Zero means file isn't attributed yet. Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct AttributionTag(parse::direct => u64) = AttributeId::cmn_ext(crate::sys::ATTR_CMNEXT_ATTRIBUTION_TAG);

    /// Number of full clones (each shares all of its blocks with this file)
    ///
    /// Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct CloneReferenceCount(parse::direct => u32) = AttributeId::cmn_ext(crate::sys::ATTR_CMNEXT_CLONE_REFCNT);

}
