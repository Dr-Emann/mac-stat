//! Attributes for files and other non-directory objects.
//!
//! These attributes apply to files, symlinks, device nodes, and other non-directory
//! filesystem objects. When requested for directories, they will be silently ignored
//! and not included in the returned metadata.
//!
//! These attributes can be freely mixed with [`common`](crate::attr::cmn) and
//! [`directory`](crate::attr::dir) attributes in the same request.

use super::{AttributeKind, AttributeKindInner};

/// The number of hard links to this file.
pub const LINK_COUNT: AttributeKind = AttributeKind::new(AttributeKindInner::FILE_LINK_COUNT);

/// The total number of bytes in all forks of the file (the logical size).
pub const TOTAL_SIZE: AttributeKind = AttributeKind::new(AttributeKindInner::FILE_TOTAL_SIZE);

/// A count of the bytes on disk used by all of the file's forks (the physical size).
pub const ALLOCATION_SIZE: AttributeKind =
    AttributeKind::new(AttributeKindInner::FILE_ALLOCATION_SIZE);

/// The optimal block size when reading or writing this file's data.
pub const OPTIMAL_BLOCK_SIZE: AttributeKind =
    AttributeKind::new(AttributeKindInner::FILE_OPTIMAL_BLOCK_SIZE);

/// The allocation clump size for this file, in bytes.
pub const CLUMP_SIZE: AttributeKind = AttributeKind::new(AttributeKindInner::FILE_CLUMP_SIZE);

/// (read/write) The device type for a special device file.
pub const DEVICE_TYPE: AttributeKind = AttributeKind::new(AttributeKindInner::FILE_DEVICE_TYPE);

/// The length of the data fork in bytes (the logical size).
pub const DATA_LENGTH: AttributeKind = AttributeKind::new(AttributeKindInner::FILE_DATA_LENGTH);

/// A count of the bytes on disk used by the data fork (the physical size).
pub const DATA_ALLOCATION_SIZE: AttributeKind =
    AttributeKind::new(AttributeKindInner::FILE_DATA_ALLOCATION_SIZE);

/// The length of the resource fork in bytes (the logical size).
pub const RESOURCE_LENGTH: AttributeKind =
    AttributeKind::new(AttributeKindInner::FILE_RESOURCE_LENGTH);

/// A count of the bytes on disk used by the resource fork (the physical size).
pub const RESOURCE_ALLOCATION_SIZE: AttributeKind =
    AttributeKind::new(AttributeKindInner::FILE_RESOURCE_ALLOCATION_SIZE);
