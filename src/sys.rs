//! Low-level system types and constants.
//!
//! This module provides type-safe wrappers around macOS filesystem types
//! and constants used by the getattrlist family of system calls.

use crate::attr::AttributeSet;
use std::ffi::c_void;
use std::io;
use std::os::fd::RawFd;

/// Converts our `AttributeSet` to the system's `attrlist` structure.
pub(crate) fn metadata_to_attrlist(mut metadata: AttributeSet) -> libc::attrlist {
    metadata.insert(attr::cmn::ERROR);
    metadata.insert(attr::cmn::RETURNED_ATTRS);
    let AttributeSet(libc::attribute_set_t {
        commonattr,
        volattr,
        dirattr,
        fileattr,
        forkattr,
    }) = metadata;
    libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr,
        volattr,
        dirattr,
        fileattr,
        forkattr,
    }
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
            std::ptr::from_ref(attrlist).cast_mut().cast::<c_void>(),
            buffer.as_mut_ptr().cast::<c_void>(),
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
    fd: RawFd,
    attrlist: &libc::attrlist,
    buffer: &mut [std::mem::MaybeUninit<u8>],
) -> io::Result<()> {
    assert!(
        buffer.as_ptr().cast::<u32>().is_aligned(),
        "Buffer must be aligned to 4 bytes"
    );
    let result = unsafe {
        libc::fgetattrlist(
            fd,
            std::ptr::from_ref(attrlist).cast_mut().cast::<c_void>(),
            buffer.as_mut_ptr().cast::<c_void>(),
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
///
/// Returns the number of entries written.
pub(crate) fn safe_getattrlistbulk(
    fd: RawFd,
    attrlist: &libc::attrlist,
    buffer: &mut [std::mem::MaybeUninit<u8>],
) -> io::Result<usize> {
    assert!(
        buffer.as_ptr().cast::<u32>().is_aligned(),
        "Buffer must be aligned to 4 bytes"
    );
    let result = unsafe {
        libc::getattrlistbulk(
            fd,
            std::ptr::from_ref(attrlist).cast_mut().cast::<c_void>(),
            buffer.as_mut_ptr().cast::<c_void>(),
            buffer.len(),
            u64::from(libc::FSOPT_ATTR_CMN_EXTENDED),
        )
    };

    if result >= 0 {
        let count = result as usize;
        Ok(count)
    } else {
        let err = io::Error::last_os_error();
        // Map ERANGE to OutOfMemory for consistency with other functions
        if err.raw_os_error() == Some(libc::ERANGE) {
            Err(io::ErrorKind::OutOfMemory.into())
        } else {
            Err(err)
        }
    }
}

/// Converts system's `attribute_set_t` to our `AttributeSet` by iterating over set bits
/// in each attribute group using the mapping constants.
#[inline(never)]
pub(crate) fn convert_returned_attrs(returned: &libc::attribute_set_t) -> AttributeSet {
    AttributeSet(*returned)
}

mod raw {
    /// Filesystem identifier type, a pair of 32-bit integers.
    #[allow(non_camel_case_types)]
    pub type fsid_t = [i32; 2];

    /// Filesystem object type identifier.
    #[allow(non_camel_case_types)]
    pub type fsobj_type_t = u32;

    /// Filesystem object tag identifier.
    #[allow(non_camel_case_types)]
    pub type fsobj_tag_t = u32;

    /// Text encoding identifier.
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

    pub(crate) const ATTR_CMN_ERROR: libc::attrgroup_t = 0x2000_0000;

    // Missing file attributes not in libc crate
    /// `ATTR_FILE_CLUMPSIZE` (obsolete but still present)
    pub(crate) const ATTR_FILE_CLUMPSIZE: libc::attrgroup_t = 0x0000_0010;
    /// `ATTR_FILE_FILETYPE` (always zero, but still present)
    pub(crate) const ATTR_FILE_FILETYPE: libc::attrgroup_t = 0x0000_0040;
    /// `ATTR_FILE_DATAEXTENTS` (obsolete, HFS-specific)
    pub(crate) const ATTR_FILE_DATAEXTENTS: libc::attrgroup_t = 0x0000_0800;
    /// `ATTR_FILE_RSRCEXTENTS` (obsolete, HFS-specific)
    pub(crate) const ATTR_FILE_RSRCEXTENTS: libc::attrgroup_t = 0x0000_4000;

    // Missing volume attributes not in libc crate
    /// `ATTR_VOL_MOUNTEXTFLAGS`
    pub(crate) const ATTR_VOL_MOUNTEXTFLAGS: libc::attrgroup_t = 0x0008_0000;
    /// `ATTR_VOL_FSTYPENAME`
    pub(crate) const ATTR_VOL_FSTYPENAME: libc::attrgroup_t = 0x0010_0000;
    /// `ATTR_VOL_FSSUBTYPE`
    pub(crate) const ATTR_VOL_FSSUBTYPE: libc::attrgroup_t = 0x0020_0000;
    /// `ATTR_VOL_OWNER`
    pub(crate) const ATTR_VOL_OWNER: libc::attrgroup_t = 0x0040_0000;
    /// `ATTR_VOL_SPACEUSED`
    pub(crate) const ATTR_VOL_SPACEUSED: libc::attrgroup_t = 0x0080_0000;

    // Missing extended common attributes
    /// `ATTR_CMNEXT_ATTRIBUTION_TAG`
    pub(crate) const ATTR_CMNEXT_ATTRIBUTION_TAG: libc::attrgroup_t = 0x1000_0000;
    /// `ATTR_CMNEXT_CLONE_REFCNT`
    pub(crate) const ATTR_CMNEXT_CLONE_REFCNT: libc::attrgroup_t = 0x2000_0000;

    bitflags::bitflags! {
        /// Extended flags for filesystem objects.
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct ExtFlags: u64 {
            /// The file may share blocks with another file.
            const MAY_SHARE_BLOCKS = 0x0000_0001;
            /// The file has no extended attributes.
            const NO_XATTRS = 0x0000_0002;
            /// The file is a sync root.
            const IS_SYNC_ROOT = 0x0000_0004;
            /// The file is purgeable.
            const IS_PURGEABLE = 0x0000_0008;
            /// The file is sparse.
            const IS_SPARSE = 0x0000_0010;
            /// The file is synthetic.
            const IS_SYNTHETIC = 0x0000_0020;
            /// The file shares all blocks with another file.
            const SHARES_ALL_BLOCKS = 0x0000_0040;
            const _ = !0;
        }
    }
}
use crate::attr;
pub use raw::*;
