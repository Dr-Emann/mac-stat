//! File and directory attribute definitions and organized re-exports.
//!
//! This module provides the core attribute types and organized submodules for convenient importing:
//!
//! - [`cmn`] - Attributes that work for all filesystem objects
//! - [`mod@file`] - Attributes that apply to files and other non-directory objects
//! - [`dir`] - Attributes that apply only to directories
//!
//! # Flexible Attribute Mixing
//!
//! Attributes from different categories can be freely mixed and matched in any combination.
//! The system will return only the attributes that are applicable to the specific filesystem
//! object being queried, silently ignoring any that don't apply.
//!
//! ```rust
//! use mac_stat::attr;
//!
//! // This is perfectly valid - mix any attributes you might need
//! let attrs = attr::cmn::NAME | attr::file::TOTAL_SIZE | attr::dir::ENTRY_COUNT;
//!
//! // When queried on a file: returns Name and TotalSize
//! // When queried on a directory: returns Name and DirEntryCount
//! ```

mod parse;
pub(crate) mod registry;

// Import the macros we'll use for code generation
use registry::with_attributes;

/// File and directory metadata attributes that can be requested.
///
/// This is an opaque wrapper around the internal attribute representation. Individual attributes
/// can be freely combined into an [`AttributeSet`] using the `|` operator, regardless of the
/// filesystem object type they're intended for. The system will return only the attributes that
/// are applicable to the specific object being queried.
///
/// Attributes are accessed through organized namespaces:
/// - [`cmn`] - Attributes for all filesystem objects
/// - [`mod@file`] - Attributes for files and non-directory objects  
/// - [`dir`] - Attributes for directories only
///
/// For example: `attr::common::NAME | attr::file::TOTAL_SIZE | attr::directory::DIR_ENTRY_COUNT`
/// can be used on both files and directories - files will get NAME and TOTAL_SIZE, while
/// directories will get NAME and DIR_ENTRY_COUNT.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeKind(AttributeKindInner);

/// Generate the AttributeKindInner enum from the attribute registry.
///
/// This creates the enum with all variants in the exact order they appear
/// in the registry, which is critical for the unsafe transmute in iterators.
macro_rules! generate_attribute_kind_enum {
    {
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    } => {
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub(crate) enum AttributeKindInner {
            $(
                #[doc = $doc]
                $enum_name,
            )*
        }
    };
}
// Generate the AttributeKindInner enum from our central registry
with_attributes! { generate_attribute_kind_enum! }

/// Attribute group information specifying which `libc::attrlist` group and flag to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AttrGroup {
    /// Common attributes that apply to all filesystem objects.
    Common(libc::attrgroup_t),
    /// Volume-specific attributes.
    Volume(libc::attrgroup_t),
    /// Directory-specific attributes.
    Directory(libc::attrgroup_t),
    /// File-specific attributes.
    File(libc::attrgroup_t),
    /// Extended common attributes (stored in forkattr field when using extended mode).
    ExtendedCommon(libc::attrgroup_t),
}

impl AttributeKind {
    /// Create an AttributeKind from the internal enum (for internal use).
    pub(crate) const fn new(inner: AttributeKindInner) -> Self {
        Self(inner)
    }

    // Generate the get_attr_info and parse_from_buffer methods from our central registry
}

// Helper macros for code generation

/// generate the get_attr_info method from the attribute registry.
///
/// this creates the match arms that map each attribute to its AttrGroup and flag.
macro_rules! generate_get_attr_info {
    {
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    } => {
        impl AttributeKind {
            /// returns the attribute group and flag for this attribute.
            ///
            /// this specifies which field in `libc::attrlist` should be used and what flag
            /// should be set to request this particular attribute.
            pub(crate) fn get_attr_info(self) -> AttrGroup {
                use crate::attr::AttrGroup;

                match self.0 {
                    $(
                        AttributeKindInner::$enum_name => AttrGroup::$attr_group($flag),
                    )*
                }
            }
        }
    };
}

/// generate the parse_from_buffer method from the attribute registry.
///
/// this creates the match arms that parse each attribute using its specified parse function.
macro_rules! generate_parse_from_buffer {
    {
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    } => {
        impl AttributeKind {
            /// parse this attribute from a buffer into the destination metadata.
            ///
            /// this function reads the appropriate data type for this attribute from the buffer
            /// and stores it in the corresponding field of the metadata. the buffer reference
            /// is advanced past the consumed data.
            ///
            /// returns `some(())` on successful parsing, `none` if parsing fails.
            pub(crate) fn parse_from_buffer<'a>(
                self,
                buf: &mut &'a [u8],
                dst: &mut crate::metadata::Metadata<'a>,
            ) -> Option<()> {
                use crate::attr::parse::*;

                match self.0 {
                    $(
                        AttributeKindInner::$enum_name => {
                            generate_parse_field!($field_name, $type, $parse_fn, dst, buf)
                        }
                    )*
                }
                Some(())
            }
        }
    };
}

/// generate const exports for each submodule from the attribute registry.
///
/// this creates the const definitions that are exported in cmn.rs, file.rs, and dir.rs.
macro_rules! generate_submodule_consts {
    (
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    ) => {
        // generate consts for common attributes
        pub mod cmn{
           //! Common attributes for all filesystem objects.
           //!
           //! These attributes work for files, directories, symlinks, and other filesystem objects.
           //! They can be freely mixed with [`file`](crate::attr::file) and
           //! [`directory`](crate::attr::dir) attributes in the same request.

            use $crate::attr::{AttributeKind, AttributeKindInner};
            $(
                $crate::attr::registry::generate_submodule_const!(cmn, $kind, $enum_name, $const_name, $doc);
            )*
        }

        // generate consts for file attributes
        pub mod file {
            //! Attributes for files and other non-directory objects.
            //!
            //! These attributes apply to files, symlinks, device nodes, and other non-directory
            //! filesystem objects. When requested for directories, they will be silently ignored
            //! and not included in the returned metadata.
            //!
            //! These attributes can be freely mixed with [`common`](crate::attr::cmn) and
            //! [`directory`](crate::attr::dir) attributes in the same request.

            use $crate::attr::{AttributeKind, AttributeKindInner};
            $(
                $crate::attr::registry::generate_submodule_const!(file, $kind, $enum_name, $const_name, $doc);
            )*
        }

        // generate consts for directory attributes
        pub mod dir {
            //! Directory-specific attributes.
            //!
            //! These attributes apply only to directories. When requested for files or other
            //! non-directory objects, they will be silently ignored and not included in the
            //! returned metadata.
            //!
            //! These attributes can be freely mixed with [`common`](crate::attr::cmn) and
            //! [`file`](crate::attr::file) attributes in the same request.

            use $crate::attr::{AttributeKind, AttributeKindInner};
            $(
                $crate::attr::registry::generate_submodule_const!(dir, $kind, $enum_name, $const_name, $doc);
            )*
        }
    };
}

/// Generate the actual parse function call and assignment.
macro_rules! generate_parse_field {
    // Special case for fields that need to be consumed but not stored
    (_file_link_count, (), $parse_fn:expr, $dst:ident, $buf:ident) => {
        // File link count is not exposed in Metadata, just consume the bytes
        $parse_fn($buf)?;
    };
    // For other () types, just call the parse function to consume bytes
    ($field_name:ident, (), $parse_fn:expr, $dst:ident, $buf:ident) => {
        $parse_fn($buf)?;
    };
    // For real types, need to determine the target based on field name pattern
    ($field_name:ident, $type:ty, $parse_fn:expr, $dst:ident, $buf:ident) => {{
        let value = $parse_fn($buf)?;
        generate_parse_assign!($field_name, value, $dst);
    }};
}

/// Generate the assignment to the correct field location (common vs union variants)
macro_rules! generate_parse_assign {
    // Special case: _file_link_count is not stored, skip assignment
    (_file_link_count, $value:expr, $dst:ident) => {
        // This field is consumed but not stored
        let _ = $value; // Suppress unused variable warning
    };
    // Directory fields (prefixed with dir_)
    (dir_link_count, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.dir_data.dir_link_count.write($value) };
    };
    (dir_entry_count, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.dir_data.dir_entry_count.write($value) };
    };
    (dir_mount_status, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.dir_data.dir_mount_status.write($value) };
    };
    (dir_allocation_size, $value:expr, $dst:ident) => {
        unsafe {
            $dst.specific_data
                .dir_data
                .dir_allocation_size
                .write($value)
        };
    };
    (dir_optimal_block_size, $value:expr, $dst:ident) => {
        unsafe {
            $dst.specific_data
                .dir_data
                .dir_optimal_block_size
                .write($value)
        };
    };
    (dir_data_length, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.dir_data.dir_data_length.write($value) };
    };

    // File fields - non-prefixed or explicitly file-prefixed fields
    (total_size, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.file_data.total_size.write($value) };
    };
    (allocation_size, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.file_data.allocation_size.write($value) };
    };
    (optimal_block_size, $value:expr, $dst:ident) => {
        unsafe {
            $dst.specific_data
                .file_data
                .optimal_block_size
                .write($value)
        };
    };
    (clump_size, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.file_data.clump_size.write($value) };
    };
    (device_type, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.file_data.device_type.write($value) };
    };
    (data_length, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.file_data.data_length.write($value) };
    };
    (data_allocation_size, $value:expr, $dst:ident) => {
        unsafe {
            $dst.specific_data
                .file_data
                .data_allocation_size
                .write($value)
        };
    };
    (resource_length, $value:expr, $dst:ident) => {
        unsafe { $dst.specific_data.file_data.resource_length.write($value) };
    };
    (resource_allocation_size, $value:expr, $dst:ident) => {
        unsafe {
            $dst.specific_data
                .file_data
                .resource_allocation_size
                .write($value)
        };
    };

    // Common fields - all other fields go directly to the main struct
    ($field_name:ident, $value:expr, $dst:ident) => {
        $dst.$field_name.write($value);
    };
}

with_attributes! { generate_get_attr_info! }
with_attributes! { generate_parse_from_buffer! }
with_attributes! { generate_submodule_consts! }

impl std::fmt::Debug for AttributeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Delegate to the inner enum's Debug implementation to show just the variant name
        write!(f, "{:?}", self.0)
    }
}

macro_rules! last_enum_const {
    {
        { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        $(,)?
    } => {
        impl AttributeKindInner {
            pub(crate) const MAX: Self = Self::$enum_name;
        }
    };
    {
        $first:tt,
        $second:tt,
        $(
            $rest:tt
        ),* $(,)?
    } => {
        last_enum_const!(
            $second,
            $($rest,)*
        );
    };
}
with_attributes! { last_enum_const! }

/// A set of file and directory metadata attributes that can be requested.
///
/// This wraps a `u64` where each bit represents whether a specific [`AttributeKind`] is included.
/// Multiple attributes can be combined using the `|` operator or by using the [`insert`](AttributeSet::insert)
/// method. The set can be iterated over to yield the individual [`AttributeKind`] values it contains.
///
/// **Attributes can be freely mixed from any category** - common, file-specific, and directory-specific
/// attributes can all be combined in a single set. The system will return only the attributes that
/// are applicable to the specific filesystem object being queried.
///
/// # Examples
///
/// ```rust
/// # use mac_stat::{attr, AttributeSet};
/// // Mix attributes from different categories - this is perfectly valid
/// let attrs = attr::cmn::NAME | attr::file::TOTAL_SIZE | attr::dir::ENTRY_COUNT;
///
/// // When used on a file: returns Name and TotalSize (DirEntryCount ignored)
/// // When used on a directory: returns Name and DirEntryCount (TotalSize ignored)
///
/// // Check if an attribute is included
/// assert!(attrs.contains(attr::cmn::NAME));
/// assert!(!attrs.contains(attr::cmn::CREATION_TIME));
///
/// // Iterate over the attributes
/// for attr in attrs {
///     println!("Requesting: {:?}", attr);
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AttributeSet(u64);

impl AttributeSet {
    /// Creates an attribute set containing a single attribute.
    pub const fn from_attr(attr: AttributeKind) -> Self {
        Self(1 << attr.0 as u8)
    }

    /// Creates an attribute set containing a single attribute.
    pub const fn from_attrs(attr: &[AttributeKind]) -> Self {
        let mut set = Self::empty();
        let mut i = 0;
        while i < attr.len() {
            set.insert(attr[i]);
            i += 1;
        }
        set
    }

    /// Creates an empty attribute set.
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Creates an attribute set containing all possible attributes.
    pub const fn all() -> Self {
        Self((!0u64) >> (64 - (AttributeKindInner::MAX as u64 + 1)))
    }

    /// Returns `true` if the set contains the specified attribute.
    pub const fn contains(&self, attr: AttributeKind) -> bool {
        self.0 & (1 << attr.0 as u8) != 0
    }

    /// Adds an attribute to the set.
    pub const fn insert(&mut self, attr: AttributeKind) {
        self.0 |= 1 << attr.0 as u8;
    }

    /// Removes an attribute from the set.
    pub const fn remove(&mut self, attr: AttributeKind) {
        self.0 &= !(1 << attr.0 as u8);
    }

    /// Toggles the presence of an attribute in the set.
    ///
    /// If the attribute is present, it will be removed. If it's not present, it will be added.
    pub const fn toggle(&mut self, attr: AttributeKind) {
        self.0 ^= 1 << attr.0 as u8;
    }

    /// Returns an iterator over the attributes in this set.
    pub const fn iter(self) -> AttributeSetIter {
        AttributeSetIter { bits: self.0 }
    }

    // Convenience constructors for common combinations

    /// Basic file information: name, size, and object type.
    pub const BASIC: Self = Self::from_attrs(&[cmn::NAME, file::TOTAL_SIZE, cmn::OBJECT_TYPE]);

    /// Time-related attributes: creation, modification, change, access, backup, and added times.
    pub const TIMES: Self = Self::from_attrs(&[
        cmn::CREATION_TIME,
        cmn::MODIFICATION_TIME,
        cmn::CHANGE_TIME,
        cmn::ACCESS_TIME,
        cmn::BACKUP_TIME,
        cmn::ADDED_TIME,
    ]);

    /// Ownership and permissions: owner ID, group ID, and permission bits.
    pub const OWNERSHIP: Self = Self::from_attrs(&[cmn::OWNER_ID, cmn::GROUP_ID, cmn::PERMISSIONS]);

    /// Const helper to combine two AttributeSets.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Iterator over the attributes in an [`AttributeSet`].
///
/// This struct is created by the [`iter`](AttributeSet::iter) method on [`AttributeSet`].
pub struct AttributeSetIter {
    bits: u64,
}

impl Iterator for AttributeSetIter {
    type Item = AttributeKind;

    fn next(&mut self) -> Option<Self::Item> {
        if self.bits == 0 {
            return None;
        }

        let bit_pos = self.bits.trailing_zeros() as u8;
        self.bits &= self.bits - 1; // Clear the lowest set bit

        unsafe {
            Some(AttributeKind(
                std::mem::transmute::<u8, AttributeKindInner>(bit_pos),
            ))
        }
    }
}

impl IntoIterator for AttributeSet {
    type Item = AttributeKind;
    type IntoIter = AttributeSetIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// BitOr implementations for ergonomic set building

impl std::ops::BitOr<AttributeKind> for AttributeKind {
    type Output = AttributeSet;

    fn bitor(self, rhs: AttributeKind) -> AttributeSet {
        let mut set = AttributeSet::from(self);
        set |= rhs;
        set
    }
}

impl std::ops::BitOr<AttributeSet> for AttributeKind {
    type Output = AttributeSet;

    fn bitor(self, rhs: AttributeSet) -> AttributeSet {
        AttributeSet::from(self) | rhs
    }
}

impl std::ops::BitOr<AttributeKind> for AttributeSet {
    type Output = AttributeSet;

    fn bitor(self, rhs: AttributeKind) -> AttributeSet {
        self | AttributeSet::from(rhs)
    }
}

impl std::ops::BitOr for AttributeSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign<AttributeKind> for AttributeSet {
    fn bitor_assign(&mut self, rhs: AttributeKind) {
        self.insert(rhs);
    }
}

impl std::ops::BitOrAssign for AttributeSet {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl From<AttributeKind> for AttributeSet {
    fn from(attr: AttributeKind) -> Self {
        Self(1 << attr.0 as u8)
    }
}

impl FromIterator<AttributeKind> for AttributeSet {
    fn from_iter<T: IntoIterator<Item = AttributeKind>>(iter: T) -> Self {
        let mut set = Self::empty();
        for attr in iter {
            set |= attr;
        }
        set
    }
}

impl Extend<AttributeKind> for AttributeSet {
    fn extend<T: IntoIterator<Item = AttributeKind>>(&mut self, iter: T) {
        for attr in iter {
            self.insert(attr);
        }
    }
}

impl<const N: usize> From<[AttributeKind; N]> for AttributeSet {
    fn from(attrs: [AttributeKind; N]) -> Self {
        Self::from_attrs(&attrs)
    }
}

/// Volume metadata attributes that can be requested.
///
/// Individual attributes can be combined into a [`VolumeAttributeSet`] using the `|` operator.
/// Volume attributes cannot be mixed with file/directory attributes in the same request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VolumeAttributeKind {
    /// The file system type. Equivalent to the f_type field of the statfs structure
    /// returned by statfs(2). Generally not a useful value.
    FilesystemType,

    /// The volume signature word. This value is unique within a given file system type
    /// and lets you distinguish between different volume formats handled by the same file system.
    Signature,

    /// The total size of the volume in bytes.
    Size,

    /// The free space on the volume in bytes.
    FreeSpace,

    /// The space, in bytes, on the volume available to non-privileged processes. This is
    /// the free space minus the amount of space reserved by the system to prevent critical
    /// disk exhaustion errors.
    AvailableSpace,

    /// The minimum allocation size on the volume in bytes. If you create a file containing
    /// one byte, it will consume this much space.
    MinAllocation,

    /// The allocation clump size on the volume, in bytes. As a file is extended, the file
    /// system will attempt to allocate this much space each time in order to reduce fragmentation.
    AllocationClump,

    /// The optimal block size when reading or writing data. Equivalent to the f_iosize
    /// field of the statfs structure returned by statfs(2).
    OptimalBlockSize,

    /// The number of file system objects on the volume.
    ObjectCount,

    /// The number of files on the volume.
    FileCount,

    /// The number of directories on the volume.
    DirectoryCount,

    /// The maximum number of file system objects that can be stored on the volume.
    MaxObjectCount,

    /// The path to the volume's mount point as a UTF-8 encoded, null terminated C string.
    /// Equivalent to the f_mntonname field of the statfs structure returned by statfs(2).
    MountPoint,

    /// (read/write) The name of the volume as a UTF-8 encoded, null terminated C string.
    /// This attribute is only read/write if the VOL_CAP_INT_VOL_RENAME bit is set in the
    /// volume capabilities.
    Name,

    /// The volume mount flags. This is a copy of the value passed to the flags parameter
    /// of mount(2) when the volume was mounted. Equivalent to the f_flags field of the
    /// statfs structure returned by statfs(2).
    MountFlags,

    /// Returns the same value as the f_mntfromname field of the statfs structure returned
    /// by statfs(2). For local volumes this is the path to the device on which the volume
    /// is mounted. For network volumes, this is a unique string that identifies the mount.
    MountedDevice,

    /// A bitmap of the text encodings used on this volume. For more information about this,
    /// see the discussion of encodingsBitmap in DTS Technote 1150 "HFS Plus Volume Format".
    EncodingsUsed,

    /// A vol_capabilities_attr_t structure describing the optional features supported by this volume.
    Capabilities,

    /// The file system UUID. Typically this will be a version 5 UUID.
    Uuid,

    /// The maximum size of the volume in bytes.
    QuotaSize,

    /// The minimum size of the volume in bytes.
    ReservedSize,

    /// A vol_attributes_attr_t structure describing the attributes supported by this volume.
    Attributes,

    /// The total space used on the volume in bytes.
    ///
    /// On space sharing volumes, this value may not be identical to the difference
    /// between the volume's size and its free space.
    SpaceUsed,

    /// The volume extended mount flags.
    ///
    /// Equivalent to the f_flags_ext field of the statfs structure returned by statfs(2).
    MountExtFlags,

    /// The file system type name as a UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than MFSTYPENAMELEN.
    FilesystemTypeName,

    /// The file system sub-type.
    ///
    /// Equivalent to the f_fssubtype field of the statfs structure returned by statfs(2).
    FilesystemSubtype,

    /// The user that mounted the filesystem.
    ///
    /// Equivalent to the f_owner field of the statfs structure returned by statfs(2).
    Owner,
}

/// A set of volume metadata attributes that can be requested.
///
/// This wraps a `u32` where each bit represents whether a specific [`VolumeAttributeKind`] is included.
/// Multiple attributes can be combined using the `|` operator or by using the [`insert`](VolumeAttributeSet::insert)
/// method. The set can be iterated over to yield the individual [`VolumeAttributeKind`] values it contains.
///
/// Volume attributes cannot be mixed with file/directory attributes in the same request.
///
/// # Examples
///
/// ```rust
/// # use mac_stat::{VolumeAttributeKind, VolumeAttributeSet};
/// // Combine volume attributes using the | operator
/// let attrs = VolumeAttributeKind::Name | VolumeAttributeKind::Size | VolumeAttributeKind::FreeSpace;
///
/// // Check if an attribute is included
/// assert!(attrs.contains(VolumeAttributeKind::Name));
/// assert!(!attrs.contains(VolumeAttributeKind::Uuid));
///
/// // Iterate over the attributes
/// for attr in attrs {
///     println!("Requesting volume attribute: {:?}", attr);
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct VolumeAttributeSet(u32);

impl VolumeAttributeSet {
    /// Creates an empty volume attribute set.
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Creates a volume attribute set containing all possible attributes.
    pub const fn all() -> Self {
        Self(u32::MAX)
    }

    /// Returns `true` if the set contains the specified volume attribute.
    pub const fn contains(&self, attr: VolumeAttributeKind) -> bool {
        self.0 & (1 << attr as u8) != 0
    }

    /// Adds a volume attribute to the set.
    pub fn insert(&mut self, attr: VolumeAttributeKind) {
        self.0 |= 1 << attr as u8;
    }

    /// Removes a volume attribute from the set.
    pub fn remove(&mut self, attr: VolumeAttributeKind) {
        self.0 &= !(1 << attr as u8);
    }

    /// Toggles the presence of a volume attribute in the set.
    ///
    /// If the attribute is present, it will be removed. If it's not present, it will be added.
    pub fn toggle(&mut self, attr: VolumeAttributeKind) {
        self.0 ^= 1 << attr as u8;
    }

    /// Returns an iterator over the volume attributes in this set.
    pub fn iter(self) -> VolumeAttributeSetIter {
        VolumeAttributeSetIter { bits: self.0 }
    }

    /// Basic volume information: name, total size, and free space.
    pub const fn basic() -> Self {
        Self(
            (1 << VolumeAttributeKind::Name as u8)
                | (1 << VolumeAttributeKind::Size as u8)
                | (1 << VolumeAttributeKind::FreeSpace as u8),
        )
    }

    /// Const helper to combine two VolumeAttributeSets.
    pub const fn const_or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Const helper to add a single volume attribute to the set.
    pub const fn const_with(self, attr: VolumeAttributeKind) -> Self {
        Self(self.0 | (1 << attr as u8))
    }

    /// Const helper to create a set from a single volume attribute.
    pub const fn const_from(attr: VolumeAttributeKind) -> Self {
        Self(1 << attr as u8)
    }
}

/// Iterator over the volume attributes in a [`VolumeAttributeSet`].
///
/// This struct is created by the [`iter`](VolumeAttributeSet::iter) method on [`VolumeAttributeSet`].
pub struct VolumeAttributeSetIter {
    bits: u32,
}

impl Iterator for VolumeAttributeSetIter {
    type Item = VolumeAttributeKind;

    fn next(&mut self) -> Option<Self::Item> {
        if self.bits == 0 {
            return None;
        }

        let bit_pos = self.bits.trailing_zeros() as u8;
        self.bits &= self.bits - 1; // Clear the lowest set bit

        unsafe { Some(std::mem::transmute::<u8, VolumeAttributeKind>(bit_pos)) }
    }
}

impl IntoIterator for VolumeAttributeSet {
    type Item = VolumeAttributeKind;
    type IntoIter = VolumeAttributeSetIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// BitOr implementations for ergonomic set building

impl std::ops::BitOr<VolumeAttributeKind> for VolumeAttributeKind {
    type Output = VolumeAttributeSet;

    fn bitor(self, rhs: VolumeAttributeKind) -> VolumeAttributeSet {
        VolumeAttributeSet::from(self) | VolumeAttributeSet::from(rhs)
    }
}

impl std::ops::BitOr<VolumeAttributeSet> for VolumeAttributeKind {
    type Output = VolumeAttributeSet;

    fn bitor(self, rhs: VolumeAttributeSet) -> VolumeAttributeSet {
        VolumeAttributeSet::from(self) | rhs
    }
}

impl std::ops::BitOr<VolumeAttributeKind> for VolumeAttributeSet {
    type Output = VolumeAttributeSet;

    fn bitor(self, rhs: VolumeAttributeKind) -> VolumeAttributeSet {
        self | VolumeAttributeSet::from(rhs)
    }
}

impl std::ops::BitOr for VolumeAttributeSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign<VolumeAttributeKind> for VolumeAttributeSet {
    fn bitor_assign(&mut self, rhs: VolumeAttributeKind) {
        self.insert(rhs);
    }
}

impl std::ops::BitOrAssign for VolumeAttributeSet {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl From<VolumeAttributeKind> for VolumeAttributeSet {
    fn from(attr: VolumeAttributeKind) -> Self {
        Self(1 << attr as u8)
    }
}

impl std::fmt::Debug for AttributeSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for attr in self.iter() {
            if !first {
                write!(f, " | ")?;
            }
            write!(f, "{:?}", attr)?;
            first = false;
        }

        if first {
            write!(f, "(empty)")?;
        }

        Ok(())
    }
}

impl std::fmt::Debug for VolumeAttributeSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for attr in self.iter() {
            if !first {
                write!(f, " | ")?;
            }
            write!(f, "{:?}", attr)?;
            first = false;
        }

        if first {
            write!(f, "(empty)")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attr::{cmn, file};

    #[test]
    fn test_attribute_set_empty() {
        let empty = AttributeSet::empty();
        assert_eq!(empty.0, 0);
        assert!(!empty.contains(cmn::NAME));

        let mut iter = empty.iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_attribute_set_all() {
        let all = AttributeSet::all();
        // Don't hardcode specific bit pattern since enum order may change
        // Just verify that it contains some key attributes
        assert!(all.contains(cmn::NAME));
        assert!(all.contains(cmn::MODIFICATION_TIME));
        // Ensure it's not empty (not equal to empty set)
        assert!(all != AttributeSet::empty());
        // Ensure it contains more than just a few attributes
        assert!(all.into_iter().count() > 10);
    }

    #[test]
    fn test_attribute_set_from_single() {
        let set = AttributeSet::from(cmn::NAME);
        assert!(set.contains(cmn::NAME));
        assert!(!set.contains(file::TOTAL_SIZE));
        // Note: Can no longer test discriminant values since AttributeKind is now opaque
    }

    #[test]
    fn test_attribute_set_bitor_operations() {
        let set1 = cmn::NAME | file::TOTAL_SIZE;
        assert!(set1.contains(cmn::NAME));
        assert!(set1.contains(file::TOTAL_SIZE));
        assert!(!set1.contains(cmn::MODIFICATION_TIME));

        let set2 = set1 | cmn::MODIFICATION_TIME;
        assert!(set2.contains(cmn::NAME));
        assert!(set2.contains(file::TOTAL_SIZE));
        assert!(set2.contains(cmn::MODIFICATION_TIME));

        let set3 = cmn::CREATION_TIME | set2;
        assert!(set3.contains(cmn::CREATION_TIME));
        assert!(set3.contains(cmn::NAME));
    }

    #[test]
    fn test_attribute_set_insert_remove_toggle() {
        let mut set = AttributeSet::empty();

        set.insert(cmn::NAME);
        assert!(set.contains(cmn::NAME));

        set.insert(file::TOTAL_SIZE);
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTAL_SIZE));

        set.remove(cmn::NAME);
        assert!(!set.contains(cmn::NAME));
        assert!(set.contains(file::TOTAL_SIZE));

        set.toggle(cmn::MODIFICATION_TIME);
        assert!(set.contains(cmn::MODIFICATION_TIME));

        set.toggle(cmn::MODIFICATION_TIME);
        assert!(!set.contains(cmn::MODIFICATION_TIME));
    }

    #[test]
    fn test_attribute_set_bitor_assign() {
        let mut set = AttributeSet::from(cmn::NAME);
        set |= file::TOTAL_SIZE;
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTAL_SIZE));

        let other = cmn::MODIFICATION_TIME | cmn::CREATION_TIME;
        set |= other;
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTAL_SIZE));
        assert!(set.contains(cmn::MODIFICATION_TIME));
        assert!(set.contains(cmn::CREATION_TIME));
    }

    #[test]
    fn test_attribute_set_convenience_constructors() {
        let basic = AttributeSet::BASIC;
        assert!(basic.contains(cmn::NAME));
        assert!(basic.contains(file::TOTAL_SIZE));
        assert!(basic.contains(cmn::OBJECT_TYPE));

        let times = AttributeSet::TIMES;
        assert!(times.contains(cmn::CREATION_TIME));
        assert!(times.contains(cmn::MODIFICATION_TIME));
        assert!(times.contains(cmn::CHANGE_TIME));
        assert!(times.contains(cmn::ACCESS_TIME));
        assert!(times.contains(cmn::BACKUP_TIME));
        assert!(times.contains(cmn::ADDED_TIME));

        let ownership = AttributeSet::OWNERSHIP;
        assert!(ownership.contains(cmn::OWNER_ID));
        assert!(ownership.contains(cmn::GROUP_ID));
        assert!(ownership.contains(cmn::PERMISSIONS));
    }

    #[test]
    fn test_attribute_set_const_helpers() {
        const {
            let set = AttributeSet::from_attr(cmn::NAME);
            assert!(set.contains(cmn::NAME));

            let mut set2 = set;
            set2.insert(file::TOTAL_SIZE);

            assert!(set2.contains(cmn::NAME));
            assert!(set2.contains(file::TOTAL_SIZE));

            let set3 = AttributeSet::from_attr(cmn::MODIFICATION_TIME).union(set2);
            assert!(set3.contains(cmn::NAME));
            assert!(set3.contains(file::TOTAL_SIZE));
            assert!(set3.contains(cmn::MODIFICATION_TIME));
        }
    }

    #[test]
    fn test_attribute_set_iterator() {
        let set = cmn::NAME | file::TOTAL_SIZE | cmn::MODIFICATION_TIME;
        let attrs: Vec<_> = set.iter().collect();

        assert_eq!(attrs.len(), 3);
        // Note: Can no longer test specific ordering since AttributeKind is opaque
        assert!(attrs.contains(&cmn::NAME));
        assert!(attrs.contains(&cmn::MODIFICATION_TIME));
        assert!(attrs.contains(&file::TOTAL_SIZE));
    }

    #[test]
    fn test_attribute_set_iterator_unsafe_transmute() {
        let set = AttributeSet::from(cmn::NAME);
        let mut count = 0;
        for attr in set {
            assert_eq!(attr, cmn::NAME);
            count += 1;
        }
        assert_eq!(count, 1);

        // Test iterator with multiple attributes to ensure unsafe transmute is correct
        let set = cmn::NAME | file::TOTAL_SIZE | cmn::MODIFICATION_TIME | cmn::OBJECT_TYPE;
        let attrs: Vec<_> = set.iter().collect();
        assert_eq!(attrs.len(), 4);

        // Verify that each attribute corresponds to the correct bit position
        for attr in attrs {
            assert!(set.contains(attr));
            // Note: Can no longer test bit positions since AttributeKind is opaque
        }
    }

    #[test]
    fn test_attribute_set_into_iterator() {
        let set = cmn::NAME | file::TOTAL_SIZE;
        let attrs: Vec<_> = set.into_iter().collect();
        assert_eq!(attrs.len(), 2);
    }

    #[test]
    fn test_volume_attribute_set_empty() {
        let empty = VolumeAttributeSet::empty();
        assert_eq!(empty.0, 0);
        assert!(!empty.contains(VolumeAttributeKind::Name));

        let mut iter = empty.iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_volume_attribute_set_all() {
        let all = VolumeAttributeSet::all();
        assert_eq!(all.0, u32::MAX);
        assert!(all.contains(VolumeAttributeKind::Name));
        assert!(all.contains(VolumeAttributeKind::Size));
    }

    #[test]
    fn test_volume_attribute_set_from_single() {
        let set = VolumeAttributeSet::from(VolumeAttributeKind::Name);
        assert!(set.contains(VolumeAttributeKind::Name));
        assert!(!set.contains(VolumeAttributeKind::Size));
        assert_eq!(set.0, 1 << VolumeAttributeKind::Name as u8);
    }

    #[test]
    fn test_volume_attribute_set_bitor_operations() {
        let set1 = VolumeAttributeKind::Name | VolumeAttributeKind::Size;
        assert!(set1.contains(VolumeAttributeKind::Name));
        assert!(set1.contains(VolumeAttributeKind::Size));
        assert!(!set1.contains(VolumeAttributeKind::FreeSpace));

        let set2 = set1 | VolumeAttributeKind::FreeSpace;
        assert!(set2.contains(VolumeAttributeKind::Name));
        assert!(set2.contains(VolumeAttributeKind::Size));
        assert!(set2.contains(VolumeAttributeKind::FreeSpace));

        let set3 = VolumeAttributeKind::Uuid | set2;
        assert!(set3.contains(VolumeAttributeKind::Uuid));
        assert!(set3.contains(VolumeAttributeKind::Name));
    }

    #[test]
    fn test_volume_attribute_set_insert_remove_toggle() {
        let mut set = VolumeAttributeSet::empty();

        set.insert(VolumeAttributeKind::Name);
        assert!(set.contains(VolumeAttributeKind::Name));

        set.insert(VolumeAttributeKind::Size);
        assert!(set.contains(VolumeAttributeKind::Name));
        assert!(set.contains(VolumeAttributeKind::Size));

        set.remove(VolumeAttributeKind::Name);
        assert!(!set.contains(VolumeAttributeKind::Name));
        assert!(set.contains(VolumeAttributeKind::Size));

        set.toggle(VolumeAttributeKind::FreeSpace);
        assert!(set.contains(VolumeAttributeKind::FreeSpace));

        set.toggle(VolumeAttributeKind::FreeSpace);
        assert!(!set.contains(VolumeAttributeKind::FreeSpace));
    }

    #[test]
    fn test_volume_attribute_set_bitor_assign() {
        let mut set = VolumeAttributeSet::from(VolumeAttributeKind::Name);
        set |= VolumeAttributeKind::Size;
        assert!(set.contains(VolumeAttributeKind::Name));
        assert!(set.contains(VolumeAttributeKind::Size));

        let other = VolumeAttributeKind::FreeSpace | VolumeAttributeKind::AvailableSpace;
        set |= other;
        assert!(set.contains(VolumeAttributeKind::Name));
        assert!(set.contains(VolumeAttributeKind::Size));
        assert!(set.contains(VolumeAttributeKind::FreeSpace));
        assert!(set.contains(VolumeAttributeKind::AvailableSpace));
    }

    #[test]
    fn test_volume_attribute_set_convenience_constructors() {
        let basic = VolumeAttributeSet::basic();
        assert!(basic.contains(VolumeAttributeKind::Name));
        assert!(basic.contains(VolumeAttributeKind::Size));
        assert!(basic.contains(VolumeAttributeKind::FreeSpace));
    }

    #[test]
    fn test_volume_attribute_set_const_helpers() {
        let set = VolumeAttributeSet::const_from(VolumeAttributeKind::Name);
        assert!(set.contains(VolumeAttributeKind::Name));

        let set2 = set.const_with(VolumeAttributeKind::Size);
        assert!(set2.contains(VolumeAttributeKind::Name));
        assert!(set2.contains(VolumeAttributeKind::Size));

        let set3 = VolumeAttributeSet::const_from(VolumeAttributeKind::FreeSpace);
        let combined = set2.const_or(set3);
        assert!(combined.contains(VolumeAttributeKind::Name));
        assert!(combined.contains(VolumeAttributeKind::Size));
        assert!(combined.contains(VolumeAttributeKind::FreeSpace));
    }

    #[test]
    fn test_volume_attribute_set_iterator() {
        let set =
            VolumeAttributeKind::Name | VolumeAttributeKind::Size | VolumeAttributeKind::FreeSpace;
        let mut attrs: Vec<_> = set.iter().collect();
        attrs.sort_by_key(|attr| *attr as u8);

        assert_eq!(attrs.len(), 3);
        assert_eq!(attrs[0], VolumeAttributeKind::Size); // Size=2
        assert_eq!(attrs[1], VolumeAttributeKind::FreeSpace); // FreeSpace=3
        assert_eq!(attrs[2], VolumeAttributeKind::Name); // Name=10
    }

    #[test]
    fn test_volume_attribute_set_iterator_unsafe_transmute() {
        let set = VolumeAttributeSet::from(VolumeAttributeKind::Name);
        let mut count = 0;
        for attr in set {
            assert_eq!(attr, VolumeAttributeKind::Name);
            count += 1;
        }
        assert_eq!(count, 1);

        // Test iterator with multiple attributes to ensure unsafe transmute is correct
        let set = VolumeAttributeKind::Name
            | VolumeAttributeKind::Size
            | VolumeAttributeKind::FreeSpace
            | VolumeAttributeKind::Uuid;
        let attrs: Vec<_> = set.iter().collect();
        assert_eq!(attrs.len(), 4);

        // Verify that each attribute corresponds to the correct bit position
        for attr in attrs {
            assert!(set.contains(attr));
            // Note: Can no longer test bit positions since AttributeKind is opaque
        }
    }

    #[test]
    fn test_volume_attribute_set_into_iterator() {
        let set = VolumeAttributeKind::Name | VolumeAttributeKind::Size;
        let attrs: Vec<_> = set.into_iter().collect();
        assert_eq!(attrs.len(), 2);
    }

    #[test]
    fn test_debug_attribute_set_empty() {
        let empty = AttributeSet::empty();
        assert_eq!(format!("{:?}", empty), "(empty)");
    }

    #[test]
    fn test_debug_attribute_set_single() {
        let single = AttributeSet::from(cmn::NAME);
        assert_eq!(format!("{:?}", single), "Name");
    }

    #[test]
    fn test_debug_attribute_set_multiple() {
        let set = cmn::NAME | cmn::CHANGE_TIME;
        let debug_str = format!("{:?}", set);
        assert_eq!(debug_str, "Name | ChangeTime");
    }

    #[test]
    fn test_debug_attribute_set_many_sorted() {
        let set = cmn::CHANGE_TIME | cmn::NAME | file::TOTAL_SIZE;
        let debug_str = format!("{:?}", set);
        // Should be sorted by enum discriminant value
        assert_eq!(debug_str, "Name | ChangeTime | FileTotalSize");
    }

    #[test]
    fn test_debug_volume_attribute_set_empty() {
        let empty = VolumeAttributeSet::empty();
        assert_eq!(format!("{:?}", empty), "(empty)");
    }

    #[test]
    fn test_debug_volume_attribute_set_single() {
        let single = VolumeAttributeSet::from(VolumeAttributeKind::Name);
        assert_eq!(format!("{:?}", single), "Name");
    }

    #[test]
    fn test_debug_volume_attribute_set_multiple() {
        let set = VolumeAttributeKind::Name | VolumeAttributeKind::Size;
        let debug_str = format!("{:?}", set);
        // Should be sorted by enum discriminant value (Size=2, Name=10)
        assert_eq!(debug_str, "Size | Name");
    }

    #[test]
    fn test_debug_volume_attribute_set_many_sorted() {
        let set =
            VolumeAttributeKind::Size | VolumeAttributeKind::Name | VolumeAttributeKind::FreeSpace;
        let debug_str = format!("{:?}", set);
        // Should be sorted by enum discriminant value (Size=2, FreeSpace=3, Name=10)
        assert_eq!(debug_str, "Size | FreeSpace | Name");
    }

    // Note: This test is no longer applicable since AttributeKind is now opaque
    // #[test]
    // fn test_attribute_enum_discriminants() {
    //     // Test that enum discriminants are sequential and start from 0
    //     // This is important for the unsafe transmute in the iterators
    //     assert_eq!(common::NAME as u8, 0);
    //     assert_eq!(common::DEVICE_ID as u8, 1);
    //     assert_eq!(common::FILESYSTEM_ID as u8, 2);
    // }

    #[test]
    fn test_volume_attribute_enum_discriminants() {
        // Test that enum discriminants are sequential and start from 0
        // This is important for the unsafe transmute in the iterators
        assert_eq!(VolumeAttributeKind::FilesystemType as u8, 0);
        assert_eq!(VolumeAttributeKind::Signature as u8, 1);
        assert_eq!(VolumeAttributeKind::Size as u8, 2);
    }

    #[test]
    fn test_iterator_boundary_conditions() {
        // Test iterator with maximum bit position
        let set = AttributeSet::all();
        let attrs: Vec<_> = set.iter().collect();
        // Should contain all attributes
        assert!(attrs.len() > 10); // We have many attributes

        // Test volume iterator with maximum bit position
        let vol_set = VolumeAttributeSet::all();
        let vol_attrs: Vec<_> = vol_set.iter().collect();
        assert!(vol_attrs.len() > 10); // We have many volume attributes
    }
}
