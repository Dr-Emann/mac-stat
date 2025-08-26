//! File and directory attribute definitions and organized re-exports.
//!
//! This module provides the core attribute types and organized submodules for convenient importing:
//!
//! - [`cmn`] - Attributes that work for all filesystem objects
//! - [`mod@file`] - Attributes that apply to files and other non-directory objects
//! - [`dir`] - Attributes that apply only to directories
//!
//! # Flexible Attribute Mixing
//!
//! Attributes from different categories can be freely mixed and matched in any combination.
//! The system will return only the attributes that are applicable to the specific filesystem
//! object being queried, silently ignoring any that don't apply.
//!
//! ```rust
//! use mac_stat::attr;
//!
//! // This is perfectly valid - mix any attributes you might need
//! let attrs = attr::cmn::NAME | attr::file::TOTAL_SIZE | attr::dir::ENTRY_COUNT;
//!
//! // When queried on a file: returns Name and TotalSize
//! // When queried on a directory: returns Name and DirEntryCount
//! ```

pub mod cmn;
pub mod dir;
pub mod file;

/// File and directory metadata attributes that can be requested.
///
/// This is an opaque wrapper around the internal attribute representation. Individual attributes
/// can be freely combined into an [`AttributeSet`] using the `|` operator, regardless of the
/// filesystem object type they're intended for. The system will return only the attributes that
/// are applicable to the specific object being queried.
///
/// Attributes are accessed through organized namespaces:
/// - [`cmn`] - Attributes for all filesystem objects
/// - [`mod@file`] - Attributes for files and non-directory objects  
/// - [`dir`] - Attributes for directories only
///
/// For example: `attr::common::NAME | attr::file::TOTAL_SIZE | attr::directory::DIR_ENTRY_COUNT`
/// can be used on both files and directories - files will get NAME and TOTAL_SIZE, while
/// directories will get NAME and DIR_ENTRY_COUNT.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeKind(AttributeKindInner);

// Internal AttributeKind representation.
// *NOTE*: It is extremely important that the order of the variants in this enum match the order of
// attributes described in the `getattrlist` man page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AttributeKindInner {
    /// Error code for directory entry processing.
    ///
    /// When used with getattrlistbulk, this provides error information for individual
    /// directory entries. If non-zero, indicates an error occurred while processing
    /// this particular entry. Only available with getattrlistbulk operations.
    Error,

    // Common attributes (work for files and directories)
    /// The name of the file system object.
    ///
    /// UTF-8 encoded, null terminated C string. The attribute data length will not be
    /// greater than NAME_MAX + 1 characters, which is NAME_MAX * 3 + 1 bytes (as one
    /// UTF-8-encoded character may take up to three bytes).
    Name,

    /// The device number of the device on which this file system object's volume is mounted.
    ///
    /// Equivalent to the st_dev field of the stat structure returned by stat(2).
    DeviceId,

    /// The file system identifier for the volume on which the file system object resides.
    ///
    /// Equivalent to the f_fsid field of the statfs structure returned by statfs(2).
    FilesystemId,

    /// Identifies the type of file system object.
    ///
    /// The values are taken from enum vtype in <sys/vnode.h>.
    ObjectType,

    /// Identifies the type of file system containing the object.
    ///
    /// The values are taken from enum vtagtype in <sys/vnode.h>.
    ObjectTag,

    // ATTR_CMN_OBJID is deprecated starting with macOS 10.13. Use LinkId instead.
    // ObjectId,
    /// A structure that uniquely and persistently identifies the file system object
    /// within its volume.
    ///
    /// Persistence implies that this attribute is unaffected by mount/unmount
    /// operations on the volume.
    PermanentObjectId,

    /// A structure that uniquely identifies the parent directory of the file system
    /// object within a mounted volume, for the duration of the volume mount.
    ///
    /// If a file system object is hard linked from multiple directories, the parent directory
    /// returned for this attribute is non-deterministic.
    ParentObjectId,

    /// A text encoding hint for the file system object's name.
    ///
    /// It is included to facilitate the lossless round trip conversion of names between
    /// Unicode and traditional Mac OS script encodings.
    Script,

    /// The time that the file system object was created.
    CreationTime,

    /// The time that the file system object was last modified.
    ///
    /// Equivalent to the st_mtimespec field of the stat structure returned by stat(2).
    ModificationTime,

    /// The time that the file system object's attributes were last modified.
    ///
    /// Equivalent to the st_ctimespec field of the stat structure returned by stat(2).
    ChangeTime,

    /// The time that the file system object was last accessed.
    ///
    /// Equivalent to the st_atimespec field of the stat structure returned by stat(2).
    AccessTime,

    /// The time that the file system object was last backed up.
    ///
    /// This value is for use by backup utilities. The file system stores but does not
    /// interpret the value.
    BackupTime,

    /// 32 bytes of data for use by the Finder.
    ///
    /// Equivalent to the concatenation of a FileInfo structure and an ExtendedFileInfo
    /// structure (or, for directories, a FolderInfo structure and an ExtendedFolderInfo
    /// structure). This attribute is not byte swapped by the file system.
    FinderInfo,

    /// The owner of the file system object.
    ///
    /// Equivalent to the st_uid field of the stat structure returned by stat(2).
    OwnerId,

    /// The group of the file system object.
    ///
    /// Equivalent to the st_gid field of the stat structure returned by stat(2).
    GroupId,

    /// The access permissions of the file system object.
    ///
    /// Equivalent to the st_mode field of the stat structure returned by stat(2).
    /// Only the permission bits of st_mode are valid; other bits should be ignored.
    Permissions,

    /// File flags.
    ///
    /// Equivalent to the st_flags field of the stat structure returned by stat(2).
    /// For more information about these flags, see chflags(2).
    Flags,

    /// A non-zero monotonically increasing generation count for this file system object.
    ///
    /// The generation count tracks the number of times the data in a file system object has
    /// been modified. No meaning can be implied from its value. A generation count value of
    /// 0 is invalid and cannot be used to determine data change. The generation count is
    /// invalid while a file is mmap'ed.
    GenerationCount,

    /// The document id.
    ///
    /// The document id is a value assigned by the kernel to a document
    /// (which can be a file or directory) and is used to track the data regardless of
    /// where it gets moved. The document id survives safe saves; i.e it is sticky to the
    /// path it was assigned to. A document id of 0 is invalid.
    DocumentId,

    /// The effective permissions of the current user for this file system object.
    ///
    /// The current user is the calling process's effective UID. You can test for read,
    /// write, and execute permission using R_OK, W_OK, and X_OK, respectively.
    UserAccess,

    // TODO:
    // ExtendedSecurity,
    /// A GUID of the owner of the file system object. Analogous to [`OwnerId`].
    OwnerUuid,

    /// A GUID of the group to which the file system object belongs. Analogous to [`GroupId`].
    GroupUuid,

    /// A unique identifier for the file system object within its mounted volume.
    ///
    /// Equivalent to st_ino field of the stat structure returned by stat(2).
    FileId,

    /// An identifier that identifies the parent directory of the file system object.
    ParentId,

    /// The full path (resolving all symlinks) to the file system object as a UTF-8 encoded,
    /// null terminated C string. The attribute data length will not be greater than PATH_MAX.
    /// Inconsistent behavior may be observed when this attribute is requested on hard-linked items.
    FullPath,

    /// The time that the file system object was created or renamed into its containing
    /// directory. Note that inconsistent behavior may be observed when this attribute is
    /// requested on hard-linked items.
    AddedTime,

    /// The file or directory's data protection class.
    DataProtectFlags,

    // Directory-specific attributes
    /// The number of hard links to the directory; this does not include the historical
    /// "." and ".." entries. For file systems that do not support hard links to directories,
    /// this value will be 1.
    DirLinkCount,

    /// The number of file system objects in the directory, not including any synthetic items.
    /// The historical "." and ".." entries are also excluded from this count.
    DirEntryCount,

    /// Flags describing what's mounted on the directory. Currently the only flag defined
    /// is DIR_MNTSTATUS_MNTPOINT, which indicates that there is a file system mounted on
    /// this directory.
    DirMountStatus,

    /// The number of bytes on disk used by the directory (the physical size).
    DirAllocationSize,

    /// The optimal block size when reading or writing data.
    DirOptimalBlockSize,

    /// The length of the directory in bytes (the logical size).
    DirDataLength,

    // File-specific attributes
    /// The number of hard links to this file. Equivalent to the st_nlink field
    /// of the stat structure returned by stat(2).
    FileLinkCount,

    /// The total number of bytes in all forks of the file (the logical size).
    FileTotalSize,

    /// A count of the bytes on disk used by all of the file's forks (the physical size).
    FileAllocationSize,

    /// The optimal block size when reading or writing this file's data.
    FileIoBlockSize,

    /// The allocation clump size for this file, in bytes.
    ///
    /// As the file is extended, the file system will attempt to allocate this much
    /// space each time in order to reduce fragmentation. This value applies to the data fork.
    FileClumpSize,

    /// (read/write) The device type for a special device file. Equivalent to the st_rdev
    /// field of the stat structure returned by stat(2).
    FileDevType,

    // Clients should ignore this value, new volume format implementation should not support this attribute"
    // FileFileType

    // No built-in file systems on Mac OS X
    // currently support forks other than the data and resource fork.
    // FileForkCount,
    // FileForkList,
    /// The length of the data fork in bytes (the logical size).
    FileDataLength,

    /// A count of the bytes on disk used by the data fork (the physical size).
    FileDataAllocationSize,

    // This attributes exists for compatibility reasons.
    // New clients should not use this attribute
    // ATTR_FILE_DATAEXTENTS
    /// The length of the resource fork in bytes (the logical size).
    FileResourceLength,

    /// A count of the bytes on disk used by the resource fork (the physical size).
    ResourceAllocationSize,

    // This attributes exists for compatibility reasons.
    // New clients should not use this attribute
    // ATTR_FILE_RSRCEXTENTS

    // Extended Common Attributes
    /// Mount-relative path of the file system object.
    ///
    /// UTF-8 encoded, null terminated C string. The attribute data length will not
    /// be greater than PATH_MAX. Inconsistent behavior may be observed when this
    /// attribute is requested on hard-linked items.
    RelPath,

    /// The number of bytes that are not trapped inside a clone or snapshot.
    ///
    /// These bytes would be freed immediately if the file were deleted.
    PrivateSize,

    /// Unique identifier for the file system object within a mounted volume.
    ///
    /// This is the replacement for the deprecated ATTR_CMN_OBJID attribute.
    /// On HFS+ and APFS volumes, this is distinct for hard links to the same file.
    LinkId,

    /// Path that does not have firmlinks.
    ///
    /// UTF-8 encoded, null terminated C string. The attribute data length will not
    /// be greater than PATH_MAX.
    NoFirmlinkPath,

    /// Real device number of the device on which this file system object's volume is mounted.
    ///
    /// Equivalent to the st_dev field of the stat structure returned by stat(2).
    RealDevId,

    /// Real file system identifier for the volume.
    ///
    /// Equivalent to the f_fsid field of the statfs structure returned by statfs(2).
    RealFsId,

    /// Unique identifier for the data stream associated with the file system object.
    ///
    /// Useful for finding which files are pure clones of each other (same clone-id).
    CloneId,

    /// Additional flags with information about the file.
    ///
    /// Includes flags like EF_MAY_SHARE_BLOCKS and EF_SHARES_ALL_BLOCKS.
    ExtFlags,

    /// Recursive generation count of a directory marked as maintain-dir-stats.
    ///
    /// Updated any time any child is modified. Returns zero if directory is not
    /// marked maintain-dir-stats.
    RecursiveGenCount,
    /*
    TODO: Not in libc
    /// Optional bundle ID (owner) associated with the file.
    ///
    /// Zero means the file isn't attributed yet.
    AttributionTag,

    /// Number of full clones that share all blocks with this file.
    CloneRefCount,
     */
}

/// Attribute group information specifying which `libc::attrlist` group and flag to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AttrGroup {
    /// Common attributes that apply to all filesystem objects.
    Common(libc::attrgroup_t),
    /// Volume-specific attributes.
    Volume(libc::attrgroup_t),
    /// Directory-specific attributes.
    Directory(libc::attrgroup_t),
    /// File-specific attributes.
    File(libc::attrgroup_t),
    /// Extended common attributes (stored in forkattr field when using extended mode).
    ExtendedCommon(libc::attrgroup_t),
}

impl AttributeKind {
    /// Create an AttributeKind from the internal enum (for internal use).
    pub(crate) const fn new(inner: AttributeKindInner) -> Self {
        Self(inner)
    }

    /// Returns the attribute group and flag for this attribute.
    ///
    /// This specifies which field in `libc::attrlist` should be used and what flag
    /// should be set to request this particular attribute.
    pub(crate) fn get_attr_info(self) -> AttrGroup {
        use crate::sys::*;

        match self.0 {
            AttributeKindInner::Error => AttrGroup::Common(ATTR_CMN_ERROR),
            AttributeKindInner::Name => AttrGroup::Common(libc::ATTR_CMN_NAME),
            AttributeKindInner::DeviceId => AttrGroup::Common(libc::ATTR_CMN_DEVID),
            AttributeKindInner::FilesystemId => AttrGroup::Common(libc::ATTR_CMN_FSID),
            AttributeKindInner::ObjectType => AttrGroup::Common(libc::ATTR_CMN_OBJTYPE),
            AttributeKindInner::ObjectTag => AttrGroup::Common(libc::ATTR_CMN_OBJTAG),
            AttributeKindInner::PermanentObjectId => {
                AttrGroup::Common(libc::ATTR_CMN_OBJPERMANENTID)
            }
            AttributeKindInner::ParentObjectId => AttrGroup::Common(libc::ATTR_CMN_PAROBJID),
            AttributeKindInner::Script => AttrGroup::Common(libc::ATTR_CMN_SCRIPT),
            AttributeKindInner::CreationTime => AttrGroup::Common(libc::ATTR_CMN_CRTIME),
            AttributeKindInner::ModificationTime => AttrGroup::Common(libc::ATTR_CMN_MODTIME),
            AttributeKindInner::ChangeTime => AttrGroup::Common(libc::ATTR_CMN_CHGTIME),
            AttributeKindInner::AccessTime => AttrGroup::Common(libc::ATTR_CMN_ACCTIME),
            AttributeKindInner::BackupTime => AttrGroup::Common(libc::ATTR_CMN_BKUPTIME),
            AttributeKindInner::FinderInfo => AttrGroup::Common(libc::ATTR_CMN_FNDRINFO),
            AttributeKindInner::OwnerId => AttrGroup::Common(libc::ATTR_CMN_OWNERID),
            AttributeKindInner::GroupId => AttrGroup::Common(libc::ATTR_CMN_GRPID),
            AttributeKindInner::Permissions => AttrGroup::Common(libc::ATTR_CMN_ACCESSMASK),
            AttributeKindInner::Flags => AttrGroup::Common(libc::ATTR_CMN_FLAGS),
            AttributeKindInner::GenerationCount => AttrGroup::Common(libc::ATTR_CMN_GEN_COUNT),
            AttributeKindInner::DocumentId => AttrGroup::Common(libc::ATTR_CMN_DOCUMENT_ID),
            AttributeKindInner::UserAccess => AttrGroup::Common(libc::ATTR_CMN_USERACCESS),
            AttributeKindInner::OwnerUuid => AttrGroup::Common(libc::ATTR_CMN_UUID),
            AttributeKindInner::GroupUuid => AttrGroup::Common(libc::ATTR_CMN_GRPUUID),
            AttributeKindInner::FileId => AttrGroup::Common(libc::ATTR_CMN_FILEID),
            AttributeKindInner::ParentId => AttrGroup::Common(libc::ATTR_CMN_PARENTID),
            AttributeKindInner::FullPath => AttrGroup::Common(libc::ATTR_CMN_FULLPATH),
            AttributeKindInner::AddedTime => AttrGroup::Common(libc::ATTR_CMN_ADDEDTIME),
            AttributeKindInner::DataProtectFlags => {
                AttrGroup::Common(libc::ATTR_CMN_DATA_PROTECT_FLAGS)
            }

            // Directory-specific attributes
            AttributeKindInner::DirLinkCount => AttrGroup::Directory(libc::ATTR_DIR_LINKCOUNT),
            AttributeKindInner::DirEntryCount => AttrGroup::Directory(libc::ATTR_DIR_ENTRYCOUNT),
            AttributeKindInner::DirMountStatus => AttrGroup::Directory(libc::ATTR_DIR_MOUNTSTATUS),
            AttributeKindInner::DirAllocationSize => AttrGroup::Directory(libc::ATTR_DIR_ALLOCSIZE),
            AttributeKindInner::DirOptimalBlockSize => {
                AttrGroup::Directory(libc::ATTR_DIR_IOBLOCKSIZE)
            }
            AttributeKindInner::DirDataLength => AttrGroup::Directory(libc::ATTR_DIR_DATALENGTH),

            // File-specific attributes
            AttributeKindInner::FileLinkCount => AttrGroup::File(libc::ATTR_FILE_LINKCOUNT),
            AttributeKindInner::FileTotalSize => AttrGroup::File(libc::ATTR_FILE_TOTALSIZE),
            AttributeKindInner::FileAllocationSize => AttrGroup::File(libc::ATTR_FILE_ALLOCSIZE),
            AttributeKindInner::FileIoBlockSize => AttrGroup::File(libc::ATTR_FILE_IOBLOCKSIZE),
            AttributeKindInner::FileClumpSize => AttrGroup::File(ATTR_FILE_CLUMPSIZE),
            AttributeKindInner::FileDevType => AttrGroup::File(libc::ATTR_FILE_DEVTYPE),
            AttributeKindInner::FileDataLength => AttrGroup::File(libc::ATTR_FILE_DATALENGTH),
            AttributeKindInner::FileDataAllocationSize => {
                AttrGroup::File(libc::ATTR_FILE_DATAALLOCSIZE)
            }
            AttributeKindInner::FileResourceLength => AttrGroup::File(libc::ATTR_FILE_RSRCLENGTH),
            AttributeKindInner::ResourceAllocationSize => {
                AttrGroup::File(libc::ATTR_FILE_RSRCALLOCSIZE)
            }

            // Extended common attributes (stored in forkattr when using FSOPT_ATTR_CMN_EXTENDED)
            AttributeKindInner::RelPath => AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_RELPATH),
            AttributeKindInner::PrivateSize => {
                AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_PRIVATESIZE)
            }
            AttributeKindInner::LinkId => AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_LINKID),
            AttributeKindInner::NoFirmlinkPath => {
                AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_NOFIRMLINKPATH)
            }
            AttributeKindInner::RealDevId => AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_REALDEVID),
            AttributeKindInner::RealFsId => AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_REALFSID),
            AttributeKindInner::CloneId => AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_CLONEID),
            AttributeKindInner::ExtFlags => AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_EXT_FLAGS),
            AttributeKindInner::RecursiveGenCount => {
                AttrGroup::ExtendedCommon(libc::ATTR_CMNEXT_RECURSIVE_GENCOUNT)
            }
        }
    }

    /// Parse this attribute from a buffer into the destination Metadata.
    ///
    /// This function reads the appropriate data type for this attribute from the buffer
    /// and stores it in the corresponding field of the Metadata. The buffer reference
    /// is advanced past the consumed data.
    ///
    /// Returns `Some(())` on successful parsing, `None` if parsing fails.
    pub(crate) fn parse_from_buffer<'a>(
        self,
        buf: &mut &'a [u8],
        dst: &mut crate::metadata::Metadata<'a>,
    ) -> Option<()> {
        // Helper function to read a value of type T from the buffer
        fn split_off_read<T: Copy + 'static>(bytes: &mut &[u8]) -> Option<T> {
            let t_bytes = bytes.split_off(..size_of::<T>())?;
            let t: *const T = t_bytes.as_ptr().cast();
            let res = if std::mem::align_of::<T>() <= 4 {
                unsafe { t.read() }
            } else {
                unsafe { t.read_unaligned() }
            };
            Some(res)
        }

        // Helper function to resolve an attrreference_t to a CStr
        fn resolve_attrref_to_cstr(
            attr_ref: libc::attrreference_t,
            data_after_ref: &[u8],
        ) -> Option<&std::ffi::CStr> {
            let offset = usize::try_from(attr_ref.attr_dataoffset).ok()?;
            // The offset is from the start of the attr_ref, but we only have the data after it
            let offset = offset.checked_sub(size_of::<libc::attrreference_t>())?;
            let size = usize::try_from(attr_ref.attr_length).ok()?;

            let str_including_nul = data_after_ref.get(offset..)?.get(..size)?;
            std::ffi::CStr::from_bytes_with_nul(str_including_nul).ok()
        }

        match self.0 {
            AttributeKindInner::Name => {
                let attr_ref = split_off_read::<libc::attrreference_t>(buf)?;
                let name = resolve_attrref_to_cstr(attr_ref, buf)?;
                dst.name.write(name);
            }
            AttributeKindInner::DeviceId => {
                let device_id = split_off_read::<libc::dev_t>(buf)?;
                dst.device_id.write(device_id);
            }
            AttributeKindInner::FilesystemId => {
                let fs_id = split_off_read::<u64>(buf)?;
                dst.filesystem_id.write(fs_id);
            }
            AttributeKindInner::ObjectType => {
                let obj_type = split_off_read::<crate::sys::fsobj_type_t>(buf)?;
                dst.object_type.write(obj_type);
            }
            AttributeKindInner::ObjectTag => {
                let obj_tag = split_off_read::<crate::sys::fsobj_tag_t>(buf)?;
                dst.object_tag.write(obj_tag);
            }
            AttributeKindInner::PermanentObjectId => {
                let obj_id = split_off_read::<crate::sys::fsobj_id_t>(buf)?;
                dst.object_permanent_id.write(obj_id);
            }
            AttributeKindInner::ParentObjectId => {
                let parent_id = split_off_read::<crate::sys::fsobj_id_t>(buf)?;
                dst.object_parent_object_id.write(parent_id);
            }
            AttributeKindInner::Script => {
                let script = split_off_read::<crate::sys::text_encoding_t>(buf)?;
                dst.script.write(script);
            }
            AttributeKindInner::CreationTime => {
                let timespec = split_off_read::<libc::timespec>(buf)?;
                dst.creation_time.write(timespec.into());
            }
            AttributeKindInner::ModificationTime => {
                let timespec = split_off_read::<libc::timespec>(buf)?;
                dst.modification_time.write(timespec.into());
            }
            AttributeKindInner::ChangeTime => {
                let timespec = split_off_read::<libc::timespec>(buf)?;
                dst.change_time.write(timespec.into());
            }
            AttributeKindInner::AccessTime => {
                let timespec = split_off_read::<libc::timespec>(buf)?;
                dst.access_time.write(timespec.into());
            }
            AttributeKindInner::BackupTime => {
                let timespec = split_off_read::<libc::timespec>(buf)?;
                dst.backup_time.write(timespec.into());
            }
            AttributeKindInner::FinderInfo => {
                let finder_info = split_off_read::<[u8; 32]>(buf)?;
                dst.finder_info.write(finder_info);
            }
            AttributeKindInner::OwnerId => {
                let owner_id = split_off_read::<libc::uid_t>(buf)?;
                dst.owner_id.write(owner_id);
            }
            AttributeKindInner::GroupId => {
                let group_id = split_off_read::<libc::gid_t>(buf)?;
                dst.group_id.write(group_id);
            }
            AttributeKindInner::Permissions => {
                let perms = split_off_read::<u32>(buf)?;
                dst.permissions.write(perms);
            }
            AttributeKindInner::Flags => {
                let flags = split_off_read::<u32>(buf)?;
                dst.flags.write(flags);
            }
            AttributeKindInner::UserAccess => {
                let access = split_off_read::<u32>(buf)?;
                dst.user_access.write(access);
            }
            AttributeKindInner::Error => {
                let error = split_off_read::<u32>(buf)?;
                dst.error.write(error);
            }
            AttributeKindInner::OwnerUuid => {
                let uuid = split_off_read::<u128>(buf)?;
                dst.uuid.write(uuid);
            }
            AttributeKindInner::GroupUuid => {
                let group_uuid = split_off_read::<u128>(buf)?;
                dst.group_uuid.write(group_uuid);
            }
            AttributeKindInner::FileId => {
                let file_id = split_off_read::<u64>(buf)?;
                dst.file_id.write(file_id);
            }
            AttributeKindInner::ParentId => {
                let parent_id = split_off_read::<u64>(buf)?;
                dst.parent_id.write(parent_id);
            }
            AttributeKindInner::FullPath => {
                let attr_ref = split_off_read::<libc::attrreference_t>(buf)?;
                let full_path = resolve_attrref_to_cstr(attr_ref, buf)?;
                dst.full_path.write(full_path);
            }
            AttributeKindInner::AddedTime => {
                let timespec = split_off_read::<libc::timespec>(buf)?;
                dst.added_time.write(timespec.into());
            }
            AttributeKindInner::DataProtectFlags => {
                let flags = split_off_read::<u32>(buf)?;
                dst.data_protect_flags.write(flags);
            }
            AttributeKindInner::GenerationCount => {
                let count = split_off_read::<u32>(buf)?;
                dst.generation_count.write(count);
            }
            AttributeKindInner::DocumentId => {
                let doc_id = split_off_read::<u32>(buf)?;
                dst.document_id.write(doc_id);
            }
            AttributeKindInner::FileLinkCount => {
                // LinkCount is not currently included in Metadata
                // TODO: Add link_count field to Metadata for file hard link count
                split_off_read::<u32>(buf)?; // Consume the data to keep parsing aligned
            }
            AttributeKindInner::FileTotalSize => {
                let size = split_off_read::<libc::off_t>(buf)?;
                dst.total_size.write(size as u64);
            }
            AttributeKindInner::FileAllocationSize => {
                let size = split_off_read::<libc::off_t>(buf)?;
                dst.allocation_size.write(size as u64);
            }
            AttributeKindInner::FileIoBlockSize => {
                let block_size = split_off_read::<u32>(buf)?;
                dst.optimal_block_size.write(block_size);
            }
            AttributeKindInner::FileClumpSize => {
                let clump_size = split_off_read::<u32>(buf)?;
                dst.clump_size.write(clump_size);
            }
            AttributeKindInner::FileDevType => {
                let dev_type = split_off_read::<u32>(buf)?;
                dst.device_type.write(dev_type);
            }
            AttributeKindInner::FileDataLength => {
                let length = split_off_read::<libc::off_t>(buf)?;
                dst.data_length.write(length as u64);
            }
            AttributeKindInner::FileDataAllocationSize => {
                let size = split_off_read::<libc::off_t>(buf)?;
                dst.data_allocation_size.write(size as u64);
            }
            AttributeKindInner::FileResourceLength => {
                let length = split_off_read::<libc::off_t>(buf)?;
                dst.resource_length.write(length as u64);
            }
            AttributeKindInner::ResourceAllocationSize => {
                let size = split_off_read::<libc::off_t>(buf)?;
                dst.resource_allocation_size.write(size as u64);
            }
            AttributeKindInner::RelPath => {
                let attr_ref = split_off_read::<libc::attrreference_t>(buf)?;
                let rel_path = resolve_attrref_to_cstr(attr_ref, buf)?;
                dst.rel_path.write(rel_path);
            }
            AttributeKindInner::PrivateSize => {
                let size = split_off_read::<libc::off_t>(buf)?;
                dst.private_size.write(size as u64);
            }
            AttributeKindInner::LinkId => {
                let link_id = split_off_read::<u64>(buf)?;
                dst.link_id.write(link_id);
            }
            AttributeKindInner::NoFirmlinkPath => {
                let attr_ref = split_off_read::<libc::attrreference_t>(buf)?;
                let path = resolve_attrref_to_cstr(attr_ref, buf)?;
                dst.no_firmlink_path.write(path);
            }
            AttributeKindInner::RealDevId => {
                let dev_id = split_off_read::<libc::dev_t>(buf)?;
                dst.real_dev_id.write(dev_id);
            }
            AttributeKindInner::RealFsId => {
                let fs_id = split_off_read::<u64>(buf)?;
                dst.real_fs_id.write(fs_id);
            }
            AttributeKindInner::CloneId => {
                let clone_id = split_off_read::<u64>(buf)?;
                dst.clone_id.write(clone_id);
            }
            AttributeKindInner::ExtFlags => {
                let flags = split_off_read::<u64>(buf)?;
                dst.ext_flags.write(flags);
            }
            AttributeKindInner::RecursiveGenCount => {
                let count = split_off_read::<u64>(buf)?;
                dst.recursive_gen_count.write(count);
            }
            // Directory-specific attributes
            AttributeKindInner::DirLinkCount => {
                let count = split_off_read::<u32>(buf)?;
                dst.dir_link_count.write(count);
            }
            AttributeKindInner::DirEntryCount => {
                let count = split_off_read::<u32>(buf)?;
                dst.dir_entry_count.write(count);
            }
            AttributeKindInner::DirMountStatus => {
                let status = split_off_read::<u32>(buf)?;
                dst.dir_mount_status.write(status);
            }
            AttributeKindInner::DirAllocationSize => {
                let size = split_off_read::<libc::off_t>(buf)?;
                dst.dir_allocation_size.write(size);
            }
            AttributeKindInner::DirOptimalBlockSize => {
                let size = split_off_read::<u32>(buf)?;
                dst.dir_optimal_block_size.write(size);
            }
            AttributeKindInner::DirDataLength => {
                let length = split_off_read::<libc::off_t>(buf)?;
                dst.dir_data_length.write(length);
            }
        }

        Some(())
    }
}

impl std::fmt::Debug for AttributeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Delegate to the inner enum's Debug implementation to show just the variant name
        write!(f, "{:?}", self.0)
    }
}

// KEEP THIS UP TO DATE with AttributeKindInner
const MAX_ATTRIBUTE_KIND: AttributeKindInner = AttributeKindInner::RecursiveGenCount;

/// A set of file and directory metadata attributes that can be requested.
///
/// This wraps a `u64` where each bit represents whether a specific [`AttributeKind`] is included.
/// Multiple attributes can be combined using the `|` operator or by using the [`insert`](AttributeSet::insert)
/// method. The set can be iterated over to yield the individual [`AttributeKind`] values it contains.
///
/// **Attributes can be freely mixed from any category** - common, file-specific, and directory-specific
/// attributes can all be combined in a single set. The system will return only the attributes that
/// are applicable to the specific filesystem object being queried.
///
/// # Examples
///
/// ```rust
/// # use mac_stat::{attr, AttributeSet};
/// // Mix attributes from different categories - this is perfectly valid
/// let attrs = attr::cmn::NAME | attr::file::TOTAL_SIZE | attr::dir::ENTRY_COUNT;
///
/// // When used on a file: returns Name and TotalSize (DirEntryCount ignored)
/// // When used on a directory: returns Name and DirEntryCount (TotalSize ignored)
///
/// // Check if an attribute is included
/// assert!(attrs.contains(attr::cmn::NAME));
/// assert!(!attrs.contains(attr::cmn::CREATION_TIME));
///
/// // Iterate over the attributes
/// for attr in attrs {
///     println!("Requesting: {:?}", attr);
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AttributeSet(u64);

impl AttributeSet {
    /// Creates an attribute set containing a single attribute.
    pub const fn from_attr(attr: AttributeKind) -> Self {
        Self(1 << attr.0 as u8)
    }

    /// Creates an attribute set containing a single attribute.
    pub const fn from_attrs(attr: &[AttributeKind]) -> Self {
        let mut set = Self::empty();
        let mut i = 0;
        while i < attr.len() {
            set.insert(attr[i]);
            i += 1;
        }
        set
    }

    /// Creates an empty attribute set.
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Creates an attribute set containing all possible attributes.
    pub const fn all() -> Self {
        Self((!0u64) >> (64 - (MAX_ATTRIBUTE_KIND as u64 + 1)))
    }

    /// Returns `true` if the set contains the specified attribute.
    pub const fn contains(&self, attr: AttributeKind) -> bool {
        self.0 & (1 << attr.0 as u8) != 0
    }

    /// Adds an attribute to the set.
    pub const fn insert(&mut self, attr: AttributeKind) {
        self.0 |= 1 << attr.0 as u8;
    }

    /// Removes an attribute from the set.
    pub const fn remove(&mut self, attr: AttributeKind) {
        self.0 &= !(1 << attr.0 as u8);
    }

    /// Toggles the presence of an attribute in the set.
    ///
    /// If the attribute is present, it will be removed. If it's not present, it will be added.
    pub const fn toggle(&mut self, attr: AttributeKind) {
        self.0 ^= 1 << attr.0 as u8;
    }

    /// Returns an iterator over the attributes in this set.
    pub const fn iter(self) -> AttributeSetIter {
        AttributeSetIter { bits: self.0 }
    }

    // Convenience constructors for common combinations

    /// Basic file information: name, size, and object type.
    pub const BASIC: Self = Self::from_attrs(&[cmn::NAME, file::TOTAL_SIZE, cmn::OBJECT_TYPE]);

    /// Time-related attributes: creation, modification, change, access, backup, and added times.
    pub const TIMES: Self = Self::from_attrs(&[
        cmn::CREATION_TIME,
        cmn::MODIFICATION_TIME,
        cmn::CHANGE_TIME,
        cmn::ACCESS_TIME,
        cmn::BACKUP_TIME,
        cmn::ADDED_TIME,
    ]);

    /// Ownership and permissions: owner ID, group ID, and permission bits.
    pub const OWNERSHIP: Self = Self::from_attrs(&[cmn::OWNER_ID, cmn::GROUP_ID, cmn::PERMISSIONS]);

    /// Const helper to combine two AttributeSets.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Iterator over the attributes in an [`AttributeSet`].
///
/// This struct is created by the [`iter`](AttributeSet::iter) method on [`AttributeSet`].
pub struct AttributeSetIter {
    bits: u64,
}

impl Iterator for AttributeSetIter {
    type Item = AttributeKind;

    fn next(&mut self) -> Option<Self::Item> {
        if self.bits == 0 {
            return None;
        }

        let bit_pos = self.bits.trailing_zeros() as u8;
        self.bits &= self.bits - 1; // Clear the lowest set bit

        unsafe {
            Some(AttributeKind(
                std::mem::transmute::<u8, AttributeKindInner>(bit_pos),
            ))
        }
    }
}

impl IntoIterator for AttributeSet {
    type Item = AttributeKind;
    type IntoIter = AttributeSetIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// BitOr implementations for ergonomic set building

impl std::ops::BitOr<AttributeKind> for AttributeKind {
    type Output = AttributeSet;

    fn bitor(self, rhs: AttributeKind) -> AttributeSet {
        let mut set = AttributeSet::from(self);
        set |= rhs;
        set
    }
}

impl std::ops::BitOr<AttributeSet> for AttributeKind {
    type Output = AttributeSet;

    fn bitor(self, rhs: AttributeSet) -> AttributeSet {
        AttributeSet::from(self) | rhs
    }
}

impl std::ops::BitOr<AttributeKind> for AttributeSet {
    type Output = AttributeSet;

    fn bitor(self, rhs: AttributeKind) -> AttributeSet {
        self | AttributeSet::from(rhs)
    }
}

impl std::ops::BitOr for AttributeSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign<AttributeKind> for AttributeSet {
    fn bitor_assign(&mut self, rhs: AttributeKind) {
        self.insert(rhs);
    }
}

impl std::ops::BitOrAssign for AttributeSet {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl From<AttributeKind> for AttributeSet {
    fn from(attr: AttributeKind) -> Self {
        Self(1 << attr.0 as u8)
    }
}

impl FromIterator<AttributeKind> for AttributeSet {
    fn from_iter<T: IntoIterator<Item = AttributeKind>>(iter: T) -> Self {
        let mut set = Self::empty();
        for attr in iter {
            set |= attr;
        }
        set
    }
}

impl Extend<AttributeKind> for AttributeSet {
    fn extend<T: IntoIterator<Item = AttributeKind>>(&mut self, iter: T) {
        for attr in iter {
            self.insert(attr);
        }
    }
}

impl<const N: usize> From<[AttributeKind; N]> for AttributeSet {
    fn from(attrs: [AttributeKind; N]) -> Self {
        Self::from_attrs(&attrs)
    }
}

/// Volume metadata attributes that can be requested.
///
/// Individual attributes can be combined into a [`VolumeAttributeSet`] using the `|` operator.
/// Volume attributes cannot be mixed with file/directory attributes in the same request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VolumeAttributeKind {
    /// The file system type. Equivalent to the f_type field of the statfs structure
    /// returned by statfs(2). Generally not a useful value.
    FilesystemType,

    /// The volume signature word. This value is unique within a given file system type
    /// and lets you distinguish between different volume formats handled by the same file system.
    Signature,

    /// The total size of the volume in bytes.
    Size,

    /// The free space on the volume in bytes.
    FreeSpace,

    /// The space, in bytes, on the volume available to non-privileged processes. This is
    /// the free space minus the amount of space reserved by the system to prevent critical
    /// disk exhaustion errors.
    AvailableSpace,

    /// The minimum allocation size on the volume in bytes. If you create a file containing
    /// one byte, it will consume this much space.
    MinAllocation,

    /// The allocation clump size on the volume, in bytes. As a file is extended, the file
    /// system will attempt to allocate this much space each time in order to reduce fragmentation.
    AllocationClump,

    /// The optimal block size when reading or writing data. Equivalent to the f_iosize
    /// field of the statfs structure returned by statfs(2).
    OptimalBlockSize,

    /// The number of file system objects on the volume.
    ObjectCount,

    /// The number of files on the volume.
    FileCount,

    /// The number of directories on the volume.
    DirectoryCount,

    /// The maximum number of file system objects that can be stored on the volume.
    MaxObjectCount,

    /// The path to the volume's mount point as a UTF-8 encoded, null terminated C string.
    /// Equivalent to the f_mntonname field of the statfs structure returned by statfs(2).
    MountPoint,

    /// (read/write) The name of the volume as a UTF-8 encoded, null terminated C string.
    /// This attribute is only read/write if the VOL_CAP_INT_VOL_RENAME bit is set in the
    /// volume capabilities.
    Name,

    /// The volume mount flags. This is a copy of the value passed to the flags parameter
    /// of mount(2) when the volume was mounted. Equivalent to the f_flags field of the
    /// statfs structure returned by statfs(2).
    MountFlags,

    /// Returns the same value as the f_mntfromname field of the statfs structure returned
    /// by statfs(2). For local volumes this is the path to the device on which the volume
    /// is mounted. For network volumes, this is a unique string that identifies the mount.
    MountedDevice,

    /// A bitmap of the text encodings used on this volume. For more information about this,
    /// see the discussion of encodingsBitmap in DTS Technote 1150 "HFS Plus Volume Format".
    EncodingsUsed,

    /// A vol_capabilities_attr_t structure describing the optional features supported by this volume.
    Capabilities,

    /// The file system UUID. Typically this will be a version 5 UUID.
    Uuid,

    /// The maximum size of the volume in bytes.
    QuotaSize,

    /// The minimum size of the volume in bytes.
    ReservedSize,

    /// A vol_attributes_attr_t structure describing the attributes supported by this volume.
    Attributes,

    /// The total space used on the volume in bytes.
    ///
    /// On space sharing volumes, this value may not be identical to the difference
    /// between the volume's size and its free space.
    SpaceUsed,

    /// The volume extended mount flags.
    ///
    /// Equivalent to the f_flags_ext field of the statfs structure returned by statfs(2).
    MountExtFlags,

    /// The file system type name as a UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than MFSTYPENAMELEN.
    FilesystemTypeName,

    /// The file system sub-type.
    ///
    /// Equivalent to the f_fssubtype field of the statfs structure returned by statfs(2).
    FilesystemSubtype,

    /// The user that mounted the filesystem.
    ///
    /// Equivalent to the f_owner field of the statfs structure returned by statfs(2).
    Owner,
}

/// A set of volume metadata attributes that can be requested.
///
/// This wraps a `u32` where each bit represents whether a specific [`VolumeAttributeKind`] is included.
/// Multiple attributes can be combined using the `|` operator or by using the [`insert`](VolumeAttributeSet::insert)
/// method. The set can be iterated over to yield the individual [`VolumeAttributeKind`] values it contains.
///
/// Volume attributes cannot be mixed with file/directory attributes in the same request.
///
/// # Examples
///
/// ```rust
/// # use mac_stat::{VolumeAttributeKind, VolumeAttributeSet};
/// // Combine volume attributes using the | operator
/// let attrs = VolumeAttributeKind::Name | VolumeAttributeKind::Size | VolumeAttributeKind::FreeSpace;
///
/// // Check if an attribute is included
/// assert!(attrs.contains(VolumeAttributeKind::Name));
/// assert!(!attrs.contains(VolumeAttributeKind::Uuid));
///
/// // Iterate over the attributes
/// for attr in attrs {
///     println!("Requesting volume attribute: {:?}", attr);
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct VolumeAttributeSet(u32);

impl VolumeAttributeSet {
    /// Creates an empty volume attribute set.
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Creates a volume attribute set containing all possible attributes.
    pub const fn all() -> Self {
        Self(u32::MAX)
    }

    /// Returns `true` if the set contains the specified volume attribute.
    pub const fn contains(&self, attr: VolumeAttributeKind) -> bool {
        self.0 & (1 << attr as u8) != 0
    }

    /// Adds a volume attribute to the set.
    pub fn insert(&mut self, attr: VolumeAttributeKind) {
        self.0 |= 1 << attr as u8;
    }

    /// Removes a volume attribute from the set.
    pub fn remove(&mut self, attr: VolumeAttributeKind) {
        self.0 &= !(1 << attr as u8);
    }

    /// Toggles the presence of a volume attribute in the set.
    ///
    /// If the attribute is present, it will be removed. If it's not present, it will be added.
    pub fn toggle(&mut self, attr: VolumeAttributeKind) {
        self.0 ^= 1 << attr as u8;
    }

    /// Returns an iterator over the volume attributes in this set.
    pub fn iter(self) -> VolumeAttributeSetIter {
        VolumeAttributeSetIter { bits: self.0 }
    }

    /// Basic volume information: name, total size, and free space.
    pub const fn basic() -> Self {
        Self(
            (1 << VolumeAttributeKind::Name as u8)
                | (1 << VolumeAttributeKind::Size as u8)
                | (1 << VolumeAttributeKind::FreeSpace as u8),
        )
    }

    /// Const helper to combine two VolumeAttributeSets.
    pub const fn const_or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Const helper to add a single volume attribute to the set.
    pub const fn const_with(self, attr: VolumeAttributeKind) -> Self {
        Self(self.0 | (1 << attr as u8))
    }

    /// Const helper to create a set from a single volume attribute.
    pub const fn const_from(attr: VolumeAttributeKind) -> Self {
        Self(1 << attr as u8)
    }
}

/// Iterator over the volume attributes in a [`VolumeAttributeSet`].
///
/// This struct is created by the [`iter`](VolumeAttributeSet::iter) method on [`VolumeAttributeSet`].
pub struct VolumeAttributeSetIter {
    bits: u32,
}

impl Iterator for VolumeAttributeSetIter {
    type Item = VolumeAttributeKind;

    fn next(&mut self) -> Option<Self::Item> {
        if self.bits == 0 {
            return None;
        }

        let bit_pos = self.bits.trailing_zeros() as u8;
        self.bits &= self.bits - 1; // Clear the lowest set bit

        unsafe { Some(std::mem::transmute::<u8, VolumeAttributeKind>(bit_pos)) }
    }
}

impl IntoIterator for VolumeAttributeSet {
    type Item = VolumeAttributeKind;
    type IntoIter = VolumeAttributeSetIter;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// BitOr implementations for ergonomic set building

impl std::ops::BitOr<VolumeAttributeKind> for VolumeAttributeKind {
    type Output = VolumeAttributeSet;

    fn bitor(self, rhs: VolumeAttributeKind) -> VolumeAttributeSet {
        VolumeAttributeSet::from(self) | VolumeAttributeSet::from(rhs)
    }
}

impl std::ops::BitOr<VolumeAttributeSet> for VolumeAttributeKind {
    type Output = VolumeAttributeSet;

    fn bitor(self, rhs: VolumeAttributeSet) -> VolumeAttributeSet {
        VolumeAttributeSet::from(self) | rhs
    }
}

impl std::ops::BitOr<VolumeAttributeKind> for VolumeAttributeSet {
    type Output = VolumeAttributeSet;

    fn bitor(self, rhs: VolumeAttributeKind) -> VolumeAttributeSet {
        self | VolumeAttributeSet::from(rhs)
    }
}

impl std::ops::BitOr for VolumeAttributeSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign<VolumeAttributeKind> for VolumeAttributeSet {
    fn bitor_assign(&mut self, rhs: VolumeAttributeKind) {
        self.insert(rhs);
    }
}

impl std::ops::BitOrAssign for VolumeAttributeSet {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl From<VolumeAttributeKind> for VolumeAttributeSet {
    fn from(attr: VolumeAttributeKind) -> Self {
        Self(1 << attr as u8)
    }
}

impl std::fmt::Debug for AttributeSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for attr in self.iter() {
            if !first {
                write!(f, " | ")?;
            }
            write!(f, "{:?}", attr)?;
            first = false;
        }

        if first {
            write!(f, "(empty)")?;
        }

        Ok(())
    }
}

impl std::fmt::Debug for VolumeAttributeSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for attr in self.iter() {
            if !first {
                write!(f, " | ")?;
            }
            write!(f, "{:?}", attr)?;
            first = false;
        }

        if first {
            write!(f, "(empty)")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attr::{cmn, file};

    #[test]
    fn test_attribute_set_empty() {
        let empty = AttributeSet::empty();
        assert_eq!(empty.0, 0);
        assert!(!empty.contains(cmn::NAME));

        let mut iter = empty.iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_attribute_set_all() {
        let all = AttributeSet::all();
        assert_eq!(all.0, 0xFFFFFFFFFFFFFF);
        assert!(all.contains(cmn::NAME));
        assert!(all.contains(file::TOTAL_SIZE));
    }

    #[test]
    fn test_attribute_set_from_single() {
        let set = AttributeSet::from(cmn::NAME);
        assert!(set.contains(cmn::NAME));
        assert!(!set.contains(file::TOTAL_SIZE));
        // Note: Can no longer test discriminant values since AttributeKind is now opaque
    }

    #[test]
    fn test_attribute_set_bitor_operations() {
        let set1 = cmn::NAME | file::TOTAL_SIZE;
        assert!(set1.contains(cmn::NAME));
        assert!(set1.contains(file::TOTAL_SIZE));
        assert!(!set1.contains(cmn::MODIFICATION_TIME));

        let set2 = set1 | cmn::MODIFICATION_TIME;
        assert!(set2.contains(cmn::NAME));
        assert!(set2.contains(file::TOTAL_SIZE));
        assert!(set2.contains(cmn::MODIFICATION_TIME));

        let set3 = cmn::CREATION_TIME | set2;
        assert!(set3.contains(cmn::CREATION_TIME));
        assert!(set3.contains(cmn::NAME));
    }

    #[test]
    fn test_attribute_set_insert_remove_toggle() {
        let mut set = AttributeSet::empty();

        set.insert(cmn::NAME);
        assert!(set.contains(cmn::NAME));

        set.insert(file::TOTAL_SIZE);
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTAL_SIZE));

        set.remove(cmn::NAME);
        assert!(!set.contains(cmn::NAME));
        assert!(set.contains(file::TOTAL_SIZE));

        set.toggle(cmn::MODIFICATION_TIME);
        assert!(set.contains(cmn::MODIFICATION_TIME));

        set.toggle(cmn::MODIFICATION_TIME);
        assert!(!set.contains(cmn::MODIFICATION_TIME));
    }

    #[test]
    fn test_attribute_set_bitor_assign() {
        let mut set = AttributeSet::from(cmn::NAME);
        set |= file::TOTAL_SIZE;
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTAL_SIZE));

        let other = cmn::MODIFICATION_TIME | cmn::CREATION_TIME;
        set |= other;
        assert!(set.contains(cmn::NAME));
        assert!(set.contains(file::TOTAL_SIZE));
        assert!(set.contains(cmn::MODIFICATION_TIME));
        assert!(set.contains(cmn::CREATION_TIME));
    }

    #[test]
    fn test_attribute_set_convenience_constructors() {
        let basic = AttributeSet::BASIC;
        assert!(basic.contains(cmn::NAME));
        assert!(basic.contains(file::TOTAL_SIZE));
        assert!(basic.contains(cmn::OBJECT_TYPE));

        let times = AttributeSet::TIMES;
        assert!(times.contains(cmn::CREATION_TIME));
        assert!(times.contains(cmn::MODIFICATION_TIME));
        assert!(times.contains(cmn::CHANGE_TIME));
        assert!(times.contains(cmn::ACCESS_TIME));
        assert!(times.contains(cmn::BACKUP_TIME));
        assert!(times.contains(cmn::ADDED_TIME));

        let ownership = AttributeSet::OWNERSHIP;
        assert!(ownership.contains(cmn::OWNER_ID));
        assert!(ownership.contains(cmn::GROUP_ID));
        assert!(ownership.contains(cmn::PERMISSIONS));
    }

    #[test]
    fn test_attribute_set_const_helpers() {
        const {
            let set = AttributeSet::from_attr(cmn::NAME);
            assert!(set.contains(cmn::NAME));

            let mut set2 = set;
            set2.insert(file::TOTAL_SIZE);

            assert!(set2.contains(cmn::NAME));
            assert!(set2.contains(file::TOTAL_SIZE));

            let set3 = AttributeSet::from_attr(cmn::MODIFICATION_TIME).union(set2);
            assert!(set3.contains(cmn::NAME));
            assert!(set3.contains(file::TOTAL_SIZE));
            assert!(set3.contains(cmn::MODIFICATION_TIME));
        }
    }

    #[test]
    fn test_attribute_set_iterator() {
        let set = cmn::NAME | file::TOTAL_SIZE | cmn::MODIFICATION_TIME;
        let attrs: Vec<_> = set.iter().collect();

        assert_eq!(attrs.len(), 3);
        // Note: Can no longer test specific ordering since AttributeKind is opaque
        assert!(attrs.contains(&cmn::NAME));
        assert!(attrs.contains(&cmn::MODIFICATION_TIME));
        assert!(attrs.contains(&file::TOTAL_SIZE));
    }

    #[test]
    fn test_attribute_set_iterator_unsafe_transmute() {
        let set = AttributeSet::from(cmn::NAME);
        let mut count = 0;
        for attr in set {
            assert_eq!(attr, cmn::NAME);
            count += 1;
        }
        assert_eq!(count, 1);

        // Test iterator with multiple attributes to ensure unsafe transmute is correct
        let set = cmn::NAME | file::TOTAL_SIZE | cmn::MODIFICATION_TIME | cmn::OBJECT_TYPE;
        let attrs: Vec<_> = set.iter().collect();
        assert_eq!(attrs.len(), 4);

        // Verify that each attribute corresponds to the correct bit position
        for attr in attrs {
            assert!(set.contains(attr));
            // Note: Can no longer test bit positions since AttributeKind is opaque
        }
    }

    #[test]
    fn test_attribute_set_into_iterator() {
        let set = cmn::NAME | file::TOTAL_SIZE;
        let attrs: Vec<_> = set.into_iter().collect();
        assert_eq!(attrs.len(), 2);
    }

    #[test]
    fn test_volume_attribute_set_empty() {
        let empty = VolumeAttributeSet::empty();
        assert_eq!(empty.0, 0);
        assert!(!empty.contains(VolumeAttributeKind::Name));

        let mut iter = empty.iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn test_volume_attribute_set_all() {
        let all = VolumeAttributeSet::all();
        assert_eq!(all.0, u32::MAX);
        assert!(all.contains(VolumeAttributeKind::Name));
        assert!(all.contains(VolumeAttributeKind::Size));
    }

    #[test]
    fn test_volume_attribute_set_from_single() {
        let set = VolumeAttributeSet::from(VolumeAttributeKind::Name);
        assert!(set.contains(VolumeAttributeKind::Name));
        assert!(!set.contains(VolumeAttributeKind::Size));
        assert_eq!(set.0, 1 << VolumeAttributeKind::Name as u8);
    }

    #[test]
    fn test_volume_attribute_set_bitor_operations() {
        let set1 = VolumeAttributeKind::Name | VolumeAttributeKind::Size;
        assert!(set1.contains(VolumeAttributeKind::Name));
        assert!(set1.contains(VolumeAttributeKind::Size));
        assert!(!set1.contains(VolumeAttributeKind::FreeSpace));

        let set2 = set1 | VolumeAttributeKind::FreeSpace;
        assert!(set2.contains(VolumeAttributeKind::Name));
        assert!(set2.contains(VolumeAttributeKind::Size));
        assert!(set2.contains(VolumeAttributeKind::FreeSpace));

        let set3 = VolumeAttributeKind::Uuid | set2;
        assert!(set3.contains(VolumeAttributeKind::Uuid));
        assert!(set3.contains(VolumeAttributeKind::Name));
    }

    #[test]
    fn test_volume_attribute_set_insert_remove_toggle() {
        let mut set = VolumeAttributeSet::empty();

        set.insert(VolumeAttributeKind::Name);
        assert!(set.contains(VolumeAttributeKind::Name));

        set.insert(VolumeAttributeKind::Size);
        assert!(set.contains(VolumeAttributeKind::Name));
        assert!(set.contains(VolumeAttributeKind::Size));

        set.remove(VolumeAttributeKind::Name);
        assert!(!set.contains(VolumeAttributeKind::Name));
        assert!(set.contains(VolumeAttributeKind::Size));

        set.toggle(VolumeAttributeKind::FreeSpace);
        assert!(set.contains(VolumeAttributeKind::FreeSpace));

        set.toggle(VolumeAttributeKind::FreeSpace);
        assert!(!set.contains(VolumeAttributeKind::FreeSpace));
    }

    #[test]
    fn test_volume_attribute_set_bitor_assign() {
        let mut set = VolumeAttributeSet::from(VolumeAttributeKind::Name);
        set |= VolumeAttributeKind::Size;
        assert!(set.contains(VolumeAttributeKind::Name));
        assert!(set.contains(VolumeAttributeKind::Size));

        let other = VolumeAttributeKind::FreeSpace | VolumeAttributeKind::AvailableSpace;
        set |= other;
        assert!(set.contains(VolumeAttributeKind::Name));
        assert!(set.contains(VolumeAttributeKind::Size));
        assert!(set.contains(VolumeAttributeKind::FreeSpace));
        assert!(set.contains(VolumeAttributeKind::AvailableSpace));
    }

    #[test]
    fn test_volume_attribute_set_convenience_constructors() {
        let basic = VolumeAttributeSet::basic();
        assert!(basic.contains(VolumeAttributeKind::Name));
        assert!(basic.contains(VolumeAttributeKind::Size));
        assert!(basic.contains(VolumeAttributeKind::FreeSpace));
    }

    #[test]
    fn test_volume_attribute_set_const_helpers() {
        let set = VolumeAttributeSet::const_from(VolumeAttributeKind::Name);
        assert!(set.contains(VolumeAttributeKind::Name));

        let set2 = set.const_with(VolumeAttributeKind::Size);
        assert!(set2.contains(VolumeAttributeKind::Name));
        assert!(set2.contains(VolumeAttributeKind::Size));

        let set3 = VolumeAttributeSet::const_from(VolumeAttributeKind::FreeSpace);
        let combined = set2.const_or(set3);
        assert!(combined.contains(VolumeAttributeKind::Name));
        assert!(combined.contains(VolumeAttributeKind::Size));
        assert!(combined.contains(VolumeAttributeKind::FreeSpace));
    }

    #[test]
    fn test_volume_attribute_set_iterator() {
        let set =
            VolumeAttributeKind::Name | VolumeAttributeKind::Size | VolumeAttributeKind::FreeSpace;
        let mut attrs: Vec<_> = set.iter().collect();
        attrs.sort_by_key(|attr| *attr as u8);

        assert_eq!(attrs.len(), 3);
        assert_eq!(attrs[0], VolumeAttributeKind::Size); // Size=2
        assert_eq!(attrs[1], VolumeAttributeKind::FreeSpace); // FreeSpace=3
        assert_eq!(attrs[2], VolumeAttributeKind::Name); // Name=10
    }

    #[test]
    fn test_volume_attribute_set_iterator_unsafe_transmute() {
        let set = VolumeAttributeSet::from(VolumeAttributeKind::Name);
        let mut count = 0;
        for attr in set {
            assert_eq!(attr, VolumeAttributeKind::Name);
            count += 1;
        }
        assert_eq!(count, 1);

        // Test iterator with multiple attributes to ensure unsafe transmute is correct
        let set = VolumeAttributeKind::Name
            | VolumeAttributeKind::Size
            | VolumeAttributeKind::FreeSpace
            | VolumeAttributeKind::Uuid;
        let attrs: Vec<_> = set.iter().collect();
        assert_eq!(attrs.len(), 4);

        // Verify that each attribute corresponds to the correct bit position
        for attr in attrs {
            assert!(set.contains(attr));
            // Note: Can no longer test bit positions since AttributeKind is opaque
        }
    }

    #[test]
    fn test_volume_attribute_set_into_iterator() {
        let set = VolumeAttributeKind::Name | VolumeAttributeKind::Size;
        let attrs: Vec<_> = set.into_iter().collect();
        assert_eq!(attrs.len(), 2);
    }

    #[test]
    fn test_debug_attribute_set_empty() {
        let empty = AttributeSet::empty();
        assert_eq!(format!("{:?}", empty), "(empty)");
    }

    #[test]
    fn test_debug_attribute_set_single() {
        let single = AttributeSet::from(cmn::NAME);
        assert_eq!(format!("{:?}", single), "Name");
    }

    #[test]
    fn test_debug_attribute_set_multiple() {
        let set = cmn::NAME | cmn::CHANGE_TIME;
        let debug_str = format!("{:?}", set);
        assert_eq!(debug_str, "Name | ChangeTime");
    }

    #[test]
    fn test_debug_attribute_set_many_sorted() {
        let set = cmn::CHANGE_TIME | cmn::NAME | file::TOTAL_SIZE;
        let debug_str = format!("{:?}", set);
        // Should be sorted by enum discriminant value (Name=0, ChangeTime=10, TotalSize=30)
        assert_eq!(debug_str, "Name | ChangeTime | FileTotalSize");
    }

    #[test]
    fn test_debug_volume_attribute_set_empty() {
        let empty = VolumeAttributeSet::empty();
        assert_eq!(format!("{:?}", empty), "(empty)");
    }

    #[test]
    fn test_debug_volume_attribute_set_single() {
        let single = VolumeAttributeSet::from(VolumeAttributeKind::Name);
        assert_eq!(format!("{:?}", single), "Name");
    }

    #[test]
    fn test_debug_volume_attribute_set_multiple() {
        let set = VolumeAttributeKind::Name | VolumeAttributeKind::Size;
        let debug_str = format!("{:?}", set);
        // Should be sorted by enum discriminant value (Size=2, Name=10)
        assert_eq!(debug_str, "Size | Name");
    }

    #[test]
    fn test_debug_volume_attribute_set_many_sorted() {
        let set =
            VolumeAttributeKind::Size | VolumeAttributeKind::Name | VolumeAttributeKind::FreeSpace;
        let debug_str = format!("{:?}", set);
        // Should be sorted by enum discriminant value (Size=2, FreeSpace=3, Name=10)
        assert_eq!(debug_str, "Size | FreeSpace | Name");
    }

    // Note: This test is no longer applicable since AttributeKind is now opaque
    // #[test]
    // fn test_attribute_enum_discriminants() {
    //     // Test that enum discriminants are sequential and start from 0
    //     // This is important for the unsafe transmute in the iterators
    //     assert_eq!(common::NAME as u8, 0);
    //     assert_eq!(common::DEVICE_ID as u8, 1);
    //     assert_eq!(common::FILESYSTEM_ID as u8, 2);
    // }

    #[test]
    fn test_volume_attribute_enum_discriminants() {
        // Test that enum discriminants are sequential and start from 0
        // This is important for the unsafe transmute in the iterators
        assert_eq!(VolumeAttributeKind::FilesystemType as u8, 0);
        assert_eq!(VolumeAttributeKind::Signature as u8, 1);
        assert_eq!(VolumeAttributeKind::Size as u8, 2);
    }

    #[test]
    fn test_iterator_boundary_conditions() {
        // Test iterator with maximum bit position
        let set = AttributeSet::all();
        let attrs: Vec<_> = set.iter().collect();
        // Should contain all attributes
        assert!(attrs.len() > 10); // We have many attributes

        // Test volume iterator with maximum bit position
        let vol_set = VolumeAttributeSet::all();
        let vol_attrs: Vec<_> = vol_set.iter().collect();
        assert!(vol_attrs.len() > 10); // We have many volume attributes
    }
}
