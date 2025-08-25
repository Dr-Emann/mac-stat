//! Attributes for files and other non-directory objects.
//!
//! These attributes apply to files, symlinks, device nodes, and other non-directory
//! filesystem objects. When requested for directories, they will be silently ignored
//! and not included in the returned metadata.
//!
//! These attributes can be freely mixed with [`common`](crate::attr::common) and
//! [`directory`](crate::attr::directory) attributes in the same request.

pub use crate::AttributeKind::{
    AllocationSize, ClumpSize, DataAllocationSize, DataLength, DeviceType, LinkCount,
    OptimalBlockSize, ResourceAllocationSize, ResourceLength, TotalSize,
};
