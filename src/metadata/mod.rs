//! Typed access to records the kernel writes.

// @spec META-CHECK-009
#![deny(unsafe_code)]

pub(crate) mod check;
pub(crate) mod layout;
pub(crate) mod selection;
pub(crate) mod slots;
pub(crate) mod views;

#[cfg(test)]
#[allow(unsafe_code)]
mod tests;

use std::fmt::{self, Debug};

use zerocopy::{FromBytes, Immutable, KnownLayout, Unalign, Unaligned};

use crate::catalogue::constants::ATTR_CMN_ERROR;
use crate::catalogue::rows::SlotContents;
use crate::catalogue::table;
use crate::catalogue::types::AttributeSet;
use crate::catalogue::value::Value;
use crate::types::ObjectType;
use crate::{Attribute, common};
use layout::{ErrorField, selected};
use selection::{DescribesObjects, DescribesVolumes, Selection, Selects};
use slots::{Holds, Stored};
use views::{Directory, Extended, File, SectionView, Volume};

/// A kernel record whose header holds the present set after the report is checked.
#[derive(FromBytes, KnownLayout, Immutable)]
#[repr(C)]
struct Record<S: Selection> {
    length: Unalign<u32>,
    present_attributes: Unalign<AttributeSet>,
    error: ErrorField<S>,
    common: slots::common::Slots<S>,
    /// The slots of the other sections, then variable-length data.
    tail_after_common: [u8],
}

impl<S: Selection> Record<S> {
    #[inline]
    fn common_slot<A: Attribute>(&self) -> Option<Stored<A>>
    where
        slots::common::Slots<S>: Holds<A>,
    {
        if !self.present_attributes.get().contains::<A>() {
            return None;
        }
        self.common.stored()
    }

    #[inline]
    fn object_type(&self) -> Option<ObjectType> {
        self.common_slot::<common::object_type>()
    }
}

/// The attributes of a file, directory, or volume, as returned by the system.
///
/// `S` is a type declared with [`selection!`](crate::selection!), and there is an accessor for each
/// attribute it includes.
/// An accessor returns [`None`] if the value is missing or cannot be decoded.
///
/// This borrows one record in the read buffer, and copying it is cheap.
// @spec META-GET-006
pub struct Metadata<'a, S: Selection> {
    record: &'a Record<S>,
    /// Relative to the end of the common section.
    slots_end: usize,
}

impl<S: Selection> Clone for Metadata<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Selection> Copy for Metadata<'_, S> {}

impl<'a, S: Selection> Metadata<'a, S> {
    /// Returns the attributes that apply only to directories.
    ///
    /// Returns [`None`] if the object is not a directory or its type is unavailable.
    // @spec META-VIEW-001, META-VIEW-004, META-VIEW-005
    #[inline]
    pub fn directory(self) -> Option<Directory<'a, S>>
    where
        S: DescribesObjects,
    {
        self.find_directory()
    }

    /// Returns the attributes that apply to objects other than directories.
    ///
    /// Returns [`None`] if the object is a directory or its type is unavailable.
    // @spec META-VIEW-002, META-VIEW-004, META-VIEW-005
    #[inline]
    pub fn file(self) -> Option<File<'a, S>>
    where
        S: DescribesObjects,
    {
        self.find_file()
    }

    /// Returns the object's extended attributes.
    // @spec META-VIEW-003, META-VIEW-004, META-VIEW-005
    #[inline]
    pub fn extended(self) -> Extended<'a, S>
    where
        S: DescribesObjects,
    {
        self.find_extended()
    }

    /// Returns the attributes of the volume.
    // @spec META-VIEW-003, META-VIEW-005
    #[inline]
    pub fn volume(self) -> Volume<'a, S>
    where
        S: DescribesVolumes,
    {
        self.find_volume()
    }

    #[inline]
    fn find_directory(self) -> Option<Directory<'a, S>> {
        if self.record.object_type()? != ObjectType::VDIR {
            return None;
        }
        let (slots, _) =
            slots::directory::Slots::<S>::ref_from_prefix(&self.record.tail_after_common).ok()?;
        Some(Directory(SectionView::new(
            self.record.present_attributes.get().directory,
            slots,
        )))
    }

    #[inline]
    fn find_file(self) -> Option<File<'a, S>> {
        if self.record.object_type()? == ObjectType::VDIR {
            return None;
        }
        let (slots, _) =
            slots::file::Slots::<S>::ref_from_prefix(&self.record.tail_after_common).ok()?;
        Some(File(SectionView::new(
            self.record.present_attributes.get().file,
            slots,
        )))
    }

    #[inline]
    fn find_extended(self) -> Extended<'a, S> {
        Extended {
            section: self.section_with_data(self.record.present_attributes.get().extended),
        }
    }

    #[inline]
    fn find_volume(self) -> Volume<'a, S> {
        Volume {
            section: self.section_with_data(self.record.present_attributes.get().volume),
        }
    }

    /// Only the final section is followed directly by the record's variable-length data.
    #[inline]
    fn section_with_data<T>(self, present: u32) -> Option<(SectionView<'a, T>, &'a [u8])>
    where
        T: FromBytes + KnownLayout + Immutable + Unaligned,
    {
        let start = self.slots_end.checked_sub(size_of::<T>())?;
        let bytes = self.record.tail_after_common.get(start..)?;
        let (slots, data) = T::ref_from_prefix(bytes).ok()?;
        Some((SectionView::new(present, slots), data))
    }

    /// Decodes the slot of `A` as a `V`.
    // @spec META-GET-001, META-GET-002, META-GET-004, META-GET-007, META-GET-010, META-GET-012
    #[inline]
    fn common_attribute<A, V>(self) -> Option<V::Output<'a>>
    where
        A: Attribute,
        slots::common::Slots<S>: Holds<A>,
        V: Value<Stored = Stored<A>> + ?Sized,
    {
        let Self { record, slots_end } = self;
        let stored = record.common_slot::<A>()?;
        let slot = const { slot_from_end::<A, slots::common::Slots<S>>() };
        let data = variable_data::<A>(&record.tail_after_common, slots_end)?;
        V::decode(stored, slot - slots_end.cast_signed(), data)
    }
}

/// Returns the position of the slot of `A` relative to the end of its section.
const fn slot_from_end<A: Attribute, T: Holds<A>>() -> isize {
    T::OFFSET.cast_signed() - size_of::<T>().cast_signed()
}

/// Returns the part of `bytes` that an attribute's reference may point into, which is empty for an
/// attribute that has no reference, so that reading a plain value costs nothing extra.
#[inline]
fn variable_data<A: Attribute>(bytes: &[u8], slots_end: usize) -> Option<&[u8]> {
    match <A::Value as Value>::SLOT_CONTENTS {
        SlotContents::Value => Some(&[]),
        SlotContents::Reference => bytes.get(slots_end..),
    }
}

/// Returns the error code in the record for a directory entry.
// @spec META-GET-008
pub(crate) fn error_code<S: DescribesObjects>(metadata: Metadata<'_, S>) -> Option<u32> {
    if metadata.record.present_attributes.get().common & ATTR_CMN_ERROR == 0 {
        return None;
    }
    metadata.record.error.as_ref().first().map(Unalign::get)
}

// @spec META-DEBUG-001, META-DEBUG-002, META-DEBUG-004
impl<S: Selection> Debug for Metadata<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output = f.debug_struct(S::NAME);
        self.debug_attributes(&mut output);
        let AttributeSet {
            common: _,
            volume,
            directory,
            file,
            extended,
        } = selected::<S>();
        if directory != 0 {
            output.field("directory", &self.find_directory());
        }
        if file != 0 {
            output.field("file", &self.find_file());
        }
        if extended != 0 {
            output.field("extended", &self.find_extended());
        }
        if volume != 0 {
            output.field("volume", &self.find_volume());
        }
        output.finish()
    }
}

/// Expands to the type an accessor returns for a value type, so that documentation shows the type
/// itself rather than an expression for it.
// @spec META-GET-009
macro_rules! output_type {
    ($a:lifetime {::core::ffi::CStr}) => {
        &$a::core::ffi::CStr
    };
    ($a:lifetime {[u8]}) => {
        &$a[u8]
    };
    ($a:lifetime {$value:ty}) => {
        $value
    };
}

// A hand-written Selects implementation can claim an attribute absent from the list.
const fn require_selected<S: Selection, A: Attribute>() {
    assert!(
        selected::<S>().contains::<A>(),
        "the selection does not include this attribute",
    );
}

/// Expands to the accessor for the bytes of a string, or to nothing for any other value.
// @spec CAT-TABLE-015, META-GET-005, META-GET-011, META-GET-013, META-GET-014
macro_rules! bytes_accessor {
    ({$($meta:tt)*} $a:lifetime $S:ident $section:ident $name:ident / $bytes:ident
        {::core::ffi::CStr}
    ) => {
        $($meta)*
        ///
        /// Returns the bytes exactly as the system wrote them, including the terminating NUL.
        /// The library does not check that the NUL is there, or that it is the only one.
        #[doc = concat!(
            "This makes it faster than [`", stringify!($name), "`](Self::", stringify!($name),
            "), which searches the whole string.",
        )]
        #[inline]
        pub fn $bytes(self) -> Option<&$a [u8]>
        where
            $S: Selects<crate::$section::$name>,
        {
            const { require_selected::<$S, crate::$section::$name>() };
            define_accessors!(@read self, $section::$name, [u8])
        }
    };
    ({$($meta:tt)*} $a:lifetime $S:ident $section:ident $name:ident {::core::ffi::CStr}) => {
        compile_error!(concat!("`", stringify!($name), "` needs a name for its bytes accessor"));
    };
    ({$($meta:tt)*} $a:lifetime $S:ident $section:ident $name:ident $value:tt) => {};
}

use self::Metadata as Common;

// @spec META-GET-003, META-GET-005, META-DEBUG-003
macro_rules! define_accessors {
    (@read $this:ident, common::$name:ident, $value:ty) => {
        $this.common_attribute::<crate::common::$name, $value>()
    };
    (@read $this:ident, directory::$name:ident, $value:ty) => {
        $this.0.attribute::<crate::directory::$name, $value>(&[])
    };
    (@read $this:ident, file::$name:ident, $value:ty) => {
        $this.0.attribute::<crate::file::$name, $value>(&[])
    };
    (@read $this:ident, $section:ident::$name:ident, $value:ty) => {
        $this.section.and_then(|(section, data)| {
            section.attribute::<crate::$section::$name, $value>(data)
        })
    };
    ($($section:ident $view:ident {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => {$($value:tt)+} $marks:tt $(data: $bound:ident)?;
        )*
    })*) => {
        $(
            #[allow(deprecated)]
            impl<'a, S: Selection> $view<'a, S> {
                $(
                    $(#[$meta])*
                    #[inline]
                    pub fn $name(self) -> Option<output_type!('a {$($value)+})>
                    where
                        S: Selects<crate::$section::$name>,
                    {
                        const { require_selected::<S, crate::$section::$name>() };
                        define_accessors!(@read self, $section::$name, $($value)+)
                    }

                    bytes_accessor!({$(#[$meta])*} 'a S $section $name $(/ $bytes)? {$($value)+});
                )*

                fn debug_attributes(self, output: &mut fmt::DebugStruct<'_, '_>) {
                    $(
                        if const { selected::<S>().contains::<crate::$section::$name>() } {
                            output.field(
                                stringify!($name),
                                &define_accessors!(@read self, $section::$name, $($value)+),
                            );
                        }
                    )*
                }
            }
        )*
    };
}

table::catalogue!(define_accessors);
