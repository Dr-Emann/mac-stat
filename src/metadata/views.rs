use std::fmt::{self, Debug};
use std::marker::PhantomData;

use zerocopy::{FromBytes, Immutable, IntoBytes};

use super::layout::offset;
use super::selection::Selection;
use super::variable_data;
use crate::catalogue::rows::{Row, SlotKind, rows};
use crate::catalogue::value::Value;
use crate::{Attribute, Section};

// `Slots` gives accessors no variable-length data for a reference to lead to.
// @spec META-VIEW-007
const _: () = {
    assert!(holds_only_values(rows(Section::Directory)));
    assert!(holds_only_values(rows(Section::File)));
};

const fn holds_only_values(rows: &[Row]) -> bool {
    let mut index = 0;
    while index < rows.len() {
        match rows[index].slot_kind {
            SlotKind::Value => {}
            SlotKind::Reference => return false,
        }
        index += 1;
    }
    true
}

/// The slots of a section, whose size is that of `T`.
pub(super) struct Slots<'a, S, T> {
    returned: u32,
    slots: &'a T,
    selection: PhantomData<fn() -> S>,
}

impl<S, T> Clone for Slots<'_, S, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S, T> Copy for Slots<'_, S, T> {}

impl<'a, S: Selection, T: IntoBytes + Immutable> Slots<'a, S, T> {
    #[inline]
    pub(super) fn new(returned: u32, slots: &'a T) -> Self {
        Self {
            returned,
            slots,
            selection: PhantomData,
        }
    }

    // @spec META-GET-001, META-GET-010
    #[inline]
    fn attribute<A, V>(self) -> Option<V::Output<'a>>
    where
        A: Attribute,
        V: Value<Stored = <A::Value as Value>::Stored> + ?Sized,
    {
        let Self {
            returned,
            slots,
            selection: _,
        } = self;
        if returned & A::BIT == 0 {
            return None;
        }
        let at = const { offset::<S, A>() };
        let (stored, _) = FromBytes::read_from_prefix(slots.as_bytes().get(at..)?).ok()?;
        V::decode(stored, 0, &[])
    }
}

/// A section other than the common one, and everything after it.
pub(super) struct View<'a, S> {
    returned: u32,
    bytes: &'a [u8],
    slots_end: usize,
    selection: PhantomData<fn() -> S>,
}

impl<S> Clone for View<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for View<'_, S> {}

impl<'a, S: Selection> View<'a, S> {
    #[inline]
    pub(super) fn new(returned: u32, bytes: &'a [u8], slots_end: usize) -> Self {
        Self {
            returned,
            bytes,
            slots_end,
            selection: PhantomData,
        }
    }

    // @spec META-GET-001, META-GET-002, META-GET-004, META-GET-012
    #[inline]
    fn attribute<A, V>(self) -> Option<V::Output<'a>>
    where
        A: Attribute,
        V: Value<Stored = <A::Value as Value>::Stored> + ?Sized,
    {
        let Self {
            returned,
            bytes,
            slots_end,
            selection: _,
        } = self;
        if returned & A::BIT == 0 {
            return None;
        }
        let at = const { offset::<S, A>() };
        let (stored, _) = FromBytes::read_from_prefix(bytes.get(at..)?).ok()?;
        let slot = at.cast_signed() - slots_end.cast_signed();
        V::decode(stored, slot, variable_data::<A>(bytes, slots_end)?)
    }
}

macro_rules! views {
    ($($(#[$meta:meta])* $name:ident<$a:lifetime, $S:ident>($contents:ty);)*) => {
        $(
            $(#[$meta])*
            ///
            /// An accessor returns [`None`] if the system did not supply the attribute.
            // @spec META-GET-006
            pub struct $name<$a, $S: Selection>(pub(super) $contents);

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
    Directory<'a, S>(Slots<'a, S, S::Directory>);
    /// The attributes of anything other than a directory.
    File<'a, S>(Slots<'a, S, S::File>);
    /// The extended attributes of an object.
    Extended<'a, S>(View<'a, S>);
    /// The attributes of a mounted volume.
    Volume<'a, S>(View<'a, S>);
}
