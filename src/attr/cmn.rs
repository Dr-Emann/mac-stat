//! Common attributes for all filesystem objects.

use super::Attribute;

/// Raw error code for directory entry processing. Only available when using getattrlistbulk operations.
pub const ERROR: Attribute = Attribute::cmn(crate::sys::ATTR_CMN_ERROR);

/// An `attribute_set_t` structure which is used to report which of the requested attributes were actually returned.
///
/// This attribute, when requested, will always be the first attribute returned.
/// By default, unsupported attributes will be skipped (i.e. not packed into the
/// output buffer). This behavior can be overridden using the
/// `FSOPT_PACK_INVAL_ATTRS` option flag. Both getattrlist(2) and
/// getatttrlistbulk(2) support this attribute while searchfs(2) does not.
pub const RETURNED_ATTRS: Attribute = Attribute::cmn(libc::ATTR_CMN_RETURNED_ATTRS);

/// An attrreference structure containing the name of the file system object as UTF-8 encoded, null terminated C string.
///
/// The attribute data length will not be greater than `NAME_MAX` + 1 characters,
/// which is `NAME_MAX * 3 + 1` bytes (as one UTF-8-encoded character may take up
/// to three bytes).
pub const NAME: Attribute = Attribute::cmn(libc::ATTR_CMN_NAME);

/// A `dev_t` containing the device number of the device on which this file system object's volume is mounted.
///
/// Equivalent to the `st_dev` field of the stat structure returned by stat(2).
pub const DEVID: Attribute = Attribute::cmn(libc::ATTR_CMN_DEVID);

/// An `fsid_t` structure containing the file system identifier for the volume on which the file system object resides.
///
/// Equivalent to the `f_fsid` field of the statfs structure returned by
/// statfs(2).
pub const FSID: Attribute = Attribute::cmn(libc::ATTR_CMN_FSID);

/// An `fsobj_type_t` that identifies the type of file system object.
///
/// The values are taken from enum vtype in ⟨sys/vnode.h⟩.
pub const OBJTYPE: Attribute = Attribute::cmn(libc::ATTR_CMN_OBJTYPE);

/// An `fsobj_tag_t` that identifies the type of file system containing the object.
///
/// The values are taken from enum vtagtype in ⟨sys/vnode.h⟩.
pub const OBJTAG: Attribute = Attribute::cmn(libc::ATTR_CMN_OBJTAG);

/// An `fsobj_id_t` structure that uniquely identifies the file system object within a mounted volume for the duration of its mount; this identifier is not guaranteed to be persistent for the volume and may change every time the volume is mounted.
pub const OBJID: Attribute = Attribute::cmn(libc::ATTR_CMN_OBJID);

/// An `fsobj_id_t` structure that uniquely and persistently identifies the file system object within its volume; persistence implies that this attribute is unaffected by mount/unmount operations on the volume.
pub const OBJPERMANENTID: Attribute = Attribute::cmn(libc::ATTR_CMN_OBJPERMANENTID);

/// An `fsobj_id_t` structure that uniquely identifies the parent directory of the file system object within a mounted volume, for the duration of the volume mount; this identifier is not guaranteed to be persistent for the volume and may change every time the volume is mounted.
pub const PAROBJID: Attribute = Attribute::cmn(libc::ATTR_CMN_PAROBJID);

/// A `text_encoding_t` containing a text encoding hint for the file system object's name.
///
/// It is included to facilitate the lossless round trip conversion of names
/// between Unicode and traditional Mac OS script encodings. File systems that
/// do not have an appropriate text encoding value should return
/// kTextEncodingMacUnicode.
pub const SCRIPT: Attribute = Attribute::cmn(libc::ATTR_CMN_SCRIPT);

/// A timespec structure containing the time that the file system object was created.
pub const CRTIME: Attribute = Attribute::cmn(libc::ATTR_CMN_CRTIME);

/// A timespec structure containing the time that the file system object was last modified.
///
/// Equivalent to the `st_mtimespec` field of the stat structure returned by
/// stat(2).
pub const MODTIME: Attribute = Attribute::cmn(libc::ATTR_CMN_MODTIME);

/// A timespec structure containing the time that the file system object's attributes were last modified.
///
/// Equivalent to the `st_ctimespec` field of the stat structure returned by
/// stat(2).
pub const CHGTIME: Attribute = Attribute::cmn(libc::ATTR_CMN_CHGTIME);

/// A timespec structure containing the time that the file system object was last accessed.
///
/// Equivalent to the `st_atimespec` field of the stat structure returned by
/// stat(2).
pub const ACCTIME: Attribute = Attribute::cmn(libc::ATTR_CMN_ACCTIME);

/// A timespec structure containing the time that the file system object was last backed up.
///
/// This value is for use by backup utilities. The file system stores but does
/// not interpret the value.
pub const BKUPTIME: Attribute = Attribute::cmn(libc::ATTR_CMN_BKUPTIME);

/// 32 bytes of data for use by the Finder.
///
/// Equivalent to the concatenation of a `FileInfo` structure and an
/// `ExtendedFileInfo` structure (or, for directories, a `FolderInfo` structure and
/// an `ExtendedFolderInfo` structure).
pub const FNDRINFO: Attribute = Attribute::cmn(libc::ATTR_CMN_FNDRINFO);

/// A `uid_t` containing the owner of the file system object.
///
/// Equivalent to the `st_uid` field of the stat structure returned by stat(2).
pub const OWNERID: Attribute = Attribute::cmn(libc::ATTR_CMN_OWNERID);

/// A `gid_t` containing the group of the file system object.
///
/// Equivalent to the `st_gid` field of the stat structure returned by stat(2).
pub const GRPID: Attribute = Attribute::cmn(libc::ATTR_CMN_GRPID);

/// A `u_int32_t` containing the access permissions of the file system object.
///
/// Equivalent to the `st_mode` field of the stat structure returned by stat(2).
/// Only the permission bits of `st_mode` are valid; other bits should be ignored,
/// e.g., by masking with ~`S_IFMT`.
pub const ACCESSMASK: Attribute = Attribute::cmn(libc::ATTR_CMN_ACCESSMASK);

/// A `u_int32_t` containing file flags.
///
/// Equivalent to the `st_flags` field of the stat structure returned by stat(2).
/// For more information about these flags, see chflags(2).
pub const FLAGS: Attribute = Attribute::cmn(libc::ATTR_CMN_FLAGS);

/// A `u_int32_t` containing a non zero monotonically increasing generation count for this file system object.
///
/// The generation count tracks the number of times the data in a file system
/// object has been modified. No meaning can be implied from its value. The
/// value of the generation count for a file system object can be compared
/// against a previous value of the same file system object for equality; i.e.
/// an unchanged generation count indicates identical data. Requesting this
/// attribute requires the `FSOPT_ATTR_CMN_EXTENDED` option flag.
pub const GEN_COUNT: Attribute = Attribute::cmn(libc::ATTR_CMN_GEN_COUNT);

/// A `u_int32_t` containing the document id.
///
/// The document id is a value assigned by the kernel to a document (which can
/// be a file or directory) and is used to track the data regardless of where it
/// gets moved. The document id survives safe saves; i.e it is sticky to the
/// path it was assigned to. Requesting this attribute requires the
/// `FSOPT_ATTR_CMN_EXTENDED` option flag.
pub const DOCUMENT_ID: Attribute = Attribute::cmn(libc::ATTR_CMN_DOCUMENT_ID);

/// A `u_int32_t` containing the effective permissions of the current user (the calling process's effective UID) for this file system object.
///
/// You can test for read, write, and execute permission using `R_OK`, `W_OK`, and
/// `X_OK`, respectively. See access(2) for more details.
pub const USERACCESS: Attribute = Attribute::cmn(libc::ATTR_CMN_USERACCESS);

/// A variable-length object (thus an attrreference structure) containing a `kauth_filesec`
/// structure, of which only the ACL entry is used.
pub const EXTENDED_SECURITY: Attribute = Attribute::cmn(libc::ATTR_CMN_EXTENDED_SECURITY);

/// A `guid_t` of the owner of the file system object.
///
/// Analoguous to `ATTR_CMN_OWNERID`.
pub const UUID: Attribute = Attribute::cmn(libc::ATTR_CMN_UUID);

/// A `guid_t` of the group to which the file system object belongs.
///
/// Analoguous to `ATTR_CMN_GRPID`.
pub const GRPUUID: Attribute = Attribute::cmn(libc::ATTR_CMN_GRPUUID);

/// A `u_int64_t` that uniquely identifies the file system object within its mounted volume.
///
/// Equivalent to `st_ino` field of the stat structure returned by stat(2).
pub const FILEID: Attribute = Attribute::cmn(libc::ATTR_CMN_FILEID);

/// A `u_int64_t` that identifies the parent directory of the file system object.
pub const PARENTID: Attribute = Attribute::cmn(libc::ATTR_CMN_PARENTID);

/// An attrreference structure containing the full path (resolving all symlinks) to the file system object as a UTF-8 encoded, null terminated C string.
///
/// The attribute data length will not be greater than `PATH_MAX`. Inconsistent
/// behavior may be observed when this attribute is requested on hard-linked
/// items, particularly when the file system does not support
pub const FULLPATH: Attribute = Attribute::cmn(libc::ATTR_CMN_FULLPATH);

/// A timespec that contains the time that the file system object was created or renamed into its containing directory.
///
/// Note that inconsistent behavior may be observed when this attribute is
/// requested on hard-linked items.
pub const ADDEDTIME: Attribute = Attribute::cmn(libc::ATTR_CMN_ADDEDTIME);

/// A `u_int32_t` that contains the file or directory's data protection class.
pub const DATA_PROTECT_FLAGS: Attribute = Attribute::cmn(libc::ATTR_CMN_DATA_PROTECT_FLAGS);

super::define_names![
    ERROR,
    RETURNED_ATTRS,
    NAME,
    DEVID,
    FSID,
    OBJTYPE,
    OBJTAG,
    OBJID,
    OBJPERMANENTID,
    PAROBJID,
    SCRIPT,
    CRTIME,
    MODTIME,
    CHGTIME,
    ACCTIME,
    BKUPTIME,
    FNDRINFO,
    OWNERID,
    GRPID,
    ACCESSMASK,
    FLAGS,
    GEN_COUNT,
    DOCUMENT_ID,
    USERACCESS,
    EXTENDED_SECURITY,
    UUID,
    GRPUUID,
    FILEID,
    PARENTID,
    FULLPATH,
    ADDEDTIME,
    DATA_PROTECT_FLAGS,
];
