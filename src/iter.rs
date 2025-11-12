//! Directory iteration types for retrieving metadata in batches.
//!
//! This module provides types for efficiently iterating over directory entries
//! using the `getattrlistbulk` system call.

pub use crate::buffer::{DirMetadataIter, MetadataChunk};
