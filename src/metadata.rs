use crate::attr::AttributeSet;
use crate::time::FileTime;
use std::ffi::CStr;
use std::mem::MaybeUninit;

#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;

/// Helper macro to conditionally generate getters (skip () types)
macro_rules! generate_getter_if_not_unit {
    ($field_name:ident, (), $attr_const:expr, $doc:literal, $variant:ident) => {
        // Skip () types - no getter generated
    };
    ($field_name:ident, $field_type:ty, $attr_const:expr, $doc:literal, file) => {
        #[doc = $doc]
        pub fn $field_name(&self) -> Option<$field_type> {
            if self.returned.contains($attr_const) {
                Some(unsafe { self.specific_data.file_data.$field_name.assume_init() })
            } else {
                None
            }
        }
    };
    ($field_name:ident, $field_type:ty, $attr_const:expr, $doc:literal, dir) => {
        #[doc = $doc]
        pub fn $field_name(&self) -> Option<$field_type> {
            if self.returned.contains($attr_const) {
                Some(unsafe { self.specific_data.dir_data.$field_name.assume_init() })
            } else {
                None
            }
        }
    };
    ($field_name:ident, $field_type:ty, $attr_const:expr, $doc:literal, common) => {
        #[doc = $doc]
        pub fn $field_name(&self) -> Option<$field_type> {
            if self.returned.contains($attr_const) {
                Some(unsafe { self.$field_name.assume_init() })
            } else {
                None
            }
        }
    };
}

/// Macro for generating the Metadata struct with union-based object-specific data.
///
/// Takes three lists: common fields, file fields, and directory fields.
macro_rules! define_metadata {
    (
        // Common fields that apply to all objects
        common: [$(
            $cmn_field_name:ident: $cmn_field_type:ty, $cmn_attr_const:expr, $cmn_doc:literal,
        )*],
        // File-specific fields
        file: [$(
            $file_field_name:ident: $file_field_type:ty, $file_attr_const:expr, $file_doc:literal,
        )*],
        // Directory-specific fields
        dir: [$(
            $dir_field_name:ident: $dir_field_type:ty, $dir_attr_const:expr, $dir_doc:literal,
        )*]
    ) => {
        /// File-specific metadata fields.
        #[derive(Clone, Copy)]
        pub(crate) struct FileMetadata {
            $(
                pub(crate) $file_field_name: MaybeUninit<$file_field_type>,
            )*
        }

        /// Directory-specific metadata fields.
        #[derive(Clone, Copy)]
        pub(crate) struct DirMetadata {
            $(
                pub(crate) $dir_field_name: MaybeUninit<$dir_field_type>,
            )*
        }

        /// Union of object-specific metadata.
        #[derive(Clone, Copy)]
        pub(crate) union ObjectSpecificData {
            pub(crate) empty: (),
            pub(crate) file_data: FileMetadata,
            pub(crate) dir_data: DirMetadata,
        }

        /// Represents the file metadata returned by the system.
        ///
        /// This struct provides safe access to the attributes requested in a
        /// metadata call. The data is borrowed from the underlying buffer,
        /// so this struct cannot outlive the buffer.
        pub struct Metadata<'a> {
            pub(crate) returned: AttributeSet, // What was actually returned by the system
            // Common fields that apply to all filesystem objects
            $(
                pub(crate) $cmn_field_name: MaybeUninit<$cmn_field_type>,
            )*
            // Object-specific fields in a union
            pub(crate) specific_data: ObjectSpecificData,
        }

        impl<'a> Metadata<'a> {
            /// Creates a new empty instance.
            ///
            /// All fields will be None on the returned object
            pub const fn new() -> Self {
                Self {
                    returned: AttributeSet::empty(),
                    $(
                        $cmn_field_name: MaybeUninit::uninit(),
                    )*
                    specific_data: ObjectSpecificData { empty: () },
                }
            }

            // Common field getters
            $(
                generate_getter_if_not_unit!($cmn_field_name, $cmn_field_type, $cmn_attr_const, $cmn_doc, common);
            )*

            // File field getters (skip () types)
            $(
                generate_getter_if_not_unit!($file_field_name, $file_field_type, $file_attr_const, $file_doc, file);
            )*

            // Directory field getters (skip () types)
            $(
                generate_getter_if_not_unit!($dir_field_name, $dir_field_type, $dir_attr_const, $dir_doc, dir);
            )*
        }

        impl<'a> std::fmt::Debug for Metadata<'a> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("Metadata")
                    $(
                        .field(stringify!($cmn_field_name), &self.$cmn_field_name())
                    )*
                    $(
                        .field(stringify!($file_field_name), &self.$file_field_name())
                    )*
                    $(
                        .field(stringify!($dir_field_name), &self.$dir_field_name())
                    )*
                    .finish()
            }
        }
    };
}

// Generate the Metadata struct from the attribute registry
use crate::attr::registry::with_attributes;

/// generate the metadata struct definition from the attribute registry.
macro_rules! generate_metadata_struct {
    (
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    ) => {
        // Process each field and separate by kind
        generate_metadata_process! {
            common: [],
            file: [],
            dir: [],
            remaining: [$( { kind: $kind, name: $const_name | $field_name, type: $type, doc: $doc }, )*]
        }
    };
}

/// helper macro to process fields recursively and separate them by kind
macro_rules! generate_metadata_process {
    // base case: no more fields to process
    (
        common: [$( $cmn_acc:tt )*],
        file: [$( $file_acc:tt )*],
        dir: [$( $dir_acc:tt )*],
        remaining: []
    ) => {
        define_metadata! {
            common: [$( $cmn_acc )*],
            file: [$( $file_acc )*],
            dir: [$( $dir_acc )*]
        }
    };


    // handle cmn fields
    (
        common: [$( $cmn_acc:tt )*],
        file: [$( $file_acc:tt )*],
        dir: [$( $dir_acc:tt )*],
        remaining: [{ kind: cmn, name: $const_name:ident | $field_name:ident, type: $field_type:ty, doc: $doc:literal }, $( $rest:tt )*]
    ) => {
        generate_metadata_process! {
            common: [$( $cmn_acc )* $field_name: $field_type, crate::attr::cmn::$const_name, $doc,],
            file: [$( $file_acc )*],
            dir: [$( $dir_acc )*],
            remaining: [$( $rest )*]
        }
    };

    // handle file fields
    (
        common: [$( $cmn_acc:tt )*],
        file: [$( $file_acc:tt )*],
        dir: [$( $dir_acc:tt )*],
        remaining: [{ kind: file, name: $const_name:ident | $field_name:ident, type: $field_type:ty, doc: $doc:literal }, $( $rest:tt )*]
    ) => {
        generate_metadata_process! {
            common: [$( $cmn_acc )*],
            file: [$( $file_acc )* $field_name: $field_type, crate::attr::file::$const_name, $doc,],
            dir: [$( $dir_acc )*],
            remaining: [$( $rest )*]
        }
    };

    // handle dir fields
    (
        common: [$( $cmn_acc:tt )*],
        file: [$( $file_acc:tt )*],
        dir: [$( $dir_acc:tt )*],
        remaining: [{ kind: dir, name: $const_name:ident | $field_name:ident, type: $field_type:ty, doc: $doc:literal }, $( $rest:tt )*]
    ) => {
        generate_metadata_process! {
            common: [$( $cmn_acc )*],
            file: [$( $file_acc )*],
            dir: [$( $dir_acc )* $field_name: $field_type, crate::attr::dir::$const_name, $doc,],
            remaining: [$( $rest )*]
        }
    };
}

with_attributes! { generate_metadata_struct! }

impl<'a> Metadata<'a> {
    /// Returns which attributes were actually retrieved.
    ///
    /// This tells you which attributes are available and can be safely accessed
    /// using the getter methods. This may be a subset of what was requested if
    /// some attributes are not supported by the filesystem or file type.
    pub fn available_fields(&self) -> AttributeSet {
        self.returned
    }

    /// Returns the error as an `io::Error` if an error occurred during processing.
    ///
    /// This is built from the raw errno value stored in the raw_error field.
    /// Only available when using getattrlistbulk operations.
    pub fn error(&self) -> Option<std::io::Error> {
        self.raw_error().and_then(|errno| {
            if errno == 0 {
                None
            } else {
                Some(std::io::Error::from_raw_os_error(errno as _))
            }
        })
    }

    /// Returns the name of the file system object
    ///
    /// See also [`Self::name_raw`] which returns a raw [`CStr`] instead.
    pub fn name(&self) -> Option<&std::path::Path> {
        self.name_raw()
            .map(|cstr| std::path::Path::new(std::ffi::OsStr::from_bytes(cstr.to_bytes())))
    }

    /// Returns the full path (resolving all symlinks) to the file system object as a [`std::path::Path`].
    ///
    /// See also [`Self::full_path_raw`]
    pub fn full_path(&self) -> Option<&std::path::Path> {
        self.full_path_raw()
            .map(|cstr| std::path::Path::new(std::ffi::OsStr::from_bytes(cstr.to_bytes())))
    }

    /// Returns the mount-relative path of the file system object as a [`std::path::Path`].
    ///
    /// See also [`Self::rel_path_raw`]
    pub fn rel_path(&self) -> Option<&std::path::Path> {
        self.rel_path_raw()
            .map(|cstr| std::path::Path::new(std::ffi::OsStr::from_bytes(cstr.to_bytes())))
    }

    /// Returns the path that does not have firmlinks as a [`std::path::Path`].
    ///
    /// See also [`Self::no_firmlink_path_raw`]
    pub fn no_firmlink_path(&self) -> Option<&std::path::Path> {
        self.no_firmlink_path_raw()
            .map(|cstr| std::path::Path::new(std::ffi::OsStr::from_bytes(cstr.to_bytes())))
    }
}

impl<'a> Default for Metadata<'a> {
    fn default() -> Self {
        Self::new()
    }
}
