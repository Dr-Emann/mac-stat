use crate::{AttributeSet, attr, sys, time::FileTime};
use core::ffi;
use std::ffi::CStr;
use std::fmt;
use std::mem::MaybeUninit;

/// File system metadata returned by the getattrlist family of system calls.
///
/// This structure contains fields for all possible attributes that can be requested.
/// Fields are stored as [`MaybeUninit`] and are only initialized if the corresponding
/// attribute was requested and returned by the system.
///
/// Use the accessor methods to safely access attribute values. Each accessor returns
/// `Option<T>` based on whether the attribute was actually returned.
pub struct Metadata<'a> {
    /// The set of attributes that were actually returned by the system.
    returned: AttributeSet,

    // For consistency, include this as a field, but it'll already be in `returned`
    returned_attrs: MaybeUninit<()>,
    // Common attributes
    error: MaybeUninit<u32>,
    cmn_name: MaybeUninit<&'a CStr>,
    dev_id: MaybeUninit<libc::dev_t>,
    fs_id: MaybeUninit<crate::sys::fsid_t>,
    obj_type: MaybeUninit<crate::sys::FileObjectType>,
    obj_tag: MaybeUninit<u32>,
    obj_id: MaybeUninit<crate::sys::fsobj_id_t>,
    obj_permanent_id: MaybeUninit<crate::sys::fsobj_id_t>,
    parent_obj_id: MaybeUninit<crate::sys::fsobj_id_t>,
    script: MaybeUninit<u32>,
    creation_time: MaybeUninit<FileTime>,
    modification_time: MaybeUninit<FileTime>,
    change_time: MaybeUninit<FileTime>,
    access_time: MaybeUninit<FileTime>,
    backup_time: MaybeUninit<FileTime>,
    finder_info: MaybeUninit<[u8; 32]>,
    owner_id: MaybeUninit<libc::uid_t>,
    group_id: MaybeUninit<libc::gid_t>,
    access_mask: MaybeUninit<u32>,
    flags: MaybeUninit<u32>,
    generation_count: MaybeUninit<u32>,
    document_id: MaybeUninit<u32>,
    user_access: MaybeUninit<u32>,
    extended_security: MaybeUninit<&'a [u8]>,
    cmn_uuid: MaybeUninit<libc::uuid_t>,
    group_uuid: MaybeUninit<libc::uuid_t>,
    file_id: MaybeUninit<u64>,
    parent_id: MaybeUninit<u64>,
    full_path: MaybeUninit<&'a CStr>,
    added_time: MaybeUninit<FileTime>,
    data_protect_flags: MaybeUninit<u32>,

    // Common Extended attributes
    rel_path: MaybeUninit<&'a CStr>,
    private_size: MaybeUninit<u64>,
    link_id: MaybeUninit<u64>,
    no_firmlink_path: MaybeUninit<&'a CStr>,
    real_dev_id: MaybeUninit<libc::dev_t>,
    real_fsid: MaybeUninit<crate::sys::fsid_t>,
    clone_id: MaybeUninit<u64>,
    ext_flags: MaybeUninit<crate::sys::ExtFlags>,
    recursive_gencount: MaybeUninit<u64>,
    attribution_tag: MaybeUninit<u64>,
    clone_refcnt: MaybeUninit<u32>,

    /// Type-specific attributes (file, directory, or volume).
    ///
    /// Only one variant will be populated depending on the type of filesystem object.
    type_specific: TypeSpecificAttrs<'a>,
}

/// Union of type-specific attributes.
///
/// Only one of these will be valid at a time, depending on the filesystem object type.
#[derive(Copy, Clone)]
union TypeSpecificAttrs<'a> {
    file: FileAttrs<'a>,
    dir: DirAttrs,
    vol: VolAttrs<'a>,
}

/// File-specific attributes.
#[derive(Copy, Clone)]
struct FileAttrs<'a> {
    file_link_count: MaybeUninit<u32>,
    total_size: MaybeUninit<u64>,
    file_alloc_size: MaybeUninit<u64>,
    file_io_block_size: MaybeUninit<u32>,
    clump_size: MaybeUninit<u32>,
    dev_type: MaybeUninit<u32>,
    file_type: MaybeUninit<()>,
    fork_count: MaybeUninit<u32>,
    fork_list: MaybeUninit<&'a [u8]>,
    file_data_length: MaybeUninit<u64>,
    data_alloc_size: MaybeUninit<u64>,
    data_extents: MaybeUninit<()>,
    resource_length: MaybeUninit<u64>,
    resource_alloc_size: MaybeUninit<u64>,
    resource_extents: MaybeUninit<()>,
}

/// Directory-specific attributes.
#[derive(Copy, Clone)]
struct DirAttrs {
    dir_link_count: MaybeUninit<u32>,
    entry_count: MaybeUninit<u32>,
    mount_status: MaybeUninit<u32>,
    dir_alloc_size: MaybeUninit<u64>,
    dir_io_block_size: MaybeUninit<u32>,
    dir_data_length: MaybeUninit<u64>,
}

/// Volume-specific attributes.
#[derive(Copy, Clone)]
struct VolAttrs<'a> {
    info: MaybeUninit<()>,
    fs_type: MaybeUninit<u32>,
    signature: MaybeUninit<u32>,
    size: MaybeUninit<u64>,
    space_free: MaybeUninit<u64>,
    space_available: MaybeUninit<u64>,
    space_used: MaybeUninit<u64>,
    min_allocation: MaybeUninit<u64>,
    allocation_clump: MaybeUninit<u64>,
    vol_io_block_size: MaybeUninit<u32>,
    obj_count: MaybeUninit<u32>,
    file_count: MaybeUninit<u32>,
    dir_count: MaybeUninit<u32>,
    max_obj_count: MaybeUninit<u32>,
    mount_point: MaybeUninit<&'a CStr>,
    vol_name: MaybeUninit<&'a CStr>,
    mount_flags: MaybeUninit<u32>,
    mounted_device: MaybeUninit<&'a CStr>,
    encodings_used: MaybeUninit<ffi::c_ulonglong>,
    capabilities: MaybeUninit<libc::vol_capabilities_attr_t>,
    vol_uuid: MaybeUninit<libc::uuid_t>,
    mount_ext_flags: MaybeUninit<u32>,
    quota_size: MaybeUninit<u64>,
    reserved_size: MaybeUninit<u64>,
    attributes: MaybeUninit<libc::vol_attributes_attr_t>,
    fs_type_name: MaybeUninit<&'a CStr>,
    fs_subtype: MaybeUninit<u32>,
    owner: MaybeUninit<libc::uid_t>,
}

pub const fn safe_attr_set(mut attributes: AttributeSet) -> AttributeSet {
    // Only one of the special fields are allowed to be set
    if attributes.0.fileattr != 0 {
        attributes.0.dirattr = 0;
        attributes.0.volattr = 0;
    } else if attributes.0.dirattr != 0 {
        attributes.0.fileattr = 0;
        attributes.0.volattr = 0;
    } else if attributes.0.volattr != 0 {
        attributes.0.fileattr = 0;
        attributes.0.dirattr = 0;
    }

    attributes
}

impl<'a> Metadata<'a> {
    /// An empty metadata instance with no attributes set.
    pub const EMPTY: Self = unsafe { Self::new(AttributeSet::EMPTY) };

    const unsafe fn new(returned: AttributeSet) -> Self {
        let mut res = MaybeUninit::<Self>::uninit();
        unsafe {
            (&raw mut (*res.as_mut_ptr()).returned).write(safe_attr_set(returned));
            res.assume_init()
        }
    }

    /// Returns the set of attributes that were actually returned by the system.
    #[must_use]
    pub const fn available_fields(&self) -> AttributeSet {
        self.returned
    }

    #[must_use]
    pub(crate) fn load(returned: AttributeSet, data: &'a [u8]) -> Option<Self> {
        let mut res = unsafe { Self::new(returned) };
        res.returned.intersect_all(KNOWN_ATTRS);
        let res = parse_attrs(res, data)?;
        debug_assert_eq!(
            res.returned,
            returned,
            "unknown attribute returned: {:?}",
            returned - res.returned
        );

        Some(res)
    }
}

macro_rules! def_parse {
    (
        ($res:ident),
        $($cond:expr => [
            $({$attr:expr, $dst:expr, $parse:expr}),* $(,)?
        ]),* $(,)?
    ) => {
        #[allow(deprecated)]
        pub(crate) const KNOWN_ATTRS: AttributeSet = AttributeSet::from_attrs(&[$($($attr),*),*]);

        fn parse_attrs<'a>(mut $res: Metadata<'a>, mut data: &'a [u8]) -> Option<Metadata<'a>> {
            $(
            if $cond {
                $(
                #[allow(deprecated)]
                let has_attr = $res.returned.contains($attr);
                if has_attr {
                    let val = ($parse)(&mut data)?;
                    #[allow(unused_unsafe)]
                    unsafe {
                        $dst.write(val)
                    };
                }
                )*
            }
            )*
            Some($res)
        }

        impl fmt::Debug for Metadata<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let $res = self;
                let mut d = f.debug_struct("Metadata");
                $(
                if $cond {
                    $(
                    #[allow(deprecated)]
                    let has_attr = $res.returned.contains($attr);
                    let value: Option<&_> = has_attr.then(|| unsafe { $dst.assume_init_ref() });
                    #[allow(deprecated)]
                    d.field(&format!("{:?}", $attr), &value);
                    )*
                }
                )*
                d.finish_non_exhaustive()
            }
        }
    };
}

def_parse!(
    (res),
    res.returned.0.commonattr != 0 => [
        { attr::cmn::RETURNED_ATTRS, res.returned_attrs, attr::parse::parse_ignore },
        { attr::cmn::ERROR, res.error, attr::parse::parse_direct },
        { attr::cmn::NAME, res.cmn_name, attr::parse::parse_attrref_cstr },
        { attr::cmn::DEVID, res.dev_id, attr::parse::parse_direct },
        { attr::cmn::FSID, res.fs_id, attr::parse::parse_direct },
        { attr::cmn::OBJTYPE, res.obj_type, attr::parse::parse_direct },
        { attr::cmn::OBJTAG, res.obj_tag, attr::parse::parse_direct },
        { attr::cmn::OBJID, res.obj_id, attr::parse::parse_direct },
        { attr::cmn::OBJPERMANENTID, res.obj_permanent_id, attr::parse::parse_direct },
        { attr::cmn::PAROBJID, res.parent_obj_id, attr::parse::parse_direct },
        { attr::cmn::SCRIPT, res.script, attr::parse::parse_direct },
        { attr::cmn::CRTIME, res.creation_time, attr::parse::parse_timespec_to_filetime },
        { attr::cmn::MODTIME, res.modification_time, attr::parse::parse_timespec_to_filetime },
        { attr::cmn::CHGTIME, res.change_time, attr::parse::parse_timespec_to_filetime },
        { attr::cmn::ACCTIME, res.access_time, attr::parse::parse_timespec_to_filetime },
        { attr::cmn::BKUPTIME, res.backup_time, attr::parse::parse_timespec_to_filetime },
        { attr::cmn::FNDRINFO, res.finder_info, attr::parse::parse_direct },
        { attr::cmn::OWNERID, res.owner_id, attr::parse::parse_direct },
        { attr::cmn::GRPID, res.group_id, attr::parse::parse_direct },
        { attr::cmn::ACCESSMASK, res.access_mask, attr::parse::parse_direct },
        { attr::cmn::FLAGS, res.flags, attr::parse::parse_direct },
        { attr::cmn::GEN_COUNT, res.generation_count, attr::parse::parse_direct },
        { attr::cmn::DOCUMENT_ID, res.document_id, attr::parse::parse_direct },
        { attr::cmn::USERACCESS, res.user_access, attr::parse::parse_direct },
        { attr::cmn::EXTENDED_SECURITY, res.extended_security, attr::parse::parse_attrref },
        { attr::cmn::UUID, res.cmn_uuid, attr::parse::parse_direct },
        { attr::cmn::GRPUUID, res.group_uuid, attr::parse::parse_direct },
        { attr::cmn::FILEID, res.file_id, attr::parse::parse_direct },
        { attr::cmn::PARENTID, res.parent_id, attr::parse::parse_direct },
        { attr::cmn::FULLPATH, res.full_path, attr::parse::parse_attrref_cstr },
        { attr::cmn::ADDEDTIME, res.added_time, attr::parse::parse_timespec_to_filetime },
        { attr::cmn::DATA_PROTECT_FLAGS, res.data_protect_flags, attr::parse::parse_direct },
    ],
    res.returned.0.volattr != 0 => [
        { attr::vol::INFO, res.type_specific.vol.info, attr::parse::parse_ignore },
        { attr::vol::FSTYPE, res.type_specific.vol.fs_type, attr::parse::parse_direct },
        { attr::vol::SIGNATURE, res.type_specific.vol.signature, attr::parse::parse_direct },
        { attr::vol::SIZE, res.type_specific.vol.size, attr::parse::parse_off_t_as_u64 },
        { attr::vol::SPACEFREE, res.type_specific.vol.space_free, attr::parse::parse_off_t_as_u64 },
        { attr::vol::SPACEAVAIL, res.type_specific.vol.space_available, attr::parse::parse_off_t_as_u64 },
        { attr::vol::SPACEUSED, res.type_specific.vol.space_used, attr::parse::parse_off_t_as_u64 },
        { attr::vol::MINALLOCATION, res.type_specific.vol.min_allocation, attr::parse::parse_off_t_as_u64 },
        { attr::vol::ALLOCATIONCLUMP, res.type_specific.vol.allocation_clump, attr::parse::parse_off_t_as_u64 },
        { attr::vol::IOBLOCKSIZE, res.type_specific.vol.vol_io_block_size, attr::parse::parse_direct },
        { attr::vol::OBJCOUNT, res.type_specific.vol.obj_count, attr::parse::parse_direct },
        { attr::vol::FILECOUNT, res.type_specific.vol.file_count, attr::parse::parse_direct },
        { attr::vol::DIRCOUNT, res.type_specific.vol.dir_count, attr::parse::parse_direct },
        { attr::vol::MAXOBJCOUNT, res.type_specific.vol.max_obj_count, attr::parse::parse_direct },
        { attr::vol::MOUNTPOINT, res.type_specific.vol.mount_point, attr::parse::parse_attrref_cstr },
        { attr::vol::NAME, res.type_specific.vol.vol_name, attr::parse::parse_attrref_cstr },
        { attr::vol::MOUNTFLAGS, res.type_specific.vol.mount_flags, attr::parse::parse_direct },
        { attr::vol::MOUNTEDDEVICE, res.type_specific.vol.mounted_device, attr::parse::parse_attrref_cstr },
        { attr::vol::ENCODINGSUSED, res.type_specific.vol.encodings_used, attr::parse::parse_direct },
        { attr::vol::CAPABILITIES, res.type_specific.vol.capabilities, attr::parse::parse_direct },
        { attr::vol::UUID, res.type_specific.vol.vol_uuid, attr::parse::parse_direct },
        { attr::vol::MOUNTEXTFLAGS, res.type_specific.vol.mount_ext_flags, attr::parse::parse_direct },
        { attr::vol::QUOTA_SIZE, res.type_specific.vol.quota_size, attr::parse::parse_direct },
        { attr::vol::RESERVED_SIZE, res.type_specific.vol.reserved_size, attr::parse::parse_direct },
        { attr::vol::ATTRIBUTES, res.type_specific.vol.attributes, attr::parse::parse_direct },
        { attr::vol::FSTYPENAME, res.type_specific.vol.fs_type_name, attr::parse::parse_attrref_cstr },
        { attr::vol::FSSUBTYPE, res.type_specific.vol.fs_subtype, attr::parse::parse_direct },
        { attr::vol::OWNER, res.type_specific.vol.owner, attr::parse::parse_direct },
    ],
    res.returned.0.dirattr != 0 => [
        { attr::dir::LINKCOUNT, res.type_specific.dir.dir_link_count, attr::parse::parse_direct },
        { attr::dir::ENTRYCOUNT, res.type_specific.dir.entry_count, attr::parse::parse_direct },
        { attr::dir::MOUNTSTATUS, res.type_specific.dir.mount_status, attr::parse::parse_direct },
        { attr::dir::ALLOCSIZE, res.type_specific.dir.dir_alloc_size, attr::parse::parse_off_t_as_u64 },
        { attr::dir::IOBLOCKSIZE, res.type_specific.dir.dir_io_block_size, attr::parse::parse_direct },
        { attr::dir::DATALENGTH, res.type_specific.dir.dir_data_length, attr::parse::parse_off_t_as_u64 },
    ],
    res.returned.0.fileattr != 0 => [
        { attr::file::LINKCOUNT, res.type_specific.file.file_link_count, attr::parse::parse_direct },
        { attr::file::TOTALSIZE, res.type_specific.file.total_size, attr::parse::parse_off_t_as_u64 },
        { attr::file::ALLOCSIZE, res.type_specific.file.file_alloc_size, attr::parse::parse_off_t_as_u64 },
        { attr::file::IOBLOCKSIZE, res.type_specific.file.file_io_block_size, attr::parse::parse_direct },
        { attr::file::CLUMPSIZE, res.type_specific.file.clump_size, attr::parse::parse_direct },
        { attr::file::DEVTYPE, res.type_specific.file.dev_type, attr::parse::parse_direct },
        { attr::file::FILETYPE, res.type_specific.file.file_type, attr::parse::parse_discard::<u32> },
        { attr::file::FORKCOUNT, res.type_specific.file.fork_count, attr::parse::parse_direct },
        { attr::file::FORKLIST, res.type_specific.file.fork_list, attr::parse::parse_attrref },
        { attr::file::DATALENGTH, res.type_specific.file.file_data_length, attr::parse::parse_off_t_as_u64 },
        { attr::file::DATAALLOCSIZE, res.type_specific.file.data_alloc_size, attr::parse::parse_off_t_as_u64 },
        { attr::file::DATAEXTENTS, res.type_specific.file.data_extents, attr::parse::parse_todo },
        { attr::file::RSRCLENGTH, res.type_specific.file.resource_length, attr::parse::parse_off_t_as_u64 },
        { attr::file::RSRCALLOCSIZE, res.type_specific.file.resource_alloc_size, attr::parse::parse_off_t_as_u64 },
        { attr::file::RSRCEXTENTS, res.type_specific.file.resource_extents, attr::parse::parse_todo },
    ],
    res.returned.0.forkattr != 0 => [
        { attr::cmn_ext::RELPATH, res.rel_path, attr::parse::parse_attrref_cstr },
        { attr::cmn_ext::PRIVATESIZE, res.private_size, attr::parse::parse_off_t_as_u64 },
        { attr::cmn_ext::LINKID, res.link_id, attr::parse::parse_direct },
        { attr::cmn_ext::NOFIRMLINKPATH, res.no_firmlink_path, attr::parse::parse_attrref_cstr },
        { attr::cmn_ext::REALDEVID, res.real_dev_id, attr::parse::parse_direct },
        { attr::cmn_ext::REALFSID, res.real_fsid, attr::parse::parse_direct },
        { attr::cmn_ext::CLONEID, res.clone_id, attr::parse::parse_direct },
        { attr::cmn_ext::EXT_FLAGS, res.ext_flags, attr::parse::parse_direct },
        { attr::cmn_ext::RECURSIVE_GENCOUNT, res.recursive_gencount, attr::parse::parse_direct },
        { attr::cmn_ext::ATTRIBUTION_TAG, res.attribution_tag, attr::parse::parse_direct },
        { attr::cmn_ext::CLONE_REFCNT, res.clone_refcnt, attr::parse::parse_direct },
    ],
);

impl<'a> Metadata<'a> {
    // Common attribute accessors

    /// A `uint32_t` that contains an error code for this entry.
    ///
    /// If non-zero, indicates an error occurred while processing this specific directory entry.
    /// Used by `getattrlistbulk` to report per-entry errors.
    #[must_use]
    pub fn cmn_error(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn::ERROR)
            .then(|| unsafe { self.error.assume_init() })
    }

    /// An attrreference structure containing the name of the file system object as UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than `NAME_MAX` + 1 characters,
    /// which is `NAME_MAX` * 3 + 1 bytes (as one UTF-8-encoded character may take up
    /// to three bytes).
    #[must_use]
    pub fn name(&self) -> Option<&'a CStr> {
        self.returned
            .contains(attr::cmn::NAME)
            .then(|| unsafe { self.cmn_name.assume_init() })
    }

    /// A `dev_t` containing the device number of the device on which this file system object's volume is mounted.
    ///
    /// Equivalent to the `st_dev` field of the stat structure returned by stat(2).
    #[must_use]
    pub fn dev_id(&self) -> Option<libc::dev_t> {
        self.returned
            .contains(attr::cmn::DEVID)
            .then(|| unsafe { self.dev_id.assume_init() })
    }

    /// An `fsid_t` structure containing the file system identifier for the volume on which the file system object resides.
    ///
    /// Equivalent to the `f_fsid` field of the statfs structure returned by
    /// statfs(2).
    #[must_use]
    pub fn fs_id(&self) -> Option<crate::sys::fsid_t> {
        self.returned
            .contains(attr::cmn::FSID)
            .then(|| unsafe { self.fs_id.assume_init() })
    }

    /// An `fsobj_type_t` that identifies the type of file system object.
    ///
    /// The values are taken from enum vtype in ⟨sys/vnode.h⟩.
    #[must_use]
    pub fn obj_type(&self) -> Option<sys::FileObjectType> {
        self.returned
            .contains(attr::cmn::OBJTYPE)
            .then(|| unsafe { self.obj_type.assume_init() })
    }

    /// An `fsobj_tag_t` that identifies the type of file system containing the object.
    ///
    /// The values are taken from enum vtagtype in ⟨sys/vnode.h⟩.
    #[must_use]
    pub fn obj_tag(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn::OBJTAG)
            .then(|| unsafe { self.obj_tag.assume_init() })
    }

    /// An `fsobj_id_t` structure that uniquely identifies the file system object within a mounted volume for the duration of its mount; this identifier is not guaranteed to be persistent for the volume and may change every time the volume is mounted.
    #[must_use]
    pub fn obj_id(&self) -> Option<crate::sys::fsobj_id_t> {
        self.returned
            .contains(attr::cmn::OBJID)
            .then(|| unsafe { self.obj_id.assume_init() })
    }

    /// An `fsobj_id_t` structure that uniquely and persistently identifies the file system object within its volume; persistence implies that this attribute is unaffected by mount/unmount operations on the volume.
    #[must_use]
    pub fn obj_permanent_id(&self) -> Option<crate::sys::fsobj_id_t> {
        self.returned
            .contains(attr::cmn::OBJPERMANENTID)
            .then(|| unsafe { self.obj_permanent_id.assume_init() })
    }

    /// An `fsobj_id_t` structure that uniquely identifies the parent directory of the file system object within a mounted volume, for the duration of the volume mount; this identifier is not guaranteed to be persistent for the volume and may change every time the volume is mounted.
    #[must_use]
    pub fn parent_obj_id(&self) -> Option<crate::sys::fsobj_id_t> {
        self.returned
            .contains(attr::cmn::PAROBJID)
            .then(|| unsafe { self.parent_obj_id.assume_init() })
    }

    /// A `text_encoding_t` containing a text encoding hint for the file system object's name.
    ///
    /// It is included to facilitate the lossless round trip conversion of names
    /// between Unicode and traditional Mac OS script encodings. File systems that
    /// do not have an appropriate text encoding value should return
    /// kTextEncodingMacUnicode.
    #[must_use]
    pub fn script(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn::SCRIPT)
            .then(|| unsafe { self.script.assume_init() })
    }

    /// A timespec structure containing the time that the file system object was created.
    #[must_use]
    pub fn creation_time(&self) -> Option<FileTime> {
        self.returned
            .contains(attr::cmn::CRTIME)
            .then(|| unsafe { self.creation_time.assume_init() })
    }

    /// A timespec structure containing the time that the file system object was last modified.
    ///
    /// Equivalent to the `st_mtimespec` field of the stat structure returned by
    /// stat(2).
    #[must_use]
    pub fn modification_time(&self) -> Option<FileTime> {
        self.returned
            .contains(attr::cmn::MODTIME)
            .then(|| unsafe { self.modification_time.assume_init() })
    }

    /// A timespec structure containing the time that the file system object's attributes were last modified.
    ///
    /// Equivalent to the `st_ctimespec` field of the stat structure returned by
    /// stat(2).
    #[must_use]
    pub fn change_time(&self) -> Option<FileTime> {
        self.returned
            .contains(attr::cmn::CHGTIME)
            .then(|| unsafe { self.change_time.assume_init() })
    }

    /// A timespec structure containing the time that the file system object was last accessed.
    ///
    /// Equivalent to the `st_atimespec` field of the stat structure returned by
    /// stat(2).
    #[must_use]
    pub fn access_time(&self) -> Option<FileTime> {
        self.returned
            .contains(attr::cmn::ACCTIME)
            .then(|| unsafe { self.access_time.assume_init() })
    }

    /// A timespec structure containing the time that the file system object was last backed up.
    ///
    /// This value is for use by backup utilities. The file system stores but does
    /// not interpret the value.
    #[must_use]
    pub fn backup_time(&self) -> Option<FileTime> {
        self.returned
            .contains(attr::cmn::BKUPTIME)
            .then(|| unsafe { self.backup_time.assume_init() })
    }

    /// 32 bytes of data for use by the Finder.
    ///
    /// Equivalent to the concatenation of a `FileInfo` structure and an
    /// `ExtendedFileInfo` structure (or, for directories, a `FolderInfo` structure and
    /// an `ExtendedFolderInfo` structure).
    #[must_use]
    pub fn finder_info(&self) -> Option<[u8; 32]> {
        self.returned
            .contains(attr::cmn::FNDRINFO)
            .then(|| unsafe { self.finder_info.assume_init() })
    }

    /// A `uid_t` containing the owner of the file system object.
    ///
    /// Equivalent to the `st_uid` field of the stat structure returned by stat(2).
    #[must_use]
    pub fn owner_id(&self) -> Option<libc::uid_t> {
        self.returned
            .contains(attr::cmn::OWNERID)
            .then(|| unsafe { self.owner_id.assume_init() })
    }

    /// A `gid_t` containing the group of the file system object.
    ///
    /// Equivalent to the `st_gid` field of the stat structure returned by stat(2).
    #[must_use]
    pub fn group_id(&self) -> Option<libc::gid_t> {
        self.returned
            .contains(attr::cmn::GRPID)
            .then(|| unsafe { self.group_id.assume_init() })
    }

    /// A `u_int32_t` containing the access permissions of the file system object.
    ///
    /// Equivalent to the `st_mode` field of the stat structure returned by stat(2).
    /// Only the permission bits of `st_mode` are valid; other bits should be ignored,
    /// e.g., by masking with ~`S_IFMT`.
    #[doc(alias = "permissions")]
    #[must_use]
    pub fn access_mask(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn::ACCESSMASK)
            .then(|| unsafe { self.access_mask.assume_init() })
    }

    /// A `u_int32_t` containing file flags.
    ///
    /// Equivalent to the `st_flags` field of the stat structure returned by stat(2).
    /// For more information about these flags, see chflags(2).
    #[must_use]
    pub fn flags(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn::FLAGS)
            .then(|| unsafe { self.flags.assume_init() })
    }

    /// A `u_int32_t` containing a non zero monotonically increasing generation count for this file system object.
    ///
    /// The generation count tracks the number of times the data in a file system
    /// object has been modified. No meaning can be implied from its value. The
    /// value of the generation count for a file system object can be compared
    /// against a previous value of the same file system object for equality; i.e.
    /// an unchanged generation count indicates identical data. Requesting this
    /// attribute requires the `FSOPT_ATTR_CMN_EXTENDED` option flag.
    #[must_use]
    pub fn generation_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn::GEN_COUNT)
            .then(|| unsafe { self.generation_count.assume_init() })
    }

    /// A `u_int32_t` containing the document id.
    ///
    /// The document id is a value assigned by the kernel to a document (which can
    /// be a file or directory) and is used to track the data regardless of where it
    /// gets moved. The document id survives safe saves; i.e it is sticky to the
    /// path it was assigned to. Requesting this attribute requires the
    /// `FSOPT_ATTR_CMN_EXTENDED` option flag.
    #[must_use]
    pub fn document_id(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn::DOCUMENT_ID)
            .then(|| unsafe { self.document_id.assume_init() })
    }

    /// A `u_int32_t` containing the effective permissions of the current user (the calling process's effective UID) for this file system object.
    ///
    /// You can test for read, write, and execute permission using `R_OK`, `W_OK`, and
    /// `X_OK`, respectively. See access(2) for more details.
    #[must_use]
    pub fn user_access(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn::USERACCESS)
            .then(|| unsafe { self.user_access.assume_init() })
    }

    /// Returns the extended security information for the object, if available.
    #[must_use]
    pub fn extended_security(&self) -> Option<&'a [u8]> {
        self.returned
            .contains(attr::cmn::EXTENDED_SECURITY)
            .then(|| unsafe { self.extended_security.assume_init() })
    }

    /// A `guid_t` of the owner of the file system object.
    ///
    /// Analoguous to `ATTR_CMN_OWNERID`.
    #[must_use]
    pub fn cmn_uuid(&self) -> Option<libc::uuid_t> {
        self.returned
            .contains(attr::cmn::UUID)
            .then(|| unsafe { self.cmn_uuid.assume_init() })
    }

    /// A `guid_t` of the group to which the file system object belongs.
    ///
    /// Analoguous to `ATTR_CMN_GRPID`.
    #[must_use]
    pub fn group_uuid(&self) -> Option<libc::uuid_t> {
        self.returned
            .contains(attr::cmn::GRPUUID)
            .then(|| unsafe { self.group_uuid.assume_init() })
    }

    /// A `u_int64_t` that uniquely identifies the file system object within its mounted volume.
    ///
    /// Equivalent to `st_ino` field of the stat structure returned by stat(2).
    #[must_use]
    pub fn file_id(&self) -> Option<u64> {
        self.returned
            .contains(attr::cmn::FILEID)
            .then(|| unsafe { self.file_id.assume_init() })
    }

    /// A `u_int64_t` that identifies the parent directory of the file system object.
    #[must_use]
    pub fn parent_id(&self) -> Option<u64> {
        self.returned
            .contains(attr::cmn::PARENTID)
            .then(|| unsafe { self.parent_id.assume_init() })
    }

    /// An attrreference structure containing the full path (resolving all symlinks) to the file system object as a UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than `PATH_MAX`. Inconsistent
    /// behavior may be observed when this attribute is requested on hard-linked
    /// items, particularly when the file system does not support
    #[must_use]
    pub fn full_path(&self) -> Option<&'a CStr> {
        self.returned
            .contains(attr::cmn::FULLPATH)
            .then(|| unsafe { self.full_path.assume_init() })
    }

    /// A timespec that contains the time that the file system object was created or renamed into its containing directory.
    ///
    /// Note that inconsistent behavior may be observed when this attribute is
    /// requested on hard-linked items.
    #[must_use]
    pub fn added_time(&self) -> Option<FileTime> {
        self.returned
            .contains(attr::cmn::ADDEDTIME)
            .then(|| unsafe { self.added_time.assume_init() })
    }

    // Common Extended attribute accessors

    /// An attrreference structure containing the mount-relative path of the file system object as a UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than `PATH_MAX`. Inconsistent
    /// behavior may be observed when this attribute is requested on hard- linked
    /// items, particularly when the file system does not support `ATTR_CMN_PARENTID`
    /// natively. Callers should be aware of this when requesting the relative path
    /// of a hard-linked item.
    #[must_use]
    pub fn rel_path(&self) -> Option<&'a CStr> {
        self.returned
            .contains(attr::cmn_ext::RELPATH)
            .then(|| unsafe { self.rel_path.assume_init() })
    }

    /// An `off_t` containing the number of bytes that are not trapped inside a clone or snapshot, and which would be freed immediately if the file were deleted.
    #[must_use]
    pub fn private_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::cmn_ext::PRIVATESIZE)
            .then(|| unsafe { self.private_size.assume_init() })
    }

    /// A `u_int64_t` that uniquely identifies the file system object within a mounted volume for the duration of its mount.
    #[must_use]
    pub fn link_id(&self) -> Option<u64> {
        self.returned
            .contains(attr::cmn_ext::LINKID)
            .then(|| unsafe { self.link_id.assume_init() })
    }

    /// An attrreference structure containing a path that does not have firmlinks of the file system object as a UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than `PATH_MAX`. Inconsistent
    /// behavior may be observed when this attribute is requested on hard-linked
    /// items, particularly when the file system does not support
    #[must_use]
    pub fn no_firmlink_path(&self) -> Option<&'a CStr> {
        self.returned
            .contains(attr::cmn_ext::NOFIRMLINKPATH)
            .then(|| unsafe { self.no_firmlink_path.assume_init() })
    }

    /// A `dev_t` containing the real device number of the device on which this file system object's volume is mounted.
    ///
    /// Equivalent to the `st_dev` field of the stat structure returned by stat(2).
    #[must_use]
    pub fn real_dev_id(&self) -> Option<libc::dev_t> {
        self.returned
            .contains(attr::cmn_ext::REALDEVID)
            .then(|| unsafe { self.real_dev_id.assume_init() })
    }

    /// An `fsid_t` structure containing the real file system identifier for the volume on which the file system object resides.
    ///
    /// Equivalent to the `f_fsid` field of the statfs structure returned by
    /// statfs(2).
    #[must_use]
    pub fn real_fsid(&self) -> Option<crate::sys::fsid_t> {
        self.returned
            .contains(attr::cmn_ext::REALFSID)
            .then(|| unsafe { self.real_fsid.assume_init() })
    }

    /// A `u_int64_t` that uniquely identifies the data stream associated with the file system object.
    ///
    /// Useful for finding which files are pure clones of each other (as they will
    /// have the same clone-id).
    #[must_use]
    pub fn clone_id(&self) -> Option<u64> {
        self.returned
            .contains(attr::cmn_ext::CLONEID)
            .then(|| unsafe { self.clone_id.assume_init() })
    }

    /// A `u_int64_t` that contains additional flags with information about the file.
    ///
    /// The flags are:
    #[must_use]
    pub fn ext_flags(&self) -> Option<crate::sys::ExtFlags> {
        self.returned
            .contains(attr::cmn_ext::EXT_FLAGS)
            .then(|| unsafe { self.ext_flags.assume_init() })
    }

    /// A `u_int64_t` that represents the recursive generation count of a directory that has been marked as maintain-dir-stats in an apfs file system.
    ///
    /// This gencount is updated any time any child is modified (as part of the
    /// contract that a maintain- dir-stats directory manages). If the directory is
    /// not marked maintain-dir- stats, a zero is returned.
    #[must_use]
    pub fn recursive_gencount(&self) -> Option<u64> {
        self.returned
            .contains(attr::cmn_ext::RECURSIVE_GENCOUNT)
            .then(|| unsafe { self.recursive_gencount.assume_init() })
    }

    /// An optional `u_int64_t` id that represents the bundle id (owner) assoicated with the file (zero means the file isn't attributed yet)
    #[must_use]
    pub fn attribution_tag(&self) -> Option<u64> {
        self.returned
            .contains(attr::cmn_ext::ATTRIBUTION_TAG)
            .then(|| unsafe { self.attribution_tag.assume_init() })
    }

    /// A `u_int32_t` that represents the number of full clones (each shares all of its blocks with this file).
    #[must_use]
    pub fn clone_refcnt(&self) -> Option<u32> {
        self.returned
            .contains(attr::cmn_ext::CLONE_REFCNT)
            .then(|| unsafe { self.clone_refcnt.assume_init() })
    }

    // File attribute accessors

    /// A `u_int32_t` containing the number of hard links to this file.
    ///
    /// Equivalent to the `st_nlink` field of the stat structure returned by stat(2).
    #[must_use]
    pub fn file_link_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::file::LINKCOUNT)
            .then(|| unsafe { self.type_specific.file.file_link_count.assume_init() })
    }

    /// An `off_t` containing the total number of bytes in all forks of the file (the logical size).
    #[must_use]
    pub fn total_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::file::TOTALSIZE)
            .then(|| unsafe { self.type_specific.file.total_size.assume_init() })
    }

    /// An `off_t` containing a count of the bytes on disk used by all of the file's forks (the physical size).
    #[must_use]
    pub fn file_alloc_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::file::ALLOCSIZE)
            .then(|| unsafe { self.type_specific.file.file_alloc_size.assume_init() })
    }

    /// A `u_int32_t` containing the optimal block size when reading or writing this file's data.
    #[must_use]
    pub fn file_io_block_size(&self) -> Option<u32> {
        self.returned
            .contains(attr::file::IOBLOCKSIZE)
            .then(|| unsafe { self.type_specific.file.file_io_block_size.assume_init() })
    }

    /// A `u_int32_t` containing the allocation clump size for this file, in bytes.
    ///
    /// As the file is extended, the file system will attempt to allocate this much
    /// space each time in order to reduce fragmentation. This value applies to the
    /// data fork.
    #[must_use]
    pub fn clump_size(&self) -> Option<u32> {
        self.returned
            .contains(attr::file::CLUMPSIZE)
            .then(|| unsafe { self.type_specific.file.clump_size.assume_init() })
    }

    /// A `u_int32_t` containing the device type for a special device file.
    ///
    /// Equivalent to the `st_rdev` field of the stat structure returned by stat(2).
    #[must_use]
    pub fn dev_type(&self) -> Option<u32> {
        self.returned
            .contains(attr::file::DEVTYPE)
            .then(|| unsafe { self.type_specific.file.dev_type.assume_init() })
    }

    /// A `u_int32_t` containing the number of forks in the file.
    ///
    /// No built-in file systems on Mac OS X currently support forks other than the
    /// data and resource fork.
    #[must_use]
    pub fn fork_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::file::FORKCOUNT)
            .then(|| unsafe { self.type_specific.file.fork_count.assume_init() })
    }

    /// An attrreference structure containing a list of named forks of the file.
    ///
    /// No built-in file systems on Mac OS X currently support forks other than the
    /// data and resource fork. Because of this, the structure of this attribute's
    /// value is not yet defined.
    #[must_use]
    pub fn fork_list(&self) -> Option<&'a [u8]> {
        self.returned
            .contains(attr::file::FORKLIST)
            .then(|| unsafe { self.type_specific.file.fork_list.assume_init() })
    }

    /// An `off_t` containing the length of the data fork in bytes (the logical size).
    #[must_use]
    pub fn file_data_length(&self) -> Option<u64> {
        self.returned
            .contains(attr::file::DATALENGTH)
            .then(|| unsafe { self.type_specific.file.file_data_length.assume_init() })
    }

    /// An `off_t` containing a count of the bytes on disk used by the data fork (the physical size).
    #[must_use]
    pub fn data_alloc_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::file::DATAALLOCSIZE)
            .then(|| unsafe { self.type_specific.file.data_alloc_size.assume_init() })
    }

    /// An `off_t` containing the length of the resource fork in bytes (the logical size).
    #[must_use]
    pub fn resource_length(&self) -> Option<u64> {
        self.returned
            .contains(attr::file::RSRCLENGTH)
            .then(|| unsafe { self.type_specific.file.resource_length.assume_init() })
    }

    /// An `off_t` containing a count of the bytes on disk used by the resource fork (the physical size).
    #[must_use]
    pub fn resource_alloc_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::file::RSRCALLOCSIZE)
            .then(|| unsafe { self.type_specific.file.resource_alloc_size.assume_init() })
    }

    // Directory attribute accessors

    /// A `u_int32_t` containing the number of hard links to the directory; this does not include the historical "." and ".." entries. For file systems that do not support hard links to directories, this value will be 1.
    #[must_use]
    pub fn dir_link_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::dir::LINKCOUNT)
            .then(|| unsafe { self.type_specific.dir.dir_link_count.assume_init() })
    }

    /// A `u_int32_t` containing the number of file system objects in the directory, not including any synthetic items.
    ///
    /// The historical "." and ".." entries are also excluded from this count.
    #[must_use]
    pub fn entry_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::dir::ENTRYCOUNT)
            .then(|| unsafe { self.type_specific.dir.entry_count.assume_init() })
    }

    /// A `u_int32_t` containing flags describing what's mounted on the directory.
    ///
    /// Currently the only flag defined is `DIR_MNTSTATUS_MNTPOINT`, which indicates
    /// that there is a file system mounted on this directory.
    #[must_use]
    pub fn mount_status(&self) -> Option<u32> {
        self.returned
            .contains(attr::dir::MOUNTSTATUS)
            .then(|| unsafe { self.type_specific.dir.mount_status.assume_init() })
    }

    /// An `off_t` containing the number of bytes on disk used by the directory (the physical size).
    #[must_use]
    pub fn dir_alloc_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::dir::ALLOCSIZE)
            .then(|| unsafe { self.type_specific.dir.dir_alloc_size.assume_init() })
    }

    /// A `u_int32_t` containing the optimal block size when reading or writing data.
    #[must_use]
    pub fn dir_io_block_size(&self) -> Option<u32> {
        self.returned
            .contains(attr::dir::IOBLOCKSIZE)
            .then(|| unsafe { self.type_specific.dir.dir_io_block_size.assume_init() })
    }

    /// An `off_t` containing the length of the directory in bytes (the logical size).
    #[must_use]
    pub fn dir_data_length(&self) -> Option<u64> {
        self.returned
            .contains(attr::dir::DATALENGTH)
            .then(|| unsafe { self.type_specific.dir.dir_data_length.assume_init() })
    }

    // Volume attribute accessors

    /// A `u_int32_t` containing the file system type.
    ///
    /// Equivalent to the `f_type` field of the statfs structure returned by
    /// statfs(2). Generally not a useful value.
    #[must_use]
    pub fn fs_type(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::FSTYPE)
            .then(|| unsafe { self.type_specific.vol.fs_type.assume_init() })
    }

    /// A `u_int32_t` containing the volume signature word.
    ///
    /// This value is unique within a given file system type and lets you
    /// distinguish between different volume formats handled by the same file
    /// system.
    #[must_use]
    pub fn vol_signature(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::SIGNATURE)
            .then(|| unsafe { self.type_specific.vol.signature.assume_init() })
    }

    /// An `off_t` containing the total size of the volume in bytes.
    #[must_use]
    pub fn vol_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::SIZE)
            .then(|| unsafe { self.type_specific.vol.size.assume_init() })
    }

    /// An `off_t` containing the free space on the volume in bytes.
    #[must_use]
    pub fn vol_space_free(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::SPACEFREE)
            .then(|| unsafe { self.type_specific.vol.space_free.assume_init() })
    }

    /// An `off_t` containing the space, in bytes, on the volume available to non-privileged processes.
    ///
    /// This is the free space minus the amount of space reserved by the system to
    /// prevent critical disk exhaustion errors. Non- privileged programs, like a
    /// disk management tool, should use this value to display the space available
    /// to the user.
    #[must_use]
    pub fn vol_space_available(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::SPACEAVAIL)
            .then(|| unsafe { self.type_specific.vol.space_available.assume_init() })
    }

    /// An `off_t` containing the total space used on the volume in bytes.
    ///
    /// On space sharing volumes, this value may not be identical to the difference
    /// between the volume's size and its free space.
    #[must_use]
    pub fn vol_space_used(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::SPACEUSED)
            .then(|| unsafe { self.type_specific.vol.space_used.assume_init() })
    }

    /// An `off_t` containing the minimum allocation size on the volume in bytes.
    ///
    /// If you create a file containing one byte, it will consume this much space.
    #[must_use]
    pub fn vol_min_allocation(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::MINALLOCATION)
            .then(|| unsafe { self.type_specific.vol.min_allocation.assume_init() })
    }

    /// An `off_t` containing the allocation clump size on the volume, in bytes.
    ///
    /// As a file is extended, the file system will attempt to allocate this much
    /// space each time in order to reduce fragmentation.
    #[must_use]
    pub fn vol_allocation_clump(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::ALLOCATIONCLUMP)
            .then(|| unsafe { self.type_specific.vol.allocation_clump.assume_init() })
    }

    /// A `u_int32_t` containing the optimal block size when reading or writing data.
    ///
    /// Equivalent to the `f_iosize` field of the statfs structure returned by
    /// statfs(2).
    #[must_use]
    pub fn vol_io_block_size(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::IOBLOCKSIZE)
            .then(|| unsafe { self.type_specific.vol.vol_io_block_size.assume_init() })
    }

    /// A `u_int32_t` containing the number of file system objects on the volume.
    #[must_use]
    pub fn vol_obj_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::OBJCOUNT)
            .then(|| unsafe { self.type_specific.vol.obj_count.assume_init() })
    }

    /// A `u_int32_t` containing the number of files on the volume.
    #[must_use]
    pub fn vol_file_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::FILECOUNT)
            .then(|| unsafe { self.type_specific.vol.file_count.assume_init() })
    }

    /// A `u_int32_t` containing the number of directories on the volume.
    #[must_use]
    pub fn vol_dir_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::DIRCOUNT)
            .then(|| unsafe { self.type_specific.vol.dir_count.assume_init() })
    }

    /// A `u_int32_t` containing the maximum number of file system objects that can be stored on the volume.
    #[must_use]
    pub fn vol_max_obj_count(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::MAXOBJCOUNT)
            .then(|| unsafe { self.type_specific.vol.max_obj_count.assume_init() })
    }

    /// An attrreference structure containing the path to the volume's mount point as a UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than MAXPATHLEN. Equivalent to
    /// the `f_mntonname` field of the statfs structure returned by statfs(2).
    #[must_use]
    pub fn vol_mount_point(&self) -> Option<&'a CStr> {
        self.returned
            .contains(attr::vol::MOUNTPOINT)
            .then(|| unsafe { self.type_specific.vol.mount_point.assume_init() })
    }

    /// An attrreference structure containing the name of the volume as a UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than `NAME_MAX` + 1.
    #[must_use]
    pub fn vol_name(&self) -> Option<&'a CStr> {
        self.returned
            .contains(attr::vol::NAME)
            .then(|| unsafe { self.type_specific.vol.vol_name.assume_init() })
    }

    /// A `u_int32_t` containing the volume mount flags.
    ///
    /// This is a copy of the value passed to the flags parameter of mount(2) when
    /// the volume was mounted. Equivalent to the `f_flags` field of the statfs
    /// structure returned by statfs(2).
    #[must_use]
    pub fn vol_mount_flags(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::MOUNTFLAGS)
            .then(|| unsafe { self.type_specific.vol.mount_flags.assume_init() })
    }

    /// An attrreference structure that returns the same value as the `f_mntfromname` field of the statfs structure returned by statfs(2).
    ///
    /// For local volumes this is the path to the device on which the volume is
    /// mounted as a UTF-8 encoded, null terminated C string. For network volumes,
    /// this is a unique string that identifies the mount. The attribute data length
    /// will not be greater than MAXPATHLEN.
    #[must_use]
    pub fn vol_mounted_device(&self) -> Option<&'a CStr> {
        self.returned
            .contains(attr::vol::MOUNTEDDEVICE)
            .then(|| unsafe { self.type_specific.vol.mounted_device.assume_init() })
    }

    /// An unsigned long long containing a bitmap of the text encodings used on this volume.
    ///
    /// For more information about this, see the discussion of encodingsBitmap in
    /// DTS Technote 1150 "HFS Plus Volume Format".
    #[must_use]
    pub fn vol_encodings_used(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::ENCODINGSUSED)
            .then(|| unsafe { self.type_specific.vol.encodings_used.assume_init() })
    }

    /// A `uuid_t` containing the file system UUID.
    ///
    /// Typically this will be a version 5 UUID.
    #[must_use]
    pub fn vol_uuid(&self) -> Option<libc::uuid_t> {
        self.returned
            .contains(attr::vol::UUID)
            .then(|| unsafe { self.type_specific.vol.vol_uuid.assume_init() })
    }

    /// A `u_int32_t` containing the volume extended mount flags.
    ///
    /// Equivalent to the `f_flags_ext` field of the statfs structure returned by
    /// statfs(2).
    #[must_use]
    pub fn vol_mount_ext_flags(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::MOUNTEXTFLAGS)
            .then(|| unsafe { self.type_specific.vol.mount_ext_flags.assume_init() })
    }

    /// An `off_t` containing the maximum size of the volume in bytes.
    #[must_use]
    pub fn vol_quota_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::QUOTA_SIZE)
            .then(|| unsafe { self.type_specific.vol.quota_size.assume_init() })
    }

    /// An `off_t` containing the minimum size of the volume in bytes.
    #[must_use]
    pub fn vol_reserved_size(&self) -> Option<u64> {
        self.returned
            .contains(attr::vol::RESERVED_SIZE)
            .then(|| unsafe { self.type_specific.vol.reserved_size.assume_init() })
    }

    /// An attrreference structure containing the file system type name as a UTF-8 encoded, null terminated C string.
    ///
    /// The attribute data length will not be greater than MFSTYPENAMELEN.
    #[must_use]
    pub fn fs_type_name(&self) -> Option<&'a CStr> {
        self.returned
            .contains(attr::vol::FSTYPENAME)
            .then(|| unsafe { self.type_specific.vol.fs_type_name.assume_init() })
    }

    /// A `u_int32_t` containing the file system sub- type.
    ///
    /// Equivalent to the `f_fssubtype` field of the statfs structure returned by
    /// statfs(2).
    #[must_use]
    pub fn fs_subtype(&self) -> Option<u32> {
        self.returned
            .contains(attr::vol::FSSUBTYPE)
            .then(|| unsafe { self.type_specific.vol.fs_subtype.assume_init() })
    }

    /// A `uid_t` containing the user that mounted the filesystem.
    ///
    /// Equivalent to the `f_owner` field of the statfs structure returned by
    /// statfs(2).
    #[must_use]
    pub fn vol_owner(&self) -> Option<libc::uid_t> {
        self.returned
            .contains(attr::vol::OWNER)
            .then(|| unsafe { self.type_specific.vol.owner.assume_init() })
    }
}
