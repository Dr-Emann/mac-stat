//! Directory-specific attributes.
//!
//! These attributes apply only to directories. When requested for files or other
//! non-directory objects, they will be silently ignored and not included in the
//! returned metadata.
//!
//! These attributes can be freely mixed with [`common`](crate::attr::common) and
//! [`file`](crate::attr::file) attributes in the same request.

use super::{AttributeKind, AttributeKindInner};

/// The number of hard links to the directory.
pub const DIR_LINK_COUNT: AttributeKind = AttributeKind::new(AttributeKindInner::DirLinkCount);

/// The number of file system objects in the directory.
pub const DIR_ENTRY_COUNT: AttributeKind = AttributeKind::new(AttributeKindInner::DirEntryCount);

/// Flags describing what's mounted on the directory.
pub const DIR_MOUNT_STATUS: AttributeKind = AttributeKind::new(AttributeKindInner::DirMountStatus);

/// The number of bytes on disk used by the directory (the physical size).
pub const DIR_ALLOCATION_SIZE: AttributeKind =
    AttributeKind::new(AttributeKindInner::DirAllocationSize);

/// The optimal block size when reading or writing data.
pub const DIR_OPTIMAL_BLOCK_SIZE: AttributeKind =
    AttributeKind::new(AttributeKindInner::DirOptimalBlockSize);

/// The length of the directory in bytes (the logical size).
pub const DIR_DATA_LENGTH: AttributeKind = AttributeKind::new(AttributeKindInner::DirDataLength);
