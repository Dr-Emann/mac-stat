//! Directory-specific attributes.
//!
//! These attributes apply only to directories. When requested for files or other
//! non-directory objects, they will be silently ignored and not included in the
//! returned metadata.
//!
//! These attributes can be freely mixed with [`common`](crate::attr::common) and
//! [`file`](crate::attr::file) attributes in the same request.

pub use crate::AttributeKind::{
    DirAllocationSize, DirDataLength, DirEntryCount, DirLinkCount, DirMountStatus,
    DirOptimalBlockSize,
};
