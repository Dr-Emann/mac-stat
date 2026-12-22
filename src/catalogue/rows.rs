use super::attribute::{Attribute, Section};
use super::table;
use super::value::Value;

/// What an attribute's slot in the kernel's buffer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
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

/// The facts about an attribute that decide its place in a buffer.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    /// The attribute's name.
    pub name: &'static str,
    /// The bit that requests the attribute.
    pub bit: u32,
    /// The size of the attribute's slot, in bytes.
    pub size: usize,
    /// What the slot holds.
    pub slot: Slot,
    /// The largest size of the data that a reference in the slot leads to, in bytes.
    pub largest_data: usize,
    /// Whether the attribute can be set.
    pub access: Access,
}

const fn row<A: Attribute>(access: Access) -> Row {
    Row {
        name: A::NAME,
        bit: A::BIT,
        size: size_of::<<A::Value as Value>::Stored>(),
        slot: <A::Value as Value>::SLOT,
        largest_data: <A::Value as Value>::LARGEST_DATA,
        access,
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

macro_rules! define_rows {
    ({} $($section:ident {
        $($(#[$meta:meta])* $name:ident: $constant:ident => $value:tt [$($mark:ident)*];)*
    })*) => {
        /// Returns the attributes of a section in the order the kernel packs them.
        // @spec CAT-TABLE-011, CAT-TABLE-012
        #[allow(deprecated)]
        pub const fn rows(section: Section) -> &'static [Row] {
            match section {
                $(super::section!($section) => const {
                    &[$(row::<crate::$section::$name>(access!($($mark)*))),*]
                },)*
            }
        }
    };
}

table::catalogue!(define_rows! {});
