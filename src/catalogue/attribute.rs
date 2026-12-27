use super::value::Value;

/// The group an attribute belongs to, which decides where it is requested and returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    /// Attributes that apply to every object.
    Common,
    /// Attributes that apply only to directories.
    Directory,
    /// Attributes that apply to objects other than directories.
    File,
    /// Further attributes that apply to every object.
    Extended,
    /// Attributes of a mounted volume.
    Volume,
}

pub(crate) mod sealed {
    /// Prevents any crate but this one from implementing the attribute traits.
    ///
    /// It is deliberately unnameable outside this crate, which is what seals the traits.
    #[allow(unnameable_types)]
    pub trait Sealed {}
}

/// An attribute that macOS can return.
///
/// The types that implement this trait name attributes and have no values.
/// They are found in the module for their section, such as
/// [`file::data_length`](crate::file::data_length).
///
/// The trait is sealed: only this library implements it, for the attributes in its catalogue.
pub trait Attribute: sealed::Sealed {
    /// The attribute's name, as used in selections.
    #[doc(hidden)]
    const NAME: &'static str;
    /// The section the attribute belongs to.
    #[doc(hidden)]
    const SECTION: Section;
    /// The bit that requests the attribute within its section.
    #[doc(hidden)]
    const BIT: u32;
    /// The bound in bytes for the attribute's variable-length data.
    #[doc(hidden)]
    const LARGEST_DATA: usize = 0;
    /// What the attribute holds.
    #[doc(hidden)]
    type Value: Value + ?Sized;
}

/// An attribute that can be requested in a bulk read.
// @spec CAT-MARK-004, CAT-MARK-006
#[diagnostic::on_unimplemented(message = "the attribute `{Self}` cannot be used in bulk reads")]
pub trait AllowedInBulk: Attribute {}

/// An attribute that can be requested for a volume.
// @spec CAT-MARK-005, CAT-MARK-006
#[diagnostic::on_unimplemented(message = "the attribute `{Self}` cannot be read for a volume")]
pub trait AllowedForVolumes: Attribute {}
