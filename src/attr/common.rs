use crate::attr::AttributeId;
use crate::parse;

super::impl_attributes! {
    /// Reports which requested attributes were actually returned
    ///
    /// When requested, always the first attribute returned. By default, unsupported attributes are skipped. Use `FSOPT_PACK_INVAL_ATTRS` to override this behavior. Not supported by `searchfs(2)`.
    pub struct ReturnedAttrs(parse::direct => libc::attribute_set_t) = AttributeId::cmn(libc::ATTR_CMN_RETURNED_ATTRS);

    /// The error code that was encountered during processing of a directory entry
    pub struct Error(parse::direct => u32, |code: &u32| std::io::Error::from_raw_os_error(*code as i32) => std::io::Error) = AttributeId::cmn(crate::sys::ATTR_CMN_ERROR);

    /// Name of the file system object as UTF-8 encoded, null terminated C string
    ///
    /// Data length will not be greater than `NAME_MAX + 1` characters (`NAME_MAX * 3 + 1` bytes as UTF-8 character may take up to 3 bytes).
    pub struct Name(parse::attrref_cstr => &'a std::ffi::CStr) = AttributeId::cmn(libc::ATTR_CMN_NAME);

    /// Device number of the device on which this volume is mounted
    pub struct DeviceId(parse::direct => libc::dev_t) = AttributeId::cmn(libc::ATTR_CMN_DEVID);

    /// File system identifier for the volume
    pub struct FilesystemId(parse::direct => crate::sys::fsid_t) = AttributeId::cmn(libc::ATTR_CMN_FSID);

    /// Type of file system object
    ///
    /// Values are taken from `enum vtype` in `<sys/vnode.h>`.
    pub struct ObjectType(parse::direct => crate::sys::FileObjectType) = AttributeId::cmn(libc::ATTR_CMN_OBJTYPE);

    /// Type of file system containing the object
    ///
    /// Values are taken from `enum vtagtype` in `<sys/vnode.h>`.
    pub struct ObjectTag(parse::direct => crate::sys::fsobj_tag_t) = AttributeId::cmn(libc::ATTR_CMN_OBJTAG);

    /// Uniquely identifies the file system object within a mounted volume for the duration of its mount
    ///
    /// Not guaranteed to be persistent. On HFS+ volumes, distinct from `ATTR_CMN_OBJID` of hard links. Deprecated starting with macOS 10.13, iOS 11.0, watchOS 4.0, tvOS 11.0. Use `ATTR_CMNEXT_LINKID` instead. Only usable on older systems if file system doesn't use 64-bit IDs.
    pub struct ObjectId(parse::direct => crate::sys::FileSystemObjectId) = AttributeId::cmn(libc::ATTR_CMN_OBJID);

    /// Uniquely and persistently identifies the file system object within its volume
    ///
    /// Persistence implies unaffected by mount/unmount operations. Some file systems cannot return this when volume is mounted read-only and will fail with `EROFS`.
    pub struct PermanentObjectId(parse::direct => crate::sys::FileSystemObjectId) = AttributeId::cmn(libc::ATTR_CMN_OBJPERMANENTID);

    /// Uniquely identifies the parent directory within a mounted volume for the duration of mount
    ///
    /// Not guaranteed to be persistent. For hard-linked objects, parent directory is non-deterministic. Computing cost can be significant for some volume formats.
    pub struct ParentObjectId(parse::direct => crate::sys::FileSystemObjectId) = AttributeId::cmn(libc::ATTR_CMN_PAROBJID);

    /// Text encoding hint for the file system object's name
    ///
    /// Facilitates lossless round trip conversion of names between Unicode and traditional Mac OS script encodings. File systems without appropriate encoding should return `kTextEncodingMacUnicode`.
    pub struct Script(parse::direct => crate::sys::text_encoding_t) = AttributeId::cmn(libc::ATTR_CMN_SCRIPT);

    /// Time that the file system object was created
    pub struct CreationTime(parse::timespec_to_filetime => crate::time::FileTime) = AttributeId::cmn(libc::ATTR_CMN_CRTIME);

    /// Time that the file system object was last modified
    pub struct ModificationTime(parse::timespec_to_filetime => crate::time::FileTime) = AttributeId::cmn(libc::ATTR_CMN_MODTIME);

    /// Time that the file system object's attributes were last modified
    pub struct ChangeTime(parse::timespec_to_filetime => crate::time::FileTime) = AttributeId::cmn(libc::ATTR_CMN_CHGTIME);

    /// Time that the file system object was last accessed
    pub struct AccessTime(parse::timespec_to_filetime => crate::time::FileTime) = AttributeId::cmn(libc::ATTR_CMN_ACCTIME);

    /// Time that the file system object was last backed up
    ///
    /// For use by backup utilities. File system stores but does not interpret the value.
    pub struct BackupTime(parse::timespec_to_filetime => crate::time::FileTime) = AttributeId::cmn(libc::ATTR_CMN_BKUPTIME);

    /// 32 bytes of data for use by the Finder
    ///
    /// Equivalent to concatenation of `FileInfo` and `ExtendedFileInfo` structures (or for directories, `FolderInfo` and `ExtendedFolderInfo`). Not byte swapped by file system. Multibyte fields on disk are always big endian.
    pub struct FinderInfo(parse::direct => [u8; 32]) = AttributeId::cmn(libc::ATTR_CMN_FNDRINFO);

    /// Owner of the file system object
    pub struct OwnerId(parse::direct => libc::uid_t) = AttributeId::cmn(libc::ATTR_CMN_OWNERID);

    /// Group of the file system object
    pub struct GroupId(parse::direct => libc::gid_t) = AttributeId::cmn(libc::ATTR_CMN_GRPID);

    /// Access permissions of the file system object
    ///
    /// Only the permission bits of `st_mode` are valid; other bits should be masked with `~S_IFMT`.
    pub struct AccessMask(parse::direct => u32) = AttributeId::cmn(libc::ATTR_CMN_ACCESSMASK);

    /// File flags
    ///
    /// See `chflags(2)` for more information about these flags.
    pub struct Flags(parse::direct => u32) = AttributeId::cmn(libc::ATTR_CMN_FLAGS);

    /// Non-zero monotonically increasing generation count for this file system object
    ///
    /// Tracks number of times data in file system object has been modified. No meaning can be implied from its value, only equality comparisons are valid. Value of `0` is invalid. Generation count is invalid while file is `mmap`'ed (returns `0`). Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct GenerationCount(parse::direct => u32) = AttributeId::cmn(libc::ATTR_CMN_GEN_COUNT);

    /// Document id assigned by kernel to track data regardless of where it moves
    ///
    /// Survives safe saves; sticky to the path it was assigned to. Value of `0` is invalid. Requires `FSOPT_ATTR_CMN_EXTENDED` option flag.
    pub struct DocumentId(parse::direct => u32) = AttributeId::cmn(libc::ATTR_CMN_DOCUMENT_ID);

    /// Effective permissions of the current user for this file system object
    ///
    /// Test for read, write, and execute permission using `R_OK`, `W_OK`, and `X_OK`. See `access(2)` for details.
    pub struct UserAccess(parse::direct => u32) = AttributeId::cmn(libc::ATTR_CMN_USERACCESS);

    /// Variable-length `kauth_filesec` structure containing ACL entry
    ///
    /// Only the ACL entry of the `kauth_filesec` structure is used.
    pub struct ExtendedSecurity(parse::attrref => &'a [u8]) = AttributeId::cmn(libc::ATTR_CMN_EXTENDED_SECURITY);

    /// UUID of the owner of the file system object
    ///
    /// Analogous to `ATTR_CMN_OWNERID`.
    pub struct Uuid(parse::direct => libc::uuid_t) = AttributeId::cmn(libc::ATTR_CMN_UUID);

    /// UUID of the group to which the file system object belongs
    ///
    /// Analogous to `ATTR_CMN_GRPID`.
    pub struct GroupUuid(parse::direct => libc::uuid_t) = AttributeId::cmn(libc::ATTR_CMN_GRPUUID);

    /// Uniquely identifies the file system object within its mounted volume
    pub struct FileId(parse::direct => u64) = AttributeId::cmn(libc::ATTR_CMN_FILEID);

    /// Identifies the parent directory of the file system object
    pub struct ParentId(parse::direct => u64) = AttributeId::cmn(libc::ATTR_CMN_PARENTID);

    /// Full path (resolving all symlinks) to the file system object as UTF-8 encoded, null terminated C string
    ///
    /// Data length will not be greater than `PATH_MAX`. Inconsistent behavior may be observed for hard-linked items, particularly when file system does not support `ATTR_CMN_PARENTID` natively.
    pub struct FullPath(parse::attrref_cstr => &'a std::ffi::CStr) = AttributeId::cmn(libc::ATTR_CMN_FULLPATH);

    /// Time that the file system object was created or renamed into its containing directory
    ///
    /// Inconsistent behavior may be observed for hard-linked items.
    pub struct AddedTime(parse::timespec_to_filetime => crate::time::FileTime) = AttributeId::cmn(libc::ATTR_CMN_ADDEDTIME);

    /// File or directory's data protection class
    pub struct DataProtectFlags(parse::direct => u32) = AttributeId::cmn(libc::ATTR_CMN_DATA_PROTECT_FLAGS);

}
