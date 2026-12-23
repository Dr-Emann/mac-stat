use std::fmt::{self, Debug};
use std::marker::PhantomData;

use zerocopy::{FromBytes, Immutable, IntoBytes};

use super::declaration::Declaration;
use super::layout::offset;
use super::variable_data;
use crate::catalogue::rows::{Row, Slot, rows};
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
        match rows[index].slot {
            Slot::Value => {}
            Slot::Reference => return false,
        }
        index += 1;
    }
    true
}

/// The slots of a section, whose size is that of `S`.
pub(super) struct Slots<'a, D, S> {
    returned: u32,
    slots: &'a S,
    declaration: PhantomData<fn() -> D>,
}

impl<D, S> Clone for Slots<'_, D, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D, S> Copy for Slots<'_, D, S> {}

impl<'a, D: Declaration, S: IntoBytes + Immutable> Slots<'a, D, S> {
    #[inline]
    pub(super) fn new(returned: u32, slots: &'a S) -> Self {
        Self {
            returned,
            slots,
            declaration: PhantomData,
        }
    }

    // @spec META-GET-001, META-GET-010
    #[inline]
    fn attribute<A: Attribute>(self) -> Option<<A::Value as Value>::Output<'a>> {
        let Self {
            returned,
            slots,
            declaration: _,
        } = self;
        if returned & A::BIT == 0 {
            return None;
        }
        let at = const { offset::<D, A>() };
        let (stored, _) = FromBytes::read_from_prefix(slots.as_bytes().get(at..)?).ok()?;
        A::Value::decode(stored, 0, &[])
    }
}

/// A section other than the common one, and everything after it.
pub(super) struct View<'a, D> {
    returned: u32,
    bytes: &'a [u8],
    slots_end: usize,
    declaration: PhantomData<fn() -> D>,
}

impl<D> Clone for View<'_, D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D> Copy for View<'_, D> {}

impl<'a, D: Declaration> View<'a, D> {
    #[inline]
    pub(super) fn new(returned: u32, bytes: &'a [u8], slots_end: usize) -> Self {
        Self {
            returned,
            bytes,
            slots_end,
            declaration: PhantomData,
        }
    }

    // @spec META-GET-001, META-GET-002, META-GET-004
    #[inline]
    fn attribute<A: Attribute>(self) -> Option<<A::Value as Value>::Output<'a>> {
        let Self {
            returned,
            bytes,
            slots_end,
            declaration: _,
        } = self;
        if returned & A::BIT == 0 {
            return None;
        }
        let at = const { offset::<D, A>() };
        let (stored, _) = FromBytes::read_from_prefix(bytes.get(at..)?).ok()?;
        let slot = at.cast_signed() - slots_end.cast_signed();
        A::Value::decode(stored, slot, variable_data::<A>(bytes, slots_end)?)
    }
}

macro_rules! views {
    ($($(#[$meta:meta])* $name:ident<$a:lifetime, $D:ident>($contents:ty);)*) => {
        $(
            $(#[$meta])*
            ///
            /// An accessor returns [`None`] if the system did not supply the attribute.
            // @spec META-GET-006
            pub struct $name<$a, $D: Declaration>(pub(super) $contents);

            impl<D: Declaration> Clone for $name<'_, D> {
                fn clone(&self) -> Self {
                    *self
                }
            }

            impl<D: Declaration> Copy for $name<'_, D> {}

            impl<'a, D: Declaration> $name<'a, D> {
                #[inline]
                pub(super) fn attribute<A: Attribute>(
                    self,
                ) -> Option<<A::Value as Value>::Output<'a>> {
                    self.0.attribute::<A>()
                }
            }

            // @spec META-DEBUG-003
            impl<D: Declaration> Debug for $name<'_, D> {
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
    Directory<'a, D>(Slots<'a, D, D::Directory>);
    /// The attributes of anything other than a directory.
    File<'a, D>(Slots<'a, D, D::File>);
    /// The extended attributes of an object.
    Extended<'a, D>(View<'a, D>);
    /// The attributes of a mounted volume.
    Volume<'a, D>(View<'a, D>);
}
