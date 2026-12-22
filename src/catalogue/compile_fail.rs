//! Code that must not compile, checked as documentation tests.

/// A path cannot be used where an attribute allowed in bulk reads is required.
///
/// ```compile_fail,E0277
/// use mac_stat::{AllowedInBulk, common};
///
/// fn bulk<A: AllowedInBulk>() {}
/// bulk::<common::full_path>();
/// ```
// @spec CAT-MARK-004, CAT-MARK-006
struct PathInBulk;

/// A file attribute cannot be used where one allowed for volumes is required.
///
/// ```compile_fail,E0277
/// use mac_stat::{AllowedForVolumes, file};
///
/// fn volume<A: AllowedForVolumes>() {}
/// volume::<file::data_length>();
/// ```
// @spec CAT-MARK-005, CAT-MARK-006
struct FileInVolume;

/// The attribute trait is sealed, so a foreign type cannot implement it.
///
/// ```compile_fail
/// enum Local {}
/// impl mac_stat::Attribute for Local {
///     const NAME: &'static str = "local";
///     const SECTION: mac_stat::__private::Section = mac_stat::__private::Section::Common;
///     const BIT: u32 = 1;
///     type Value = u32;
/// }
/// ```
// @spec CAT-MARK-008
struct SealedAttribute;
