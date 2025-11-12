extern crate core;

pub mod attr;
mod buffer;
mod metadata;
mod sys;
mod time;

pub use attr::{Attribute, AttributeSet};
pub use buffer::{
    DirMetadataIter, MetadataChunk, get_metadata, get_metadata_cstr, get_metadata_fd,
    iter_dir_metadata,
};
pub use metadata::Metadata;
pub use sys::{FileObjectType, FileSystemObjectId};
pub use time::FileTime;
