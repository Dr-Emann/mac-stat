use crate::attr::AttributeSet;
use crate::time::FileTime;
use std::ffi::CStr;
use std::mem::MaybeUninit;

/// Macro for generating the Metadata struct and its methods.
///
/// Called by the registry's generate_metadata_struct_inner macro.
macro_rules! define_metadata {
    ($(
        $field_name:ident: $field_type:ty, $attr_const:expr, $doc:literal,
    )*) => {
        /// Represents the file metadata returned by the system.
        ///
        /// This struct provides safe access to the attributes requested in a
        /// metadata call. The data is borrowed from the underlying buffer,
        /// so this struct cannot outlive the buffer.
        pub struct Metadata<'a> {
            pub(crate) returned: AttributeSet, // What was actually returned by the system
            $(
                pub(crate) $field_name: MaybeUninit<$field_type>,
            )*
        }

        impl<'a> Metadata<'a> {
            /// Creates a new uninitialized [`Metadata`] instance.
            ///
            /// This is used internally during parsing to create a metadata struct
            /// with all fields uninitialized, which are then filled as they're parsed.
            pub(crate) const fn new_uninit() -> Self {
                Self {
                    returned: AttributeSet::empty(),
                    $(
                        $field_name: MaybeUninit::uninit(),
                    )*
                }
            }

            $(
                #[doc = $doc]
                pub fn $field_name(&self) -> Option<$field_type> {
                    if self.returned.contains($attr_const) {
                        Some(unsafe { self.$field_name.assume_init() })
                    } else {
                        None
                    }
                }
            )*
        }

        impl<'a> std::fmt::Debug for Metadata<'a> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("Metadata")
                    $(
                        .field(stringify!($field_name), &self.$field_name())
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
        // Process each field and filter out () types
        generate_metadata_process! {
            [],  // accumulated fields
            [$( { kind: $kind, name: $const_name | $field_name, type: $type, doc: $doc }, )*]  // remaining fields
        }
    };
}

/// helper macro to process fields recursively
macro_rules! generate_metadata_process {
    // base case: no more fields to process
    ([$( $field_name:ident: $field_type:ty, $attr_const:expr, $doc:literal, )*], []) => {
        define_metadata! {
            $( $field_name: $field_type, $attr_const, $doc, )*
        }
    };

    // skip () types
    ([$( $acc:tt )*], [{ kind: $kind:ident, name: $const_name:ident | $field_name:ident, type: (), doc: $doc:literal }, $( $rest:tt )*]) => {
        generate_metadata_process! {
            [$( $acc )*],
            [$( $rest )*]
        }
    };

    // handle cmn fields
    ([$( $acc:tt )*], [{ kind: cmn, name: $const_name:ident | $field_name:ident, type: $field_type:ty, doc: $doc:literal }, $( $rest:tt )*]) => {
        generate_metadata_process! {
            [$( $acc )* $field_name: $field_type, crate::attr::cmn::$const_name, $doc,],
            [$( $rest )*]
        }
    };

    // handle file fields
    ([$( $acc:tt )*], [{ kind: file, name: $const_name:ident | $field_name:ident, type: $field_type:ty, doc: $doc:literal }, $( $rest:tt )*]) => {
        generate_metadata_process! {
            [$( $acc )* $field_name: $field_type, crate::attr::file::$const_name, $doc,],
            [$( $rest )*]
        }
    };

    // handle dir fields
    ([$( $acc:tt )*], [{ kind: dir, name: $const_name:ident | $field_name:ident, type: $field_type:ty, doc: $doc:literal }, $( $rest:tt )*]) => {
        generate_metadata_process! {
            [$( $acc )* $field_name: $field_type, crate::attr::dir::$const_name, $doc,],
            [$( $rest )*]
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
}
