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

/// A hand-written `Declaration` whose byte-array sizes do not match its attributes
/// cannot be used to read, even without `unsafe`.
///
/// ```compile_fail
/// enum Bad {}
/// impl mac_stat::Declaration for Bad {
///     const NAME: &'static str = "Bad";
///     const KIND: mac_stat::__private::Kind = mac_stat::__private::Kind::Objects;
///     const DECLARED: mac_stat::__private::AttributeSet =
///         mac_stat::__private::AttributeSet::EMPTY.with::<mac_stat::common::name>();
///     type Common = [u8; 0];
///     type Largest = [u8; 0];
///     type Attributes = ();
/// }
///
/// let mut buffer = mac_stat::Buffer::<Bad>::new();
/// let _ = buffer.read("Cargo.toml");
/// ```
// @spec META-SOUND-001, META-SOUND-002
struct UnsoundDeclaration;

/// A volume type cannot declare the common `name`, which avoids a macOS kernel bug.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Disk { volume { size } common { name } } }
/// ```
// @spec CAT-SAFE-001
struct CommonNameInVolume;

/// A hand-written volume type cannot request the common `name`, which could panic the kernel.
///
/// The array sizes are right, so only the attributes can be rejected.
///
/// ```compile_fail,E0080
/// use mac_stat::__private::{AttributeSet, Kind, common_size, largest_entry};
///
/// const KIND: Kind = Kind::Volumes;
/// const DECLARED: AttributeSet = AttributeSet::EMPTY.with::<mac_stat::common::name>();
///
/// enum Bad {}
/// impl mac_stat::Declaration for Bad {
///     const NAME: &'static str = "Bad";
///     const KIND: Kind = KIND;
///     const DECLARED: AttributeSet = DECLARED;
///     type Common = [u8; common_size(DECLARED, KIND)];
///     type Largest = [u8; largest_entry(DECLARED, KIND)];
///     type Attributes = ();
/// }
///
/// let _ = mac_stat::Buffer::<Bad>::new().read("/");
/// ```
// @spec META-SOUND-002, META-SOUND-004
struct HandWrittenNameInVolume;

/// A hand-written type for files and directories cannot request volume attributes.
///
/// The array sizes are right, so only the attributes can be rejected.
///
/// ```compile_fail,E0080
/// use mac_stat::__private::{AttributeSet, Kind, common_size, largest_entry};
///
/// const KIND: Kind = Kind::Objects;
/// const DECLARED: AttributeSet = AttributeSet::EMPTY.with::<mac_stat::volume::size>();
///
/// enum Bad {}
/// impl mac_stat::Declaration for Bad {
///     const NAME: &'static str = "Bad";
///     const KIND: Kind = KIND;
///     const DECLARED: AttributeSet = DECLARED;
///     type Common = [u8; common_size(DECLARED, KIND)];
///     type Largest = [u8; largest_entry(DECLARED, KIND)];
///     type Attributes = ();
/// }
///
/// let _ = mac_stat::Buffer::<Bad>::new().read("/");
/// ```
// @spec META-SOUND-002, META-SOUND-004
struct HandWrittenVolumeAttributeInObject;

/// A hand-written type cannot request a bit that is not in the catalogue.
///
/// The array sizes are right, so only the attributes can be rejected.
///
/// ```compile_fail,E0080
/// use mac_stat::__private::{AttributeSet, Kind, common_size, largest_entry};
///
/// const KIND: Kind = Kind::Objects;
/// const DECLARED: AttributeSet = AttributeSet { common: 0x100, ..AttributeSet::EMPTY };
///
/// enum Bad {}
/// impl mac_stat::Declaration for Bad {
///     const NAME: &'static str = "Bad";
///     const KIND: Kind = KIND;
///     const DECLARED: AttributeSet = DECLARED;
///     type Common = [u8; common_size(DECLARED, KIND)];
///     type Largest = [u8; largest_entry(DECLARED, KIND)];
///     type Attributes = ();
/// }
///
/// let _ = mac_stat::Buffer::<Bad>::new().read("/");
/// ```
// @spec META-SOUND-002, META-SOUND-004
struct HandWrittenUnknownBit;

/// A hand-written type is checked before a bulk read, even if the entries are never looked at.
///
/// ```compile_fail,E0080
/// use mac_stat::__private::{AttributeSet, Kind, common_size, largest_entry};
///
/// const KIND: Kind = Kind::Objects;
/// const DECLARED: AttributeSet = AttributeSet::EMPTY
///     .with::<mac_stat::common::name>()
///     .with::<mac_stat::volume::size>();
///
/// enum Bad {}
/// impl mac_stat::Declaration for Bad {
///     const NAME: &'static str = "Bad";
///     const KIND: Kind = KIND;
///     const DECLARED: AttributeSet = DECLARED;
///     type Common = [u8; common_size(DECLARED, KIND)];
///     type Largest = [u8; largest_entry(DECLARED, KIND)];
///     type Attributes = ();
/// }
/// impl mac_stat::DescribesObjects for Bad {}
/// impl mac_stat::Declares<mac_stat::common::name> for Bad {}
///
/// let directory = std::fs::File::open("/").unwrap();
/// let mut buffer = mac_stat::BulkBuffer::<Bad>::new();
/// let _ = buffer.read_directory(&directory).next_batch().is_ok();
/// ```
// @spec META-SOUND-002, META-SOUND-004
struct HandWrittenBulkWithoutEntries;

/// The type for the largest entry must be plain bytes, even if it has the right size.
///
/// ```compile_fail,E0277
/// use mac_stat::__private::{AttributeSet, Kind, common_size, largest_entry};
///
/// const KIND: Kind = Kind::Objects;
/// const DECLARED: AttributeSet = AttributeSet::EMPTY;
///
/// enum Bad {}
/// impl mac_stat::Declaration for Bad {
///     const NAME: &'static str = "Bad";
///     const KIND: Kind = KIND;
///     const DECLARED: AttributeSet = DECLARED;
///     type Common = [u8; common_size(DECLARED, KIND)];
///     type Largest = [bool; largest_entry(DECLARED, KIND)];
///     type Attributes = ();
/// }
/// ```
// @spec META-SOUND-005
struct LargestIsNotBytes;
