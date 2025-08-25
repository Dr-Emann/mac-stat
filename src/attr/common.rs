//! Common attributes for all filesystem objects.
//!
//! These attributes work for files, directories, symlinks, and other filesystem objects.
//! They can be freely mixed with [`file`](crate::attr::file) and
//! [`directory`](crate::attr::directory) attributes in the same request.

pub use crate::AttributeKind::{
    AccessTime, AddedTime, AttributionTag, BackupTime, ChangeTime, CloneId, CloneRefCount,
    CreationTime, DataProtectFlags, DeviceId, DocumentId, Error, ExtFlags, FileId, FilesystemId,
    FinderInfo, Flags, FullPath, GenerationCount, GroupId, GroupUuid, LinkId, ModificationTime,
    Name, NoFirmlinkPath, ObjectTag, ObjectType, OwnerId, ParentId, ParentObjectId,
    PermanentObjectId, Permissions, PrivateSize, RealDevId, RealFsId, RecursiveGenCount, RelPath,
    Script, UserAccess, Uuid,
};
