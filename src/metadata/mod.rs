//! Typed access to the buffers the kernel returns.

// @spec META-CHECK-009
#![deny(unsafe_code)]

pub(crate) mod check;
pub(crate) mod declaration;
pub(crate) mod layout;
pub(crate) mod views;

#[cfg(test)]
#[allow(unsafe_code)]
mod tests;

use std::fmt::{self, Debug};

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unalign};

use crate::catalogue::constants::ATTR_CMN_ERROR;
use crate::catalogue::rows::Slot;
use crate::catalogue::table;
use crate::catalogue::types::AttributeSet;
use crate::catalogue::value::Value;
use crate::types::ObjectType;
use crate::{Attribute, Section, common};
use declaration::{Declaration, Declares, DescribesObjects, DescribesVolumes};
use layout::{declared, offset, section_size};
use views::{Directory, Extended, File, Slots, View, Volume};

/// One entry, as the kernel writes it.
#[derive(FromBytes, KnownLayout, Immutable)]
#[repr(C)]
struct Buffer<D: Declaration> {
    length: Unalign<u32>,
    returned: Unalign<AttributeSet>,
    common: D::Common,
    /// The slots of the other sections, then variable-length data.
    variable: [u8],
}

/// The attributes of a file, directory, or volume, as returned by the system.
///
/// `D` is a type declared with [`metadata!`](crate::metadata!), and there is an accessor for each
/// attribute it declares.
/// An accessor returns [`None`] if the system did not supply the attribute.
///
/// This borrows the buffer the system wrote, and copying it is cheap.
// @spec META-GET-006
pub struct Metadata<'a, D: Declaration> {
    buffer: &'a Buffer<D>,
    /// Relative to the end of the common section.
    slots_end: usize,
}

impl<D: Declaration> Clone for Metadata<'_, D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D: Declaration> Copy for Metadata<'_, D> {}

impl<'a, D: Declaration> Metadata<'a, D> {
    /// Returns the entry's attributes that apply only to directories.
    ///
    /// Returns [`None`] if the entry is not a directory, or if the system could not tell what it
    /// is.
    // @spec META-VIEW-001, META-VIEW-004, META-VIEW-005
    #[inline]
    pub fn directory(self) -> Option<Directory<'a, D>>
    where
        D: DescribesObjects,
    {
        self.find_directory()
    }

    /// Returns the entry's attributes that apply to everything except directories.
    ///
    /// Returns [`None`] if the entry is a directory, or if the system could not tell what it is.
    // @spec META-VIEW-002, META-VIEW-004, META-VIEW-005
    #[inline]
    pub fn file(self) -> Option<File<'a, D>>
    where
        D: DescribesObjects,
    {
        self.find_file()
    }

    /// Returns the entry's extended attributes.
    // @spec META-VIEW-003, META-VIEW-004, META-VIEW-005
    #[inline]
    pub fn extended(self) -> Extended<'a, D>
    where
        D: DescribesObjects,
    {
        self.find_extended()
    }

    /// Returns the attributes of the volume.
    // @spec META-VIEW-003, META-VIEW-005
    #[inline]
    pub fn volume(self) -> Volume<'a, D>
    where
        D: DescribesVolumes,
    {
        self.find_volume()
    }

    #[inline]
    fn find_directory(self) -> Option<Directory<'a, D>> {
        if self.attribute::<common::object_type>()? != ObjectType::VDIR {
            return None;
        }
        let (slots, _) = D::Directory::ref_from_prefix(&self.buffer.variable).ok()?;
        Some(Directory(Slots::new(
            self.buffer.returned.get().directory,
            slots,
        )))
    }

    #[inline]
    fn find_file(self) -> Option<File<'a, D>> {
        if self.attribute::<common::object_type>()? == ObjectType::VDIR {
            return None;
        }
        let (slots, _) = D::File::ref_from_prefix(&self.buffer.variable).ok()?;
        Some(File(Slots::new(self.buffer.returned.get().file, slots)))
    }

    #[inline]
    fn find_extended(self) -> Extended<'a, D> {
        let start = self
            .slots_end
            .saturating_sub(const { section_size::<D>(Section::Extended) });
        Extended(self.view(Section::Extended, start))
    }

    #[inline]
    fn find_volume(self) -> Volume<'a, D> {
        Volume(self.view(Section::Volume, 0))
    }

    #[inline]
    fn view(self, section: Section, start: usize) -> View<'a, D> {
        let bytes = self.buffer.variable.get(start..).unwrap_or_default();
        View::new(
            self.buffer.returned.get().section(section),
            bytes,
            self.slots_end.saturating_sub(start),
        )
    }

    // @spec META-GET-001, META-GET-002, META-GET-004, META-GET-007, META-GET-010
    #[inline]
    fn attribute<A: Attribute>(self) -> Option<<A::Value as Value>::Output<'a>> {
        let Self { buffer, slots_end } = self;
        if buffer.returned.get().common & A::BIT == 0 {
            return None;
        }
        let at = const { offset::<D, A>() };
        let (stored, _) = FromBytes::read_from_prefix(buffer.common.as_bytes().get(at..)?).ok()?;
        let slot = at.cast_signed() - size_of::<D::Common>().cast_signed();
        let data = variable_data::<A>(&buffer.variable, slots_end)?;
        A::Value::decode(stored, slot - slots_end.cast_signed(), data)
    }
}

/// Returns the part of `bytes` that an attribute's reference may point into, which is empty for an
/// attribute that has no reference, so that reading a plain value costs nothing extra.
#[inline]
fn variable_data<A: Attribute>(bytes: &[u8], slots_end: usize) -> Option<&[u8]> {
    match <A::Value as Value>::SLOT {
        Slot::Value => Some(&[]),
        Slot::Reference => bytes.get(slots_end..),
    }
}

/// Returns the error the system met in reading an entry in bulk.
// @spec META-GET-008
pub(crate) fn error_code<D: DescribesObjects>(metadata: Metadata<'_, D>) -> Option<u32> {
    if metadata.buffer.returned.get().common & ATTR_CMN_ERROR == 0 {
        return None;
    }
    let (code, _) = u32::read_from_prefix(metadata.buffer.common.as_bytes()).ok()?;
    Some(code)
}

// @spec META-DEBUG-001, META-DEBUG-002, META-DEBUG-004
impl<D: Declaration> Debug for Metadata<'_, D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output = f.debug_struct(D::NAME);
        self.debug_attributes(&mut output);
        let AttributeSet {
            common: _,
            volume,
            directory,
            file,
            extended,
        } = declared::<D>();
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

macro_rules! view {
    (common $a:lifetime $D:ident) => { Metadata<$a, $D> };
    (directory $a:lifetime $D:ident) => { Directory<$a, $D> };
    (file $a:lifetime $D:ident) => { File<$a, $D> };
    (extended $a:lifetime $D:ident) => { Extended<$a, $D> };
    (volume $a:lifetime $D:ident) => { Volume<$a, $D> };
}

/// Expands to the type an accessor returns for a value type, so that documentation shows the type
/// itself rather than an expression for it.
// @spec META-GET-009
macro_rules! returned {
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

// @spec META-GET-003, META-GET-005, META-DEBUG-003
macro_rules! define_accessors {
    ({} $($section:ident {
        $($(#[$meta:meta])* $name:ident: $constant:ident => $value:tt [$($mark:ident)*];)*
    })*) => {
        $(
            #[allow(deprecated)]
            impl<'a, D: Declaration> view!($section 'a D) {
                $(
                    $(#[$meta])*
                    #[inline]
                    pub fn $name(self) -> Option<returned!('a $value)>
                    where
                        D: Declares<crate::$section::$name>,
                    {
                        self.attribute::<crate::$section::$name>()
                    }
                )*

                fn debug_attributes(self, output: &mut fmt::DebugStruct<'_, '_>) {
                    $(
                        if const { declared::<D>().$section & <crate::$section::$name>::BIT != 0 } {
                            output.field(
                                stringify!($name),
                                &self.attribute::<crate::$section::$name>(),
                            );
                        }
                    )*
                }
            }
        )*
    };
}

table::catalogue!(define_accessors! {});
