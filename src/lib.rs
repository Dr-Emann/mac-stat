#![doc = include_str!("../README.md")]
#![warn(missing_docs, unnameable_types, unreachable_pub)]

#[cfg(not(target_os = "macos"))]
compile_error!("mac-stat works only on macOS");

mod catalogue;
mod metadata;
mod reading;
mod target;
mod writing;

// @spec CAT-TYPE-010
pub(crate) use catalogue::attribute::Section;
pub use catalogue::attribute::{AllowedForVolumes, AllowedInBulk, Attribute};
pub use catalogue::{common, directory, extended, file, volume};

pub use metadata::Metadata;
pub use metadata::declaration::{
    BulkReadable, Declaration, Declares, DescribesObjects, DescribesVolumes,
};
// @spec READ-API-001
pub use reading::buffer::Buffer;
pub use reading::bulk::BulkBuffer;
// @spec WRITE-API-001
pub use writing::Changes;

/// The types of attribute values.
// @spec CAT-TYPE-013
pub mod types {
    pub use crate::catalogue::flags::{
        AccessMask, ExtendedFlags, ExtendedMountFlags, FileFlags, FormatCapabilities,
        InterfaceCapabilities, MountFlags, MountStatus, UserAccess,
    };
    pub use crate::catalogue::types::{
        CapabilitySet, FileSystemId, ObjectType, SupportedAttributes, Timespec, VolumeCapabilities,
    };
}

/// The sections of an entry, as returned by the methods of [`Metadata`].
// @spec META-VIEW-006
pub mod views {
    pub use crate::metadata::views::{Directory, Extended, File, Volume};
}

/// Reading the entries of a directory with a [`BulkBuffer`].
// @spec READ-API-001
pub mod bulk {
    pub use crate::reading::bulk::{Batch, Entries, EntryError};
}

/// Items that this library's macros and tests need to reach from other crates.
#[doc(hidden)]
pub mod __private {
    pub use crate::catalogue::attribute::Section;
    pub use crate::catalogue::constants::ATTR_VOL_INFO;
    pub use crate::catalogue::rows::{Access, InVolumes, Row, Slot, rows};
    pub use crate::catalogue::types::AttributeSet;
    pub use crate::catalogue::value::{AttributeReference, Value};
    pub use crate::metadata::check::{Mismatch, ReadKind, check};
    pub use crate::metadata::declaration::{
        AllAllowedInBulk, AttributeList, Kind, require_volumes,
    };
    pub use crate::metadata::error_code;
    pub use crate::metadata::layout::{common_size, declared, largest_entry, requested};
    pub use crate::reading::bulk::batch;
    pub use crate::reading::system::{checked_length, metadata_or_error};
}
