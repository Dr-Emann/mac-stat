//! The slots of each section, with zero-sized fields for attributes without slots.

// These appear in the hidden items of public traits, and other crates must not implement them.
#![allow(unnameable_types)]

use std::mem::offset_of;
use std::panic::{RefUnwindSafe, UnwindSafe};

use zerocopy::{FromBytes, Immutable, KnownLayout, Unalign, Unaligned};

use super::selection::{Selection, SelectionKind, sealed};
use crate::Attribute;
use crate::catalogue::table;
use crate::catalogue::types::AttributeSet;
use crate::catalogue::value::Value;

/// What a field needs for views to be shared between threads whatever their selection.
// @spec META-GET-015
#[allow(
    unreachable_pub,
    reason = "Rust 1.93 overlooks the bound on SelectionKind::Error"
)]
pub trait Shareable: Send + Sync + UnwindSafe + RefUnwindSafe {}

impl<T: Send + Sync + UnwindSafe + RefUnwindSafe> Shareable for T {}

/// Whether a field occupies space.
#[allow(
    unreachable_pub,
    reason = "Rust 1.93 overlooks the bound on SelectionKind::Error"
)]
pub trait FieldStorage {
    /// Reserves a slot if either field needs storage.
    type Or<Other: FieldStorage>: FieldStorage;

    /// The type of the attribute's field: one element for a slot, zero otherwise.
    type Field<T: FromBytes + KnownLayout + Immutable + Shareable>: AsRef<[Unalign<T>]>
        + FromBytes
        + KnownLayout
        + Immutable
        + Unaligned
        + Shareable;
}

pub enum WithStorage {}
pub enum NoStorage {}

impl FieldStorage for WithStorage {
    type Or<Other: FieldStorage> = WithStorage;
    type Field<T: FromBytes + KnownLayout + Immutable + Shareable> = [Unalign<T>; 1];
}

impl FieldStorage for NoStorage {
    type Or<Other: FieldStorage> = Other;
    type Field<T: FromBytes + KnownLayout + Immutable + Shareable> = [Unalign<T>; 0];
}

type AttributesWithSlots<S> =
    <<S as Selection>::Kind as SelectionKind>::AttributesWithSlots<<S as Selection>::Attributes>;
pub(super) type Stored<A> = <<A as Attribute>::Value as Value>::Stored;
type Field<P, T> = <P as FieldStorage>::Field<T>;

const fn slot_bit<A: Attribute, P: FieldStorage>() -> u32
where
    Stored<A>: Shareable,
{
    assert!(size_of::<Stored<A>>() != 0);
    if size_of::<Field<P, Stored<A>>>() == 0 {
        0
    } else {
        A::BIT
    }
}

/// Returns the largest size of the data of `A`, in whole slots.
const fn longest_data<A: Attribute>() -> usize {
    A::LARGEST_DATA.next_multiple_of(4)
}

/// The slots of the section that `A` belongs to.
pub(crate) trait Holds<A: Attribute> {
    /// The position of the attribute's slot within the section.
    const OFFSET: usize;

    /// Returns the contents of the attribute's slot, or [`None`] if it has no slot.
    fn stored(&self) -> Option<Stored<A>>;
}

/// Prepending an attribute changes only the list for its own section.
macro_rules! implement_lists {
    ([$($before:ident)*]) => {};
    ([$($before:ident)*] $section:ident $names:tt $($after:ident $rows:tt)*) => {
        implement_lists!(@section $section $names [$($before)* $($after)*]);
        implement_lists!([$($before)* $section] $($after $rows)*);
    };
    (@section $section:ident { $($name:ident)* } $others:tt) => {
        $(implement_lists!(@attribute $section $name $others);)*
    };
    (@attribute $section:ident $name:ident [$($other:ident)*]) => {
        #[allow(deprecated)]
        impl<Rest: AttributeList> AttributeList for (crate::$section::$name, Rest) {
            const SET: AttributeSet = Rest::SET.with::<crate::$section::$name>();
            type $section = (crate::$section::$name, Rest::$section);
            $(type $other = Rest::$other;)*
        }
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
            type $added = WithStorage;
            $(type $after = Rest::$after;)*
        }
        implement_has!([$($before)* $added] $($after)*);
    };
}

// @spec META-DECL-002, META-LAYOUT-003, META-LAYOUT-004, META-LAYOUT-007, META-LAYOUT-008
macro_rules! define_slots {
    (@storage common access_mask $list:ty) => {
        <<$list as Has>::access_mask as FieldStorage>::Or<<$list as Has>::finder_info>
    };
    (@storage $section:ident $name:ident $list:ty) => {
        <$list as Has>::$name
    };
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
    ($($section:ident $variant:ident {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => $value:tt $marks:tt $(data: $bound:ident)?;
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

                /// Which of the section's attributes occur in the list.
                #[allow(unreachable_pub, reason = "Rust 1.93 overlooks the bound on AttributeList")]
                pub trait Has {
                    $(type $name: FieldStorage;)*
                }

                impl Has for () {
                    $(type $name = NoStorage;)*
                }

                implement_has!([] $($name)*);

                type SectionList<S> = <AttributesWithSlots<S> as AttributeList>::$section;

                /// The section's slots, in the order the kernel packs them.
                #[derive(FromBytes, KnownLayout, Immutable, Unaligned)]
                #[repr(C)]
                pub(crate) struct Slots<S: Selection> {
                    $($name: Field<define_slots!(@storage $section $name SectionList<S>), Stored<attributes::$name>>,)*
                }

                impl<S: Selection> Slots<S> {
                    /// The bits of the attributes that have a slot.
                    pub(crate) const SLOT_MASK: u32 = 0 $(
                        | slot_bit::<attributes::$name, define_slots!(@storage $section $name SectionList<S>)>()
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

table::catalogue!(define_slots);
