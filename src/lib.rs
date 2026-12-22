//! Gets and sets file attributes on macOS with `getattrlist`, `getattrlistbulk`, and `setattrlist`.

#![warn(missing_docs, unnameable_types, unreachable_pub)]

mod catalogue;
mod metadata;

// @spec CAT-TYPE-010
pub use catalogue::attribute::{AllowedForVolumes, AllowedInBulk, Attribute, Section, Settable};
pub use catalogue::{common, directory, extended, file, volume};

pub use metadata::Metadata;
pub use metadata::declaration::{BulkReadable, Declares, DescribesObjects, DescribesVolumes};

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

/// Items that this library's macros need to reach from other crates.
#[doc(hidden)]
pub mod __private {
    pub use crate::catalogue::constants::ATTR_VOL_INFO;
    pub use crate::catalogue::rows::{Access, Row, Slot, rows};
    pub use crate::catalogue::value::{AttributeReference, Value};
    pub use crate::metadata::check::{Mismatch, ReadKind, check};
    pub use crate::metadata::declaration::{AllAllowedInBulk, Declaration, Kind, require_volumes};
    pub use crate::metadata::error_code;
    pub use crate::metadata::layout::{Masks, common_size, requested};
}
