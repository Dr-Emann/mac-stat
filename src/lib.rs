#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

extern crate core;

pub mod attr;
pub mod iter;
pub mod sys;
pub mod time;

mod buffer;
mod metadata;

pub use attr::{Attribute, AttributeSet};
pub use buffer::{
    get_metadata, get_metadata_cstr, get_metadata_fd, iter_dir_metadata as get_children_metadata,
};
pub use metadata::Metadata;
