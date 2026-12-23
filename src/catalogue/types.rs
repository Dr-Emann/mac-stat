use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

use super::attribute::{Attribute, Section};
use super::flags::{FormatCapabilities, InterfaceCapabilities};
use super::value::sized_values;

/// A point in time: the sum of `seconds` and `nanoseconds`, counted from the Unix epoch.
///
/// Converts to and from [`SystemTime`].
///
/// Values are ordered by `seconds` and then by `nanoseconds`.
/// This is the order of the times they stand for only if `nanoseconds` is from 0 to 999,999,999,
/// as it is after converting from a [`SystemTime`].
///
/// # Examples
///
/// ```
/// use std::time::{Duration, SystemTime, UNIX_EPOCH};
///
/// use mac_stat::types::Timespec;
///
/// let time = Timespec::from(UNIX_EPOCH - Duration::from_millis(500));
/// assert_eq!(time, Timespec { seconds: -1, nanoseconds: 500_000_000 });
/// assert!(SystemTime::from(time) < SystemTime::now());
/// ```
// @spec CAT-TYPE-011, CAT-TYPE-017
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
    ///
    /// May be negative, or a second or more.
    pub nanoseconds: i64,
}

impl Timespec {
    /// Returns the same time with `nanoseconds` from 0 to 999,999,999, or `seconds` at its limit if
    /// the time is beyond it.
    const fn normalized(self) -> Self {
        const SECOND: i64 = 1_000_000_000;
        let Self {
            seconds,
            nanoseconds,
        } = self;
        Self {
            seconds: seconds.saturating_add(nanoseconds.div_euclid(SECOND)),
            nanoseconds: nanoseconds.rem_euclid(SECOND),
        }
    }
}

// @spec CAT-TYPE-014, CAT-TYPE-015
impl From<Timespec> for SystemTime {
    /// Converts exactly, except that a time more than `i64::MAX` seconds from the epoch keeps its
    /// seconds at that limit.
    fn from(time: Timespec) -> Self {
        let Timespec {
            seconds,
            nanoseconds,
        } = time.normalized();
        let whole = Duration::from_secs(seconds.unsigned_abs());
        let whole = if seconds < 0 {
            UNIX_EPOCH - whole
        } else {
            UNIX_EPOCH + whole
        };
        whole + Duration::from_nanos(nanoseconds.unsigned_abs())
    }
}

// @spec CAT-TYPE-016
impl From<SystemTime> for Timespec {
    /// Converts exactly, with `nanoseconds` from 0 to 999,999,999.
    fn from(time: SystemTime) -> Self {
        match time.duration_since(UNIX_EPOCH) {
            Ok(after) => Self {
                seconds: 0_i64.saturating_add_unsigned(after.as_secs()),
                nanoseconds: i64::from(after.subsec_nanos()),
            },
            Err(error) => {
                let before = error.duration();
                Self {
                    seconds: 0_i64.saturating_sub_unsigned(before.as_secs()),
                    nanoseconds: -i64::from(before.subsec_nanos()),
                }
                .normalized()
            }
        }
    }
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

/// A set of attributes, laid out as the kernel's `attribute_set_t`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, FromBytes, IntoBytes, KnownLayout, Immutable,
)]
#[repr(C)]
pub struct AttributeSet {
    /// Attributes in the common section.
    pub common: u32,
    /// Attributes in the volume section.
    pub volume: u32,
    /// Attributes in the directory section.
    pub directory: u32,
    /// Attributes in the file section.
    pub file: u32,
    /// Attributes in the extended section.
    pub extended: u32,
}

impl AttributeSet {
    /// The set with no attributes.
    pub const EMPTY: Self = Self {
        common: 0,
        volume: 0,
        directory: 0,
        file: 0,
        extended: 0,
    };

    /// Returns the set with the attribute `A` added.
    pub const fn with<A: Attribute>(mut self) -> Self {
        match A::SECTION {
            Section::Common => self.common |= A::BIT,
            Section::Volume => self.volume |= A::BIT,
            Section::Directory => self.directory |= A::BIT,
            Section::File => self.file |= A::BIT,
            Section::Extended => self.extended |= A::BIT,
        }
        self
    }

    pub(crate) const fn section(self, section: Section) -> u32 {
        match section {
            Section::Common => self.common,
            Section::Volume => self.volume,
            Section::Directory => self.directory,
            Section::File => self.file,
            Section::Extended => self.extended,
        }
    }

    const fn contains<A: Attribute>(self) -> bool {
        self.section(A::SECTION) & A::BIT != 0
    }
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
    valid: AttributeSet,
    native: AttributeSet,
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
        self.valid.contains::<A>()
    }

    /// Returns whether the volume reports that its format stores the attribute `A` itself, rather
    /// than the system emulating it.
    // @spec CAT-TYPE-007
    pub fn supports_natively<A: Attribute>(self) -> bool {
        self.native.contains::<A>()
    }
}

sized_values!(
    Timespec,
    FileSystemId,
    ObjectType,
    VolumeCapabilities,
    SupportedAttributes
);
