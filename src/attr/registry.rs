//! Central attribute registry and code generation macros.
//!
//! This module provides the single source of truth for all attribute definitions
//! and the macros that generate the various components of the attribute system.

/// The central registry of all attribute definitions.
///
/// This x-macro defines every attribute once and drives all code generation.
/// Each entry specifies:
/// - `kind`: The submodule (cmn, file, dir) - used to derive AttrGroup
/// - `name`: EnumName | CONST_NAME | field_name - the constant name and struct field name
/// - `type`: The Rust type for this attribute
/// - `attr_group_flag`: The libc constant for the attribute flag
/// - `parse`: The parse function to extract this attribute from the buffer
/// - `doc`: Documentation string for the attribute
macro_rules! with_attributes {
    ($macro_to_call:ident! $(,$args:tt)* $(,)?) => {
        $macro_to_call! {
            $($args,)*
            { kind: cmn, name: Error | ERROR | error, type: u32, attr_group: Common, attr_group_flag: crate::sys::ATTR_CMN_ERROR, parse: parse_direct::<u32>, doc: "Error code for directory entry processing. Only available when using getattrlistbulk operations." },

            // Common attributes (work for files and directories)
            { kind: cmn, name: Name | NAME | name, type: &'a CStr, attr_group: Common, attr_group_flag: libc::ATTR_CMN_NAME, parse: parse_attrref_cstr, doc: "The name of the file system object." },
            { kind: cmn, name: DeviceId | DEVICE_ID | device_id, type: libc::dev_t, attr_group: Common, attr_group_flag: libc::ATTR_CMN_DEVID, parse: parse_direct::<libc::dev_t>, doc: "The device number of the device on which this file system object's volume is mounted." },
            { kind: cmn, name: FilesystemId | FILESYSTEM_ID | filesystem_id, type: u64, attr_group: Common, attr_group_flag: libc::ATTR_CMN_FSID, parse: parse_direct::<u64>, doc: "The file system identifier for the volume on which the file system object resides." },
            { kind: cmn, name: ObjectType | OBJECT_TYPE | object_type, type: crate::sys::fsobj_type_t, attr_group: Common, attr_group_flag: libc::ATTR_CMN_OBJTYPE, parse: parse_direct::<crate::sys::fsobj_type_t>, doc: "Identifies the type of file system object." },
            { kind: cmn, name: ObjectTag | OBJECT_TAG | object_tag, type: crate::sys::fsobj_tag_t, attr_group: Common, attr_group_flag: libc::ATTR_CMN_OBJTAG, parse: parse_direct::<crate::sys::fsobj_tag_t>, doc: "Identifies the type of file system containing the object." },
            { kind: cmn, name: PermanentObjectId | PERMANENT_OBJECT_ID | object_permanent_id, type: crate::sys::fsobj_id_t, attr_group: Common, attr_group_flag: libc::ATTR_CMN_OBJPERMANENTID, parse: parse_direct::<crate::sys::fsobj_id_t>, doc: "A structure that uniquely and persistently identifies the file system object within its volume." },
            { kind: cmn, name: ParentObjectId | PARENT_OBJECT_ID | object_parent_object_id, type: crate::sys::fsobj_id_t, attr_group: Common, attr_group_flag: libc::ATTR_CMN_PAROBJID, parse: parse_direct::<crate::sys::fsobj_id_t>, doc: "A structure that uniquely identifies the parent directory of the file system object within a mounted volume." },
            { kind: cmn, name: Script | SCRIPT | script, type: crate::sys::text_encoding_t, attr_group: Common, attr_group_flag: libc::ATTR_CMN_SCRIPT, parse: parse_direct::<crate::sys::text_encoding_t>, doc: "A text encoding hint for the file system object's name." },
            { kind: cmn, name: CreationTime | CREATION_TIME | creation_time, type: FileTime, attr_group: Common, attr_group_flag: libc::ATTR_CMN_CRTIME, parse: parse_timespec_to_filetime, doc: "The time that the file system object was created." },
            { kind: cmn, name: ModificationTime | MODIFICATION_TIME | modification_time, type: FileTime, attr_group: Common, attr_group_flag: libc::ATTR_CMN_MODTIME, parse: parse_timespec_to_filetime, doc: "The time that the file system object was last modified." },
            { kind: cmn, name: ChangeTime | CHANGE_TIME | change_time, type: FileTime, attr_group: Common, attr_group_flag: libc::ATTR_CMN_CHGTIME, parse: parse_timespec_to_filetime, doc: "The time that the file system object's attributes were last modified." },
            { kind: cmn, name: AccessTime | ACCESS_TIME | access_time, type: FileTime, attr_group: Common, attr_group_flag: libc::ATTR_CMN_ACCTIME, parse: parse_timespec_to_filetime, doc: "The time that the file system object was last accessed." },
            { kind: cmn, name: BackupTime | BACKUP_TIME | backup_time, type: FileTime, attr_group: Common, attr_group_flag: libc::ATTR_CMN_BKUPTIME, parse: parse_timespec_to_filetime, doc: "The time that the file system object was last backed up." },
            { kind: cmn, name: FinderInfo | FINDER_INFO | finder_info, type: [u8; 32], attr_group: Common, attr_group_flag: libc::ATTR_CMN_FNDRINFO, parse: parse_direct::<[u8; 32]>, doc: "32 bytes of data for use by the Finder." },
            { kind: cmn, name: OwnerId | OWNER_ID | owner_id, type: libc::uid_t, attr_group: Common, attr_group_flag: libc::ATTR_CMN_OWNERID, parse: parse_direct::<libc::uid_t>, doc: "The owner of the file system object." },
            { kind: cmn, name: GroupId | GROUP_ID | group_id, type: libc::gid_t, attr_group: Common, attr_group_flag: libc::ATTR_CMN_GRPID, parse: parse_direct::<libc::gid_t>, doc: "The group of the file system object." },
            { kind: cmn, name: Permissions | PERMISSIONS | permissions, type: u32, attr_group: Common, attr_group_flag: libc::ATTR_CMN_ACCESSMASK, parse: parse_direct::<u32>, doc: "The access permissions of the file system object." },
            { kind: cmn, name: Flags | FLAGS | flags, type: u32, attr_group: Common, attr_group_flag: libc::ATTR_CMN_FLAGS, parse: parse_direct::<u32>, doc: "File flags." },
            { kind: cmn, name: GenerationCount | GENERATION_COUNT | generation_count, type: u32, attr_group: Common, attr_group_flag: libc::ATTR_CMN_GEN_COUNT, parse: parse_direct::<u32>, doc: "A non-zero monotonically increasing generation count for this file system object." },
            { kind: cmn, name: DocumentId | DOCUMENT_ID | document_id, type: u32, attr_group: Common, attr_group_flag: libc::ATTR_CMN_DOCUMENT_ID, parse: parse_direct::<u32>, doc: "The document id." },
            { kind: cmn, name: UserAccess | USER_ACCESS | user_access, type: u32, attr_group: Common, attr_group_flag: libc::ATTR_CMN_USERACCESS, parse: parse_direct::<u32>, doc: "The effective permissions of the current user for this file system object." },
            { kind: cmn, name: Uuid | UUID | uuid, type: u128, attr_group: Common, attr_group_flag: libc::ATTR_CMN_UUID, parse: parse_direct::<u128>, doc: "A GUID of the owner of the file system object." },
            { kind: cmn, name: GroupUuid | GROUP_UUID | group_uuid, type: u128, attr_group: Common, attr_group_flag: libc::ATTR_CMN_GRPUUID, parse: parse_direct::<u128>, doc: "A GUID of the group to which the file system object belongs." },
            { kind: cmn, name: FileId | FILE_ID | file_id, type: u64, attr_group: Common, attr_group_flag: libc::ATTR_CMN_FILEID, parse: parse_direct::<u64>, doc: "A unique identifier for the file system object within its mounted volume." },
            { kind: cmn, name: ParentId | PARENT_ID | parent_id, type: u64, attr_group: Common, attr_group_flag: libc::ATTR_CMN_PARENTID, parse: parse_direct::<u64>, doc: "An identifier that identifies the parent directory of the file system object." },
            { kind: cmn, name: FullPath | FULL_PATH | full_path, type: &'a CStr, attr_group: Common, attr_group_flag: libc::ATTR_CMN_FULLPATH, parse: parse_attrref_cstr, doc: "The full path (resolving all symlinks) to the file system object as a UTF-8 encoded, null terminated C string." },
            { kind: cmn, name: AddedTime | ADDED_TIME | added_time, type: FileTime, attr_group: Common, attr_group_flag: libc::ATTR_CMN_ADDEDTIME, parse: parse_timespec_to_filetime, doc: "The time that the file system object was created or renamed into its containing directory." },
            { kind: cmn, name: DataProtectFlags | DATA_PROTECT_FLAGS | data_protect_flags, type: u32, attr_group: Common, attr_group_flag: libc::ATTR_CMN_DATA_PROTECT_FLAGS, parse: parse_direct::<u32>, doc: "The file or directory's data protection class." },

            // Directory-specific attributes
            { kind: dir, name: DirLinkCount | LINK_COUNT | dir_link_count, type: u32, attr_group: Directory, attr_group_flag: libc::ATTR_DIR_LINKCOUNT, parse: parse_direct::<u32>, doc: "The number of hard links to the directory." },
            { kind: dir, name: DirEntryCount | ENTRY_COUNT | dir_entry_count, type: u32, attr_group: Directory, attr_group_flag: libc::ATTR_DIR_ENTRYCOUNT, parse: parse_direct::<u32>, doc: "The number of file system objects in the directory, not including any synthetic items." },
            { kind: dir, name: DirMountStatus | MOUNT_STATUS | dir_mount_status, type: u32, attr_group: Directory, attr_group_flag: libc::ATTR_DIR_MOUNTSTATUS, parse: parse_direct::<u32>, doc: "Flags describing what's mounted on the directory." },
            { kind: dir, name: DirAllocationSize | ALLOCATION_SIZE | dir_allocation_size, type: libc::off_t, attr_group: Directory, attr_group_flag: libc::ATTR_DIR_ALLOCSIZE, parse: parse_direct::<libc::off_t>, doc: "The number of bytes on disk used by the directory (the physical size)." },
            { kind: dir, name: DirOptimalBlockSize | OPTIMAL_BLOCK_SIZE | dir_optimal_block_size, type: u32, attr_group: Directory, attr_group_flag: libc::ATTR_DIR_IOBLOCKSIZE, parse: parse_direct::<u32>, doc: "The optimal block size when reading or writing data." },
            { kind: dir, name: DirDataLength | DATA_LENGTH | dir_data_length, type: libc::off_t, attr_group: Directory, attr_group_flag: libc::ATTR_DIR_DATALENGTH, parse: parse_direct::<libc::off_t>, doc: "The length of the directory in bytes (the logical size)." },

            // File-specific attributes
            { kind: file, name: FileLinkCount | LINK_COUNT | _file_link_count, type: (), attr_group: File, attr_group_flag: libc::ATTR_FILE_LINKCOUNT, parse: parse_consume::<u32>, doc: "The number of hard links to this file (not currently exposed in Metadata)." },
            { kind: file, name: FileTotalSize | TOTAL_SIZE | total_size, type: u64, attr_group: File, attr_group_flag: libc::ATTR_FILE_TOTALSIZE, parse: parse_off_t_as_u64, doc: "The total number of bytes in all forks of the file (the logical size)." },
            { kind: file, name: FileAllocationSize | ALLOCATION_SIZE | allocation_size, type: u64, attr_group: File, attr_group_flag: libc::ATTR_FILE_ALLOCSIZE, parse: parse_off_t_as_u64, doc: "A count of the bytes on disk used by all of the file's forks (the physical size)." },
            { kind: file, name: FileOptimalBlockSize | OPTIMAL_BLOCK_SIZE | optimal_block_size, type: u32, attr_group: File, attr_group_flag: libc::ATTR_FILE_IOBLOCKSIZE, parse: parse_direct::<u32>, doc: "The optimal block size when reading or writing this file's data." },
            { kind: file, name: FileClumpSize | CLUMP_SIZE | clump_size, type: u32, attr_group: File, attr_group_flag: crate::sys::ATTR_FILE_CLUMPSIZE, parse: parse_direct::<u32>, doc: "The allocation clump size for this file, in bytes." },
            { kind: file, name: FileDeviceType | DEVICE_TYPE | device_type, type: u32, attr_group: File, attr_group_flag: libc::ATTR_FILE_DEVTYPE, parse: parse_direct::<u32>, doc: "The device type for a special device file." },
            { kind: file, name: FileDataLength | DATA_LENGTH | data_length, type: u64, attr_group: File, attr_group_flag: libc::ATTR_FILE_DATALENGTH, parse: parse_off_t_as_u64, doc: "The length of the data fork in bytes (the logical size)." },
            { kind: file, name: FileDataAllocationSize | DATA_ALLOCATION_SIZE | data_allocation_size, type: u64, attr_group: File, attr_group_flag: libc::ATTR_FILE_DATAALLOCSIZE, parse: parse_off_t_as_u64, doc: "A count of the bytes on disk used by the data fork (the physical size)." },
            { kind: file, name: FileResourceLength | RESOURCE_LENGTH | resource_length, type: u64, attr_group: File, attr_group_flag: libc::ATTR_FILE_RSRCLENGTH, parse: parse_off_t_as_u64, doc: "The length of the resource fork in bytes (the logical size)." },
            { kind: file, name: FileResourceAllocationSize | RESOURCE_ALLOCATION_SIZE | resource_allocation_size, type: u64, attr_group: File, attr_group_flag: libc::ATTR_FILE_RSRCALLOCSIZE, parse: parse_off_t_as_u64, doc: "A count of the bytes on disk used by the resource fork (the physical size)." },

            // Extended common attributes (stored in forkattr when using FSOPT_ATTR_CMN_EXTENDED)
            { kind: cmn, name: RelPath | REL_PATH | rel_path, type: &'a CStr, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_RELPATH, parse: parse_attrref_cstr, doc: "Mount-relative path of the file system object." },
            { kind: cmn, name: PrivateSize | PRIVATE_SIZE | private_size, type: u64, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_PRIVATESIZE, parse: parse_off_t_as_u64, doc: "The number of bytes that are not trapped inside a clone or snapshot." },
            { kind: cmn, name: LinkId | LINK_ID | link_id, type: u64, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_LINKID, parse: parse_direct::<u64>, doc: "Unique identifier for the file system object within a mounted volume." },
            { kind: cmn, name: NoFirmlinkPath | NO_FIRMLINK_PATH | no_firmlink_path, type: &'a CStr, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_NOFIRMLINKPATH, parse: parse_attrref_cstr, doc: "Path that does not have firmlinks." },
            { kind: cmn, name: RealDevId | REAL_DEV_ID | real_dev_id, type: libc::dev_t, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_REALDEVID, parse: parse_direct::<libc::dev_t>, doc: "Real device number of the device on which this file system object's volume is mounted." },
            { kind: cmn, name: RealFsId | REAL_FS_ID | real_fs_id, type: u64, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_REALFSID, parse: parse_direct::<u64>, doc: "Real file system identifier for the volume." },
            { kind: cmn, name: CloneId | CLONE_ID | clone_id, type: u64, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_CLONEID, parse: parse_direct::<u64>, doc: "Unique identifier for the data stream associated with the file system object." },
            { kind: cmn, name: ExtFlags | EXT_FLAGS | ext_flags, type: u64, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_EXT_FLAGS, parse: parse_direct::<u64>, doc: "Additional flags with information about the file." },
            { kind: cmn, name: RecursiveGenCount | RECURSIVE_GEN_COUNT | recursive_gen_count, type: u64, attr_group: ExtendedCommon, attr_group_flag: libc::ATTR_CMNEXT_RECURSIVE_GENCOUNT, parse: parse_direct::<u64>, doc: "Recursive generation count of a directory marked as maintain-dir-stats." }
        }
    };
}

/// Generate the AttributeKindInner enum from the attribute registry.
///
/// This creates the enum with all variants in the exact order they appear
/// in the registry, which is critical for the unsafe transmute in iterators.
macro_rules! generate_attribute_kind_enum {
    {
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    } => {
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub(crate) enum AttributeKindInner {
            $(
                #[doc = $doc]
                $enum_name,
            )*
        }
    };
}

/// generate the get_attr_info method from the attribute registry.
///
/// this creates the match arms that map each attribute to its AttrGroup and flag.
macro_rules! generate_get_attr_info {
    {
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    } => {
        impl AttributeKind {
            /// returns the attribute group and flag for this attribute.
            ///
            /// this specifies which field in `libc::attrlist` should be used and what flag
            /// should be set to request this particular attribute.
            pub(crate) fn get_attr_info(self) -> AttrGroup {
                use crate::attr::AttrGroup;

                match self.0 {
                    $(
                        AttributeKindInner::$enum_name => AttrGroup::$attr_group($flag),
                    )*
                }
            }
        }
    };
}

/// generate the parse_from_buffer method from the attribute registry.
///
/// this creates the match arms that parse each attribute using its specified parse function.
macro_rules! generate_parse_from_buffer {
    {
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    } => {
        impl AttributeKind {
            /// parse this attribute from a buffer into the destination metadata.
            ///
            /// this function reads the appropriate data type for this attribute from the buffer
            /// and stores it in the corresponding field of the metadata. the buffer reference
            /// is advanced past the consumed data.
            ///
            /// returns `some(())` on successful parsing, `none` if parsing fails.
            pub(crate) fn parse_from_buffer<'a>(
                self,
                buf: &mut &'a [u8],
                dst: &mut crate::metadata::Metadata<'a>,
            ) -> Option<()> {
                use crate::attr::parse::*;

                match self.0 {
                    $(
                        AttributeKindInner::$enum_name => {
                            generate_parse_field!($field_name, $type, $parse_fn, dst, buf)
                        }
                    )*
                }
                Some(())
            }
        }
    };
}

/// generate const exports for each submodule from the attribute registry.
///
/// this creates the const definitions that are exported in cmn.rs, file.rs, and dir.rs.
macro_rules! generate_submodule_consts {
    (
        $(
            { kind: $kind:ident, name: $enum_name:ident | $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    ) => {
        // generate consts for common attributes
        pub mod cmn{
           //! Common attributes for all filesystem objects.
           //!
           //! These attributes work for files, directories, symlinks, and other filesystem objects.
           //! They can be freely mixed with [`file`](crate::attr::file) and
           //! [`directory`](crate::attr::dir) attributes in the same request.

            use $crate::attr::{AttributeKind, AttributeKindInner};
            $(
                $crate::attr::registry::generate_submodule_const!(cmn, $kind, $enum_name, $const_name, $doc);
            )*
        }

        // generate consts for file attributes
        pub mod file {
            //! Attributes for files and other non-directory objects.
            //!
            //! These attributes apply to files, symlinks, device nodes, and other non-directory
            //! filesystem objects. When requested for directories, they will be silently ignored
            //! and not included in the returned metadata.
            //!
            //! These attributes can be freely mixed with [`common`](crate::attr::cmn) and
            //! [`directory`](crate::attr::dir) attributes in the same request.

            use $crate::attr::{AttributeKind, AttributeKindInner};
            $(
                $crate::attr::registry::generate_submodule_const!(file, $kind, $enum_name, $const_name, $doc);
            )*
        }

        // generate consts for directory attributes
        pub mod dir {
            //! Directory-specific attributes.
            //!
            //! These attributes apply only to directories. When requested for files or other
            //! non-directory objects, they will be silently ignored and not included in the
            //! returned metadata.
            //!
            //! These attributes can be freely mixed with [`common`](crate::attr::cmn) and
            //! [`file`](crate::attr::file) attributes in the same request.

            use $crate::attr::{AttributeKind, AttributeKindInner};
            $(
                $crate::attr::registry::generate_submodule_const!(dir, $kind, $enum_name, $const_name, $doc);
            )*
        }
    };
}

/// generate the metadata struct definition from the attribute registry.
///
/// this creates the call to define_metadata! with all the fields.
/// we need to filter out () types which are not exposed in the metadata struct.
macro_rules! generate_metadata_struct {
    (
        $(
            { kind: $kind:ident, name: $const_name:ident | $field_name:ident, type: $type:ty, attr_group: $attr_group:ident, attr_group_flag: $flag:expr, parse: $parse_fn:expr, doc: $doc:literal }
        ),* $(,)?
    ) => {
        // first pass: collect all non-() fields with proper const paths
        generate_metadata_struct_inner! {
            fields: [],
            remaining: [ $( { kind: $kind, name: $const_name | $field_name, type: $type, flag: $flag, doc: $doc }, )* ]
        }
    };
}

/// inner macro to recursively process fields and build up the final list.
macro_rules! generate_metadata_struct_inner {
    // base case: no more fields to process, generate the struct
    (fields: [ $( $field_name:ident: $field_type:ty, $flag:expr, $doc:literal, )* ], remaining: []) => {
        crate::metadata::define_metadata! {
            $( $field_name: $field_type, $flag, $doc, )*
        }
    };

    // skip () types and _file_link_count
    (fields: [ $( $existing_field:tt )* ], remaining: [ { kind: $kind:ident, name: $const_name:ident | _file_link_count, type: (), flag: $flag:expr, doc: $doc:literal }, $( $rest:tt )* ]) => {
        generate_metadata_struct_inner! {
            fields: [ $( $existing_field )* ],
            remaining: [ $( $rest )* ]
        }
    };

    // skip other () types
    (fields: [ $( $existing_field:tt )* ], remaining: [ { kind: $kind:ident, name: $const_name:ident | $field_name:ident, type: (), flag: $flag:expr, doc: $doc:literal }, $( $rest:tt )* ]) => {
        generate_metadata_struct_inner! {
            fields: [ $( $existing_field )* ],
            remaining: [ $( $rest )* ]
        }
    };

    // process cmn fields
    (fields: [ $( $existing_field:tt )* ], remaining: [ { kind: cmn, name: $const_name:ident | $field_name:ident, type: $field_type:ty, flag: $flag:expr, doc: $doc:literal }, $( $rest:tt )* ]) => {
        generate_metadata_struct_inner! {
            fields: [ $( $existing_field )* $field_name: $field_type, crate::attr::cmn::$const_name, $doc, ],
            remaining: [ $( $rest )* ]
        }
    };

    // process file fields
    (fields: [ $( $existing_field:tt )* ], remaining: [ { kind: file, name: $const_name:ident | $field_name:ident, type: $field_type:ty, flag: $flag:expr, doc: $doc:literal }, $( $rest:tt )* ]) => {
        generate_metadata_struct_inner! {
            fields: [ $( $existing_field )* $field_name: $field_type, crate::attr::file::$const_name, $doc, ],
            remaining: [ $( $rest )* ]
        }
    };

    // process dir fields
    (fields: [ $( $existing_field:tt )* ], remaining: [ { kind: dir, name: $const_name:ident | $field_name:ident, type: $field_type:ty, flag: $flag:expr, doc: $doc:literal }, $( $rest:tt )* ]) => {
        generate_metadata_struct_inner! {
            fields: [ $( $existing_field )* $field_name: $field_type, crate::attr::dir::$const_name, $doc, ],
            remaining: [ $( $rest )* ]
        }
    };
}

/// generate a const definition for a specific submodule.
macro_rules! generate_submodule_const {
    (cmn, cmn, $enum_name:ident, $const_name:ident, $doc:literal) => {
        #[doc = $doc]
        pub const $const_name: AttributeKind = AttributeKind::new(AttributeKindInner::$enum_name);
    };
    (file, file, $enum_name:ident, $const_name:ident, $doc:literal) => {
        #[doc = $doc]
        pub const $const_name: AttributeKind = AttributeKind::new(AttributeKindInner::$enum_name);
    };
    (dir, dir, $enum_name:ident, $const_name:ident, $doc:literal) => {
        #[doc = $doc]
        pub const $const_name: AttributeKind = AttributeKind::new(AttributeKindInner::$enum_name);
    };
    ($target:ident, $other:ident, $enum_name:ident, $const_name:ident, $doc:literal) => {
        // don't generate anything if kinds don't match
    };
}

pub(crate) use generate_attribute_kind_enum;
pub(crate) use generate_get_attr_info;
pub(crate) use generate_metadata_struct;
pub(crate) use generate_parse_from_buffer;
pub(crate) use generate_submodule_const;
pub(crate) use generate_submodule_consts;
pub(crate) use with_attributes;
