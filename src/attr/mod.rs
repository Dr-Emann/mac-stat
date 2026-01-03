pub mod common;
pub mod directory;
pub mod extended_common;
pub mod file;
pub mod volume;

trait ParsableAttribute: Copy {
    const ID: AttributeId;
}

#[expect(private_bounds)]
pub trait Attribute: ParsableAttribute {
    #[doc(hidden)]
    type Storage<'a>;
    type Output<'a>;

    #[doc(hidden)]
    fn parse_prefix<'a>(input: &mut &'a [u8]) -> Option<Self::Storage<'a>>;

    #[doc(hidden)]
    fn convert_storage<'a>(storage: &'a Self::Storage<'a>) -> Self::Output<'a>;
}

macro_rules! convert_impl {
    ($name:ident, $storage_ty:ty;) => {
        type Output<'a> = $storage_ty;

        fn convert_storage<'a>(storage: &'a Self::Storage<'a>) -> Self::Output<'a> {
            *storage
        }
    };
    ($name:ident, $storage_ty:ty; $convert_fn:expr => $output_ty:ty) => {
        type Output<'a> = $output_ty;

        fn convert_storage<'a>(storage: &'a Self::Storage<'a>) -> Self::Output<'a> {
            ($convert_fn)(storage)
        }
    };
}
use convert_impl;

macro_rules! impl_attributes {
    (
        $(
            $(#[$($attrss:tt)*])*
            pub struct $name:ident($parse_fn:expr => $storage_ty:ty $(, $convert_fn:expr => $output_ty:ty)?) = $id:expr;
        )*
    ) => {
        $(
        $(#[$($attrss)*])*
        #[derive(Copy, Clone, Debug, PartialEq, Eq)]
        pub struct $name;

        impl $crate::attr::ParsableAttribute for $name {
            const ID: $crate::attr::AttributeId = $id;
        }

        impl $crate::attr::Attribute for $name {
            type Storage<'a> = $storage_ty;

            fn parse_prefix<'a>(input: &mut &'a [u8]) -> Option<Self::Storage<'a>> {
                ($parse_fn)(input)
            }

            $crate::attr::convert_impl!($name, $storage_ty; $($convert_fn => $output_ty)?);
        }


        impl<T: $crate::attr::Attribute> ::core::ops::BitOr<T> for $name {
            type Output = $crate::attr::AttributeSet;

            fn bitor(self, rhs: T) -> Self::Output {
                let mut out = $crate::attr::AttributeSet::from_attr(self);
                out.insert(rhs);
                out
            }
        }
        )*
    };
}
use impl_attributes;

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

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct AttributeId {
    kind: AttrKind,
    bit: u8,
}

const fn flag_from_bit(bit: u8) -> libc::attrgroup_t {
    1 << bit
}

const fn bit_from_flag(flag: libc::attrgroup_t) -> u8 {
    assert!(flag.is_power_of_two());
    const _: () = assert!(libc::attrgroup_t::BITS <= u8::MAX as u32);
    let bit = flag.trailing_zeros() as u8;
    bit
}

impl AttributeId {
    const fn new(kind: AttrKind, flag: libc::attrgroup_t) -> Self {
        let bit = bit_from_flag(flag);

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

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeSet {
    commonattr: libc::attrgroup_t,
    volattr: libc::attrgroup_t,
    dirattr: libc::attrgroup_t,
    fileattr: libc::attrgroup_t,
    forkattr: libc::attrgroup_t,
}

impl AttributeSet {
    /// An empty attribute set containing no attributes.
    pub const fn new() -> Self {
        Self {
            commonattr: 0,
            volattr: 0,
            dirattr: 0,
            fileattr: 0,
            forkattr: 0,
        }
    }

    /// Creates an attribute set containing a single attribute.
    #[must_use]
    pub const fn from_attr(attr: impl Attribute) -> Self {
        let mut res = Self::new();
        res.insert(attr);
        res
    }

    /// Returns `true` if the set contains the specified attribute.
    #[must_use]
    pub const fn contains<A: Attribute>(&self, _attr: A) -> bool {
        let AttributeId { kind, bit } = A::ID;
        let flag = flag_from_bit(bit);
        match kind {
            AttrKind::Common => self.commonattr & flag == flag,
            AttrKind::Volume => self.volattr & flag == flag,
            AttrKind::Directory => self.dirattr & flag == flag,
            AttrKind::File => self.fileattr & flag == flag,
            AttrKind::CommonExtended => self.forkattr & flag == flag,
        }
    }

    /// Adds an attribute to the set.
    pub const fn insert<A: Attribute>(&mut self, _attr: A) {
        let AttributeId { kind, bit } = A::ID;
        let flag = flag_from_bit(bit);
        match kind {
            AttrKind::Common => self.commonattr |= flag,
            AttrKind::Volume => self.volattr |= flag,
            AttrKind::Directory => self.dirattr |= flag,
            AttrKind::File => self.fileattr |= flag,
            AttrKind::CommonExtended => self.forkattr |= flag,
        }
    }

    pub const fn remove<A: Attribute>(&mut self, _attr: A) {
        let AttributeId { kind, bit } = A::ID;
        let flag = flag_from_bit(bit);
        match kind {
            AttrKind::Common => self.commonattr &= !flag,
            AttrKind::Volume => self.volattr &= !flag,
            AttrKind::Directory => self.dirattr &= !flag,
            AttrKind::File => self.fileattr &= !flag,
            AttrKind::CommonExtended => self.forkattr &= !flag,
        }
    }

    /// Adds all attributes from another set to this set.
    pub const fn add_all(&mut self, other: Self) {
        self.commonattr |= other.commonattr;
        self.volattr |= other.volattr;
        self.dirattr |= other.dirattr;
        self.fileattr |= other.fileattr;
        self.commonattr |= other.commonattr;
        self.forkattr |= other.forkattr;
    }

    /// Removes all attributes from another set from this set.
    pub const fn remove_all(&mut self, other: Self) {
        self.commonattr &= !other.commonattr;
        self.volattr &= !other.volattr;
        self.dirattr &= !other.dirattr;
        self.fileattr &= !other.fileattr;
        self.forkattr &= !other.forkattr;
    }

    /// Keeps only attributes that are present in both this set and another set.
    pub const fn intersect_all(&mut self, other: Self) {
        self.commonattr &= other.commonattr;
        self.volattr &= other.volattr;
        self.dirattr &= other.dirattr;
        self.fileattr &= other.fileattr;
        self.forkattr &= other.forkattr;
    }

    pub(crate) fn from_libc(attr_list: libc::attribute_set_t) -> Self {
        Self {
            commonattr: attr_list.commonattr,
            volattr: attr_list.volattr,
            dirattr: attr_list.dirattr,
            fileattr: attr_list.fileattr,
            forkattr: attr_list.forkattr,
        }
    }

    pub(crate) fn to_libc(&self) -> libc::attrlist {
        libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: self.commonattr,
            volattr: self.volattr,
            dirattr: self.dirattr,
            fileattr: self.fileattr,
            forkattr: self.forkattr,
        }
    }
}

impl core::ops::BitOr<AttributeSet> for AttributeSet {
    type Output = AttributeSet;
    fn bitor(mut self, rhs: AttributeSet) -> Self::Output {
        self.add_all(rhs);
        self
    }
}

impl core::ops::BitOrAssign<AttributeSet> for AttributeSet {
    fn bitor_assign(&mut self, rhs: AttributeSet) {
        self.add_all(rhs);
    }
}

impl<A: Attribute> core::ops::BitOrAssign<A> for AttributeSet {
    fn bitor_assign(&mut self, rhs: A) {
        self.insert(rhs);
    }
}
