use std::fmt::{self, Debug};

use super::selection::Selection;
use super::slot_from_end;
use super::slots::{Holds, directory, extended, file, volume};
use crate::catalogue::rows::{Row, SlotContents, rows};
use crate::catalogue::value::Value;
use crate::{Attribute, Section};

// `SectionView` does not carry variable-length data for an attribute reference to point into.
// @spec META-VIEW-007
const _: () = {
    assert!(holds_only_values(rows(Section::Directory)));
    assert!(holds_only_values(rows(Section::File)));
};

const fn holds_only_values(rows: &[Row]) -> bool {
    let mut index = 0;
    while index < rows.len() {
        match rows[index].slot_contents {
            SlotContents::Value => {}
            SlotContents::Reference => return false,
        }
        index += 1;
    }
    true
}

/// A section's slots and present mask.
pub(super) struct SectionView<'a, T> {
    present: u32,
    slots: &'a T,
}

impl<T> Clone for SectionView<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for SectionView<'_, T> {}

impl<'a, T> SectionView<'a, T> {
    #[inline]
    pub(super) fn new(present: u32, slots: &'a T) -> Self {
        Self { present, slots }
    }

    // @spec META-GET-001, META-GET-010
    #[inline]
    fn attribute<A, V>(self) -> Option<V::Output<'a>>
    where
        A: Attribute,
        T: Holds<A>,
        V: Value<Stored = <A::Value as Value>::Stored> + ?Sized,
    {
        self.attribute_in::<A, V>(&[])
    }

    /// Decodes the slot of `A` as a `V`, whose data is in the bytes that follow the section.
    #[inline]
    fn attribute_in<A, V>(self, data: &'a [u8]) -> Option<V::Output<'a>>
    where
        A: Attribute,
        T: Holds<A>,
        V: Value<Stored = <A::Value as Value>::Stored> + ?Sized,
    {
        let Self { present, slots } = self;
        if present & A::BIT == 0 {
            return None;
        }
        V::decode(slots.stored()?, const { slot_from_end::<A, T>() }, data)
    }
}

/// The last section of an entry, and the variable-length data after it.
pub(super) struct View<'a, T> {
    /// [`None`] only for an entry the kernel could not read.
    section: Option<SectionView<'a, T>>,
    data: &'a [u8],
}

impl<T> Clone for View<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for View<'_, T> {}

impl<'a, T> View<'a, T> {
    #[inline]
    pub(super) fn new(section: Option<SectionView<'a, T>>, data: &'a [u8]) -> Self {
        Self { section, data }
    }

    // @spec META-GET-001, META-GET-002, META-GET-004, META-GET-012
    #[inline]
    fn attribute<A, V>(self) -> Option<V::Output<'a>>
    where
        A: Attribute,
        T: Holds<A>,
        V: Value<Stored = <A::Value as Value>::Stored> + ?Sized,
    {
        let Self { section, data } = self;
        section?.attribute_in::<A, V>(data)
    }
}

macro_rules! views {
    ($($(#[$meta:meta])* $name:ident<$a:lifetime, $S:ident>($contents:ident<$slots:ty>);)*) => {
        $(
            $(#[$meta])*
            ///
            /// An accessor returns [`None`] if the value is missing or cannot be decoded.
            // @spec META-GET-006
            pub struct $name<$a, $S: Selection>(pub(super) $contents<$a, $slots>);

            impl<S: Selection> Clone for $name<'_, S> {
                fn clone(&self) -> Self {
                    *self
                }
            }

            impl<S: Selection> Copy for $name<'_, S> {}

            impl<'a, S: Selection> $name<'a, S> {
                #[inline]
                pub(super) fn attribute<A, V>(self) -> Option<V::Output<'a>>
                where
                    A: Attribute,
                    $slots: Holds<A>,
                    V: Value<Stored = <A::Value as Value>::Stored> + ?Sized,
                {
                    self.0.attribute::<A, V>()
                }
            }

            // @spec META-DEBUG-003
            impl<S: Selection> Debug for $name<'_, S> {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    let mut output = f.debug_struct(stringify!($name));
                    self.debug_attributes(&mut output);
                    output.finish()
                }
            }
        )*
    };
}

views! {
    /// The attributes of a directory that other objects do not have.
    Directory<'a, S>(SectionView<directory::Slots<S>>);
    /// The attributes of anything other than a directory.
    File<'a, S>(SectionView<file::Slots<S>>);
    /// The extended attributes of an object.
    Extended<'a, S>(View<extended::Slots<S>>);
    /// The attributes of a mounted volume.
    Volume<'a, S>(View<volume::Slots<S>>);
}
