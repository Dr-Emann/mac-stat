use super::attribute::{Attribute, Section};
use super::table;
use super::value::Value;

/// What an attribute's slot in the kernel's buffer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotKind {
    /// The attribute's value.
    Value,
    /// The position of the attribute's value.
    Reference,
}

/// Whether an attribute can be set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// The attribute can only be read.
    ReadOnly,
    /// The attribute can be read and set.
    Settable,
}

/// Whether a selection that describes volumes can request an attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InVolumes {
    /// The attribute can be requested for a volume.
    Allowed,
    /// The attribute must not be requested for a volume.
    Forbidden,
}

/// The facts about an attribute that decide its place in a buffer and which selections can request it.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    /// The attribute's name.
    pub name: &'static str,
    /// The bit that requests the attribute.
    pub bit: u32,
    /// The size of the attribute's slot, in bytes.
    pub size: usize,
    /// What the slot holds.
    pub slot_kind: SlotKind,
    /// The largest size of the data that a reference in the slot leads to, in bytes.
    pub largest_data: usize,
    /// Whether the attribute can be set.
    pub access: Access,
    /// Whether a selection that describes volumes can request the attribute.
    pub in_volumes: InVolumes,
}

const fn row<A: Attribute>(access: Access, in_volumes: InVolumes) -> Row {
    Row {
        name: A::NAME,
        bit: A::BIT,
        size: size_of::<<A::Value as Value>::Stored>(),
        slot_kind: <A::Value as Value>::SLOT_KIND,
        largest_data: <A::Value as Value>::LARGEST_DATA,
        access,
        in_volumes,
    }
}

macro_rules! access {
    (settable $($mark:ident)*) => {
        Access::Settable
    };
    ($($mark:ident)*) => {
        Access::ReadOnly
    };
}

macro_rules! in_volumes {
    (volumes $($mark:ident)*) => {
        InVolumes::Allowed
    };
    ($other:ident $($mark:ident)*) => {
        in_volumes!($($mark)*)
    };
    () => {
        InVolumes::Forbidden
    };
}

macro_rules! define_rows {
    ({} $($section:ident {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => $value:tt [$($mark:ident)*];
        )*
    })*) => {
        /// Returns the attributes of a section in the order the kernel packs them.
        // @spec CAT-TABLE-011, CAT-TABLE-012, CAT-TABLE-013
        #[allow(deprecated)]
        pub const fn rows(section: Section) -> &'static [Row] {
            match section {
                $(super::section!($section) => const {
                    &[$(row::<crate::$section::$name>(
                        access!($($mark)*),
                        in_volumes!($($mark)*),
                    )),*]
                },)*
            }
        }
    };
}

table::catalogue!(define_rows! {});
