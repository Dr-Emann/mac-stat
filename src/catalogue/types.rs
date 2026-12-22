use std::fmt;

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

use super::attribute::{Attribute, Section};
use super::flags::{FormatCapabilities, InterfaceCapabilities};
use super::value::sized_values;

/// A point in time, as an offset from the Unix epoch.
// @spec CAT-TYPE-011
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    FromBytes,
    IntoBytes,
    KnownLayout,
    Immutable,
)]
#[repr(C)]
pub struct Timespec {
    /// Whole seconds since the epoch, negative for earlier times.
    pub seconds: i64,
    /// Nanoseconds to add to `seconds`.
    pub nanoseconds: i64,
}

/// An identifier for a mounted filesystem.
///
/// Equivalent to `f_fsid` in the result of `statfs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromBytes, IntoBytes, KnownLayout, Immutable)]
#[repr(C)]
pub struct FileSystemId {
    /// The two parts of the identifier.
    pub parts: [i32; 2],
}

/// The kind of a file system object.
///
/// Holds the kernel's code, which may be one this library has no constant for.
// @spec CAT-TYPE-004
#[derive(Clone, Copy, PartialEq, Eq, Hash, FromBytes, IntoBytes, KnownLayout, Immutable)]
#[repr(transparent)]
pub struct ObjectType(u32);

macro_rules! object_types {
    ($($(#[$meta:meta])* $name:ident = $code:literal;)*) => {
        impl ObjectType {
            $($(#[$meta])* pub const $name: Self = Self($code);)*

            const NAMES: &[(Self, &str)] = &[$((Self::$name, stringify!($name))),*];
        }
    };
}

object_types! {
    /// No type.
    VNON = 0;
    /// A regular file.
    VREG = 1;
    /// A directory.
    VDIR = 2;
    /// A block device.
    VBLK = 3;
    /// A character device.
    VCHR = 4;
    /// A symbolic link.
    VLNK = 5;
    /// A socket.
    VSOCK = 6;
    /// A named pipe.
    VFIFO = 7;
    /// An object that is no longer usable.
    VBAD = 8;
    /// A type the kernel reserves for its own use.
    VSTR = 9;
    /// A type the kernel reserves for its own use.
    VCPLX = 10;
}

impl ObjectType {
    /// Returns the kernel's code for this type.
    pub const fn code(self) -> u32 {
        self.0
    }
}

// @spec CAT-TYPE-005
impl fmt::Debug for ObjectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (known, name) in Self::NAMES {
            if self == known {
                return write!(f, "ObjectType({name})");
            }
        }
        write!(f, "ObjectType({})", self.0)
    }
}

/// The optional features of a volume, and which of them it reports on.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, FromBytes, IntoBytes, KnownLayout, Immutable,
)]
// @spec CAT-TYPE-012
#[repr(C)]
pub struct VolumeCapabilities {
    /// The features the volume has.
    ///
    /// Only those also present in `valid` are meaningful.
    pub capabilities: CapabilitySet,
    /// The features whose presence or absence the volume reports.
    pub valid: CapabilitySet,
}

/// A set of optional volume features.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, FromBytes, IntoBytes, KnownLayout, Immutable,
)]
#[repr(C)]
pub struct CapabilitySet {
    /// Features of the volume's format.
    pub format: FormatCapabilities,
    /// Features of the system calls the volume supports.
    pub interfaces: InterfaceCapabilities,
    reserved: [u32; 2],
}

/// The attributes a volume reports that it supports.
///
/// This is the filesystem's own report, and may differ from what it returns for a particular
/// object.
/// For example, `/dev` reports that it supports no extended attributes but returns
/// [`link_id`](crate::extended::link_id).
// @spec CAT-TYPE-008
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, FromBytes, IntoBytes, KnownLayout, Immutable,
)]
#[repr(C)]
pub struct SupportedAttributes {
    valid: [u32; 5],
    native: [u32; 5],
}

/// Returns whether `fields`, laid out as the kernel's `attribute_set_t`, contains the bit of `A`.
fn contains<A: Attribute>(fields: [u32; 5]) -> bool {
    let [common, volume, directory, file, extended] = fields;
    let bits = match A::SECTION {
        Section::Common => common,
        Section::Volume => volume,
        Section::Directory => directory,
        Section::File => file,
        Section::Extended => extended,
    };
    bits & A::BIT != 0
}

impl SupportedAttributes {
    /// Returns whether the volume reports that it supports the attribute `A`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mac_stat::file;
    /// use mac_stat::types::SupportedAttributes;
    ///
    /// fn reports_lengths(supported: SupportedAttributes) -> bool {
    ///     supported.supports::<file::data_length>()
    /// }
    /// ```
    // @spec CAT-TYPE-006
    pub fn supports<A: Attribute>(self) -> bool {
        contains::<A>(self.valid)
    }

    /// Returns whether the volume reports that its format stores the attribute `A` itself, rather
    /// than the system emulating it.
    // @spec CAT-TYPE-007
    pub fn supports_natively<A: Attribute>(self) -> bool {
        contains::<A>(self.native)
    }
}

sized_values!(
    Timespec,
    FileSystemId,
    ObjectType,
    VolumeCapabilities,
    SupportedAttributes
);
