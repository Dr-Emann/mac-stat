# Attribute Catalogue Specs

Design: `attribute-catalogue-design.md`.

"The table" is the attribute table in the design's § The table.
Shared terms follow the HLD's [Concepts](../../high-level-design.md#concepts).

## Table

- [x] **CAT-TABLE-001**: The catalogue shall define exactly the attributes listed in the design's § The table, each in the section, under the name, and with the value type given there.
- [x] **CAT-TABLE-002**: The catalogue shall give each attribute the bit that `<sys/attr.h>` defines for the constant listed beside it in the design's § The table.
- [x] **CAT-TABLE-003**: The catalogue shall order the attributes of each section as the kernel orders their slots in a record returned for a request that includes `ATTR_CMN_RETURNED_ATTRS` and `FSOPT_PACK_INVAL_ATTRS`.
- [x] **CAT-TABLE-004**: The stored type of each attribute shall have the size of the slot the kernel gives that attribute in a record returned for a request that includes `ATTR_CMN_RETURNED_ATTRS` and `FSOPT_PACK_INVAL_ATTRS`.
- [x] **CAT-TABLE-005**: The catalogue shall define a constant for `ATTR_VOL_INFO`, the bit macOS requires in every volume request, and shall not include it in the table, because it has no value to read.
- [x] **CAT-TABLE-006**: When invoked with a single macro identifier, `catalogue!` shall invoke that macro once with the table's section and row tokens unchanged, in order, with no extra arguments.
- [x] **CAT-TABLE-009**: Each row of the table shall carry documentation that states what the attribute's value means, its unit where it has one, the system constant it corresponds to, and every restriction the design's § The table notes for it.
- [x] **CAT-TABLE-010**: The table macro shall pass each row's documentation, with the row, to the macro it invokes.
- [x] **CAT-TABLE-011**: The catalogue shall provide, for each section, rows in table order usable in constant evaluation that give each attribute's name, its bit, the size of its stored type, whether its slot holds a value or a reference to variable-length data, and whether it can be set, which it can exactly when the design's § The table notes it as "Settable".
- [x] **CAT-TABLE-012**: The catalogue shall expose each attribute's variable-length data bound in bytes as `Attribute::LARGEST_DATA` on its marker, using `NAME_MAX * 3 + 1` (766) for `common::name`, `NAME_MAX + 1` (256) for `volume::name`, `MFSTYPENAMELEN` (16) for `volume::file_system_type_name`, `PATH_MAX` (1024) for `common::full_path`, `extended::relative_path`, and `extended::no_firmlink_path`, `MAXPATHLEN` (1024) for `volume::mount_point` and `volume::mounted_device`, the size of a `kauth_filesec` with `KAUTH_ACL_MAX_ENTRIES` entries (3116) for `common::access_control_list`, and zero for attributes stored entirely in their slot.
- [x] **CAT-TABLE-013**: Each row in CAT-TABLE-011 shall also give whether volume selections may request the attribute, which they may exactly when it is marked as allowed for them (CAT-MARK-005).
- [x] **CAT-TABLE-014**: Each row of the table whose value type is `CStr`, and no other row, shall give the name of the attribute's bytes accessor, which is the attribute's name followed by `_bytes`.
- [x] **CAT-TABLE-015**: If a row of the table whose value type is `CStr` gives no name for a bytes accessor, then compilation of the library shall fail.
- [x] **CAT-TABLE-016**: The order in which a row of the table lists its marks shall not affect whether the library treats the attribute as settable, allowed in bulk reads, or allowed for volume selections.

## Attribute markers

- [x] **CAT-MARK-001**: The catalogue shall provide, for each attribute, a public marker type at the path `<section>::<name>` that gives the attribute's request field, bit, value type, and name through items hidden from the public documentation.
- [x] **CAT-MARK-002**: When a module imports an attribute's marker type, code in that module shall still be able to bind a variable with the same name.
- [x] **CAT-MARK-004**: The catalogue shall mark as allowed in bulk reads every common, directory, file, and extended attribute except those noted "Not in bulk" in the design's § The table, and no volume attribute.
- [x] **CAT-MARK-005**: The catalogue shall mark as allowed for volume selections every volume attribute, every common attribute except those noted "Not for volumes" in the design's § The table, and no directory, file, or extended attribute.
- [x] **CAT-MARK-006**: If code requires an attribute to be allowed in bulk reads or allowed for volume selections and the attribute is not, then compilation shall fail with a message that names the attribute and the use that is not allowed.
- [x] **CAT-MARK-007**: The public documentation of each attribute's marker type shall be the documentation carried by the attribute's row in the table.
- [x] **CAT-MARK-008**: The attribute trait and the two marker traits for bulk and volume use shall be sealed, so that no crate other than this one can implement any of them for any type.

## Avoiding a kernel defect

- [x] **CAT-SAFE-001**: The catalogue shall not permit a volume selection to request `common::name` (CAT-MARK-005), so that the library never issues the volume request that faults the kernel (design § A kernel bug excludes `name` from volume selections).

## Deprecation

- [x] **CAT-DEPR-001**: Where a row of the table is marked deprecated, the attribute's marker type shall be deprecated with the row's note.
- [x] **CAT-DEPR-002**: Where a row of the table is marked deprecated, the table macro shall pass the mark and its note, with the row, to the macro it invokes.
- [x] **CAT-DEPR-003**: Where a row of the table is marked deprecated, the catalogue shall treat the attribute in every other respect as it treats one that is not deprecated.

## Reading a value from its slot

- [x] **CAT-VALUE-001**: When an attribute's value type is sized, decoding its slot shall yield a copy of the value in the slot.
- [x] **CAT-VALUE-008**: For every sized type `T` implementing `FromBytes`, `KnownLayout`, `Immutable`, `Copy`, `Debug`, `Eq`, and `Hash`, `Value` shall decode a stored `T` as `Some` of that same `T` independently of the slot position and variable-length data.
- [x] **CAT-VALUE-002**: When a slot that holds a reference is decoded as a `CStr`, decoding shall yield a `&CStr` that borrows the bytes the slot's reference describes.
- [x] **CAT-VALUE-003**: When a slot that holds a reference is decoded as a `[u8]`, whether the attribute's value type is `[u8]` or `CStr`, decoding shall yield a `&[u8]` that borrows exactly the bytes the slot's reference describes, whatever they contain and even if there are none.
- [x] **CAT-VALUE-004**: The catalogue shall interpret the offset in a slot's reference as relative to the start of that reference.
- [x] **CAT-VALUE-005**: If the start or end of the bytes a slot's reference describes lies outside the bytes supplied as the record's variable-length data, even when the reference has no length, or computing either position overflows, then decoding the slot as a `CStr` or a `[u8]` shall yield `None`.
- [x] **CAT-VALUE-006**: If the bytes a slot's reference describes do not end with a NUL, or contain an earlier NUL, then decoding the slot as a `CStr` shall yield `None`.
- [x] **CAT-VALUE-007**: The public documentation of `common::finder_info` shall distinguish a returned zero value from an unreported attribute, describe the implicit access mask (META-LAYOUT-007), explain when later values remain available (META-CHECK-004), identify the attributes suppressed for a skipped slot (META-CHECK-003), and describe how to request them separately without `common::finder_info`.

## Value types

- [x] **CAT-TYPE-001**: Every stored type shall be convertible from any bytes of its size without failure and without changing any bit.
- [x] **CAT-TYPE-002**: Every sized value type shall implement `Copy`, `Debug`, `PartialEq`, `Eq`, and `Hash`.
- [x] **CAT-TYPE-003**: The value type of every settable attribute shall be convertible to bytes, giving the bytes the kernel expects for that attribute in a `setattrlist` buffer.
- [x] **CAT-TYPE-004**: `ObjectType` shall provide a constant for each code in the `enum vtype` of `<sys/vnode.h>`, with the system's name and value.
- [x] **CAT-TYPE-005**: When an `ObjectType` holds a code the library has no constant for, its `Debug` output shall show the numeric code.
- [x] **CAT-TYPE-006**: When asked whether an attribute is supported, `SupportedAttributes` shall return true exactly when the attribute's bit is set in the kernel's `validattr` field for the attribute's section.
- [x] **CAT-TYPE-007**: When asked whether an attribute is natively supported, `SupportedAttributes` shall return true exactly when the attribute's bit is set in the kernel's `nativeattr` field for the attribute's section.
- [x] **CAT-TYPE-008**: The public documentation of `SupportedAttributes` shall state that it gives the filesystem's own report, which may differ from what a read of a particular object returns.
- [x] **CAT-TYPE-009**: The type describing a reference to variable-length data shall have private fields and be hidden from the public documentation.
- [x] **CAT-TYPE-010**: The library's public API shall not include any type from the `libc` crate.
- [x] **CAT-TYPE-011**: `Timespec` values shall be ordered by seconds and then by nanoseconds.
- [x] **CAT-TYPE-012**: The default value of every flag type, `CapabilitySet`, `VolumeCapabilities`, and `SupportedAttributes` shall have no bit set.
- [x] **CAT-TYPE-013**: The structures and flag types the catalogue defines as attribute values shall be public in the library's `types` module and not at its top level.
- [x] **CAT-TYPE-014**: `Timespec` shall convert to `SystemTime` through `From`, giving the point `seconds` plus `nanoseconds` from the Unix epoch, for any `nanoseconds`, including negative values and values of a second or more.
- [x] **CAT-TYPE-015**: If the whole seconds of a `Timespec`'s sum fall outside the range of an `i64`, then its conversion to `SystemTime` shall use the nearest `i64` number of seconds, and shall not panic.
- [x] **CAT-TYPE-016**: `SystemTime` shall convert to `Timespec` through `From`, giving the same point in time with `nanoseconds` from 0 to 999,999,999, including for times before the Unix epoch.
- [x] **CAT-TYPE-017**: The public documentation of `Timespec` shall state that it stands for the sum of its fields, and that values with `nanoseconds` outside 0 to 999,999,999 do not order by the time they stand for.

## Flags

- [x] **CAT-FLAG-001**: Each flag type in the design's § Flags shall name exactly the bits § Flags assigns to it, each under the system's full constant name.
- [x] **CAT-FLAG-002**: Each named flag shall have a single bit, equal to the value the system header gives the constant of that name.
- [x] **CAT-FLAG-003**: When a flag value read from the kernel contains bits its type does not name, the flag value shall retain those bits.
- [x] **CAT-FLAG-004**: When a flag value containing bits its type does not name is converted to bytes for setting, those bits shall be included unchanged.
- [x] **CAT-FLAG-005**: When a flag value contains bits its type does not name, its `Debug` output shall show those bits in hexadecimal beside the names of the bits it does name.
- [x] **CAT-FLAG-006**: The `Debug` output of a flag value shall be the type's name followed by its flags in parentheses, or by `(0x0)` when no bit is set.
- [x] **CAT-FLAG-007**: `AccessMask` shall provide a constant `ACCESSPERMS` with the value `0o777` that is not one of its named flags.
- [x] **CAT-FLAG-008**: The public documentation of `common::access_mask` shall state that the value includes the file type, and that callers should mask it with `ACCESSPERMS` before comparing permissions.

## Effects of setting

- [x] **CAT-CHANGED-001**: While macOS accepts a `changed_time` passed to `setattrlist` and discards it, the public documentation of `common::changed_time` shall state that setting it currently has no effect.
- [x] **CAT-SET-001**: The public documentation of `common::access_mask` shall state that setting it ignores the file type.
- [x] **CAT-SET-002**: The public documentation of `common::backed_up_time` shall state that setting it on APFS succeeds but has no effect.
- [x] **CAT-SET-003**: The public documentation of `common::modified_time` shall state that setting it to a time before the object's creation also changes `created_time` to that time, unless both are set in the same call.
- [x] **CAT-SET-004**: The public documentation of `common::finder_info` and of `common::flags` shall each state that both record whether an object is hidden, that setting either changes the other, and that `finder_info` decides when both are set in the same call and disagree.
- [x] **CAT-SET-005**: The public documentation of `common::flags` shall state that a locked object can be unlocked in the same call that changes its other attributes, and that changing those alone would fail.
- [x] **CAT-SET-006**: The public documentation of `common::data_protection_class` shall state that a volume without data protection refuses some classes, and that `MNT_CPROTECT` in the volume's `mount_flags` shows whether it has data protection.
