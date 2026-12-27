//! The slots of each section, as structs whose fields are empty for attributes that are not
//! requested.

// These appear in the hidden items of public traits, and other crates must not implement them.
#![allow(unnameable_types)]

use std::mem::offset_of;

use zerocopy::{FromBytes, Immutable, KnownLayout, Unalign, Unaligned};

use super::selection::{Selection, SelectionKind, sealed};
use crate::Attribute;
use crate::catalogue::table;
use crate::catalogue::types::AttributeSet;
use crate::catalogue::value::Value;

/// Whether an attribute is requested.
#[allow(
    unreachable_pub,
    reason = "Rust 1.93 overlooks the bound on SelectionKind::Error"
)]
pub trait Presence {
    /// The type of the attribute's field: an array of one `T` if it is requested, and of none if not.
    type Field<T: FromBytes + KnownLayout + Immutable>: AsRef<[Unalign<T>]>
        + FromBytes
        + KnownLayout
        + Immutable
        + Unaligned;
}

pub enum Present {}
pub enum Absent {}

impl Presence for Present {
    type Field<T: FromBytes + KnownLayout + Immutable> = [Unalign<T>; 1];
}

impl Presence for Absent {
    type Field<T: FromBytes + KnownLayout + Immutable> = [Unalign<T>; 0];
}

type Requested<S> =
    <<S as Selection>::Kind as SelectionKind>::Requested<<S as Selection>::Attributes>;
type Stored<A> = <<A as Attribute>::Value as Value>::Stored;
type Field<P, T> = <P as Presence>::Field<T>;

const fn requested_bit<A: Attribute, P: Presence>() -> u32 {
    assert!(size_of::<Stored<A>>() != 0);
    if size_of::<Field<P, Stored<A>>>() == 0 {
        0
    } else {
        A::BIT
    }
}

/// Returns the largest size of the data of `A`, in whole slots.
const fn longest_data<A: Attribute>() -> usize {
    <A::Value as Value>::LARGEST_DATA.next_multiple_of(4)
}

/// The slots of the section that `A` belongs to.
pub(crate) trait Holds<A: Attribute> {
    /// The position of the attribute's slot within the section.
    const OFFSET: usize;

    /// Returns the contents of the attribute's slot, or [`None`] if the attribute is not requested.
    fn stored(&self) -> Option<Stored<A>>;
}

/// Prepending an attribute changes only the list for its own section.
macro_rules! implement_lists {
    ([$($before:ident)*]) => {};
    ([$($before:ident)*] $section:ident { $($name:ident)* } $($after:ident $rows:tt)*) => {
        #[allow(deprecated)]
        const _: () = {
            macro_rules! other_sections {
                () => {
                    $(type $before = Rest::$before;)*
                    $(type $after = Rest::$after;)*
                };
            }

            $(
                impl<Rest: AttributeList> AttributeList for (crate::$section::$name, Rest) {
                    const SET: AttributeSet = Rest::SET.with::<crate::$section::$name>();
                    type $section = (crate::$section::$name, Rest::$section);
                    other_sections!();
                }
            )*
        };
        implement_lists!([$($before)* $section] $($after $rows)*);
    };
}

/// Implements `Has` for `(A, Rest)`, where `A` is each attribute of a section in turn.
///
/// An associated type can only be set by name, so each implementation lists the whole section.
macro_rules! implement_has {
    ([$($before:ident)*]) => {};
    ([$($before:ident)*] $added:ident $($after:ident)*) => {
        impl<Rest: Has> Has for (attributes::$added, Rest) {
            $(type $before = Rest::$before;)*
            type $added = Present;
            $(type $after = Rest::$after;)*
        }
        implement_has!([$($before)* $added] $($after)*);
    };
}

// @spec META-DECL-002, META-LAYOUT-003, META-LAYOUT-004, META-LAYOUT-007, META-LAYOUT-008
macro_rules! define_slots {
    (@data directory $names:tt) => {};
    (@data file $names:tt) => {};
    (@data $section:ident { $($name:ident)* }) => {
        /// Room for the longest data that the section's references can lead to.
        #[repr(C)]
        pub(crate) struct LongestData<S: Selection> {
            $($name: Field<
                <SectionList<S> as Has>::$name,
                [u8; longest_data::<attributes::$name>()],
            >,)*
        }
    };
    ({} $($section:ident {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => $value:tt [$($mark:ident)*];
        )*
    })*) => {
        /// A list of attributes as nested pairs ending in `()`.
        // @spec META-SOUND-007
        #[allow(non_camel_case_types)]
        pub trait AttributeList: sealed::Sealed {
            /// The attributes in the list.
            const SET: AttributeSet;
            $(
                #[doc = concat!("The attributes in this list from the `", stringify!($section), "` section.")]
                type $section: $section::Has;
            )*
        }

        impl AttributeList for () {
            const SET: AttributeSet = AttributeSet::EMPTY;
            $(type $section = ();)*
        }

        implement_lists!([] $($section { $($name)* })*);

        $(
            #[allow(non_camel_case_types, deprecated)]
            pub(crate) mod $section {
                use super::*;
                use crate::$section as attributes;

                /// Which of the section's attributes are requested.
                #[allow(unreachable_pub, reason = "Rust 1.93 overlooks the bound on AttributeList")]
                pub trait Has {
                    $(type $name: Presence;)*
                }

                impl Has for () {
                    $(type $name = Absent;)*
                }

                implement_has!([] $($name)*);

                type SectionList<S> = <Requested<S> as AttributeList>::$section;

                /// The section's slots, in the order the kernel packs them.
                #[derive(FromBytes, KnownLayout, Immutable, Unaligned)]
                #[repr(C)]
                pub(crate) struct Slots<S: Selection> {
                    $($name: Field<<SectionList<S> as Has>::$name, Stored<attributes::$name>>,)*
                }

                impl<S: Selection> Slots<S> {
                    /// The bits of the attributes that have a slot.
                    pub(crate) const REQUESTED: u32 = 0 $(
                        | requested_bit::<attributes::$name, <SectionList<S> as Has>::$name>()
                    )*;
                }

                define_slots!(@data $section { $($name)* });

                $(
                    impl<S: Selection> Holds<attributes::$name> for Slots<S> {
                        const OFFSET: usize = offset_of!(Self, $name);

                        #[inline]
                        fn stored(&self) -> Option<Stored<attributes::$name>> {
                            self.$name.as_ref().first().map(Unalign::get)
                        }
                    }
                )*
            }
        )*
    };
}

table::catalogue!(define_slots! {});
