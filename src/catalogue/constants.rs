//! The system's constants: those `libc` has, and definitions of those it lacks.

// A definition below takes precedence if `libc` later adds a constant of the same name.
pub(crate) use libc::*;

pub(crate) const ATTR_CMN_ERROR: u32 = 0x2000_0000;
pub(crate) const ATTR_CMNEXT_ATTRIBUTION_TAG: u32 = 0x0000_0800;
pub(crate) const ATTR_CMNEXT_CLONE_REFCNT: u32 = 0x0000_1000;

/// The bit macOS requires in every request for volume attributes, which has no value to read.
// @spec CAT-TABLE-005
pub const ATTR_VOL_INFO: u32 = libc::ATTR_VOL_INFO;
pub(crate) const ATTR_VOL_MOUNTEXTFLAGS: u32 = 0x0008_0000;
pub(crate) const ATTR_VOL_FSTYPENAME: u32 = 0x0010_0000;
pub(crate) const ATTR_VOL_FSSUBTYPE: u32 = 0x0020_0000;
pub(crate) const ATTR_VOL_OWNER: u32 = 0x0040_0000;

pub(crate) const UF_DATAVAULT: u32 = 0x0000_0080;
pub(crate) const SF_RESTRICTED: u32 = 0x0008_0000;
pub(crate) const SF_NOUNLINK: u32 = 0x0010_0000;
pub(crate) const SF_FIRMLINK: u32 = 0x0080_0000;
pub(crate) const SF_DATALESS: u32 = 0x4000_0000;

pub(crate) const EF_MAY_SHARE_BLOCKS: u64 = 0x01;
pub(crate) const EF_NO_XATTRS: u64 = 0x02;
pub(crate) const EF_IS_SYNC_ROOT: u64 = 0x04;
pub(crate) const EF_IS_PURGEABLE: u64 = 0x08;
pub(crate) const EF_IS_SPARSE: u64 = 0x10;
pub(crate) const EF_IS_SYNTHETIC: u64 = 0x20;
pub(crate) const EF_SHARES_ALL_BLOCKS: u64 = 0x40;

pub(crate) const DIR_MNTSTATUS_TRIGGER: u32 = 0x02;

pub(crate) const MNT_REMOVABLE: u32 = 0x0000_0200;
pub(crate) const MNT_NOFOLLOW: u32 = 0x0800_0000;
pub(crate) const MNT_STRICTATIME: u32 = 0x8000_0000;
pub(crate) const MNT_EXT_ROOT_DATA_VOL: u32 = 0x01;
pub(crate) const MNT_EXT_FSKIT: u32 = 0x02;

pub(crate) const VOL_CAP_FMT_CLONE_MAPPING: u32 = 0x0400_0000;
pub(crate) const VOL_CAP_INT_RENAME_SECLUDE: u32 = 0x0020_0000;
pub(crate) const VOL_CAP_INT_ATTRIBUTION_TAG: u32 = 0x0040_0000;
pub(crate) const VOL_CAP_INT_PUNCHHOLE: u32 = 0x0080_0000;
pub(crate) const VOL_CAP_INT_BARRIERFSYNC: u32 = 0x0100_0000;

/// The system's limit for a path, including its NUL.
pub(crate) const LONGEST_PATH: usize = libc::PATH_MAX as usize;

const NAME_MAX: usize = 255;
/// The bound from `getattrlist(2)`, including UTF-8 expansion and the terminating NUL.
pub(crate) const LONGEST_OBJECT_NAME: usize = NAME_MAX * 3 + 1;
pub(crate) const LONGEST_VOLUME_NAME: usize = NAME_MAX + 1;
pub(crate) const MFSTYPENAMELEN: usize = 16;

const KAUTH_ACL_MAX_ENTRIES: usize = 128;
/// The size of a `kauth_filesec`: a magic number, two UUIDs, an entry count, and flags, followed by
/// entries that each hold a UUID, flags, and rights.
pub(crate) const LARGEST_ACCESS_CONTROL_LIST: usize =
    4 + 2 * 16 + 4 + 4 + KAUTH_ACL_MAX_ENTRIES * (16 + 4 + 4);
