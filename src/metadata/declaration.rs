use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

use crate::catalogue::types::AttributeSet;
use crate::{AllowedForVolumes, AllowedInBulk, Attribute, common};

/// What a declared type describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Files, directories, and everything else with a path.
    Objects,
    /// Mounted volumes.
    Volumes,
}

/// A type declared with [`metadata!`](crate::metadata!), which implements this trait for it.
// @spec META-SOUND-005, META-SOUND-006
#[diagnostic::on_unimplemented(message = "`{Self}` was not declared with `metadata!`")]
pub trait Declaration {
    /// The type's name.
    #[doc(hidden)]
    const NAME: &'static str;
    /// What the type describes.
    #[doc(hidden)]
    const KIND: Kind;
    /// Bytes of the size of the common section.
    #[doc(hidden)]
    type Common: FromBytes + IntoBytes + KnownLayout + Immutable + Unaligned;
    /// Bytes of the size of the directory section.
    #[doc(hidden)]
    type Directory: FromBytes + IntoBytes + KnownLayout + Immutable + Unaligned;
    /// Bytes of the size of the file section.
    #[doc(hidden)]
    type File: FromBytes + IntoBytes + KnownLayout + Immutable + Unaligned;
    /// Bytes of the size of the largest possible entry.
    #[doc(hidden)]
    type Largest: FromBytes + IntoBytes + KnownLayout + Immutable + Unaligned;
    /// The attributes the type declares.
    #[doc(hidden)]
    type Attributes: AttributeList;
}

mod sealed {
    /// Prevents any crate but this one from implementing [`AttributeList`](super::AttributeList).
    #[allow(unnameable_types)]
    pub trait Sealed {}
}

/// A list of attributes, as nested pairs ending in `()`.
// @spec META-SOUND-007
pub trait AttributeList: sealed::Sealed {
    /// The attributes in the list.
    const SET: AttributeSet;
}

impl sealed::Sealed for () {}

impl AttributeList for () {
    const SET: AttributeSet = AttributeSet::EMPTY;
}

impl<A: Attribute, Rest: AttributeList> sealed::Sealed for (A, Rest) {}

impl<A: Attribute, Rest: AttributeList> AttributeList for (A, Rest) {
    const SET: AttributeSet = Rest::SET.with::<A>();
}

/// Implemented by a type declared with [`metadata!`](crate::metadata!) for each attribute it
/// declares.
///
/// Use it to write a function that accepts any type with the attributes it needs.
///
/// # Examples
///
/// ```
/// use mac_stat::{Declares, DescribesObjects, Metadata, file};
///
/// fn is_empty<D>(entry: Metadata<'_, D>) -> bool
/// where
///     D: DescribesObjects + Declares<file::data_length>,
/// {
///     entry.file().and_then(|file| file.data_length()) == Some(0)
/// }
/// ```
// @spec META-DECL-011, META-GET-003
#[diagnostic::on_unimplemented(message = "`{Self}` does not declare the attribute `{A}`")]
pub trait Declares<A>: Declaration {}

/// A declared type that describes files, directories, and everything else with a path.
#[diagnostic::on_unimplemented(
    message = "`{Self}` does not describe files and directories, so it has no `file`, `directory`, or `extended` section"
)]
pub trait DescribesObjects: Declaration {}

/// A declared type that describes volumes.
#[diagnostic::on_unimplemented(
    message = "`{Self}` does not describe volumes, so it has no `volume` section"
)]
pub trait DescribesVolumes: Declaration {}

/// A list of attributes that can all be read in bulk.
pub trait AllAllowedInBulk: AttributeList {}

impl AllAllowedInBulk for () {}

impl<A: AllowedInBulk, Rest: AllAllowedInBulk> AllAllowedInBulk for (A, Rest) {}

/// A declared type that can be used for bulk reads.
///
/// [`metadata!`](crate::metadata!) implements this for a type that declares
/// [`name`](crate::common::name) and only attributes that are [`AllowedInBulk`].
// @spec META-DECL-007, META-DECL-008
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used for bulk reads",
    note = "a type for bulk reads must declare `name`, describe files and directories, and declare no paths"
)]
pub trait BulkReadable: DescribesObjects + Declares<common::name> {}

#[doc(hidden)]
impl<D> BulkReadable for D where
    D: DescribesObjects + Declares<common::name> + Declaration<Attributes: AllAllowedInBulk>
{
}

/// Fails to compile unless `A` can be read for a volume.
// @spec META-DECL-006
pub const fn require_volumes<A: AllowedForVolumes>() {}

/// Declares a type that names the attributes to read.
///
/// The type is used as the parameter of [`Metadata`](crate::Metadata), which has an accessor for
/// each attribute the type declares.
/// It has no values of its own.
///
/// The sections are `common`, `directory`, `file`, `extended`, and `volume`, and the attributes of
/// each are listed in the module of the same name.
/// Sections and attributes can be in any order, and unused sections can be left out.
///
/// A type with a `volume` section describes volumes.
/// It can also declare common attributes, which describe the volume's root directory, but not
/// attributes from the other sections.
///
/// # Examples
///
/// ```
/// mac_stat::metadata! {
///     /// What the indexer needs to know about each file.
///     pub struct Entry {
///         common { name, modified_time }
///         file { data_length }
///     }
/// }
///
/// mac_stat::metadata! {
///     struct Disk {
///         common { device_id, created_time }
///         volume { name, space_available }
///     }
/// }
/// ```
// @spec META-DECL-001, META-DECL-003, META-DECL-004, META-DECL-005, META-DECL-009, META-DECL-010
// @spec META-LAYOUT-006
#[macro_export]
macro_rules! metadata {
    (@attributes) => { () };
    (@attributes $first:path, $($rest:path,)*) => {
        ($first, $crate::metadata!(@attributes $($rest,)*))
    };

    (@describes $name:ident [$($attribute:path,)*] volume $($rest:ident)*) => {
        impl $crate::DescribesVolumes for $name {}

        #[allow(deprecated)]
        const _: () = { $($crate::__private::require_volumes::<$attribute>();)* };
    };
    (@describes $name:ident $attributes:tt $section:ident $($rest:ident)*) => {
        $crate::metadata!(@describes $name $attributes $($rest)*);
    };
    (@describes $name:ident $attributes:tt) => {
        impl $crate::DescribesObjects for $name {}
    };

    (@kind volume $($rest:ident)*) => { $crate::__private::Kind::Volumes };
    (@kind $section:ident $($rest:ident)*) => { $crate::metadata!(@kind $($rest)*) };
    (@kind) => { $crate::__private::Kind::Objects };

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
            impl $crate::Declaration for $name {
                const NAME: &'static str = ::core::stringify!($name);
                const KIND: $crate::__private::Kind = $crate::metadata!(@kind $($section)*);
                type Common = [
                    u8;
                    $crate::__private::common_size(
                        $crate::__private::declared::<$name>(),
                        <$name as $crate::Declaration>::KIND,
                    )
                ];
                type Directory = [
                    u8;
                    $crate::__private::directory_size($crate::__private::declared::<$name>())
                ];
                type File = [
                    u8;
                    $crate::__private::file_size($crate::__private::declared::<$name>())
                ];
                type Largest = [
                    u8;
                    $crate::__private::largest_entry(
                        $crate::__private::declared::<$name>(),
                        <$name as $crate::Declaration>::KIND,
                    )
                ];
                type Attributes =
                    $crate::metadata!(@attributes $($($crate::$section::$attribute,)*)*);
            }

            $($(
                #[allow(deprecated)]
                impl $crate::Declares<$crate::$section::$attribute> for $name {}
            )*)*

            $crate::metadata!(
                @describes $name [$($($crate::$section::$attribute,)*)*] $($section)*
            );
        };
    };
}
