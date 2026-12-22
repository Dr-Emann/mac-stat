//! Code that must not compile, checked as documentation tests.

/// A declared type has no values.
///
/// ```compile_fail,E0574
/// mac_stat::metadata! { struct Entry { common { file_id } file { data_length } } }
/// let entry = Entry {};
/// ```
// @spec META-DECL-004
struct Constructed;

/// An attribute must exist in its section.
///
/// ```compile_fail,E0425
/// mac_stat::metadata! { struct Entry { file { file_id } } }
/// ```
// @spec META-DECL-005
struct WrongSection;

/// An attribute can be listed only once.
///
/// ```compile_fail,E0119
/// mac_stat::metadata! { struct Entry { common { name, name } } }
/// ```
// @spec META-DECL-005
struct ListedTwice;

/// A volume type cannot declare file attributes.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Disk { file { data_length } volume { size } } }
/// ```
// @spec META-DECL-006
struct FileAttributeInVolume;

/// A volume type cannot declare a common attribute that volumes do not have.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Disk { volume { size } common { full_path } } }
/// ```
// @spec META-DECL-006
struct CommonAttributeInVolume;

/// A type that declares a path cannot be used for bulk reads.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Entry { common { name, full_path } } }
///
/// fn bulk<D: mac_stat::BulkReadable>() {}
/// bulk::<Entry>();
/// ```
// @spec META-DECL-007
struct BulkWithPath;

/// A type that does not declare `name` cannot be used for bulk reads.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Entry { common { file_id } file { data_length } } }
///
/// fn bulk<D: mac_stat::BulkReadable>() {}
/// bulk::<Entry>();
/// ```
// @spec META-DECL-008
struct BulkWithoutName;

/// An attribute that is not declared cannot be read.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Entry { common { file_id } file { data_length } } }
///
/// fn read(entry: mac_stat::Metadata<'_, Entry>) {
///     entry.name();
/// }
/// ```
// @spec META-GET-003
struct Undeclared;

/// A volume type has no `file` section.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Disk { volume { size } } }
///
/// fn read(disk: mac_stat::Metadata<'_, Disk>) {
///     disk.file();
/// }
/// ```
// @spec META-VIEW-005
struct FileOfVolume;

/// A type for files and directories has no `volume` section.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Entry { common { file_id } file { data_length } } }
///
/// fn read(entry: mac_stat::Metadata<'_, Entry>) {
///     entry.volume();
/// }
/// ```
// @spec META-VIEW-005
struct VolumeOfObject;
