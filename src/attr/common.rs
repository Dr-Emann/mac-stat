//! Common attributes for all filesystem objects.
//!
//! These attributes work for files, directories, symlinks, and other filesystem objects.
//! They can be freely mixed with [`file`](crate::attr::file) and
//! [`directory`](crate::attr::directory) attributes in the same request.

use super::{AttributeKind, AttributeKindInner};

/// The name of the file system object.
pub const NAME: AttributeKind = AttributeKind::new(AttributeKindInner::Name);

/// The device number of the device on which this file system object's volume is mounted.
pub const DEVICE_ID: AttributeKind = AttributeKind::new(AttributeKindInner::DeviceId);

/// The file system identifier for the volume on which the file system object resides.
pub const FILESYSTEM_ID: AttributeKind = AttributeKind::new(AttributeKindInner::FilesystemId);

/// Identifies the type of file system object.
pub const OBJECT_TYPE: AttributeKind = AttributeKind::new(AttributeKindInner::ObjectType);

/// Identifies the type of file system containing the object.
pub const OBJECT_TAG: AttributeKind = AttributeKind::new(AttributeKindInner::ObjectTag);

/// A structure that uniquely and persistently identifies the file system object within its volume.
pub const PERMANENT_OBJECT_ID: AttributeKind =
    AttributeKind::new(AttributeKindInner::PermanentObjectId);

/// A structure that uniquely identifies the parent directory of the file system object.
pub const PARENT_OBJECT_ID: AttributeKind = AttributeKind::new(AttributeKindInner::ParentObjectId);

/// (read/write) A text encoding hint for the file system object's name.
pub const SCRIPT: AttributeKind = AttributeKind::new(AttributeKindInner::Script);

/// (read/write) The time that the file system object was created.
pub const CREATION_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::CreationTime);

/// (read/write) The time that the file system object was last modified.
pub const MODIFICATION_TIME: AttributeKind =
    AttributeKind::new(AttributeKindInner::ModificationTime);

/// The time that the file system object's attributes were last modified.
pub const CHANGE_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::ChangeTime);

/// (read/write) The time that the file system object was last accessed.
pub const ACCESS_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::AccessTime);

/// (read/write) The time that the file system object was last backed up.
pub const BACKUP_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::BackupTime);

/// (read/write) 32 bytes of data for use by the Finder.
pub const FINDER_INFO: AttributeKind = AttributeKind::new(AttributeKindInner::FinderInfo);

/// (read/write) The owner of the file system object.
pub const OWNER_ID: AttributeKind = AttributeKind::new(AttributeKindInner::OwnerId);

/// (read/write) The group of the file system object.
pub const GROUP_ID: AttributeKind = AttributeKind::new(AttributeKindInner::GroupId);

/// (read/write) The access permissions of the file system object.
pub const PERMISSIONS: AttributeKind = AttributeKind::new(AttributeKindInner::Permissions);

/// (read/write) File flags.
pub const FLAGS: AttributeKind = AttributeKind::new(AttributeKindInner::Flags);

/// The effective permissions of the current user for this file system object.
pub const USER_ACCESS: AttributeKind = AttributeKind::new(AttributeKindInner::UserAccess);

/// Error code for directory entry processing.
pub const ERROR: AttributeKind = AttributeKind::new(AttributeKindInner::Error);

/// A GUID of the owner of the file system object.
pub const UUID: AttributeKind = AttributeKind::new(AttributeKindInner::OwnerUuid);

/// A GUID of the group to which the file system object belongs.
pub const GROUP_UUID: AttributeKind = AttributeKind::new(AttributeKindInner::GroupUuid);

/// A unique identifier for the file system object within its mounted volume.
pub const FILE_ID: AttributeKind = AttributeKind::new(AttributeKindInner::FileId);

/// An identifier that identifies the parent directory of the file system object.
pub const PARENT_ID: AttributeKind = AttributeKind::new(AttributeKindInner::ParentId);

/// The full path (resolving all symlinks) to the file system object.
pub const FULL_PATH: AttributeKind = AttributeKind::new(AttributeKindInner::FullPath);

/// The time that the file system object was created or renamed into its containing directory.
pub const ADDED_TIME: AttributeKind = AttributeKind::new(AttributeKindInner::AddedTime);

/// The file or directory's data protection class.
pub const DATA_PROTECT_FLAGS: AttributeKind =
    AttributeKind::new(AttributeKindInner::DataProtectFlags);

/// A non-zero monotonically increasing generation count for this file system object.
pub const GENERATION_COUNT: AttributeKind = AttributeKind::new(AttributeKindInner::GenerationCount);

/// The document id.
pub const DOCUMENT_ID: AttributeKind = AttributeKind::new(AttributeKindInner::DocumentId);

/// Mount-relative path of the file system object.
pub const REL_PATH: AttributeKind = AttributeKind::new(AttributeKindInner::RelPath);

/// The number of bytes that are not trapped inside a clone or snapshot.
pub const PRIVATE_SIZE: AttributeKind = AttributeKind::new(AttributeKindInner::PrivateSize);

/// Unique identifier for the file system object within a mounted volume.
pub const LINK_ID: AttributeKind = AttributeKind::new(AttributeKindInner::LinkId);

/// Path that does not have firmlinks.
pub const NO_FIRMLINK_PATH: AttributeKind = AttributeKind::new(AttributeKindInner::NoFirmlinkPath);

/// Real device number of the device on which this file system object's volume is mounted.
pub const REAL_DEV_ID: AttributeKind = AttributeKind::new(AttributeKindInner::RealDevId);

/// Real file system identifier for the volume.
pub const REAL_FS_ID: AttributeKind = AttributeKind::new(AttributeKindInner::RealFsId);

/// Unique identifier for the data stream associated with the file system object.
pub const CLONE_ID: AttributeKind = AttributeKind::new(AttributeKindInner::CloneId);

/// Additional flags with information about the file.
pub const EXT_FLAGS: AttributeKind = AttributeKind::new(AttributeKindInner::ExtFlags);

/// Recursive generation count of a directory marked as maintain-dir-stats.
pub const RECURSIVE_GEN_COUNT: AttributeKind =
    AttributeKind::new(AttributeKindInner::RecursiveGenCount);

/// Optional bundle ID (owner) associated with the file.
pub const ATTRIBUTION_TAG: AttributeKind = AttributeKind::new(AttributeKindInner::AttributionTag);

/// Number of full clones that share all blocks with this file.
pub const CLONE_REF_COUNT: AttributeKind = AttributeKind::new(AttributeKindInner::CloneRefCount);
