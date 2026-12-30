---
parent: high-level-design
prefix: CAT
---

# Attribute Catalogue

## Context and Design Philosophy

The attribute catalogue is the single description of every attribute the library supports.
Request masks, buffer layouts, accessors, `Debug` output, and the methods that set attributes are all generated from it, so a mistake here becomes a wrong value everywhere.
For that reason each fact is stated once, and the facts are tested against the running kernel.

The catalogue describes attributes.
It does not know how a buffer is laid out as a whole, make system calls, or define the macro callers use.

## Facts recorded for each attribute

| Fact | Meaning |
|------|---------|
| Name | The Rust name, used for the accessor and in the caller's selection |
| Section | Common, directory, file, extended, or volume; decides which request field holds the bit |
| Constant | The system's `ATTR_*` constant, giving the bit within that field |
| Position | Where the kernel places the attribute within its section |
| Value type | What the attribute holds; decides both what occupies its slot and what its accessor returns |
| Variable-length data bound | How many bytes to reserve for the data an attribute reference points to |
| Bytes accessor | Strings only; the name of the accessor that returns the string's bytes, which is the attribute's name followed by `_bytes` |
| Access | Read-only, or readable and settable |
| Availability | Whether bulk reads and volume selections may request it |
| Documentation | What the attribute means, as Rust doc comments on its row |
| Deprecation | Optional; a note saying why the attribute is deprecated and what to use instead |

An attribute's position is its row's position in the table; there is no separate number to keep in step.

## The table

Rows are in kernel order.
Unless the notes say otherwise, an attribute is read-only, available in bulk reads, and, for common attributes, available to volume selections.

### Common

| Name | Constant | Value type | Notes |
|------|----------|-------------|-------|
| `name` | `ATTR_CMN_NAME` | `CStr` | Not for volumes |
| `device_id` | `ATTR_CMN_DEVID` | `i32` | |
| `file_system_id` | `ATTR_CMN_FSID` | `FileSystemId` | |
| `object_type` | `ATTR_CMN_OBJTYPE` | `ObjectType` | Not for volumes |
| `object_tag` | `ATTR_CMN_OBJTAG` | `u32` | |
| `created_time` | `ATTR_CMN_CRTIME` | `Timespec` | Settable |
| `modified_time` | `ATTR_CMN_MODTIME` | `Timespec` | Settable |
| `changed_time` | `ATTR_CMN_CHGTIME` | `Timespec` | Settable, but ignored by the kernel; not for volumes |
| `accessed_time` | `ATTR_CMN_ACCTIME` | `Timespec` | Settable |
| `backed_up_time` | `ATTR_CMN_BKUPTIME` | `Timespec` | Settable |
| `finder_info` | `ATTR_CMN_FNDRINFO` | `[u8; 32]` | Settable; not for volumes |
| `owner_id` | `ATTR_CMN_OWNERID` | `u32` | Settable |
| `group_id` | `ATTR_CMN_GRPID` | `u32` | Settable |
| `access_mask` | `ATTR_CMN_ACCESSMASK` | `AccessMask` | Settable |
| `flags` | `ATTR_CMN_FLAGS` | `FileFlags` | Settable |
| `generation_count` | `ATTR_CMN_GEN_COUNT` | `u32` | Not for volumes |
| `document_id` | `ATTR_CMN_DOCUMENT_ID` | `u32` | Not for volumes |
| `user_access` | `ATTR_CMN_USERACCESS` | `UserAccess` | |
| `access_control_list` | `ATTR_CMN_EXTENDED_SECURITY` | `[u8]` | Not for volumes |
| `owner_uuid` | `ATTR_CMN_UUID` | `[u8; 16]` | Settable; not for volumes |
| `group_uuid` | `ATTR_CMN_GRPUUID` | `[u8; 16]` | Settable; not for volumes |
| `file_id` | `ATTR_CMN_FILEID` | `u64` | Not for volumes |
| `parent_id` | `ATTR_CMN_PARENTID` | `u64` | Not for volumes |
| `full_path` | `ATTR_CMN_FULLPATH` | `CStr` | Not in bulk; not for volumes |
| `added_time` | `ATTR_CMN_ADDEDTIME` | `Timespec` | Settable; not for volumes |
| `data_protection_class` | `ATTR_CMN_DATA_PROTECT_FLAGS` | `u32` | Settable; not for volumes |

`ATTR_CMN_RETURNED_ATTRS` and `ATTR_CMN_ERROR` are record header fields and are excluded from the table of selectable attributes.

### Directory

| Name | Constant | Value type |
|------|----------|-------------|
| `link_count` | `ATTR_DIR_LINKCOUNT` | `u32` |
| `entry_count` | `ATTR_DIR_ENTRYCOUNT` | `u32` |
| `mount_status` | `ATTR_DIR_MOUNTSTATUS` | `MountStatus` |
| `allocated_size` | `ATTR_DIR_ALLOCSIZE` | `i64` |
| `io_block_size` | `ATTR_DIR_IOBLOCKSIZE` | `u32` |
| `data_length` | `ATTR_DIR_DATALENGTH` | `i64` |

### File

| Name | Constant | Value type |
|------|----------|-------------|
| `link_count` | `ATTR_FILE_LINKCOUNT` | `u32` |
| `total_size` | `ATTR_FILE_TOTALSIZE` | `i64` |
| `allocated_size` | `ATTR_FILE_ALLOCSIZE` | `i64` |
| `io_block_size` | `ATTR_FILE_IOBLOCKSIZE` | `u32` |
| `device_type` | `ATTR_FILE_DEVTYPE` | `u32` |
| `data_length` | `ATTR_FILE_DATALENGTH` | `i64` |
| `data_allocated_size` | `ATTR_FILE_DATAALLOCSIZE` | `i64` |

### Extended

| Name | Constant | Value type | Notes |
|------|----------|-------------|-------|
| `relative_path` | `ATTR_CMNEXT_RELPATH` | `CStr` | Not in bulk |
| `private_size` | `ATTR_CMNEXT_PRIVATESIZE` | `i64` | |
| `link_id` | `ATTR_CMNEXT_LINKID` | `u64` | |
| `no_firmlink_path` | `ATTR_CMNEXT_NOFIRMLINKPATH` | `CStr` | Not in bulk |
| `real_device_id` | `ATTR_CMNEXT_REALDEVID` | `i32` | |
| `real_file_system_id` | `ATTR_CMNEXT_REALFSID` | `FileSystemId` | |
| `clone_id` | `ATTR_CMNEXT_CLONEID` | `u64` | |
| `extended_flags` | `ATTR_CMNEXT_EXT_FLAGS` | `ExtendedFlags` | |
| `recursive_generation_count` | `ATTR_CMNEXT_RECURSIVE_GENCOUNT` | `u64` | |
| `attribution_tag` | `ATTR_CMNEXT_ATTRIBUTION_TAG` | `u64` | |
| `clone_reference_count` | `ATTR_CMNEXT_CLONE_REFCNT` | `u32` | |

### Volume

Volume attributes are never available in bulk reads.
This section's kernel order differs from its bit order: `space_used` follows `space_available`, and the last three rows have lower bits than some rows above them.

| Name | Constant | Value type | Notes |
|------|----------|-------------|-------|
| `file_system_type` | `ATTR_VOL_FSTYPE` | `u32` | |
| `signature` | `ATTR_VOL_SIGNATURE` | `u32` | |
| `size` | `ATTR_VOL_SIZE` | `i64` | |
| `space_free` | `ATTR_VOL_SPACEFREE` | `i64` | |
| `space_available` | `ATTR_VOL_SPACEAVAIL` | `i64` | |
| `space_used` | `ATTR_VOL_SPACEUSED` | `i64` | |
| `minimum_allocation` | `ATTR_VOL_MINALLOCATION` | `i64` | |
| `allocation_clump` | `ATTR_VOL_ALLOCATIONCLUMP` | `i64` | |
| `io_block_size` | `ATTR_VOL_IOBLOCKSIZE` | `u32` | |
| `object_count` | `ATTR_VOL_OBJCOUNT` | `u32` | |
| `file_count` | `ATTR_VOL_FILECOUNT` | `u32` | |
| `directory_count` | `ATTR_VOL_DIRCOUNT` | `u32` | |
| `maximum_object_count` | `ATTR_VOL_MAXOBJCOUNT` | `u32` | |
| `mount_point` | `ATTR_VOL_MOUNTPOINT` | `CStr` | |
| `name` | `ATTR_VOL_NAME` | `CStr` | |
| `mount_flags` | `ATTR_VOL_MOUNTFLAGS` | `MountFlags` | |
| `mounted_device` | `ATTR_VOL_MOUNTEDDEVICE` | `CStr` | |
| `capabilities` | `ATTR_VOL_CAPABILITIES` | `VolumeCapabilities` | |
| `uuid` | `ATTR_VOL_UUID` | `[u8; 16]` | |
| `extended_mount_flags` | `ATTR_VOL_MOUNTEXTFLAGS` | `ExtendedMountFlags` | |
| `quota_size` | `ATTR_VOL_QUOTA_SIZE` | `i64` | |
| `reserved_size` | `ATTR_VOL_RESERVED_SIZE` | `i64` | |
| `attributes` | `ATTR_VOL_ATTRIBUTES` | `SupportedAttributes` | |
| `file_system_type_name` | `ATTR_VOL_FSTYPENAME` | `CStr` | |
| `file_system_subtype` | `ATTR_VOL_FSSUBTYPE` | `u32` | |
| `owner` | `ATTR_VOL_OWNER` | `u32` | |

macOS requires the `ATTR_VOL_INFO` bit in every volume request, but the bit has no slot in the record and no value to read.
The catalogue therefore defines it as an internal constant rather than a row in the table, so callers never see it.

## A kernel bug excludes `name` from volume selections

A volume request that asks for `ATTR_CMN_NAME` together with an owner, group, permission, or flags attribute faults the kernel when it is made against an object that is not the volume's root: the kernel copies the object's name to a null buffer and takes a data abort.
It was observed on macOS 27.0.1 (Darwin 27.0.0, APFS) and is a defect in the system, not a limit of these calls.
The reproducer must never be run, because it panics the machine.

A volume read can target any path, and the catalogue cannot know which object a caller will read, so `name` is not available to volume selections at all.
That is stricter than the known trigger, which also needs one of the other attributes, and so is safe against partner attributes that have not been tested.
A volume selection reads the volume's own name through the volume section's `name` (`ATTR_VOL_NAME`), which is unaffected.

## Names

A name is the constant's name without its prefix, with abbreviations spelled out.
Times are named for the event they record, as `modified_time`.
The same name may appear in several sections, because a selection and an accessor both name the section.

## Documentation

Each row carries the doc comments for its attribute, written once and used wherever the attribute appears in the public API: its marker, its accessor, and its setter if it has one.
They follow Rust's API documentation conventions (RFC 1574) and tell the reader:

- what the value means, and its unit where it has one;
- the system constant it corresponds to;
- any restriction on where it can be used;
- anything surprising, including what setting it does beyond its value (§ Effects of setting).

The text is the library's own, based on `getattrlist(2)` and `setattrlist(2)` rather than copied from them.

## Deprecation

A row can be marked with Rust's `#[deprecated]` attribute and a note.
The mark travels with the row's documentation to the marker, accessor, and setter, so a caller is warned both where they select the attribute and where they use it.
Callers who do not name a deprecated attribute see no warning.

An attribute is marked when Apple deprecates it or this library intends to remove it.
It keeps working until it is removed.
No attribute in the table is currently deprecated, so nothing exercises the mark.
The first attribute to be marked comes with tests that the warning appears where this section says and nowhere else.

## Value types

Integers use the size and signedness of the C type in the system header or man page: `off_t` is `i64`, `dev_t` is `i32`, and `uid_t` and `gid_t` are `u32`.

The structures and flag types defined here are public in a `types` module, following `high-level-design` § The top level lists what callers start from.

### Constants from `libc`

Constants come from the `libc` crate wherever it has them, and the other components take them from the catalogue.
The system's functions, and the structures passed to them, are not constants, so the components that call them import them from `libc` directly.
The catalogue defines only the constants `libc` lacks, under the system's name and with the header's value:

- the attribute bits `ATTR_CMNEXT_ATTRIBUTION_TAG`, `ATTR_CMNEXT_CLONE_REFCNT`, `ATTR_VOL_FSTYPENAME`, `ATTR_VOL_FSSUBTYPE`, `ATTR_VOL_OWNER`, and `ATTR_VOL_MOUNTEXTFLAGS`;
- some of the flag bits below, including all of `ExtendedFlags`;
- the codes for `ObjectType`.

`libc` stays internal to the library (`high-level-design` § `libc` stays internal), so code generated in a caller's crate reaches constants through this library.

### Structures

Types the system defines as structures, or whose values are a set of named codes, get a library type with the same memory layout:

| Type | C type | Contents |
|------|--------|----------|
| `Timespec` | `struct timespec` | Seconds and nanoseconds, both `i64` |
| `FileSystemId` | `fsid_t` | Two `i32` |
| `ObjectType` | `fsobj_type_t` | A `u32`, with a constant for each code in `enum vtype`, under the system's name, such as `ObjectType::VDIR` |
| `AttributeReference` | `attrreference_t` | An `i32` offset from the reference itself, and a `u32` length |
| `AttributeSet` | `attribute_set_t` | One `u32` per request field; internal |
| `VolumeCapabilities` | `vol_capabilities_attr_t` | Format and interface flags the volume has, and which of them are valid |
| `SupportedAttributes` | `vol_attributes_attr_t` | Two private `AttributeSet`: supported, and natively supported |

### Times

A `Timespec` stands for the point `seconds` plus `nanoseconds` from the Unix epoch, whatever the two fields hold.
Half a second before 1970 can therefore be written as -1 second and 500,000,000 nanoseconds, or as 0 seconds and -500,000,000 nanoseconds.
The kernel reads times the same way when setting them, and APFS returns `nanoseconds` between 0 and 999,999,999.

`Timespec` converts to and from the standard library's `SystemTime`, so callers can compare a time with the current one, or set it from one, without handling times before 1970 themselves:

```rust
let age = SystemTime::now().duration_since(modified_time.into())?;
let changes = Changes::new().modified_time(SystemTime::now().into());
```

Neither conversion can fail or lose precision.
On macOS a `SystemTime` holds the same range of seconds as a `Timespec`, to the nanosecond.
A `Timespec` can pass the end of that range only when its `nanoseconds` amount to a second or more, or are negative, and its `seconds` are already at the limit, about 292 billion years from 1970.
Its seconds then stay at the limit.

Converting from a `SystemTime` always gives `nanoseconds` between 0 and 999,999,999, so that the results order correctly.
Values with `nanoseconds` outside that range still order by their fields.

### Flags

A value whose bits the system names is a `bitflags` type:

| Type | Width | Bits |
|------|-------|------|
| `FileFlags` | `u32` | `UF_*` and `SF_*` |
| `AccessMask` | `u32` | Permission, set-ID, and sticky bits of `S_I*` |
| `UserAccess` | `u32` | `R_OK`, `W_OK`, `X_OK` |
| `MountStatus` | `u32` | `DIR_MNTSTATUS_*` |
| `ExtendedFlags` | `u64` | `EF_*` |
| `MountFlags` | `u32` | `MNT_*` flags that make up `MNT_VISFLAGMASK` |
| `ExtendedMountFlags` | `u32` | `MNT_EXT_*` |
| `FormatCapabilities` | `u32` | `VOL_CAP_FMT_*` |
| `InterfaceCapabilities` | `u32` | `VOL_CAP_INT_*` |

Each flag keeps the system's full name, as in `FileFlags::UF_HIDDEN`.
Prefixes carry meaning: `UF_IMMUTABLE` and `SF_IMMUTABLE` are different flags.

Bits the library does not name are kept, both when reading and when setting, so a value read from one file and set on another is unchanged.
`Debug` gives the type's name and its flags, with unnamed bits in hexadecimal, as in `FileFlags(UF_HIDDEN | 0x40000000)`; a value with no bits set shows `0x0`.
Only constants with a single bit are named, once each: combined masks such as `UF_SETTABLE`, older aliases such as `S_IREAD`, and the file type in `S_IFMT` are left out.

The kernel includes the file type in `access_mask`: a regular file with mode 644 has the value `0o100644`.
Those bits are kept like any other unnamed bits, and the kernel ignores them when setting.
`AccessMask::ACCESSPERMS` is a constant for `0o777`, so `mask & AccessMask::ACCESSPERMS` gives only the read, write, and execute permissions.
It is not one of the type's named flags, so `Debug` lists permissions one by one.
The documentation of `access_mask` tells callers to mask before comparing with `==`.

`object_tag` and `data_protection_class` are codes rather than sets of bits, and stay integers.

### What an accessor returns

The value type decides, so an accessor needs no case for any particular attribute:

| Value type | In the slot | Accessor returns |
|------------|-------------|------------------|
| Any sized type, such as `u64` | The value | `Option<u64>`, by copy |
| `CStr` | `AttributeReference` | `Option<&CStr>`, borrowed from the buffer |
| `[u8]` | `AttributeReference` | `Option<&[u8]>`, borrowed from the buffer |

Each value type names its stored type and the type inside `Some` when decoding succeeds.
Its `Value` implementation decodes the stored value given the slot's position and the record's variable-length data.
It is the only code that follows an `AttributeReference`.

One implementation of `Value` covers every sized type that meets the requirements for a stored value.
The stored type and the decoded type are both the value type itself.

The slot of a string can also be decoded as a `[u8]`, because both value types have the same stored type.
That gives every byte the reference describes, including the terminating NUL, without looking at any of them.
It is what a string's bytes accessor returns, as `Option<&[u8]>`.

A reference that starts or ends outside the record's variable-length data, even one with no length, yields `None`.
Decoding as a `CStr` also yields `None` if the string is not terminated by its only NUL, which takes a search of the whole string.
The conversion makes these checks on every access, so a corrupt reference cannot cause a read outside the record.

Strings are `CStr` rather than `str` because the kernel does not guarantee that every filesystem supplies valid UTF-8, and checking costs time the caller may not want to spend.
`access_control_list` is the kernel's `kauth_filesec` structure as unparsed bytes.

The documentation of `finder_info` distinguishes a returned value of 32 zeros from an unreported attribute.
It explains that later attributes remain available when the kernel reserves the slot and identifies which attributes return `None` when the library detects a skipped slot.
It describes the implicit access mask and how to request the affected attributes separately without `finder_info`.

### Fields

`Timespec`, `FileSystemId`, and `VolumeCapabilities` have public fields, because callers receive them by copy and changing one affects nothing else.
`AttributeReference` has private fields and is hidden from the documentation; callers never receive one.

`SupportedAttributes` keeps its sets private and answers questions about one attribute at a time, named by its marker:

```rust
let supported = volume.volume().attributes()?;
supported.supports::<file::data_length>();
supported.supports_natively::<extended::clone_id>();
```

The answer is what the filesystem reports, which is not always what it does: `/dev` reports no extended attributes but returns `link_id`.
The reported set in a record header describes which attributes the kernel says it returned.
The metadata component derives the present set from that report, and accessors decode individual values from the record.

### Requirements on stored types

Every stored type accepts any bit pattern, because the kernel may return values this library does not know.
`ObjectType` is therefore a wrapped integer rather than an enum.

Every stored type implements `Copy`, `Debug`, `Eq`, `Hash`, and the `zerocopy` traits `FromBytes`, `KnownLayout`, and `Immutable`.
Values that callers receive by copy can also be hashed, so IDs can be map keys, and `Timespec` is ordered from earlier to later.

Flag types, `VolumeCapabilities`, `CapabilitySet`, and `SupportedAttributes` implement `Default`, giving a value with no bits set.
Each is a set, so its default is the empty set.
`Timespec`, `FileSystemId`, and `ObjectType` do not, because their zero is a specific time, an identifier, or a code rather than the absence of a value.

The value types of settable attributes can also be converted to bytes, which requires that they contain no padding.

### Effects of setting

Setting some attributes does something their values do not suggest:

- `access_mask` ignores the file type, so a value read from a file can be set unchanged.
- `changed_time` can be set because `setattrlist(2)` lists it, but the kernel discards the value and reports success.
  Its value must still be present in the buffer.
- `backed_up_time` is accepted but not stored by APFS.
- `modified_time` also moves `created_time` back, if it is set to an earlier time and `created_time` is not set in the same call.
- `finder_info` and `flags` both record whether an object is hidden, so setting one changes the other.
  When both are set in one call and disagree, `finder_info` decides.
- `flags` can unlock an object in the same call that changes its other attributes, although changing those alone would fail.
- `data_protection_class` accepts only some classes on a volume without data protection, whose `mount_flags` lack `MNT_CPROTECT`.
  The kernel refuses the others with `EINVAL`, along with the rest of the call.

The documentation of each attribute whose setting has such an effect says so.
`finder_info` and `flags` each describe theirs, because a caller setting one may not read about the other.

## How other components use the catalogue

### Attribute markers

Each attribute has a public marker type in its section's module, such as `file::data_length`.
It implements `Attribute`, which gives the attribute's bit, value type, name, and variable-length data bound.
Those items are hidden from the documentation, because callers only name attributes.
Markers are empty enums, which are never constructed and, unlike unit structs, do not stop a caller who imports one from using its name for a variable.
Generated code reaches an attribute by path, using the name the caller wrote.

Where an attribute can be requested is given by two marker traits: allowed in bulk, and allowed for volumes.
`selection!` rejects a disallowed volume attribute at the declaration.
Bulk eligibility is checked when the selection is used for a bulk read.
Both diagnostics name the attribute.

The attribute trait and its two marker traits are sealed: only the library implements them, for the markers in this table.
A caller cannot define a new attribute, nor claim that an attribute is allowed in bulk reads or for volumes when the catalogue does not, so the bits and slot sizes the layout trusts always come from the catalogue.
The seal is a real restriction, not only the hiding of the traits' items, which would merely discourage naming them.

### Variable-length data bounds

The `Attribute::LARGEST_DATA` constant gives the bound in bytes for an attribute's variable-length data.
Each attribute stored by reference records its bound in its catalogue row.
String bounds include the terminating NUL.
The object name uses `NAME_MAX * 3 + 1` bytes, the volume name uses `NAME_MAX + 1` bytes, and the filesystem type name uses `MFSTYPENAMELEN` bytes.
The full, mount-relative, and no-firmlink paths use `PATH_MAX`.
The volume mount point and mounted device use `MAXPATHLEN`, which equals `PATH_MAX` on macOS.
The access control list uses the size of a `kauth_filesec` with `KAUTH_ACL_MAX_ENTRIES` entries.
An attribute stored entirely in its slot contributes zero bytes of variable-length data.

### Table macro

The private `catalogue!` macro takes a single macro name and passes it all the sections and their rows in kernel order in one invocation.
The library uses it to define the attribute markers, the structs that describe each section's slots, the accessors, the setters, and the catalogue rows.

A row marks whether its attribute can be set, read in bulk, and requested for a volume.
The marks can be listed in any order, because an attribute that lost one through its position would still compile, and would silently be missing a setter or a permitted use.

### Catalogue rows

Each section's catalogue rows are available in kernel order during constant evaluation.
A row gives the attribute's name, bit, slot size, whether the slot holds a value or a reference, whether the attribute can be set, and whether volume selections may request it.
Which attributes a selection may request, and the layout of a buffer of attributes to set, are computed from these rows.

## Attributes left out

| Attribute | Reason |
|-----------|--------|
| `ATTR_CMN_OBJID`, `ATTR_CMN_OBJPERMANENTID`, `ATTR_CMN_PAROBJID` | They carry the same IDs as `link_id` and `parent_id`, in a structure whose meaning depends on the filesystem |
| `ATTR_CMN_SCRIPT`, `ATTR_VOL_ENCODINGSUSED` | Text encoding hints that no current filesystem stores; the kernel never reports the second as returned |
| `ATTR_FILE_CLUMPSIZE`, `ATTR_FILE_FILETYPE`, `ATTR_FILE_DATAEXTENTS`, `ATTR_FILE_RSRCEXTENTS` | Obsolete; the kernel always returns zero for the first and rejects requests for the others |
| `ATTR_FILE_FORKCOUNT`, `ATTR_FILE_FORKLIST`, `ATTR_FILE_RSRCLENGTH`, `ATTR_FILE_RSRCALLOCSIZE`, `ATTR_FORK_*` | Fork information is out of scope |

## Checking the catalogue against macOS

Tests compare the table with the running kernel.
Each attribute whose slot holds its value must, read on its own, occupy exactly the size of its value type's stored form, and reading a whole section together must place every value in the table's order.
A wrong bit, size, or position therefore shows up as a mismatch.
Unsupported attributes still keep a slot, so sizes can be checked on any filesystem.

A swap of two attributes of the same size is detectable only when their values differ, so order tests use objects chosen to give neighbours different values.
The pairs that stay equal, such as free and available space, are checked only against the kernel source.

A further test sets `changed_time` and checks that the call succeeds and the changed time does not become the value supplied.
Another applies `Changes` to check how setting one attribute affects others, and that a locked object can be unlocked.
A third sets a data protection class that needs a volume with data protection, and checks that the kernel stores or refuses it as the volume's `mount_flags` predict.
If a macOS release behaves differently, these tests fail and the documentation is corrected.

## What is checked by review

These have no test, so a change that touches them needs a reviewer to check them:

- documentation, and that the table's macro carries it to where it is used (CAT-TABLE-009, CAT-TABLE-010, CAT-MARK-007, CAT-TYPE-008, CAT-TYPE-017, CAT-FLAG-008, CAT-VALUE-007);
- which attributes and restrictions the table lists, and that its macro passes on every row in order (CAT-TABLE-001, CAT-TABLE-006);
- which flags each type names, and that their values match the system's headers (CAT-FLAG-001, CAT-FLAG-002);
- the other constants defined here because `libc` lacks them;
- which types are public, and where (CAT-TYPE-009, CAT-TYPE-010, CAT-TYPE-013);
- deprecation, while no attribute is deprecated (CAT-DEPR-001, CAT-DEPR-002, CAT-DEPR-003).

That each named flag is a single bit is tested.
The compiler enforces that every string's row names a bytes accessor (CAT-TABLE-015).

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|----------|--------|------------------------|-----------|
| Where facts live | One table macro | Trait implementations written by hand; a build script; a procedural macro | Offsets depend on every row in order, which traits cannot list. A build script or procedural macro adds build cost and a second place to look. |
| Table callback | A single identifier | A qualified path and extra arguments | Each consumer defines its callback locally and needs only the table. |
| Decoding sized values | A blanket implementation of `Value` | A list of types with identical generated implementations | The stored type bounds suffice to copy a value and reserve the hidden trait implementation for qualifying types outside the catalogue. |
| Source of accessor documentation | Doc comments on the row | Written on each marker, accessor, and setter; a link to the man page | One text cannot disagree with itself, and it shows in an editor where the caller is typing. |
| Deprecated attributes | Rust's `#[deprecated]` on the row | A note in the documentation only; removing the attribute at once | The compiler warns only the callers affected and names the replacement, and existing code keeps compiling. |
| Source of order | Row position | A number per attribute; sorting by bit | A number can disagree with the row. Bit order is wrong for volumes. |
| Source of constants | `libc`, with local definitions only for what it lacks | All defined locally | Less to maintain. Attribute bits from either source are tested against the kernel. |
| Structured value types | Library types | Types from the `libc` crate | `libc` stays internal (`high-level-design` § `libc` stays internal). `zerocopy` traits cannot be implemented here for them, and some hide their contents or hold flags as plain integers. |
| Return type of an accessor | Decided by the value type | A kind recorded beside each stored type; a hand-written accessor per variable-length attribute | One fact per row instead of two that must agree, and a new kind of value needs one trait implementation. |
| Where variable-length data bounds live | On the attribute marker, from its catalogue row | A bound on each value type | Attributes that share a representation and decoder can have different kernel size limits. |
| Malformed variable-length reference | `None` | An error from the accessor; a panic | An error would put a `Result` in every string accessor for a case only a kernel fault can cause. |
| Volume's supported attributes | Queried by attribute marker | Public flag types for each request field; leaving the attribute out | The markers already name every attribute, so flag types would be a second public vocabulary for the same things. |
| Converting `Timespec` to `SystemTime` | `From`, keeping the seconds at the limit if they would pass it | `TryFrom`; `From` that panics; rejecting `nanoseconds` outside 0 to 999,999,999 | Every time the kernel returns converts exactly, so an error would be a case that every caller handles and none meets. A panic could be caused by a corrupt filesystem. The kernel accepts any `nanoseconds`, so rejecting some would disagree with it. |
| Name of a bytes accessor | Written on the row | Built from the attribute's name; a separate list of strings | A declarative macro cannot join identifiers (`high-level-design` § The macro is declarative and builds no new names). With the name on the row, the library can refuse to compile a string that has none. |
| Times returned by accessors | `Timespec` | `SystemTime` | An accessor returns what the kernel wrote with no conversion, and a caller who wants a `SystemTime` asks for one. |
| Object type | Wrapped integer with constants | Enum | An unknown value would make an enum conversion fail or be undefined. |
| Flag words | `bitflags` types that keep unknown bits, using system names | Plain integers; dropping unknown bits; names without prefixes | Callers get named, type-checked flags with no loss of what the kernel returned. Unprefixed names would collide. The types implement the crate's traits publicly, so an incompatible release of `bitflags` may require one here. |
| `ATTR_CMN_CHGTIME` | Settable, documented as ignored | Read-only | It is documented as settable, and the kernel may honour it in future. This goes against the tenet preferring compile-time rejection, because a caller can ask for a change that has no effect and be told it succeeded. The attribute's documentation warns of this, and a test fails if the kernel starts to honour the value. |
| `ATTR_CMN_UUID` | Settable | Read-only, because `setattrlist(2)` omits it | It is in the header's `ATTR_CMN_SETMASK`, and the kernel applies it. |
| Access control list | Readable as bytes, not settable | Settable from bytes; left out | It is the only settable attribute of variable length, so supporting it would complicate how changes are stored. Reading it uses the same path as names. |
| `ATTR_FILE_DEVTYPE` | Read-only | Settable, as `setattrlist(2)` and the header allow | The kernel rejects every attempt with `EINVAL`, along with any other attributes set in the same call. |
| Common attributes the kernel cannot supply for a volume | Compile error in a volume selection | Always `None` | Follows the tenet preferring compile-time rejection. |
| `finder_info` for volumes | Not allowed | Allowed | The kernel returns it only for HFS, where it holds boot data, and leaves out its slot if reading that data fails. |
| `name` for a volume selection | Compile error | Allowed; a runtime error; two system calls that avoid the pair | A macOS kernel bug faults on the combination, and the selection fixes it, so compile-time rejection follows the tenet. Forbidding `name` outright is defensive against untested partner attributes and steers callers to the volume section's `name`. |
| The attribute traits | Sealed, implemented only in the library | Left open behind hidden items | Soundness must hold even through the hidden items, and the layout trusts each attribute's bit and slot size, so a caller must not define an attribute or re-mark one. |

## Open Questions & Future Decisions

### Deferred

1. In a bulk read where the kernel has no vnode for a directory entry, the source records `real_device_id` and `real_file_system_id` under the wrong bits.
   They would then read as `None`.
   Bulk reads on APFS and `/dev` return them correctly.

## Relies on

- Bits, value types, and the settable masks follow Apple's definitions (Apple, `<sys/attr.h>`; `getattrlist(2)` § Common Attributes through § Common Extended Attributes; `setattrlist(2)` § Description).
  Pinned by `stored_types_have_the_size_of_the_kernels_slots` and `settable_values_read_from_a_file_can_be_set_as_bytes` in `tests/catalogue/kernel.rs`.
- Order within each section, and which attributes keep a slot, follow the kernel's implementation (Apple, XNU `bsd/vfs/vfs_attrlist.c`).
  Pinned by `rows_are_in_the_order_the_kernel_packs_them` and `stored_types_have_the_size_of_the_kernels_slots` in `tests/catalogue/kernel.rs`.

- Constants come from the `libc` crate (docs.rs).
  Attribute bits are pinned by the kernel tests above; flag values are unpinned.
- String payload bounds follow Apple's `getattrlist(2)` § Common Attributes, § Volume Attributes, and § Common Extended Attributes, with constants from `<sys/syslimits.h>`, `<sys/param.h>`, and `<sys/mount.h>`.
  Unpinned.
- The largest access control list uses Apple's `KAUTH_FILESEC_SIZE` and `KAUTH_ACL_MAX_ENTRIES` from `<sys/kauth.h>`.
  Unpinned.
- Flag types keep unknown bits (`bitflags` crate, docs.rs § Externally defined flags).
  Pinned by `unknown_bits_are_kept_and_printed` in `tests/catalogue/flags.rs`.
- A `SystemTime` on macOS holds any `i64` number of seconds from 1970, to the nanosecond (Rust standard library, `std::time::SystemTime`, whose documentation leaves the range to the platform).
  Pinned by `times_convert_to_and_from_system_time` in `tests/catalogue/values.rs`.
- The kernel takes a time as the sum of its seconds and nanoseconds (observed on APFS; Apple does not document it).
  Pinned by `the_kernel_and_system_time_agree_on_times` in `tests/catalogue/kernel.rs`.
- Setting an earlier `modified_time` moves `created_time`, and `changed_time` can be set (Apple, `setattrlist(2)` § Description).
  Pinned by `attributes_affect_each_other_as_documented` in `tests/writing/main.rs` and `the_kernel_still_ignores_changed_time` in `tests/catalogue/kernel.rs`.
- The kernel's other effects of setting are as § Effects of setting describes (observed on APFS; Apple does not document them).
  Pinned by `attributes_affect_each_other_as_documented`, `every_attribute_is_set_whatever_the_order`, and `some_classes_need_data_protection` in `tests/writing/main.rs`, and `the_kernel_still_ignores_changed_time` in `tests/catalogue/kernel.rs`; that a value of `access_mask` with its file type can be set unchanged is pinned by `settable_values_read_from_a_file_can_be_set_as_bytes` there.
- The documentation of `finder_info` describes when the library requests the access mask and suppresses later values (`metadata-types` § Slots of a section, § Detecting a skipped Finder information slot, META-LAYOUT-001, META-LAYOUT-007, META-CHECK-003, META-CHECK-004).
  Unpinned: documentation is checked by review.
- A volume request combining `ATTR_CMN_NAME` with an owner, group, permission, or flags common attribute faults the kernel against a non-root object (observed on macOS 27.0.1; Darwin 27.0.0, APFS).
  Unpinned: it cannot be tested without panicking the machine, and the reproducer is kept out of the repository.

## References

- `high-level-design` § Concepts, § System Design, § Record fields are private to the library, § The macro is declarative and builds no new names, § Volumes have their own selections, § Unsupported attributes keep their slot, § `libc` stays internal, § The top level lists what callers start from
