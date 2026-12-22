use std::fmt::{self, Debug};
use std::marker::PhantomData;

use zerocopy::FromBytes;

use super::declaration::Declaration;
use super::layout::offset;
use super::variable_data;
use crate::Attribute;
use crate::catalogue::value::Value;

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
    ($($(#[$meta:meta])* $name:ident;)*) => {
        $(
            $(#[$meta])*
            ///
            /// An accessor returns [`None`] if the system did not supply the attribute.
            // @spec META-GET-006
            pub struct $name<'a, D: Declaration>(pub(super) View<'a, D>);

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
    Directory;
    /// The attributes of anything other than a directory.
    File;
    /// The extended attributes of an object.
    Extended;
    /// The attributes of a mounted volume.
    Volume;
}
