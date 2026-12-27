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

macro_rules! value_type {
    ({$value:ty}) => {
        $value
    };
}

macro_rules! mark {
    (settable $name:ident) => {
        const _: () = $crate::catalogue::require_bytes::<$name>();
    };
    (bulk $name:ident) => {
        impl $crate::AllowedInBulk for $name {}
    };
    (volumes $name:ident) => {
        impl $crate::AllowedForVolumes for $name {}
    };
}

macro_rules! marks {
    ($name:ident [$($mark:ident)*]) => {
        $(mark!($mark $name);)*
    };
}

/// Expands to the first group of tokens if `settable` is among a row's marks, and to the second if
/// it is not.
// @spec CAT-TABLE-016
macro_rules! if_settable {
    ([settable $($mark:ident)*] { $($settable:tt)* } { $($read_only:tt)* }) => {
        $($settable)*
    };
    ([$other:ident $($mark:ident)*] $settable:tt $read_only:tt) => {
        $crate::catalogue::if_settable! { [$($mark)*] $settable $read_only }
    };
    ([] { $($settable:tt)* } { $($read_only:tt)* }) => {
        $($read_only)*
    };
}
pub(crate) use if_settable;

macro_rules! section {
    (common) => {
        $crate::Section::Common
    };
    (directory) => {
        $crate::Section::Directory
    };
    (file) => {
        $crate::Section::File
    };
    (extended) => {
        $crate::Section::Extended
    };
    (volume) => {
        $crate::Section::Volume
    };
}
use section;
pub(crate) use value_type;

// @spec CAT-TABLE-012, CAT-MARK-001, CAT-MARK-002, CAT-MARK-007, CAT-DEPR-001, CAT-DEPR-003
macro_rules! define_markers {
    ({} $($section:ident {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => $value:tt [$($mark:ident)*] $(data: $bound:ident)?;
        )*
    })*) => {
        $(
            #[doc = concat!("Attributes in the ", stringify!($section), " section.")]
            #[allow(non_camel_case_types)]
            pub mod $section {
                $(
                    $(#[$meta])*
                    pub enum $name {}

                    // The library's own use of a deprecated attribute is not worth a warning.
                    #[allow(deprecated)]
                    const _: () = {
                        impl $crate::catalogue::attribute::sealed::Sealed for $name {}

                        impl $crate::Attribute for $name {
                            const NAME: &'static str = stringify!($name);
                            const SECTION: $crate::Section = section!($section);
                            const BIT: u32 = $crate::catalogue::constants::$constant;
                            $(const LARGEST_DATA: usize = $crate::catalogue::constants::$bound;)?
                            type Value = value_type!($value);
                        }
                        marks!($name [$($mark)*]);
                    };
                )*
            }
        )*
    };
}

table::catalogue!(define_markers! {});
