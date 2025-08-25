use crate::bitflags::{Metadata, VolumeInfo};
use bitflags::Flags;
use std::io;

/// Converts our `Metadata` bitflags to the system's `attrlist` structure.
pub(crate) fn metadata_to_attrlist(metadata: Metadata) -> libc::attrlist {
    let mut attrlist = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_RETURNED_ATTRS, // Always request this first!
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0, // We always use extended mode, so this becomes extended common attrs
    };

    // Map our bitflags to the system's attribute constants
    if metadata.contains(Metadata::NAME) {
        attrlist.commonattr |= libc::ATTR_CMN_NAME;
    }
    if metadata.contains(Metadata::ERROR) {
        attrlist.commonattr |= ATTR_CMN_ERROR;
    }
    if metadata.contains(Metadata::DEVICE_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_DEVID;
    }
    if metadata.contains(Metadata::FILESYSTEM_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_FSID;
    }
    if metadata.contains(Metadata::OBJECT_TYPE) {
        attrlist.commonattr |= libc::ATTR_CMN_OBJTYPE;
    }
    if metadata.contains(Metadata::OBJECT_TAG) {
        attrlist.commonattr |= libc::ATTR_CMN_OBJTAG;
    }
    if metadata.contains(Metadata::PERMANENT_OBJECT_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_OBJPERMANENTID;
    }
    if metadata.contains(Metadata::PARENT_OBJECT_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_PAROBJID;
    }
    if metadata.contains(Metadata::SCRIPT) {
        attrlist.commonattr |= libc::ATTR_CMN_SCRIPT;
    }
    if metadata.contains(Metadata::CREATION_TIME) {
        attrlist.commonattr |= libc::ATTR_CMN_CRTIME;
    }
    if metadata.contains(Metadata::MODIFICATION_TIME) {
        attrlist.commonattr |= libc::ATTR_CMN_MODTIME;
    }
    if metadata.contains(Metadata::CHANGE_TIME) {
        attrlist.commonattr |= libc::ATTR_CMN_CHGTIME;
    }
    if metadata.contains(Metadata::ACCESS_TIME) {
        attrlist.commonattr |= libc::ATTR_CMN_ACCTIME;
    }
    if metadata.contains(Metadata::BACKUP_TIME) {
        attrlist.commonattr |= libc::ATTR_CMN_BKUPTIME;
    }
    if metadata.contains(Metadata::FINDER_INFO) {
        attrlist.commonattr |= libc::ATTR_CMN_FNDRINFO;
    }
    if metadata.contains(Metadata::OWNER_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_OWNERID;
    }
    if metadata.contains(Metadata::GROUP_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_GRPID;
    }
    if metadata.contains(Metadata::PERMISSIONS) {
        attrlist.commonattr |= libc::ATTR_CMN_ACCESSMASK;
    }
    if metadata.contains(Metadata::FLAGS) {
        attrlist.commonattr |= libc::ATTR_CMN_FLAGS;
    }
    if metadata.contains(Metadata::USER_ACCESS) {
        attrlist.commonattr |= libc::ATTR_CMN_USERACCESS;
    }
    if metadata.contains(Metadata::UUID) {
        attrlist.commonattr |= libc::ATTR_CMN_UUID;
    }
    if metadata.contains(Metadata::GROUP_UUID) {
        attrlist.commonattr |= libc::ATTR_CMN_GRPUUID;
    }
    if metadata.contains(Metadata::FILE_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_FILEID;
    }
    if metadata.contains(Metadata::PARENT_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_PARENTID;
    }
    if metadata.contains(Metadata::FULL_PATH) {
        attrlist.commonattr |= libc::ATTR_CMN_FULLPATH;
    }
    if metadata.contains(Metadata::ADDED_TIME) {
        attrlist.commonattr |= libc::ATTR_CMN_ADDEDTIME;
    }
    if metadata.contains(Metadata::DATA_PROTECT_FLAGS) {
        attrlist.commonattr |= libc::ATTR_CMN_DATA_PROTECT_FLAGS;
    }

    // Common attributes that require FSOPT_ATTR_CMN_EXTENDED flag
    if metadata.contains(Metadata::GENERATION_COUNT) {
        attrlist.commonattr |= libc::ATTR_CMN_GEN_COUNT;
    }
    if metadata.contains(Metadata::DOCUMENT_ID) {
        attrlist.commonattr |= libc::ATTR_CMN_DOCUMENT_ID;
    }

    // Directory-specific attributes
    if metadata.contains(Metadata::DIR_LINK_COUNT) {
        attrlist.dirattr |= libc::ATTR_DIR_LINKCOUNT;
    }
    if metadata.contains(Metadata::DIR_ENTRY_COUNT) {
        attrlist.dirattr |= libc::ATTR_DIR_ENTRYCOUNT;
    }
    if metadata.contains(Metadata::DIR_MOUNT_STATUS) {
        attrlist.dirattr |= libc::ATTR_DIR_MOUNTSTATUS;
    }
    if metadata.contains(Metadata::DIR_ALLOCATION_SIZE) {
        attrlist.dirattr |= libc::ATTR_DIR_ALLOCSIZE;
    }
    if metadata.contains(Metadata::DIR_OPTIMAL_BLOCK_SIZE) {
        attrlist.dirattr |= libc::ATTR_DIR_IOBLOCKSIZE;
    }
    if metadata.contains(Metadata::DIR_DATA_LENGTH) {
        attrlist.dirattr |= libc::ATTR_DIR_DATALENGTH;
    }

    // File-specific attributes
    if metadata.contains(Metadata::LINK_COUNT) {
        attrlist.fileattr |= libc::ATTR_FILE_LINKCOUNT;
    }
    if metadata.contains(Metadata::TOTAL_SIZE) {
        attrlist.fileattr |= libc::ATTR_FILE_TOTALSIZE;
    }
    if metadata.contains(Metadata::ALLOCATION_SIZE) {
        attrlist.fileattr |= libc::ATTR_FILE_ALLOCSIZE;
    }
    if metadata.contains(Metadata::OPTIMAL_BLOCK_SIZE) {
        attrlist.fileattr |= libc::ATTR_FILE_IOBLOCKSIZE;
    }
    if metadata.contains(Metadata::CLUMP_SIZE) {
        attrlist.fileattr |= ATTR_FILE_CLUMPSIZE;
    }
    if metadata.contains(Metadata::DEVICE_TYPE) {
        attrlist.fileattr |= libc::ATTR_FILE_DEVTYPE;
    }
    if metadata.contains(Metadata::DATA_LENGTH) {
        attrlist.fileattr |= libc::ATTR_FILE_DATALENGTH;
    }
    if metadata.contains(Metadata::DATA_ALLOCATION_SIZE) {
        attrlist.fileattr |= libc::ATTR_FILE_DATAALLOCSIZE;
    }
    if metadata.contains(Metadata::RESOURCE_LENGTH) {
        attrlist.fileattr |= libc::ATTR_FILE_RSRCLENGTH;
    }
    if metadata.contains(Metadata::RESOURCE_ALLOCATION_SIZE) {
        attrlist.fileattr |= libc::ATTR_FILE_RSRCALLOCSIZE;
    }
    if metadata.contains(Metadata::REL_PATH) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_RELPATH;
    }
    if metadata.contains(Metadata::PRIVATE_SIZE) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_PRIVATESIZE;
    }
    if metadata.contains(Metadata::LINK_ID) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_LINKID;
    }
    if metadata.contains(Metadata::NO_FIRMLINK_PATH) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_NOFIRMLINKPATH;
    }
    if metadata.contains(Metadata::REAL_DEV_ID) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_REALDEVID;
    }
    if metadata.contains(Metadata::REAL_FS_ID) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_REALFSID;
    }
    if metadata.contains(Metadata::CLONE_ID) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_CLONEID;
    }
    if metadata.contains(Metadata::EXT_FLAGS) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_EXT_FLAGS;
    }
    if metadata.contains(Metadata::RECURSIVE_GEN_COUNT) {
        attrlist.forkattr |= libc::ATTR_CMNEXT_RECURSIVE_GENCOUNT;
    }
    // TODO: ATTR_CMNEXT_ATTRIBUTION_TAG, ATTR_CMNEXT_CLONE_REFCNT

    attrlist
}

/// Converts our `VolumeInfo` bitflags to the system's `attrlist` structure for volume queries.
pub(crate) fn volume_info_to_attrlist(volume_info: VolumeInfo) -> libc::attrlist {
    let mut attrlist = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_RETURNED_ATTRS, // Always request this
        volattr: libc::ATTR_VOL_INFO,              // Required for any volume attributes
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };

    // Map our volume bitflags to the system's volume attribute constants
    if volume_info.contains(VolumeInfo::FILESYSTEM_TYPE) {
        attrlist.volattr |= libc::ATTR_VOL_FSTYPE;
    }
    if volume_info.contains(VolumeInfo::SIGNATURE) {
        attrlist.volattr |= libc::ATTR_VOL_SIGNATURE;
    }
    if volume_info.contains(VolumeInfo::SIZE) {
        attrlist.volattr |= libc::ATTR_VOL_SIZE;
    }
    if volume_info.contains(VolumeInfo::FREE_SPACE) {
        attrlist.volattr |= libc::ATTR_VOL_SPACEFREE;
    }
    if volume_info.contains(VolumeInfo::AVAILABLE_SPACE) {
        attrlist.volattr |= libc::ATTR_VOL_SPACEAVAIL;
    }
    if volume_info.contains(VolumeInfo::MIN_ALLOCATION) {
        attrlist.volattr |= libc::ATTR_VOL_MINALLOCATION;
    }
    if volume_info.contains(VolumeInfo::ALLOCATION_CLUMP) {
        attrlist.volattr |= libc::ATTR_VOL_ALLOCATIONCLUMP;
    }
    if volume_info.contains(VolumeInfo::OPTIMAL_BLOCK_SIZE) {
        attrlist.volattr |= libc::ATTR_VOL_IOBLOCKSIZE;
    }
    if volume_info.contains(VolumeInfo::OBJECT_COUNT) {
        attrlist.volattr |= libc::ATTR_VOL_OBJCOUNT;
    }
    if volume_info.contains(VolumeInfo::FILE_COUNT) {
        attrlist.volattr |= libc::ATTR_VOL_FILECOUNT;
    }
    if volume_info.contains(VolumeInfo::DIRECTORY_COUNT) {
        attrlist.volattr |= libc::ATTR_VOL_DIRCOUNT;
    }
    if volume_info.contains(VolumeInfo::MAX_OBJECT_COUNT) {
        attrlist.volattr |= libc::ATTR_VOL_MAXOBJCOUNT;
    }
    if volume_info.contains(VolumeInfo::MOUNT_POINT) {
        attrlist.volattr |= libc::ATTR_VOL_MOUNTPOINT;
    }
    if volume_info.contains(VolumeInfo::NAME) {
        attrlist.volattr |= libc::ATTR_VOL_NAME;
    }
    if volume_info.contains(VolumeInfo::MOUNT_FLAGS) {
        attrlist.volattr |= libc::ATTR_VOL_MOUNTFLAGS;
    }
    if volume_info.contains(VolumeInfo::MOUNTED_DEVICE) {
        attrlist.volattr |= libc::ATTR_VOL_MOUNTEDDEVICE;
    }
    if volume_info.contains(VolumeInfo::ENCODINGS_USED) {
        attrlist.volattr |= libc::ATTR_VOL_ENCODINGSUSED;
    }
    if volume_info.contains(VolumeInfo::CAPABILITIES) {
        attrlist.volattr |= libc::ATTR_VOL_CAPABILITIES;
    }
    if volume_info.contains(VolumeInfo::UUID) {
        attrlist.volattr |= libc::ATTR_VOL_UUID;
    }
    if volume_info.contains(VolumeInfo::QUOTA_SIZE) {
        attrlist.volattr |= libc::ATTR_VOL_QUOTA_SIZE;
    }
    if volume_info.contains(VolumeInfo::RESERVED_SIZE) {
        attrlist.volattr |= libc::ATTR_VOL_RESERVED_SIZE;
    }
    if volume_info.contains(VolumeInfo::ATTRIBUTES) {
        attrlist.volattr |= libc::ATTR_VOL_ATTRIBUTES;
    }
    if volume_info.contains(VolumeInfo::SPACE_USED) {
        attrlist.volattr |= ATTR_VOL_SPACEUSED;
    }
    if volume_info.contains(VolumeInfo::MOUNT_EXT_FLAGS) {
        attrlist.volattr |= ATTR_VOL_MOUNTEXTFLAGS;
    }
    if volume_info.contains(VolumeInfo::FILESYSTEM_TYPE_NAME) {
        attrlist.volattr |= ATTR_VOL_FSTYPENAME;
    }
    if volume_info.contains(VolumeInfo::FILESYSTEM_SUBTYPE) {
        attrlist.volattr |= ATTR_VOL_FSSUBTYPE;
    }
    if volume_info.contains(VolumeInfo::OWNER) {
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
