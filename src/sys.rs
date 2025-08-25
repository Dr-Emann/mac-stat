use crate::attributes::{AttributeKind, AttributeSet, VolumeAttributeKind, VolumeAttributeSet};
use std::io;

/// Converts our `AttributeSet` to the system's `attrlist` structure.
pub(crate) fn metadata_to_attrlist(metadata: AttributeSet) -> libc::attrlist {
    let mut attrlist = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_RETURNED_ATTRS, // Always request this first!
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0, // We always use extended mode, so this becomes extended common attrs
    };

    // Map our AttributeSet to the system's attribute constants
    if metadata.contains(AttributeKind::Name) {
        attrlist.commonattr |= libc::ATTR_CMN_NAME;
    }
    if metadata.contains(AttributeKind::Error) {
        attrlist.commonattr |= ATTR_CMN_ERROR;
    }
    if metadata.contains(AttributeKind::DeviceId) {
        attrlist.commonattr |= libc::ATTR_CMN_DEVID;
    }
    if metadata.contains(AttributeKind::FilesystemId) {
        attrlist.commonattr |= libc::ATTR_CMN_FSID;
    }
    if metadata.contains(AttributeKind::ObjectType) {
        attrlist.commonattr |= libc::ATTR_CMN_OBJTYPE;
    }
    if metadata.contains(AttributeKind::ObjectTag) {
        attrlist.commonattr |= libc::ATTR_CMN_OBJTAG;
    }
    if metadata.contains(AttributeKind::PermanentObjectId) {
        attrlist.commonattr |= libc::ATTR_CMN_OBJPERMANENTID;
    }
    if metadata.contains(AttributeKind::ParentObjectId) {
        attrlist.commonattr |= libc::ATTR_CMN_PAROBJID;
    }
    if metadata.contains(AttributeKind::Script) {
        attrlist.commonattr |= libc::ATTR_CMN_SCRIPT;
    }
    if metadata.contains(AttributeKind::CreationTime) {
        attrlist.commonattr |= libc::ATTR_CMN_CRTIME;
    }
    if metadata.contains(AttributeKind::ModificationTime) {
        attrlist.commonattr |= libc::ATTR_CMN_MODTIME;
    }
    if metadata.contains(AttributeKind::ChangeTime) {
        attrlist.commonattr |= libc::ATTR_CMN_CHGTIME;
    }
    if metadata.contains(AttributeKind::AccessTime) {
        attrlist.commonattr |= libc::ATTR_CMN_ACCTIME;
    }
    if metadata.contains(AttributeKind::BackupTime) {
        attrlist.commonattr |= libc::ATTR_CMN_BKUPTIME;
    }
    if metadata.contains(AttributeKind::FinderInfo) {
        attrlist.commonattr |= libc::ATTR_CMN_FNDRINFO;
    }
    if metadata.contains(AttributeKind::OwnerId) {
        attrlist.commonattr |= libc::ATTR_CMN_OWNERID;
    }
    if metadata.contains(AttributeKind::GroupId) {
        attrlist.commonattr |= libc::ATTR_CMN_GRPID;
    }
    if metadata.contains(AttributeKind::Permissions) {
        attrlist.commonattr |= libc::ATTR_CMN_ACCESSMASK;
    }
    if metadata.contains(AttributeKind::Flags) {
        attrlist.commonattr |= libc::ATTR_CMN_FLAGS;
    }
    if metadata.contains(AttributeKind::UserAccess) {
        attrlist.commonattr |= libc::ATTR_CMN_USERACCESS;
    }
    if metadata.contains(AttributeKind::Uuid) {
        attrlist.commonattr |= libc::ATTR_CMN_UUID;
    }
    if metadata.contains(AttributeKind::GroupUuid) {
        attrlist.commonattr |= libc::ATTR_CMN_GRPUUID;
    }
    if metadata.contains(AttributeKind::FileId) {
        attrlist.commonattr |= libc::ATTR_CMN_FILEID;
    }
    if metadata.contains(AttributeKind::ParentId) {
        attrlist.commonattr |= libc::ATTR_CMN_PARENTID;
    }
    if metadata.contains(AttributeKind::FullPath) {
        attrlist.commonattr |= libc::ATTR_CMN_FULLPATH;
    }
    if metadata.contains(AttributeKind::AddedTime) {
        attrlist.commonattr |= libc::ATTR_CMN_ADDEDTIME;
    }
    if metadata.contains(AttributeKind::DataProtectFlags) {
        attrlist.commonattr |= libc::ATTR_CMN_DATA_PROTECT_FLAGS;
    }

    // Common attributes that require FSOPT_ATTR_CMN_EXTENDED flag
    if metadata.contains(AttributeKind::GenerationCount) {
        attrlist.commonattr |= libc::ATTR_CMN_GEN_COUNT;
    }
    if metadata.contains(AttributeKind::DocumentId) {
        attrlist.commonattr |= libc::ATTR_CMN_DOCUMENT_ID;
    }

    // Directory-specific attributes
    if metadata.contains(AttributeKind::DirLinkCount) {
        attrlist.dirattr |= libc::ATTR_DIR_LINKCOUNT;
    }
    if metadata.contains(AttributeKind::DirEntryCount) {
        attrlist.dirattr |= libc::ATTR_DIR_ENTRYCOUNT;
    }
    if metadata.contains(AttributeKind::DirMountStatus) {
        attrlist.dirattr |= libc::ATTR_DIR_MOUNTSTATUS;
    }
    if metadata.contains(AttributeKind::DirAllocationSize) {
        attrlist.dirattr |= libc::ATTR_DIR_ALLOCSIZE;
    }
    if metadata.contains(AttributeKind::DirOptimalBlockSize) {
        attrlist.dirattr |= libc::ATTR_DIR_IOBLOCKSIZE;
    }
    if metadata.contains(AttributeKind::DirDataLength) {
        attrlist.dirattr |= libc::ATTR_DIR_DATALENGTH;
    }

    // File-specific attributes
    if metadata.contains(AttributeKind::LinkCount) {
        attrlist.fileattr |= libc::ATTR_FILE_LINKCOUNT;
    }
    if metadata.contains(AttributeKind::TotalSize) {
        attrlist.fileattr |= libc::ATTR_FILE_TOTALSIZE;
    }
    if metadata.contains(AttributeKind::AllocationSize) {
        attrlist.fileattr |= libc::ATTR_FILE_ALLOCSIZE;
    }
    if metadata.contains(AttributeKind::OptimalBlockSize) {
        attrlist.fileattr |= libc::ATTR_FILE_IOBLOCKSIZE;
    }
    if metadata.contains(AttributeKind::ClumpSize) {
        attrlist.fileattr |= ATTR_FILE_CLUMPSIZE;
    }
    if metadata.contains(AttributeKind::DeviceType) {
        attrlist.fileattr |= libc::ATTR_FILE_DEVTYPE;
    }
    if metadata.contains(AttributeKind::DataLength) {
        attrlist.fileattr |= libc::ATTR_FILE_DATALENGTH;
    }
    if metadata.contains(AttributeKind::DataAllocationSize) {
        attrlist.fileattr |= libc::ATTR_FILE_DATAALLOCSIZE;
    }
    if metadata.contains(AttributeKind::ResourceLength) {
        attrlist.fileattr |= libc::ATTR_FILE_RSRCLENGTH;
    }
    if metadata.contains(AttributeKind::ResourceAllocationSize) {
        attrlist.fileattr |= libc::ATTR_FILE_RSRCALLOCSIZE;
    }
    if metadata.contains(AttributeKind::RelPath) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_RELPATH;
    }
    if metadata.contains(AttributeKind::PrivateSize) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_PRIVATESIZE;
    }
    if metadata.contains(AttributeKind::LinkId) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_LINKID;
    }
    if metadata.contains(AttributeKind::NoFirmlinkPath) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_NOFIRMLINKPATH;
    }
    if metadata.contains(AttributeKind::RealDevId) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_REALDEVID;
    }
    if metadata.contains(AttributeKind::RealFsId) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_REALFSID;
    }
    if metadata.contains(AttributeKind::CloneId) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_CLONEID;
    }
    if metadata.contains(AttributeKind::ExtFlags) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_EXT_FLAGS;
    }
    if metadata.contains(AttributeKind::RecursiveGenCount) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_RECURSIVE_GENCOUNT;
    }
    // TODO: ATTR_CMNEXT_ATTRIBUTION_TAG, ATTR_CMNEXT_CLONE_REFCNT

    attrlist
}

/// Converts our `VolumeAttributeSet` to the system's `attrlist` structure for volume queries.
pub(crate) fn volume_info_to_attrlist(volume_info: VolumeAttributeSet) -> libc::attrlist {
    let mut attrlist = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_RETURNED_ATTRS, // Always request this
        volattr: libc::ATTR_VOL_INFO,              // Required for any volume attributes
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };

    // Map our volume attribute set to the system's volume attribute constants
    if volume_info.contains(VolumeAttributeKind::FilesystemType) {
        attrlist.volattr |= libc::ATTR_VOL_FSTYPE;
    }
    if volume_info.contains(VolumeAttributeKind::Signature) {
        attrlist.volattr |= libc::ATTR_VOL_SIGNATURE;
    }
    if volume_info.contains(VolumeAttributeKind::Size) {
        attrlist.volattr |= libc::ATTR_VOL_SIZE;
    }
    if volume_info.contains(VolumeAttributeKind::FreeSpace) {
        attrlist.volattr |= libc::ATTR_VOL_SPACEFREE;
    }
    if volume_info.contains(VolumeAttributeKind::AvailableSpace) {
        attrlist.volattr |= libc::ATTR_VOL_SPACEAVAIL;
    }
    if volume_info.contains(VolumeAttributeKind::MinAllocation) {
        attrlist.volattr |= libc::ATTR_VOL_MINALLOCATION;
    }
    if volume_info.contains(VolumeAttributeKind::AllocationClump) {
        attrlist.volattr |= libc::ATTR_VOL_ALLOCATIONCLUMP;
    }
    if volume_info.contains(VolumeAttributeKind::OptimalBlockSize) {
        attrlist.volattr |= libc::ATTR_VOL_IOBLOCKSIZE;
    }
    if volume_info.contains(VolumeAttributeKind::ObjectCount) {
        attrlist.volattr |= libc::ATTR_VOL_OBJCOUNT;
    }
    if volume_info.contains(VolumeAttributeKind::FileCount) {
        attrlist.volattr |= libc::ATTR_VOL_FILECOUNT;
    }
    if volume_info.contains(VolumeAttributeKind::DirectoryCount) {
        attrlist.volattr |= libc::ATTR_VOL_DIRCOUNT;
    }
    if volume_info.contains(VolumeAttributeKind::MaxObjectCount) {
        attrlist.volattr |= libc::ATTR_VOL_MAXOBJCOUNT;
    }
    if volume_info.contains(VolumeAttributeKind::MountPoint) {
        attrlist.volattr |= libc::ATTR_VOL_MOUNTPOINT;
    }
    if volume_info.contains(VolumeAttributeKind::Name) {
        attrlist.volattr |= libc::ATTR_VOL_NAME;
    }
    if volume_info.contains(VolumeAttributeKind::MountFlags) {
        attrlist.volattr |= libc::ATTR_VOL_MOUNTFLAGS;
    }
    if volume_info.contains(VolumeAttributeKind::MountedDevice) {
        attrlist.volattr |= libc::ATTR_VOL_MOUNTEDDEVICE;
    }
    if volume_info.contains(VolumeAttributeKind::EncodingsUsed) {
        attrlist.volattr |= libc::ATTR_VOL_ENCODINGSUSED;
    }
    if volume_info.contains(VolumeAttributeKind::Capabilities) {
        attrlist.volattr |= libc::ATTR_VOL_CAPABILITIES;
    }
    if volume_info.contains(VolumeAttributeKind::Uuid) {
        attrlist.volattr |= libc::ATTR_VOL_UUID;
    }
    if volume_info.contains(VolumeAttributeKind::QuotaSize) {
        attrlist.volattr |= libc::ATTR_VOL_QUOTA_SIZE;
    }
    if volume_info.contains(VolumeAttributeKind::ReservedSize) {
        attrlist.volattr |= libc::ATTR_VOL_RESERVED_SIZE;
    }
    if volume_info.contains(VolumeAttributeKind::Attributes) {
        attrlist.volattr |= libc::ATTR_VOL_ATTRIBUTES;
    }
    if volume_info.contains(VolumeAttributeKind::SpaceUsed) {
        attrlist.volattr |= ATTR_VOL_SPACEUSED;
    }
    if volume_info.contains(VolumeAttributeKind::MountExtFlags) {
        attrlist.volattr |= ATTR_VOL_MOUNTEXTFLAGS;
    }
    if volume_info.contains(VolumeAttributeKind::FilesystemTypeName) {
        attrlist.volattr |= ATTR_VOL_FSTYPENAME;
    }
    if volume_info.contains(VolumeAttributeKind::FilesystemSubtype) {
        attrlist.volattr |= ATTR_VOL_FSSUBTYPE;
    }
    if volume_info.contains(VolumeAttributeKind::Owner) {
        attrlist.volattr |= ATTR_VOL_OWNER;
    }

    attrlist
}

/// Safely calls `getattrlist` and handles errors.
pub(crate) fn safe_getattrlist(
    path: &std::ffi::CStr,
    attrlist: &libc::attrlist,
    buffer: &mut [std::mem::MaybeUninit<u8>],
) -> io::Result<()> {
    assert!(
        buffer.as_ptr().cast::<u32>().is_aligned(),
        "Buffer must be aligned to 4 bytes"
    );
    let result = unsafe {
        libc::getattrlist(
            path.as_ptr(),
            attrlist as *const libc::attrlist as *mut libc::c_void,
            buffer.as_mut_ptr() as *mut libc::c_void,
            buffer.len(),
            libc::FSOPT_ATTR_CMN_EXTENDED | libc::FSOPT_REPORT_FULLSIZE,
        )
    };

    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Safely calls `fgetattrlist` and handles errors.
pub(crate) fn safe_fgetattrlist(
    fd: libc::c_int,
    attrlist: &libc::attrlist,
    buffer: &mut [std::mem::MaybeUninit<u8>],
) -> io::Result<()> {
    let result = unsafe {
        libc::fgetattrlist(
            fd,
            attrlist as *const libc::attrlist as *mut libc::c_void,
            buffer.as_mut_ptr() as *mut libc::c_void,
            buffer.len(),
            libc::FSOPT_ATTR_CMN_EXTENDED | libc::FSOPT_REPORT_FULLSIZE,
        )
    };

    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Safely calls `getattrlistbulk` and handles errors.
pub(crate) fn safe_getattrlistbulk(
    fd: libc::c_int,
    attrlist: &libc::attrlist,
    buffer: &mut [u8],
) -> io::Result<usize> {
    let result = unsafe {
        libc::getattrlistbulk(
            fd,
            attrlist as *const libc::attrlist as *mut libc::c_void,
            buffer.as_mut_ptr() as *mut libc::c_void,
            buffer.len(),
            0, // No special options for bulk
        )
    };

    if result >= 0 {
        Ok(result as usize) // Returns number of entries
    } else {
        Err(io::Error::last_os_error())
    }
}

mod raw {
    #[allow(non_camel_case_types)]
    pub type fsobj_type_t = u32;

    #[allow(non_camel_case_types)]
    pub type fsobj_tag_t = u32;

    #[allow(non_camel_case_types)]
    pub type text_encoding_t = u32;

    #[allow(non_camel_case_types)]
    #[repr(C)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct fsobj_id_t {
        pub fid_objno: u32,
        pub fid_generation: u32,
    }

    /// Regular file
    pub const VREG: fsobj_type_t = 1;
    /// Directory
    pub const VDIR: fsobj_type_t = 2;

    pub(crate) const ATTR_CMN_ERROR: libc::attrgroup_t = 0x20000000;

    // Missing file attributes not in libc crate
    /// ATTR_FILE_CLUMPSIZE (obsolete but still present)
    pub(crate) const ATTR_FILE_CLUMPSIZE: libc::attrgroup_t = 0x00000010;
    /// ATTR_FILE_FILETYPE (always zero, but still present)
    pub(crate) const ATTR_FILE_FILETYPE: libc::attrgroup_t = 0x00000040;

    // Missing volume attributes not in libc crate
    /// ATTR_VOL_MOUNTEXTFLAGS
    pub(crate) const ATTR_VOL_MOUNTEXTFLAGS: libc::attrgroup_t = 0x00080000;
    /// ATTR_VOL_FSTYPENAME
    pub(crate) const ATTR_VOL_FSTYPENAME: libc::attrgroup_t = 0x00100000;
    /// ATTR_VOL_FSSUBTYPE
    pub(crate) const ATTR_VOL_FSSUBTYPE: libc::attrgroup_t = 0x00200000;
    /// ATTR_VOL_OWNER
    pub(crate) const ATTR_VOL_OWNER: libc::attrgroup_t = 0x00400000;
    /// ATTR_VOL_SPACEUSED
    pub(crate) const ATTR_VOL_SPACEUSED: libc::attrgroup_t = 0x00800000;

    bitflags::bitflags! {
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub(super) struct ExtFlags: u64 {
            const MAY_SHARE_BLOCKS = 0x00000001;
            const NO_XATTRS = 0x00000002;
            const IS_SYNC_ROOT = 0x00000004;
            const IS_PURGEABLE = 0x00000008;
            const IS_SPARSE = 0x00000010;
            const IS_SYNTHETIC = 0x00000020;
            const SHARES_ALL_BLOCKS = 0x00000040;
            const _ = !0;
        }
    }
}
pub use raw::*;
