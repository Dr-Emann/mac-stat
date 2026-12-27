pub use super::slots::AttributeList;
use super::slots::{Absent, Presence, Present};
use crate::{AllowedForVolumes, AllowedInBulk, Attribute, common};

/// What a selection describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Files, directories, and everything else with a path.
    Objects,
    /// Mounted volumes.
    Volumes,
}

/// A type declared with [`selection!`](crate::selection!), which implements this trait for it.
// @spec META-SOUND-006
#[diagnostic::on_unimplemented(message = "`{Self}` was not declared with `selection!`")]
pub trait Selection {
    /// The type's name.
    #[doc(hidden)]
    const NAME: &'static str;
    /// What the type describes.
    #[doc(hidden)]
    type Kind: SelectionKind;
    /// The attributes in the selection.
    #[doc(hidden)]
    type Attributes: AttributeList;
}

/// A type that says what a selection describes.
// @spec META-SOUND-009
pub trait SelectionKind: sealed::Sealed {
    /// What the selection describes.
    const KIND: Kind;
    /// The attributes with slots, including those implicit in this kind.
    type AttributesWithSlots<L: AttributeList>: AttributeList;
    /// Whether an error code comes before the common attributes.
    type Error: Presence;
}

/// The kind of a selection that describes files, directories, and everything else with a path.
pub enum Objects {}

/// The kind of a selection that describes mounted volumes.
pub enum Volumes {}

impl sealed::Sealed for Objects {}

impl SelectionKind for Objects {
    const KIND: Kind = Kind::Objects;
    type AttributesWithSlots<L: AttributeList> = (common::object_type, L);
    type Error = Present;
}

impl sealed::Sealed for Volumes {}

impl SelectionKind for Volumes {
    const KIND: Kind = Kind::Volumes;
    type AttributesWithSlots<L: AttributeList> = L;
    type Error = Absent;
}

pub(super) mod sealed {
    /// Prevents any crate but this one from implementing [`AttributeList`](super::AttributeList) and
    /// [`SelectionKind`](super::SelectionKind).
    #[allow(unnameable_types)]
    pub trait Sealed {}
}

impl sealed::Sealed for () {}

impl<A: Attribute, Rest: AttributeList> sealed::Sealed for (A, Rest) {}

/// Implemented by a type declared with [`selection!`](crate::selection!) for each attribute it
/// includes.
///
/// Use it to write a function that accepts the metadata of any selection with the attributes it
/// needs.
///
/// # Examples
///
/// ```
/// use mac_stat::{Selects, DescribesObjects, Metadata, file};
///
/// fn is_empty<S>(entry: Metadata<'_, S>) -> bool
/// where
///     S: DescribesObjects + Selects<file::data_length>,
/// {
///     entry.file().and_then(|file| file.data_length()) == Some(0)
/// }
/// ```
// @spec META-DECL-011, META-GET-003
#[diagnostic::on_unimplemented(message = "`{Self}` does not select the attribute `{A}`")]
pub trait Selects<A>: Selection {}

/// A selection that describes files, directories, and everything else with a path.
#[diagnostic::on_unimplemented(
    message = "`{Self}` does not describe files and directories, so it has no `file`, `directory`, or `extended` section"
)]
pub trait DescribesObjects: Selection<Kind = Objects> {}

/// A selection that describes volumes.
#[diagnostic::on_unimplemented(
    message = "`{Self}` does not describe volumes, so it has no `volume` section"
)]
pub trait DescribesVolumes: Selection<Kind = Volumes> {}

/// A list of attributes that can all be read in bulk.
pub trait AllAllowedInBulk: AttributeList {}

impl AllAllowedInBulk for () {}

impl<A: AllowedInBulk, Rest: AllAllowedInBulk> AllAllowedInBulk for (A, Rest) where
    (A, Rest): AttributeList
{
}

/// A selection that can be used for bulk reads.
///
/// [`selection!`](crate::selection!) implements this for a selection that includes
/// [`name`](crate::common::name) and only attributes that are [`AllowedInBulk`].
// @spec META-DECL-007, META-DECL-008
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used for bulk reads",
    note = "a selection for bulk reads must include `name`, describe files and directories, and include no paths"
)]
pub trait BulkReadable: DescribesObjects + Selects<common::name> {}

#[doc(hidden)]
impl<S> BulkReadable for S where
    S: DescribesObjects + Selects<common::name> + Selection<Attributes: AllAllowedInBulk>
{
}

/// Fails to compile unless `A` can be read for a volume.
// @spec META-DECL-006
pub const fn require_volumes<A: AllowedForVolumes>() {}

/// Declares a selection, a type that names the attributes to read.
///
/// The type has no values and is used as the parameter of [`Metadata`](crate::Metadata).
/// Common attributes have accessors on `Metadata` and the rest on their section views.
///
/// The sections are `common`, `directory`, `file`, `extended`, and `volume`, and the attributes of
/// each are listed in the module of the same name.
/// Sections and attributes can be in any order, and unused sections can be left out.
///
/// A selection with a `volume` section describes volumes.
/// It can also include common attributes, which describe the volume's root directory, but not
/// attributes from the other sections.
///
/// # Examples
///
/// ```
/// mac_stat::selection! {
///     /// What the indexer needs to know about each file.
///     pub struct Entry {
///         common { name, modified_time }
///         file { data_length }
///     }
/// }
///
/// mac_stat::selection! {
///     struct Disk {
///         common { device_id, created_time }
///         volume { name, space_available }
///     }
/// }
/// ```
// @spec META-DECL-001, META-DECL-003, META-DECL-004, META-DECL-005, META-DECL-009, META-DECL-010
// @spec META-SOUND-003
#[macro_export]
macro_rules! selection {
    (@attributes) => { () };
    (@attributes $first:path, $($rest:path,)*) => {
        ($first, $crate::selection!(@attributes $($rest,)*))
    };

    (@describes $name:ident [$($attribute:path,)*] volume $($rest:ident)*) => {
        impl $crate::DescribesVolumes for $name {}

        #[allow(deprecated)]
        const _: () = { $($crate::__private::require_volumes::<$attribute>();)* };
    };
    (@describes $name:ident $attributes:tt $section:ident $($rest:ident)*) => {
        $crate::selection!(@describes $name $attributes $($rest)*);
    };
    (@describes $name:ident $attributes:tt) => {
        impl $crate::DescribesObjects for $name {}
    };

    (@kind volume $($rest:ident)*) => { $crate::__private::Volumes };
    (@kind $section:ident $($rest:ident)*) => { $crate::selection!(@kind $($rest)*) };
    (@kind) => { $crate::__private::Objects };

    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $($section:ident { $($attribute:ident),* $(,)? })*
        }
    ) => {
        $(#[$meta])*
        $vis enum $name {}

        // The list of attributes is the one place that names each without allowing deprecation, so
        // a deprecated attribute gives one warning.
        const _: () = {
            impl $crate::Selection for $name {
                const NAME: &'static str = ::core::stringify!($name);
                type Kind = $crate::selection!(@kind $($section)*);
                type Attributes =
                    $crate::selection!(@attributes $($($crate::$section::$attribute,)*)*);
            }

            $($(
                #[allow(deprecated)]
                impl $crate::Selects<$crate::$section::$attribute> for $name {}
            )*)*

            $crate::selection!(
                @describes $name [$($($crate::$section::$attribute,)*)*] $($section)*
            );
        };
    };
}
