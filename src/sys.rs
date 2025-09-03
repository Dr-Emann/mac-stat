use crate::attr::{
    AttrGroup, AttributeInner, AttributeSet, VolumeAttributeKind, VolumeAttributeSet,
};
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

    // Iterate over all attributes in the set and apply their flags to the appropriate group
    for attr in metadata {
        match attr.0.get_attr_info() {
            AttrGroup::Common(flag) => attrlist.commonattr |= flag,
            AttrGroup::Directory(flag) => attrlist.dirattr |= flag,
            AttrGroup::File(flag) => attrlist.fileattr |= flag,
            AttrGroup::ExtendedCommon(flag) => attrlist.forkattr |= flag,
            AttrGroup::Volume(_) => {
                // Volume attributes shouldn't be mixed with file/directory attributes
                // but if they are, we ignore them here
            }
        }
    }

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

const COMMON_ATTR_BIT_TO_ATTR: [Option<Attribute>; 32] = {
    let mut result = [None; 32];
    let mut attr = AttributeInner::ZERO;
    loop {
        if let AttrGroup::Common(flag) = attr.get_attr_info() {
            let bit = flag.trailing_zeros() as usize;
            result[bit] = Some(Attribute(attr));
        }
        match attr.next() {
            Some(next) => attr = next,
            None => break,
        }
    }

    result
};
const FILE_ATTR_BIT_TO_ATTR: [Option<Attribute>; 32] = {
    let mut result = [None; 32];
    let mut attr = AttributeInner::ZERO;
    loop {
        if let AttrGroup::File(flag) = attr.get_attr_info() {
            let bit = flag.trailing_zeros() as usize;
            result[bit] = Some(Attribute(attr));
        }
        match attr.next() {
            Some(next) => attr = next,
            None => break,
        }
    }

    result
};

const DIR_ATTR_BIT_TO_ATTR: [Option<Attribute>; 32] = {
    let mut result = [None; 32];
    let mut attr = AttributeInner::ZERO;
    loop {
        if let AttrGroup::Directory(flag) = attr.get_attr_info() {
            let bit = flag.trailing_zeros() as usize;
            result[bit] = Some(Attribute(attr));
        }
        match attr.next() {
            Some(next) => attr = next,
            None => break,
        }
    }

    result
};

const VOLUME_ATTR_BIT_TO_ATTR: [Option<Attribute>; 32] = {
    let mut result = [None; 32];
    let mut attr = AttributeInner::ZERO;
    loop {
        if let AttrGroup::Volume(flag) = attr.get_attr_info() {
            let bit = flag.trailing_zeros() as usize;
            result[bit] = Some(Attribute(attr));
        }
        match attr.next() {
            Some(next) => attr = next,
            None => break,
        }
    }

    result
};

const COMMON_EXT_ATTR_BIT_TO_ATTR: [Option<Attribute>; 32] = {
    let mut result = [None; 32];
    let mut attr = AttributeInner::ZERO;
    loop {
        if let AttrGroup::ExtendedCommon(flag) = attr.get_attr_info() {
            let bit = flag.trailing_zeros() as usize;
            result[bit] = Some(Attribute(attr));
        }
        match attr.next() {
            Some(next) => attr = next,
            None => break,
        }
    }

    result
};

/// Converts system's attribute_set_t to our AttributeSet by iterating over set bits
/// in each attribute group using the mapping constants.
#[inline(never)]
pub(crate) fn convert_returned_attrs(returned: &libc::attribute_set_t) -> AttributeSet {
    let mut result = AttributeSet::empty();

    // Process common attributes
    let mut common_bits = returned.commonattr;
    while common_bits != 0 {
        let bit = common_bits.trailing_zeros() as usize;
        if let Some(attr) = COMMON_ATTR_BIT_TO_ATTR[bit] {
            result |= attr;
        }
        common_bits &= common_bits - 1; // Clear the lowest set bit
    }

    // Process file attributes
    let mut file_bits = returned.fileattr;
    while file_bits != 0 {
        let bit = file_bits.trailing_zeros() as usize;
        if let Some(attr) = FILE_ATTR_BIT_TO_ATTR[bit] {
            result |= attr;
        }
        file_bits &= file_bits - 1; // Clear the lowest set bit
    }

    // Process directory attributes
    let mut dir_bits = returned.dirattr;
    while dir_bits != 0 {
        let bit = dir_bits.trailing_zeros() as usize;
        if let Some(attr) = DIR_ATTR_BIT_TO_ATTR[bit] {
            result |= attr;
        }
        dir_bits &= dir_bits - 1; // Clear the lowest set bit
    }

    // Process extended common attributes (stored in forkattr)
    let mut ext_bits = returned.forkattr;
    while ext_bits != 0 {
        let bit = ext_bits.trailing_zeros() as usize;
        if let Some(attr) = COMMON_EXT_ATTR_BIT_TO_ATTR[bit] {
            result |= attr;
        }
        ext_bits &= ext_bits - 1; // Clear the lowest set bit
    }

    // Process volume attributes
    let mut vol_bits = returned.volattr;
    while vol_bits != 0 {
        let bit = vol_bits.trailing_zeros() as usize;
        if let Some(attr) = VOLUME_ATTR_BIT_TO_ATTR[bit] {
            result |= attr;
        }
        vol_bits &= vol_bits - 1; // Clear the lowest set bit
    }

    result
}

mod raw {
    #[allow(non_camel_case_types)]
    pub type fsobj_type_t = u32;

    #[allow(non_camel_case_types)]
    pub type fsobj_tag_t = u32;

    #[allow(non_camel_case_types)]
    pub type text_encoding_t = u32;

    /// A structure that uniquely identifies a filesystem object within a mounted volume.
    ///
    /// This corresponds to the macOS `fsobj_id_t` structure and contains both an object
    /// number and a generation count to ensure uniqueness even if object numbers are reused.
    #[doc(alias = "fsobj_id_t")]
    #[repr(C)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct FileSystemObjectId {
        /// The object number uniquely identifying the filesystem object.
        #[doc(alias = "fid_objno")]
        pub object_number: u32,
        /// The generation count for this object number.
        #[doc(alias = "fid_generation")]
        pub generation: u32,
    }

    /// Type alias for backwards compatibility.
    #[allow(non_camel_case_types)]
    pub type fsobj_id_t = FileSystemObjectId;

    /// A type-safe wrapper for filesystem object types.
    ///
    /// This corresponds to the macOS `vtype` enum values and provides named constants
    /// for different filesystem object types.
    #[doc(alias = "vtype")]
    #[repr(transparent)]
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    pub struct FileObjectType(pub u32);

    impl FileObjectType {
        /// Regular file
        #[doc(alias = "VREG")]
        pub const REGULAR: FileObjectType = FileObjectType(1);
        /// Directory
        #[doc(alias = "VDIR")]
        pub const DIRECTORY: FileObjectType = FileObjectType(2);
        /// Block device
        #[doc(alias = "VBLK")]
        pub const BLOCK_DEVICE: FileObjectType = FileObjectType(3);
        /// Character device
        #[doc(alias = "VCHR")]
        pub const CHARACTER_DEVICE: FileObjectType = FileObjectType(4);
        /// Symbolic link
        #[doc(alias = "VLNK")]
        pub const SYMBOLIC_LINK: FileObjectType = FileObjectType(5);
        /// Socket
        #[doc(alias = "VSOCK")]
        pub const SOCKET: FileObjectType = FileObjectType(6);
        /// FIFO (named pipe)
        #[doc(alias = "VFIFO")]
        pub const FIFO: FileObjectType = FileObjectType(7);
    }

    impl std::fmt::Debug for FileObjectType {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let name = match *self {
                Self::REGULAR => "REGULAR",
                Self::DIRECTORY => "DIRECTORY",
                Self::BLOCK_DEVICE => "BLOCK_DEVICE",
                Self::CHARACTER_DEVICE => "CHARACTER_DEVICE",
                Self::SYMBOLIC_LINK => "SYMBOLIC_LINK",
                Self::SOCKET => "SOCKET",
                Self::FIFO => "FIFO",
                _ => return f.debug_tuple("FileObjectType").field(&self.0).finish(),
            };
            f.write_str("FileObjectType::")?;
            f.write_str(name)
        }
    }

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

    // Missing extended common attributes
    /// ATTR_CMNEXT_ATTRIBUTION_TAG
    pub(crate) const ATTR_CMNEXT_ATTRIBUTION_TAG: libc::attrgroup_t = 0x10000000;
    /// ATTR_CMNEXT_CLONE_REFCNT
    pub(crate) const ATTR_CMNEXT_CLONE_REFCNT: libc::attrgroup_t = 0x20000000;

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
use crate::Attribute;
pub use raw::*;
