use std::fmt;

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

use super::constants;
use super::value::sized_values;

// @spec CAT-FLAG-001, CAT-FLAG-002, CAT-FLAG-003, CAT-FLAG-004, CAT-FLAG-005, CAT-FLAG-006
// @spec CAT-TYPE-012
macro_rules! flags {
    ($($(#[$meta:meta])* $type:ident: $bits:ty {
        $($(#[$($flag_meta:tt)*])* $flag:ident;)*
    })*) => {
        $(
            $(#[$meta])*
            #[derive(
                Clone, Copy, PartialEq, Eq, Hash, Default, FromBytes, IntoBytes, KnownLayout, Immutable,
            )]
            #[repr(transparent)]
            pub struct $type($bits);

            bitflags::bitflags! {
                impl $type: $bits {
                    $($(#[$($flag_meta)*])* const $flag = constants::$flag as $bits;)*

                    // Keeps bits that have no name, including when flags are inverted.
                    const _ = !0;
                }
            }

            impl fmt::Debug for $type {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str(concat!(stringify!($type), "("))?;
                    if self.is_empty() {
                        f.write_str("0x0")?;
                    } else {
                        bitflags::parser::to_writer(self, &mut *f)?;
                    }
                    f.write_str(")")
                }
            }

            sized_values!($type);
        )*
    };
}

flags! {
    /// Flags of a file or directory, as used by `chflags`.
    ///
    /// The owner can change flags that start with `UF_`; only root can change most of those that
    /// start with `SF_`.
    FileFlags: u32 {
        /// Backups made with `dump` leave the object out.
        UF_NODUMP;
        /// The object cannot be changed; the Finder calls this locked.
        UF_IMMUTABLE;
        /// The object can only be appended to.
        UF_APPEND;
        /// The directory hides the contents of directories below it in a union mount.
        UF_OPAQUE;
        /// The filesystem stores the file compressed.
        UF_COMPRESSED;
        /// The object has a document ID.
        UF_TRACKED;
        /// Reading or writing the object needs an entitlement.
        UF_DATAVAULT;
        /// The object should not be shown in a graphical interface.
        UF_HIDDEN;
        /// The object has been archived.
        SF_ARCHIVED;
        /// The object cannot be changed.
        SF_IMMUTABLE;
        /// The object can only be appended to.
        SF_APPEND;
        /// Writing to the object needs an entitlement.
        SF_RESTRICTED;
        /// The object cannot be removed, renamed, or mounted on.
        SF_NOUNLINK;
        /// The object is a firmlink, which joins the system and data volumes.
        SF_FIRMLINK;
        /// The object's contents are not stored locally and are fetched when needed.
        ///
        /// Only the system can set this flag.
        SF_DATALESS;
    }

    /// The permissions of a file or directory, as used by `chmod`.
    ///
    /// A value read from a file also contains bits for the file's type, which have no names here.
    /// Mask it with [`ACCESSPERMS`](Self::ACCESSPERMS) to leave only the permissions.
    AccessMask: u32 {
        /// The owner can read.
        S_IRUSR;
        /// The owner can write.
        S_IWUSR;
        /// The owner can execute, or search a directory.
        S_IXUSR;
        /// The group can read.
        S_IRGRP;
        /// The group can write.
        S_IWGRP;
        /// The group can execute, or search a directory.
        S_IXGRP;
        /// Others can read.
        S_IROTH;
        /// Others can write.
        S_IWOTH;
        /// Others can execute, or search a directory.
        S_IXOTH;
        /// The program runs as the file's owner.
        S_ISUID;
        /// The program runs as the file's group.
        S_ISGID;
        /// Only an entry's owner can remove or rename it in this directory.
        S_ISVTX;
    }

    /// What the calling process can do with an object, as tested by `access`.
    UserAccess: u32 {
        /// The process can read the object.
        R_OK;
        /// The process can write to the object.
        W_OK;
        /// The process can execute the object, or search a directory.
        X_OK;
    }

    /// Whether a directory is used for mounting.
    MountStatus: u32 {
        /// A volume is mounted on the directory.
        DIR_MNTSTATUS_MNTPOINT;
        /// Using the directory causes a volume to be mounted.
        DIR_MNTSTATUS_TRIGGER;
    }

    /// Further flags about how an object is stored.
    ExtendedFlags: u64 {
        /// The file may share some of its data with another file.
        EF_MAY_SHARE_BLOCKS;
        /// The object has no extended attributes.
        EF_NO_XATTRS;
        /// The directory is the root of a synced folder, such as one in iCloud.
        EF_IS_SYNC_ROOT;
        /// The filesystem can delete the object when it needs space.
        EF_IS_PURGEABLE;
        /// The file has regions with no data stored for them.
        EF_IS_SPARSE;
        /// The object is a directory or symbolic link made up by the system.
        EF_IS_SYNTHETIC;
        /// The file is a full clone, and shares all its data with another file.
        EF_SHARES_ALL_BLOCKS;
    }

    /// Options a volume is mounted with, as used by `mount`.
    MountFlags: u32 {
        /// The volume is read-only.
        MNT_RDONLY;
        /// Writes complete before the call that makes them returns.
        MNT_SYNCHRONOUS;
        /// Programs on the volume cannot be run.
        MNT_NOEXEC;
        /// The set-user-ID and set-group-ID permissions are ignored.
        MNT_NOSUID;
        /// Device files are not treated as devices.
        MNT_NODEV;
        /// The volume is combined with the directory it is mounted on.
        MNT_UNION;
        /// Writes may complete after the call that makes them returns.
        MNT_ASYNC;
        /// The volume supports data protection.
        MNT_CPROTECT;
        /// The volume is shared over NFS.
        MNT_EXPORTED;
        /// The user can remove the storage that holds the volume.
        MNT_REMOVABLE;
        /// The volume is quarantined.
        MNT_QUARANTINE;
        /// The volume is stored locally.
        MNT_LOCAL;
        /// Quotas are enabled.
        MNT_QUOTA;
        /// This is the root volume.
        MNT_ROOTFS;
        /// Objects can be opened by their ID.
        MNT_DOVOLFS;
        /// The volume should not be shown as a place for a user's files.
        MNT_DONTBROWSE;
        /// The owners of objects are ignored.
        MNT_IGNORE_OWNERSHIP;
        /// The volume was mounted automatically.
        MNT_AUTOMOUNTED;
        /// The filesystem keeps a journal.
        MNT_JOURNALED;
        /// Extended attributes set by users are not allowed.
        MNT_NOUSERXATTR;
        /// The filesystem delays writes.
        MNT_DEFWRITE;
        /// Objects can have individual security labels.
        MNT_MULTILABEL;
        /// Symbolic links were not followed when finding the mount point.
        MNT_NOFOLLOW;
        /// Reading an object does not update when it was last accessed.
        MNT_NOATIME;
        /// Reading an object always updates when it was last accessed.
        MNT_STRICTATIME;
        /// The volume is a snapshot.
        MNT_SNAPSHOT;
    }

    /// Further options a volume is mounted with.
    ExtendedMountFlags: u32 {
        /// This is the data volume that goes with the root volume.
        MNT_EXT_ROOT_DATA_VOL;
        /// The filesystem is provided by an FSKit extension.
        MNT_EXT_FSKIT;
    }

    /// Optional features of a volume's format.
    FormatCapabilities: u32 {
        /// Object IDs stay the same when the volume is unmounted and mounted again.
        VOL_CAP_FMT_PERSISTENTOBJECTIDS;
        /// The volume supports symbolic links.
        VOL_CAP_FMT_SYMBOLICLINKS;
        /// The volume supports hard links.
        VOL_CAP_FMT_HARDLINKS;
        /// The volume can keep a journal.
        VOL_CAP_FMT_JOURNAL;
        /// The volume is keeping a journal.
        VOL_CAP_FMT_JOURNAL_ACTIVE;
        /// The root directory's times are not reliable.
        VOL_CAP_FMT_NO_ROOT_TIMES;
        /// The volume supports files with regions that have no data stored for them.
        VOL_CAP_FMT_SPARSE_FILES;
        /// The volume keeps track of runs of zeros so that it need not write them.
        VOL_CAP_FMT_ZERO_RUNS;
        /// Names that differ only in case are different.
        VOL_CAP_FMT_CASE_SENSITIVE;
        /// The case of names is kept.
        VOL_CAP_FMT_CASE_PRESERVING;
        /// Calling `statfs` is fast enough that its results need not be cached.
        VOL_CAP_FMT_FAST_STATFS;
        /// The volume supports files larger than 4 GB.
        VOL_CAP_FMT_2TB_FILESIZE;
        /// Files can be opened in a way that denies access to others.
        VOL_CAP_FMT_OPENDENYMODES;
        /// The volume supports [`FileFlags::UF_HIDDEN`].
        VOL_CAP_FMT_HIDDEN_FILES;
        /// The volume can find an object's path from its ID.
        VOL_CAP_FMT_PATH_FROM_ID;
        /// The volume does not report its size or free space.
        VOL_CAP_FMT_NO_VOLUME_SIZES;
        /// The volume supports compressed files.
        VOL_CAP_FMT_DECMPFS_COMPRESSION;
        /// Object IDs are 64 bits long.
        VOL_CAP_FMT_64BIT_OBJECT_IDS;
        /// The volume supports hard links to directories.
        VOL_CAP_FMT_DIR_HARDLINKS;
        /// The volume supports document IDs.
        VOL_CAP_FMT_DOCUMENT_ID;
        /// The volume supports generation counts.
        VOL_CAP_FMT_WRITE_GENERATION_COUNT;
        /// The volume does not support [`FileFlags::UF_IMMUTABLE`].
        VOL_CAP_FMT_NO_IMMUTABLE_FILES;
        /// The volume does not support setting permissions.
        VOL_CAP_FMT_NO_PERMISSIONS;
        /// The volume can share its space with other volumes.
        VOL_CAP_FMT_SHARED_SPACE;
        /// The volume belongs to a group of volumes that are used together.
        VOL_CAP_FMT_VOL_GROUPS;
        /// The volume is sealed, so that any change to it can be detected.
        VOL_CAP_FMT_SEALED;
        /// The volume keeps track of full clones.
        VOL_CAP_FMT_CLONE_MAPPING;
    }

    /// Optional system calls and operations that a volume supports.
    InterfaceCapabilities: u32 {
        /// The volume supports `searchfs`.
        VOL_CAP_INT_SEARCHFS;
        /// The volume supports `getattrlist` and `setattrlist`.
        VOL_CAP_INT_ATTRLIST;
        /// The volume can be shared over NFS.
        VOL_CAP_INT_NFSEXPORT;
        /// The volume supports `readdirattr`.
        VOL_CAP_INT_READDIRATTR;
        /// The volume supports `exchangedata`.
        VOL_CAP_INT_EXCHANGEDATA;
        /// The volume supports the kernel's own operation for copying files.
        VOL_CAP_INT_COPYFILE;
        /// The volume supports allocating space for a file in advance, with `F_PREALLOCATE`.
        VOL_CAP_INT_ALLOCATE;
        /// The volume can be renamed.
        VOL_CAP_INT_VOL_RENAME;
        /// The volume supports POSIX locks on ranges of a file.
        VOL_CAP_INT_ADVLOCK;
        /// The volume supports whole-file locks with `flock`.
        VOL_CAP_INT_FLOCK;
        /// The volume supports access control lists.
        VOL_CAP_INT_EXTENDED_SECURITY;
        /// The volume supports [`user_access`](crate::common::user_access).
        VOL_CAP_INT_USERACCESS;
        /// The volume supports mandatory locks on ranges of a file.
        VOL_CAP_INT_MANLOCK;
        /// The volume supports named streams.
        VOL_CAP_INT_NAMEDSTREAMS;
        /// The volume supports extended attributes.
        VOL_CAP_INT_EXTENDED_ATTR;
        /// The volume supports clones.
        VOL_CAP_INT_CLONE;
        /// The volume supports snapshots.
        VOL_CAP_INT_SNAPSHOT;
        /// The volume supports swapping two objects.
        VOL_CAP_INT_RENAME_SWAP;
        /// The volume supports renaming only if the new name is not in use.
        VOL_CAP_INT_RENAME_EXCL;
        /// The volume may refuse to rename open files.
        VOL_CAP_INT_RENAME_OPENFAIL;
        /// The volume supports `RENAME_SECLUDE`.
        VOL_CAP_INT_RENAME_SECLUDE;
        /// The volume supports attributing files to applications.
        VOL_CAP_INT_ATTRIBUTION_TAG;
        /// The volume supports freeing the space used by part of a file, with `F_PUNCHHOLE`.
        VOL_CAP_INT_PUNCHHOLE;
        /// The volume supports ordering writes with `F_BARRIERFSYNC`.
        VOL_CAP_INT_BARRIERFSYNC;
    }
}

impl AccessMask {
    /// The read, write, and execute permissions of the owner, group, and others: `0o777`.
    ///
    /// # Examples
    ///
    /// ```
    /// use mac_stat::types::AccessMask;
    ///
    /// let regular_file = AccessMask::from_bits_retain(0o100_644);
    /// assert_eq!((regular_file & AccessMask::ACCESSPERMS).bits(), 0o644);
    /// ```
    // @spec CAT-FLAG-007
    pub const ACCESSPERMS: Self = Self(0o777);
}
