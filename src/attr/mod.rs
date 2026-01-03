pub mod common;

mod sealed {
    use super::AttributeId;

    pub trait ParsableAttribute {
        type Output<'a>;
        const ID: AttributeId;

        fn parse_prefix<'a>(input: &mut &'a [u8]) -> Option<Self::Output<'a>>;
    }
}

pub trait Attribute: sealed::ParsableAttribute {}

macro_rules! impl_attributes {
    (
        $(
            $(#[$($attrss:tt)*])*
            pub struct $name:ident($parse_fn:expr => $output_ty:ty) = $id:expr;
        )*
    ) => {
        $(
        $(#[$($attrss)*])*
        pub struct $name;

        impl $crate::attr::sealed::ParsableAttribute for $name {
            type Output<'a> = $output_ty;
            const ID: $crate::attr::AttributeId = $id;

            fn parse_prefix<'a>(input: &mut &'a [u8]) -> Option<Self::Output<'a>> {
                ($parse_fn)(input)
            }
        }
        impl $crate::attr::Attribute for $name {}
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
pub struct AttributeId {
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
    pub const EMPTY: Self = Self {
        commonattr: 0,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };

    /// Adds an attribute to the set.
    pub const fn insert(&mut self, attr: AttributeId) {
        let AttributeId { kind, bit } = attr;
        let flag = flag_from_bit(bit);
        match kind {
            AttrKind::Common => self.commonattr |= flag,
            AttrKind::Volume => self.volattr |= flag,
            AttrKind::Directory => self.dirattr |= flag,
            AttrKind::File => self.fileattr |= flag,
            AttrKind::CommonExtended => self.forkattr |= flag,
        }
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

const _: () = assert!(libc::attrgroup_t::BITS == 32);

const fn build_names_map(all: &[(AttributeId, &'static str)]) -> [&'static str; 32] {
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
        let (AttributeId { kind, bit }, name) = all[i];
        assert!(kind as u8 == expected_kind as u8);
        assert!(bit.is_power_of_two());
        result[bit.trailing_zeros() as usize] = name;
        i += 1;
    }

    result
}
