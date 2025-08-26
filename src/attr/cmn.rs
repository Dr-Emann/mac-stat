//! Common attributes for all filesystem objects.
//!
//! These attributes work for files, directories, symlinks, and other filesystem objects.
//! They can be freely mixed with [`file`](crate::attr::file) and
//! [`directory`](crate::attr::dir) attributes in the same request.

use super::{AttributeKind, AttributeKindInner};

/// The name of the file system object.
pub const NAME: AttributeKind = AttributeKind::new(AttributeKindInner::Name);

/// The device number of the device on which this file system object's volume is mounted.
pub const DEVICE_ID: AttributeKind = AttributeKind::new(AttributeKindInner::DEVICE_ID);

/// The file system identifier for the volume on which the file system object resides.
pub const FILESYSTEM_ID: AttributeKind = AttributeKind::new(AttributeKindInner::FILESYSTEM_ID);

/// Identifies the type of file system object.
pub const OBJECT_TYPE: AttributeKind = AttributeKind::new(AttributeKindInner::OBJECT_TYPE);

/// Identifies the type of file system containing the object.
pub const OBJECT_TAG: AttributeKind = AttributeKind::new(AttributeKindInner::OBJECT_TAG);

/// A structure that uniquely and persistently identifies the file system object within its volume.
pub const PERMANENT_OBJECT_ID: AttributeKind =
    AttributeKind::new(AttributeKindInner::PERMANENT_OBJECT_ID);

/// A structure that uniquely identifies the parent directory of the file system object.
pub const PARENT_OBJECT_ID: AttributeKind =
    AttributeKind::new(AttributeKindInner::PARENT_OBJECT_ID);

/// (read/write) A text encoding hint for the file system object's name.
pub const SCRIPT: AttributeKind = AttributeKind::new(AttributeKindInner::SCRIPT);

/// (read/write) The time that the file system object was created.
pub const CREATION_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::CREATION_TIME);

/// (read/write) The time that the file system object was last modified.
pub const MODIFICATION_TIME: AttributeKind =
    AttributeKind::new(AttributeKindInner::MODIFICATION_TIME);

/// The time that the file system object's attributes were last modified.
pub const CHANGE_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::CHANGE_TIME);

/// (read/write) The time that the file system object was last accessed.
pub const ACCESS_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::ACCESS_TIME);

/// (read/write) The time that the file system object was last backed up.
pub const BACKUP_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::BACKUP_TIME);

/// (read/write) 32 bytes of data for use by the Finder.
pub const FINDER_INFO: AttributeKind = AttributeKind::new(AttributeKindInner::FINDER_INFO);

/// (read/write) The owner of the file system object.
pub const OWNER_ID: AttributeKind = AttributeKind::new(AttributeKindInner::OWNER_ID);

/// (read/write) The group of the file system object.
pub const GROUP_ID: AttributeKind = AttributeKind::new(AttributeKindInner::GROUP_ID);

/// (read/write) The access permissions of the file system object.
pub const PERMISSIONS: AttributeKind = AttributeKind::new(AttributeKindInner::PERMISSIONS);

/// (read/write) File flags.
pub const FLAGS: AttributeKind = AttributeKind::new(AttributeKindInner::FLAGS);

/// The effective permissions of the current user for this file system object.
pub const USER_ACCESS: AttributeKind = AttributeKind::new(AttributeKindInner::USER_ACCESS);

/// Error code for directory entry processing.
pub const ERROR: AttributeKind = AttributeKind::new(AttributeKindInner::ERROR);

/// A GUID of the owner of the file system object.
pub const UUID: AttributeKind = AttributeKind::new(AttributeKindInner::UUID);

/// A GUID of the group to which the file system object belongs.
pub const GROUP_UUID: AttributeKind = AttributeKind::new(AttributeKindInner::GROUP_UUID);

/// A unique identifier for the file system object within its mounted volume.
pub const FILE_ID: AttributeKind = AttributeKind::new(AttributeKindInner::FILE_ID);

/// An identifier that identifies the parent directory of the file system object.
pub const PARENT_ID: AttributeKind = AttributeKind::new(AttributeKindInner::PARENT_ID);

/// The full path (resolving all symlinks) to the file system object.
pub const FULL_PATH: AttributeKind = AttributeKind::new(AttributeKindInner::FULL_PATH);

/// The time that the file system object was created or renamed into its containing directory.
pub const ADDED_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::ADDED_TIME);

/// The file or directory's data protection class.
pub const DATA_PROTECT_FLAGS: AttributeKind =
    AttributeKind::new(AttributeKindInner::DATA_PROTECT_FLAGS);

/// A non-zero monotonically increasing generation count for this file system object.
pub const GENERATION_COUNT: AttributeKind =
    AttributeKind::new(AttributeKindInner::GENERATION_COUNT);

/// The document id.
pub const DOCUMENT_ID: AttributeKind = AttributeKind::new(AttributeKindInner::DOCUMENT_ID);

/// Mount-relative path of the file system object.
pub const REL_PATH: AttributeKind = AttributeKind::new(AttributeKindInner::REL_PATH);

/// The number of bytes that are not trapped inside a clone or snapshot.
pub const PRIVATE_SIZE: AttributeKind = AttributeKind::new(AttributeKindInner::PRIVATE_SIZE);

/// Unique identifier for the file system object within a mounted volume.
pub const LINK_ID: AttributeKind = AttributeKind::new(AttributeKindInner::LINK_ID);

/// Path that does not have firmlinks.
pub const NO_FIRMLINK_PATH: AttributeKind =
    AttributeKind::new(AttributeKindInner::NO_FIRMLINK_PATH);

/// Real device number of the device on which this file system object's volume is mounted.
pub const REAL_DEV_ID: AttributeKind = AttributeKind::new(AttributeKindInner::REAL_DEV_ID);

/// Real file system identifier for the volume.
pub const REAL_FS_ID: AttributeKind = AttributeKind::new(AttributeKindInner::REAL_FS_ID);

/// Unique identifier for the data stream associated with the file system object.
pub const CLONE_ID: AttributeKind = AttributeKind::new(AttributeKindInner::CLONE_ID);

/// Additional flags with information about the file.
pub const EXT_FLAGS: AttributeKind = AttributeKind::new(AttributeKindInner::EXT_FLAGS);

/// Recursive generation count of a directory marked as maintain-dir-stats.
pub const RECURSIVE_GEN_COUNT: AttributeKind =
    AttributeKind::new(AttributeKindInner::RECURSIVE_GEN_COUNT);
