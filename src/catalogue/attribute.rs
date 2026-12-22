use super::value::Value;

/// The group an attribute belongs to, which decides where it is requested and returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    /// Attributes that apply to every object.
    Common,
    /// Attributes returned only for directories.
    Directory,
    /// Attributes returned for every object that is not a directory.
    File,
    /// Further attributes that apply to every object.
    Extended,
    /// Attributes of a mounted volume.
    Volume,
}

/// An attribute that macOS can return.
///
/// The types that implement this trait name attributes and have no values.
/// They are found in the module for their section, such as
/// [`file::data_length`](crate::file::data_length).
pub trait Attribute {
    /// The attribute's name, as used in declarations.
    #[doc(hidden)]
    const NAME: &'static str;
    /// The section the attribute belongs to.
    #[doc(hidden)]
    const SECTION: Section;
    /// The bit that requests the attribute within its section.
    #[doc(hidden)]
    const BIT: u32;
    /// What the attribute holds.
    #[doc(hidden)]
    type Value: Value + ?Sized;
}

/// An attribute that can be set.
// @spec CAT-MARK-003, CAT-MARK-006
#[diagnostic::on_unimplemented(message = "the attribute `{Self}` cannot be set")]
pub trait Settable: Attribute {}

/// An attribute that can be read for every entry of a directory at once.
// @spec CAT-MARK-004, CAT-MARK-006
#[diagnostic::on_unimplemented(message = "the attribute `{Self}` cannot be used in bulk reads")]
pub trait AllowedInBulk: Attribute {}

/// An attribute that can be read for a volume.
// @spec CAT-MARK-005, CAT-MARK-006
#[diagnostic::on_unimplemented(message = "the attribute `{Self}` cannot be read for a volume")]
pub trait AllowedForVolumes: Attribute {}
