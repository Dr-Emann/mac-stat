# Metadata Types Specs

Design: `metadata-types-design.md`.

Shared terms follow the HLD's [Concepts](../../high-level-design.md#concepts).
A selection's attribute list and kind are those given by its `Selection` implementation, whether written by the caller or by `selection!`.
A "string attribute" is one whose value type in the catalogue is `CStr`.
Its "bytes accessor" is the additional accessor that META-GET-011 requires, and "each accessor" includes bytes accessors unless a spec says otherwise.
"The mismatch error" is the error that building a `Metadata` from an entry's bytes yields when the bytes do not have the expected layout.

## Declaring a selection

- [x] **META-DECL-001**: When `selection!` is given a type name and sections naming attributes, it shall generate a type with that name and visibility for which `Metadata<'_, Name>` provides exactly the selected attributes.
- [x] **META-DECL-002**: The order in which sections, and attributes within them, are listed in a `selection!` declaration shall not affect the generated type's layout or behaviour.
- [x] **META-DECL-003**: The type `selection!` generates shall carry the documentation and attributes written on the declaration.
- [x] **META-DECL-004**: The type `selection!` generates shall have no values.
- [x] **META-DECL-005**: If a `selection!` declaration lists an attribute its section does not have, or lists an attribute twice, then compilation shall fail with a message that names the attribute.
- [x] **META-DECL-006**: If a `selection!` declaration has a `volume` section and an attribute not allowed for volume selections (CAT-MARK-005), then compilation shall fail at the declaration with a message that names the attribute.
- [x] **META-DECL-007**: If a selection is used for a bulk read and includes an attribute not allowed in bulk reads (CAT-MARK-004), then compilation shall fail with a message that names the attribute.
- [x] **META-DECL-008**: If a selection is used for a bulk read and does not include `common::name`, then compilation shall fail with a message that names `name`.
- [x] **META-DECL-009**: When a `selection!` declaration lists a deprecated attribute, compilation shall produce exactly one deprecation warning for that attribute at the declaration.
- [x] **META-DECL-010**: `selection!` shall work in a crate that depends on this library and on none of its dependencies.
- [x] **META-DECL-011**: `selection!` shall implement the public trait `Selects<A>` for exactly the listed attributes and the public trait `DescribesObjects` or `DescribesVolumes` matching the selection kind, so that generic code can call common accessors with `S: Selects<A>` alone and obtain other section views with the matching kind bound.

## Layout

- [x] **META-LAYOUT-001**: The request for an object selection shall contain exactly the selected bits, `ATTR_CMN_OBJTYPE`, `ATTR_CMN_RETURNED_ATTRS`, and `ATTR_CMN_ERROR`.
- [x] **META-LAYOUT-002**: The request for a volume selection shall contain exactly the selected bits, `ATTR_CMN_RETURNED_ATTRS`, and `ATTR_VOL_INFO`.
- [x] **META-LAYOUT-003**: Each accessor shall read its attribute from the position at which the kernel places it in an entry returned for its selection's requested attributes with `FSOPT_PACK_INVAL_ATTRS`.
- [x] **META-LAYOUT-004**: The accessors of a selection shall read from the same positions whether the entry came from a single read or a bulk read.
- [x] **META-LAYOUT-005**: The library shall give the largest size an entry of a selection can have, as a constant: its length field, reported set, error code if the selection describes objects, and common slots; the larger of its directory and file slots, or its volume slots; its extended slots; and the largest variable-length data of each selected attribute (CAT-TABLE-012), rounded up to a multiple of 4.
- [x] **META-LAYOUT-007**: For each section of a selection, the attributes with slots shall be exactly the selected attributes in that section plus `common::object_type` in the common section of an object selection.
- [x] **META-LAYOUT-008**: When an attribute occurs more than once in the list of attributes with slots, including an object selection's implicit `common::object_type`, its section shall contain exactly one slot for that attribute.

## Checking a buffer

- [x] **META-CHECK-001**: If an entry's bytes differ in number from the entry's length field, or end before the last common slot, then building a `Metadata` from them shall yield the mismatch error.
- [x] **META-CHECK-002**: If the kernel's reported set for an object selection lacks the object type but includes any directory, file, or extended bit, then building a `Metadata` shall yield the mismatch error even when `finder_info` is missing.
- [x] **META-CHECK-003**: When a selection includes `finder_info` and an entry's reported set omits it, the present set shall contain exactly the reported bits preceding `finder_info` in kernel packing order, including any reported header bits, whether the entry came from a single read or a bulk read.
- [x] **META-CHECK-004**: For every entry outside META-CHECK-003, the present set shall equal the reported set.
- [x] **META-CHECK-005**: If an entry whose object type was returned, or an entry of a volume selection, ends before the last slot of the requested layout even after the exclusions in META-CHECK-003, then building a `Metadata` from it shall yield the mismatch error.
- [x] **META-CHECK-006**: The library shall not reject an entry because of where its variable-length data lies.
- [x] **META-CHECK-009**: The metadata types component shall contain no `unsafe` code except in its tests.
- [x] **META-CHECK-010**: No public item of the library, including one hidden from the documentation, shall build a `Metadata` or a section view from bytes that the caller supplies.

## Soundness

- [x] **META-SOUND-002**: Giving the attributes to request for a selection (META-LAYOUT-001, META-LAYOUT-002) and building a `Metadata` from an entry's bytes shall each evaluate the constant of META-SOUND-004 for the selection, so that a `Selection` implementation for which it does not evaluate fails to compile wherever code that reads with it is built.
- [x] **META-SOUND-003**: No code that `selection!` generates in the caller's crate shall be `unsafe`, so that the macro can be used in a crate that denies or forbids unsafe code.
- [x] **META-SOUND-004**: The library shall define, for every type that implements `Selection` and by an implementation the declaring crate cannot override, a constant that evaluates without error only if every one of the selected attributes is one the selection may request: for a selection that describes volumes, one that volume selections may request (CAT-TABLE-013), and for a selection that describes objects, one in any section except the volume section.
- [x] **META-SOUND-006**: The library shall take from a `Selection` implementation only its name, its kind, and its list of attribute types, so that the attributes requested, the layout, the size of a `MetadataBuffer`, the `Debug` output, and whether the selection can be used for bulk reads all follow from the same list and kind.
- [x] **META-SOUND-007**: The trait that `Selection` requires of its list shall be sealed and implemented only for lists of the catalogue's attribute marker types (CAT-MARK-001), so that no other crate can implement it for any type.
- [x] **META-SOUND-008**: Giving the attributes to request for a bulk read shall evaluate a constant, defined by an implementation the declaring crate cannot override, that evaluates without error only if the selection describes objects and `common::name` is one of its attributes, so that a selection that breaks either condition fails to compile wherever code that reads with it in bulk is built.
- [x] **META-SOUND-009**: The trait that `Selection` requires of its kind shall be sealed and implemented for exactly two types, one for selections that describe objects and one for selections that describe volumes, so that no other crate can implement it for any type.

## Reading values

- [x] **META-GET-001**: Each accessor except a bytes accessor shall return `None` when its attribute is absent from the present set (META-CHECK-003, META-CHECK-004), and otherwise the value in the attribute's slot, decoded as the catalogue defines (CAT-VALUE-001 to CAT-VALUE-006).
- [x] **META-GET-002**: If a reference describes bytes that are not wholly after the last slot of the entry's requested layout (subject to META-GET-007) and within the entry, then every accessor for its attribute shall return `None`.
- [x] **META-GET-007**: Where META-GET-002 applies to an object selection's entry returned without its object type, the entry's last slot shall be its last common slot.
- [x] **META-GET-008**: The library shall make available to its reading component the error code the kernel returned for an entry of an object selection.
- [x] **META-GET-009**: The public signature of each accessor shall name the type it returns without referring to a trait's associated type.
- [x] **META-GET-003**: If code calls an accessor for an attribute absent from the selection's attribute list, then building that code shall fail with a diagnostic naming the selection and attribute even if the caller implemented `Selects` for it.
- [x] **META-GET-004**: A string or byte slice returned by an accessor shall remain usable after the `Metadata` or view it was read through is dropped, for as long as the buffer is borrowed.
- [x] **META-GET-005**: Each accessor shall carry the documentation and any deprecation of its attribute's row in the catalogue.
- [x] **META-GET-010**: When compiled with optimizations, the code for the accessor alone of an attribute in the common, directory, or file section whose slot holds the value itself shall have no conditional branch except the test of the attribute's bit in the present set, and shall call no function.
- [x] **META-GET-011**: Wherever a string attribute has an accessor named after it, there shall also be a bytes accessor for it, under the name the catalogue gives (CAT-TABLE-014).
- [x] **META-GET-012**: Each bytes accessor shall return `None` when its attribute is absent from the present set (META-CHECK-003, META-CHECK-004), and otherwise the attribute's slot decoded as a `[u8]` (CAT-VALUE-003 to CAT-VALUE-005).
- [x] **META-GET-013**: No bytes accessor shall read any of the bytes it returns.
- [x] **META-GET-014**: The public documentation of each bytes accessor shall state that the bytes include the terminating NUL the system writes, and that the library does not check that it is there.
- [x] **META-GET-006**: `Metadata` and every view shall be `Copy`, whatever type parameter they have.
- [x] **META-GET-015**: `Metadata` and every view shall be `Send`, `Sync`, `UnwindSafe`, and `RefUnwindSafe` for every `Selection`, without further bounds on the selection in generic code.

## Section views

- [x] **META-VIEW-001**: `directory()` shall return a view when the entry's object type was returned and is `VDIR`, and otherwise `None`.
- [x] **META-VIEW-002**: `file()` shall return a view when the entry's object type was returned and is not `VDIR`, and otherwise `None`.
- [x] **META-VIEW-003**: `extended()` on an object selection, and `volume()` on a volume selection, shall always return a view.
- [x] **META-VIEW-004**: `directory()`, `file()`, and `extended()` shall be callable on every object selection, including one that has no attribute in that section.
- [x] **META-VIEW-005**: If code calls `directory()`, `file()`, or `extended()` on a volume selection, or `volume()` on an object selection, then compilation shall fail with a message that names the selection and says what it does not describe.
- [x] **META-VIEW-007**: If the catalogue gives an attribute in the directory or file section a slot that holds a reference, then compilation of the library shall fail.
- [x] **META-VIEW-006**: The views `Directory`, `File`, `Extended`, and `Volume` shall be public in the library's `views` module and not at its top level.

## Debug output

- [x] **META-DEBUG-001**: The `Debug` output of a `Metadata` shall show the selection's name, then each selected common attribute as the name and result of the accessor named after it, in the catalogue's order.
- [x] **META-DEBUG-002**: The `Debug` output of a `Metadata` shall show, after the common attributes, the result of the view method of each section in which the selection has an attribute, and no other section.
- [x] **META-DEBUG-003**: The `Debug` output of a view shall show the view's name and each attribute the selection has in that section as the name and result of the accessor named after it, in the catalogue's order.
- [x] **META-DEBUG-004**: The `Debug` output of a `Metadata` shall show the object type only when the selection includes `common::object_type`.
