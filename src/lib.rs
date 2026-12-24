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
pub use metadata::selection::{
    BulkReadable, DescribesObjects, DescribesVolumes, Selection, Selects,
};
// @spec READ-API-001
pub use reading::buffer::{
    MetadataBuffer, metadata, metadata_at, metadata_fd, symlink_metadata, symlink_metadata_at,
};
pub use reading::bulk::{BulkBuffer, read_directory};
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
    pub use crate::reading::bulk::{Batch, Batches, EntryError};
}

/// Items that this library's macros and tests need to reach from other crates.
#[doc(hidden)]
pub mod __private {
    pub use crate::catalogue::attribute::Section;
    pub use crate::catalogue::constants::ATTR_VOL_INFO;
    pub use crate::catalogue::rows::{Access, InVolumes, Row, SlotKind, rows};
    pub use crate::catalogue::types::AttributeSet;
    pub use crate::catalogue::value::{AttributeReference, Value};
    pub use crate::metadata::layout::{
        common_size, directory_size, file_size, largest_entry, selected,
    };
    pub use crate::metadata::selection::{AllAllowedInBulk, AttributeList, Kind, require_volumes};
}
