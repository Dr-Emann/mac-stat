//! The single description of every attribute the library supports.

pub(crate) mod attribute;
pub(crate) mod constants;
pub(crate) mod flags;
pub(crate) mod rows;
pub(crate) mod table;
pub(crate) mod types;
pub(crate) mod value;

#[cfg(test)]
mod tests;

use attribute::Attribute;
use zerocopy::IntoBytes;

/// Fails to compile unless the values of `A` can be converted to bytes, as setting them requires.
// @spec CAT-TYPE-003
const fn require_bytes<A: Attribute<Value: IntoBytes>>() {}

macro_rules! check_mark {
    (settable) => {};
    (bulk) => {};
    (volumes) => {};
}

// @spec CAT-TABLE-012, CAT-MARK-001, CAT-MARK-002, CAT-MARK-007, CAT-DEPR-001, CAT-DEPR-003
macro_rules! define_markers {
    ($($section:ident $variant:ident {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => {$value:ty} [$($mark:ident)*] $(data: $bound:ident)?;
        )*
    })*) => {
        $(
            #[doc = concat!("Attributes in the ", stringify!($section), " section.")]
            #[allow(non_camel_case_types)]
            pub mod $section {
                use $crate::catalogue::table::if_marked;

                $(
                    $(#[$meta])*
                    pub enum $name {}

                    // The library's own use of a deprecated attribute is not worth a warning.
                    #[allow(deprecated)]
                    const _: () = {
                        impl $crate::catalogue::attribute::sealed::Sealed for $name {}

                        impl $crate::Attribute for $name {
                            const NAME: &'static str = stringify!($name);
                            const SECTION: $crate::Section = $crate::Section::$variant;
                            const BIT: u32 = $crate::catalogue::constants::$constant;
                            $(const LARGEST_DATA: usize = $crate::catalogue::constants::$bound;)?
                            type Value = $value;
                        }
                        $(check_mark!($mark);)*
                        if_marked!(settable [$($mark)*] {
                            $crate::catalogue::require_bytes::<$name>();
                        } {});
                        if_marked!(bulk [$($mark)*] {
                            impl $crate::AllowedInBulk for $name {}
                        } {});
                        if_marked!(volumes [$($mark)*] {
                            impl $crate::AllowedForVolumes for $name {}
                        } {});
                    };
                )*
            }
        )*
    };
}

table::catalogue!(define_markers);
