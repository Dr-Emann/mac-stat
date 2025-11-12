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
//! let attrs = attr::cmn::NAME | attr::file::TOTALSIZE | attr::dir::ENTRYCOUNT;
//!
//! // When queried on a file: returns Name and TotalSize
//! // When queried on a directory: returns Name and DirEntryCount
//! ```

use std::fmt;
use std::num::NonZero;

pub mod cmn;
pub mod cmn_ext;
pub mod dir;
pub mod file;
pub mod vol;

pub(crate) mod parse;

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
/// For example: `attr::cmn::NAME | attr::file::TOTALSIZE | attr::dir::ENTRYCOUNT`
/// can be used on both files and directories - files will get NAME and TOTALSIZE, while
/// directories will get NAME and ENTRYCOUNT.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Attribute {
    kind: AttrKind,
    bit: NonZero<libc::attrgroup_t>,
}

/// Attribute group information specifying which `libc::attrlist` group and flag to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AttrKind {
    /// Common attributes that apply to all filesystem objects.
    Common,
    /// Volume-specific attributes.
    Volume,
    /// Directory-specific attributes.
    Directory,
    /// File-specific attributes.
    File,
    /// Extended common attributes (stored in forkattr field when using extended mode).
    CommonExtended,
}

impl fmt::Debug for Attribute {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}({})", self.kind, self.name())
    }
}

impl Attribute {
    pub(crate) const fn name(self) -> &'static str {
        match self.kind {
            AttrKind::Common => cmn::NAMES[self.bit.trailing_zeros() as usize],
            AttrKind::Volume => vol::NAMES[self.bit.trailing_zeros() as usize],
            AttrKind::Directory => dir::NAMES[self.bit.trailing_zeros() as usize],
            AttrKind::File => file::NAMES[self.bit.trailing_zeros() as usize],
            AttrKind::CommonExtended => cmn_ext::NAMES[self.bit.trailing_zeros() as usize],
        }
    }

    const fn new(kind: AttrKind, bit: libc::attrgroup_t) -> Self {
        assert!(bit.is_power_of_two());
        let bit = NonZero::new(bit).unwrap();

        Self { kind, bit }
    }

    const fn cmn(group: libc::attrgroup_t) -> Self {
        Self::new(AttrKind::Common, group)
    }

    const fn vol(group: libc::attrgroup_t) -> Self {
        Self::new(AttrKind::Volume, group)
    }

    const fn dir(group: libc::attrgroup_t) -> Self {
        Self::new(AttrKind::Directory, group)
    }

    const fn file(group: libc::attrgroup_t) -> Self {
        Self::new(AttrKind::File, group)
    }

    const fn cmn_ext(group: libc::attrgroup_t) -> Self {
        Self::new(AttrKind::CommonExtended, group)
    }
}

/// A set of file and directory metadata attributes that can be requested.
///
/// This wraps a `u64` where each bit represents whether a specific [`Attribute`] is included.
/// Multiple attributes can be combined using the `|` operator or by using the [`insert`](AttributeSet::insert)
/// method. The set can be iterated over to yield the individual [`Attribute`] values it contains.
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
/// let attrs = attr::cmn::NAME | attr::file::TOTALSIZE | attr::dir::ENTRYCOUNT;
///
/// // When used on a file: returns Name and TotalSize (DirEntryCount ignored)
/// // When used on a directory: returns Name and DirEntryCount (TotalSize ignored)
///
/// // Check if an attribute is included
/// assert!(attrs.contains(attr::cmn::NAME));
/// assert!(!attrs.contains(attr::cmn::CRTIME));
///
/// // Iterate over the attributes
/// for attr in attrs {
///     println!("Requesting: {:?}", attr);
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeSet(pub(crate) libc::attribute_set_t);

impl AttributeSet {
    /// An empty attribute set containing no attributes.
    pub const EMPTY: Self = Self(libc::attribute_set_t {
        commonattr: 0,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    });

    /// An attribute set containing all known attributes.
    pub const ALL: Self = metadata::KNOWN_ATTRS;

    /// Creates an attribute set containing a single attribute.
    #[must_use]
    pub const fn from_attr(attr: Attribute) -> Self {
        let mut res = Self::EMPTY;
        res.insert(attr);
        res
    }

    /// Creates an attribute set containing a single attribute.
    #[must_use]
    pub const fn from_attrs(attr: &[Attribute]) -> Self {
        let mut set = Self::EMPTY;
        let mut i = 0;
        while i < attr.len() {
            set.insert(attr[i]);
            i += 1;
        }
        set
    }

    /// Returns `true` if the set contains the specified attribute.
    #[must_use]
    pub const fn contains(&self, attr: Attribute) -> bool {
        let Attribute { kind, bit } = attr;
        let bit = bit.get();
        match kind {
            AttrKind::Common => self.0.commonattr & bit == bit,
            AttrKind::Volume => self.0.volattr & bit == bit,
            AttrKind::Directory => self.0.dirattr & bit == bit,
            AttrKind::File => self.0.fileattr & bit == bit,
            AttrKind::CommonExtended => self.0.forkattr & bit == bit,
        }
    }

    /// Adds an attribute to the set.
    pub const fn insert(&mut self, attr: Attribute) {
        let Attribute { kind, bit } = attr;
        let bit = bit.get();
        match kind {
            AttrKind::Common => self.0.commonattr |= bit,
            AttrKind::Volume => self.0.volattr |= bit,
            AttrKind::Directory => self.0.dirattr |= bit,
            AttrKind::File => self.0.fileattr |= bit,
            AttrKind::CommonExtended => self.0.forkattr |= bit,
        }
    }

    /// Removes an attribute from the set.
    pub const fn remove(&mut self, attr: Attribute) {
        let Attribute { kind, bit } = attr;
        let bit = bit.get();
        match kind {
            AttrKind::Common => self.0.commonattr &= !bit,
            AttrKind::Volume => self.0.volattr &= !bit,
            AttrKind::Directory => self.0.dirattr &= !bit,
            AttrKind::File => self.0.fileattr &= !bit,
            AttrKind::CommonExtended => self.0.forkattr &= !bit,
        }
    }

    /// Toggles the presence of an attribute in the set.
    ///
    /// If the attribute is present, it will be removed. If it's not present, it will be added.
    pub const fn toggle(&mut self, attr: Attribute) {
        let Attribute { kind, bit } = attr;
        let bit = bit.get();
        match kind {
            AttrKind::Common => self.0.commonattr ^= bit,
            AttrKind::Volume => self.0.volattr ^= bit,
            AttrKind::Directory => self.0.dirattr ^= bit,
            AttrKind::File => self.0.fileattr ^= bit,
            AttrKind::CommonExtended => self.0.forkattr ^= bit,
        }
    }

    /// Adds all attributes from another set to this set.
    pub const fn add_all(&mut self, other: Self) {
        self.0.commonattr |= other.0.commonattr;
        self.0.volattr |= other.0.volattr;
        self.0.dirattr |= other.0.dirattr;
        self.0.fileattr |= other.0.fileattr;
        self.0.forkattr |= other.0.forkattr;
    }

    /// Removes all attributes from another set from this set.
    pub const fn remove_all(&mut self, other: Self) {
        self.0.commonattr &= !other.0.commonattr;
        self.0.volattr &= !other.0.volattr;
        self.0.dirattr &= !other.0.dirattr;
        self.0.fileattr &= !other.0.fileattr;
        self.0.forkattr &= !other.0.forkattr;
    }

    /// Keeps only attributes that are present in both this set and another set.
    pub const fn intersect_all(&mut self, other: Self) {
        self.0.commonattr &= other.0.commonattr;
        self.0.volattr &= other.0.volattr;
        self.0.dirattr &= other.0.dirattr;
        self.0.fileattr &= other.0.fileattr;
        self.0.forkattr &= other.0.forkattr;
    }

    /// Const helper to combine two `AttributeSets`.
    #[must_use]
    pub const fn union(mut self, other: Self) -> Self {
        self.add_all(other);
        self
    }

    /// Returns an iterator over the attributes in this set.
    #[must_use]
    pub fn iter(&self) -> AttributeSetIter {
        AttributeSetIter {
            attribute_set: self.0,
        }
    }
}

impl From<AttributeSet> for libc::attrlist {
    fn from(value: AttributeSet) -> Self {
        libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: value.0.commonattr,
            volattr: value.0.volattr,
            dirattr: value.0.dirattr,
            fileattr: value.0.fileattr,
            forkattr: value.0.forkattr,
        }
    }
}

/// Iterator over the attributes in an [`AttributeSet`].
///
/// This struct is created by the [`iter`](AttributeSet::iter) method on [`AttributeSet`].
pub struct AttributeSetIter {
    attribute_set: libc::attribute_set_t,
}

impl Iterator for AttributeSetIter {
    type Item = Attribute;

    fn next(&mut self) -> Option<Self::Item> {
        let values = [
            (AttrKind::Common, &mut self.attribute_set.commonattr),
            (AttrKind::Volume, &mut self.attribute_set.volattr),
            (AttrKind::Directory, &mut self.attribute_set.dirattr),
            (AttrKind::File, &mut self.attribute_set.fileattr),
            (AttrKind::CommonExtended, &mut self.attribute_set.forkattr),
        ];
        for (kind, bits) in values {
            if *bits != 0 {
                let bit = 1 << bits.trailing_zeros();
                *bits &= *bits - 1;
                return Some(Attribute::new(kind, bit));
            }
        }

        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.attribute_set.commonattr.count_ones() as usize
            + self.attribute_set.volattr.count_ones() as usize
            + self.attribute_set.dirattr.count_ones() as usize
            + self.attribute_set.fileattr.count_ones() as usize
            + self.attribute_set.forkattr.count_ones() as usize;
        (remaining, Some(remaining))
    }

    fn fold<B, F>(self, mut init: B, mut f: F) -> B
    where
        Self: Sized,
        F: FnMut(B, Self::Item) -> B,
    {

        let values = [
            (AttrKind::Common, self.attribute_set.commonattr),
            (AttrKind::Volume, self.attribute_set.volattr),
            (AttrKind::Directory, self.attribute_set.dirattr),
            (AttrKind::File, self.attribute_set.fileattr),
            (AttrKind::CommonExtended, self.attribute_set.forkattr),
        ];
        for (kind, mut bits) in values {
            if bits != 0 {
                let bit = 1 << bits.trailing_zeros();
                bits &= bits - 1;
                init = f(init, Attribute::new(kind, bit));
            }
        }

        init
    }
}

impl IntoIterator for AttributeSet {
    type Item = Attribute;
    type IntoIter = AttributeSetIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl IntoIterator for &AttributeSet {
    type Item = Attribute;
    type IntoIter = AttributeSetIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// BitOr implementations for ergonomic set building
impl std::ops::BitOr<Attribute> for Attribute {
    type Output = AttributeSet;

    fn bitor(self, rhs: Attribute) -> AttributeSet {
        let mut set = AttributeSet::from(self);
        set |= rhs;
        set
    }
}

impl std::ops::BitOr<AttributeSet> for Attribute {
    type Output = AttributeSet;

    fn bitor(self, rhs: AttributeSet) -> AttributeSet {
        AttributeSet::from(self) | rhs
    }
}

impl std::ops::BitOr<Attribute> for AttributeSet {
    type Output = AttributeSet;

    fn bitor(self, rhs: Attribute) -> AttributeSet {
        self | AttributeSet::from(rhs)
    }
}

impl std::ops::BitOr for AttributeSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl std::ops::BitOrAssign<Attribute> for AttributeSet {
    fn bitor_assign(&mut self, rhs: Attribute) {
        self.insert(rhs);
    }
}

impl std::ops::BitOrAssign for AttributeSet {
    fn bitor_assign(&mut self, rhs: Self) {
        self.add_all(rhs);
    }
}

impl std::ops::Sub<AttributeSet> for AttributeSet {
    type Output = AttributeSet;

    fn sub(mut self, rhs: AttributeSet) -> Self::Output {
        self.remove_all(rhs);
        self
    }
}

impl std::ops::BitAnd for AttributeSet {
    type Output = AttributeSet;

    fn bitand(mut self, rhs: AttributeSet) -> Self::Output {
        self.intersect_all(rhs);
        self
    }
}

impl std::ops::BitAndAssign<AttributeSet> for AttributeSet {
    fn bitand_assign(&mut self, rhs: AttributeSet) {
        self.intersect_all(rhs);
    }
}

impl From<Attribute> for AttributeSet {
    fn from(attr: Attribute) -> Self {
        Self::from_attr(attr)
    }
}

impl FromIterator<Attribute> for AttributeSet {
    fn from_iter<T: IntoIterator<Item = Attribute>>(iter: T) -> Self {
        let mut set = Self::EMPTY;
        set.extend(iter);
        set
    }
}

impl Extend<Attribute> for AttributeSet {
    fn extend<T: IntoIterator<Item = Attribute>>(&mut self, iter: T) {
        for attr in iter {
            self.insert(attr);
        }
    }
}

impl<const N: usize> From<[Attribute; N]> for AttributeSet {
    fn from(attrs: [Attribute; N]) -> Self {
        Self::from_attrs(&attrs)
    }
}

impl fmt::Debug for AttributeSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for attr in self {
            if !first {
                write!(f, " | ")?;
            }
            write!(f, "{attr:?}")?;
            first = false;
        }

        if first {
            write!(f, "(empty)")?;
        }

        Ok(())
    }
}

const fn build_names_map(
    all: &[(Attribute, &'static str)],
) -> [&'static str; libc::attrgroup_t::BITS as usize] {
    let mut result = [
        "0x00000001",
        "0x00000002",
        "0x00000004",
        "0x00000008",
        "0x00000010",
        "0x00000020",
        "0x00000040",
        "0x00000080",
        "0x00000100",
        "0x00000200",
        "0x00000400",
        "0x00000800",
        "0x00001000",
        "0x00002000",
        "0x00004000",
        "0x00008000",
        "0x00010000",
        "0x00020000",
        "0x00040000",
        "0x00080000",
        "0x00100000",
        "0x00200000",
        "0x00400000",
        "0x00800000",
        "0x01000000",
        "0x02000000",
        "0x04000000",
        "0x08000000",
        "0x10000000",
        "0x20000000",
        "0x40000000",
        "0x80000000",
    ];

    let mut i = 0;
    let expected_kind = all[0].0.kind;
    while i < all.len() {
        let (Attribute { kind, bit }, name) = all[i];
        assert!(kind as u8 == expected_kind as u8);
        assert!(bit.is_power_of_two());
        result[bit.trailing_zeros() as usize] = name;
        i += 1;
    }

    result
}

macro_rules! define_names {
    ($($attr:ident),* $(,)?) => {
        /// An attribute set containing all attributes in this module.
        pub const ALL: $crate::attr::AttributeSet = $crate::attr::AttributeSet::from_attrs(&[$($attr),*]);
        #[allow(deprecated)]
        pub(crate) const NAMES: [&str; libc::attrgroup_t::BITS as usize] = $crate::attr::build_names_map(&[$(($attr, stringify!($attr))),*]);
    };
}
use crate::metadata;
use define_names;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attr::{cmn, file};

    #[test]
    fn test_attribute_set_empty() {
        let empty = AttributeSet::EMPTY;
        assert!(!empty.contains(cmn::NAME));

        let mut iter = empty.iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_attribute_set_all() {
        let all = AttributeSet::ALL;
        // Don't hardcode specific bit pattern since enum order may change
        // Just verify that it contains some key attributes
        assert!(all.contains(cmn::NAME));
        assert!(all.contains(cmn::MODTIME));
        // Ensure it's not empty (not equal to empty set)
        assert_ne!(all, AttributeSet::EMPTY);
        // Ensure it contains more than just a few attributes
        assert!(all.into_iter().count() > 10);
    }

    #[test]
    fn test_attribute_set_from_single() {
        let set = AttributeSet::from(cmn::NAME);
        assert!(set.contains(cmn::NAME));
        assert!(!set.contains(file::TOTALSIZE));
        // Note: Can no longer test discriminant values since AttributeKind is now opaque
    }

    #[test]
    fn test_attribute_set_bitor_operations() {
        let set1 = cmn::NAME | file::TOTALSIZE;
        assert!(set1.contains(cmn::NAME));
        assert!(set1.contains(file::TOTALSIZE));
        assert!(!set1.contains(cmn::MODTIME));

        let set2 = set1 | cmn::MODTIME;
        assert!(set2.contains(cmn::NAME));
        assert!(set2.contains(file::TOTALSIZE));
        assert!(set2.contains(cmn::MODTIME));

        let set3 = cmn::CRTIME | set2;
        assert!(set3.contains(cmn::CRTIME));
        assert!(set3.contains(cmn::NAME));
    }

    #[test]
    fn test_attribute_set_insert_remove_toggle() {
        let mut set = AttributeSet::EMPTY;

        set.insert(cmn::NAME);
        assert!(set.contains(cmn::NAME));

        set.insert(file::TOTALSIZE);
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTALSIZE));

        set.remove(cmn::NAME);
        assert!(!set.contains(cmn::NAME));
        assert!(set.contains(file::TOTALSIZE));

        set.toggle(cmn::MODTIME);
        assert!(set.contains(cmn::MODTIME));

        set.toggle(cmn::MODTIME);
        assert!(!set.contains(cmn::MODTIME));
    }

    #[test]
    fn test_attribute_set_bitor_assign() {
        let mut set = AttributeSet::from(cmn::NAME);
        set |= file::TOTALSIZE;
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTALSIZE));

        let other = cmn::MODTIME | cmn::CRTIME;
        set |= other;
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTALSIZE));
        assert!(set.contains(cmn::MODTIME));
        assert!(set.contains(cmn::CRTIME));
    }

    #[test]
    fn test_attribute_set_const_helpers() {
        const {
            let set = AttributeSet::from_attr(cmn::NAME);
            assert!(set.contains(cmn::NAME));

            let mut set2 = set;
            set2.insert(file::TOTALSIZE);

            assert!(set2.contains(cmn::NAME));
            assert!(set2.contains(file::TOTALSIZE));

            let set3 = AttributeSet::from_attr(cmn::MODTIME).union(set2);
            assert!(set3.contains(cmn::NAME));
            assert!(set3.contains(file::TOTALSIZE));
            assert!(set3.contains(cmn::MODTIME));
        }
    }

    #[test]
    fn test_attribute_set_iterator() {
        let set = cmn::NAME | file::TOTALSIZE | cmn::MODTIME;
        let attrs: Vec<_> = set.iter().collect();

        assert_eq!(attrs.len(), 3);
        // Note: Can no longer test specific ordering since AttributeKind is opaque
        assert!(attrs.contains(&cmn::NAME));
        assert!(attrs.contains(&cmn::MODTIME));
        assert!(attrs.contains(&file::TOTALSIZE));
    }

    #[test]
    fn test_attribute_set_into_iterator() {
        let set = cmn::NAME | file::TOTALSIZE;
        let attrs: Vec<_> = set.into_iter().collect();
        assert_eq!(attrs.len(), 2);
    }

    #[test]
    fn test_debug_attribute_set_empty() {
        let empty = AttributeSet::EMPTY;
        insta::assert_debug_snapshot!(empty, @"(empty)");
    }

    #[test]
    fn test_debug_attribute_set_single() {
        let single = AttributeSet::from(cmn::NAME);
        insta::assert_debug_snapshot!(single, @"Common(NAME)");
    }

    #[test]
    fn test_debug_attribute_set_multiple() {
        let set = cmn::NAME | cmn::CHGTIME;
        insta::assert_debug_snapshot!(set, @"Common(NAME) | Common(CHGTIME)");
    }

    #[test]
    fn test_debug_attribute_set_many_sorted() {
        let set = cmn::CHGTIME | cmn::NAME | file::TOTALSIZE;
        insta::assert_debug_snapshot!(set, @"Common(NAME) | Common(CHGTIME) | File(TOTALSIZE)");
    }

    #[test]
    fn test_iterator_boundary_conditions() {
        // Test iterator with maximum bit position
        let set = AttributeSet::ALL;
        let attrs: Vec<_> = set.iter().collect();
        // Should contain all attributes
        assert!(attrs.len() > 10); // We have many attributes
    }
}
