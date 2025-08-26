//! Directory-specific attributes.
//!
//! These attributes apply only to directories. When requested for files or other
//! non-directory objects, they will be silently ignored and not included in the
//! returned metadata.
//!
//! These attributes can be freely mixed with [`common`](crate::attr::cmn) and
//! [`file`](crate::attr::file) attributes in the same request.

use super::{AttributeKind, AttributeKindInner};

/// The number of hard links to the directory.
pub const LINK_COUNT: AttributeKind = AttributeKind::new(AttributeKindInner::DIR_LINK_COUNT);

/// The number of file system objects in the directory.
pub const ENTRY_COUNT: AttributeKind = AttributeKind::new(AttributeKindInner::DIR_ENTRY_COUNT);

/// Flags describing what's mounted on the directory.
pub const MOUNT_STATUS: AttributeKind = AttributeKind::new(AttributeKindInner::DIR_MOUNT_STATUS);

/// The number of bytes on disk used by the directory (the physical size).
pub const ALLOCATION_SIZE: AttributeKind =
    AttributeKind::new(AttributeKindInner::DIR_ALLOCATION_SIZE);

/// The optimal block size when reading or writing data.
pub const OPTIMAL_BLOCK_SIZE: AttributeKind =
    AttributeKind::new(AttributeKindInner::DIR_OPTIMAL_BLOCK_SIZE);

/// The length of the directory in bytes (the logical size).
pub const DATA_LENGTH: AttributeKind = AttributeKind::new(AttributeKindInner::DIR_DATA_LENGTH);
