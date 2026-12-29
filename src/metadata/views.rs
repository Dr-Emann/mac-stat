use std::fmt::{self, Debug};

use super::selection::Selection;
use super::slot_from_end;
use super::slots::{Holds, Stored, directory, extended, file, volume};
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

/// A section's slots and reported mask.
pub(super) struct SectionView<'a, T> {
    reported: u32,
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
    pub(super) fn new(reported: u32, slots: &'a T) -> Self {
        Self { reported, slots }
    }

    // @spec META-GET-001, META-GET-002, META-GET-004, META-GET-010, META-GET-012
    #[inline]
    pub(super) fn attribute<A, V>(self, data: &'a [u8]) -> Option<V::Output<'a>>
    where
        A: Attribute,
        T: Holds<A>,
        V: Value<Stored = Stored<A>> + ?Sized,
    {
        let Self { reported, slots } = self;
        if reported & A::BIT == 0 {
            return None;
        }
        V::decode(slots.stored()?, const { slot_from_end::<A, T>() }, data)
    }
}

/// The attributes of a directory that other objects do not have.
///
/// An accessor returns [`None`] if the value is missing or cannot be decoded.
// @spec META-GET-006
pub struct Directory<'a, S: Selection>(pub(super) SectionView<'a, directory::Slots<S>>);

impl<S: Selection> Clone for Directory<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Selection> Copy for Directory<'_, S> {}

// @spec META-DEBUG-003
impl<S: Selection> Debug for Directory<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output = f.debug_struct("Directory");
        self.debug_attributes(&mut output);
        output.finish()
    }
}

/// The attributes of anything other than a directory.
///
/// An accessor returns [`None`] if the value is missing or cannot be decoded.
// @spec META-GET-006
pub struct File<'a, S: Selection>(pub(super) SectionView<'a, file::Slots<S>>);

impl<S: Selection> Clone for File<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Selection> Copy for File<'_, S> {}

// @spec META-DEBUG-003
impl<S: Selection> Debug for File<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output = f.debug_struct("File");
        self.debug_attributes(&mut output);
        output.finish()
    }
}

/// The extended attributes of an object.
///
/// An accessor returns [`None`] if the value is missing or cannot be decoded.
// @spec META-GET-006
pub struct Extended<'a, S: Selection> {
    pub(super) section: Option<(SectionView<'a, extended::Slots<S>>, &'a [u8])>,
}

impl<S: Selection> Clone for Extended<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Selection> Copy for Extended<'_, S> {}

// @spec META-DEBUG-003
impl<S: Selection> Debug for Extended<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output = f.debug_struct("Extended");
        self.debug_attributes(&mut output);
        output.finish()
    }
}

/// The attributes of a mounted volume.
///
/// An accessor returns [`None`] if the value is missing or cannot be decoded.
// @spec META-GET-006
pub struct Volume<'a, S: Selection> {
    pub(super) section: Option<(SectionView<'a, volume::Slots<S>>, &'a [u8])>,
}

impl<S: Selection> Clone for Volume<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Selection> Copy for Volume<'_, S> {}

// @spec META-DEBUG-003
impl<S: Selection> Debug for Volume<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output = f.debug_struct("Volume");
        self.debug_attributes(&mut output);
        output.finish()
    }
}
