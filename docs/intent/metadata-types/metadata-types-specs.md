# Metadata Types Specs

Design: `metadata-types-design.md`.

An "object declaration" is a type declared with `metadata!` that has no `volume` section, and a "volume declaration" is one that has, even if the section is empty.
"Object type" always means the kind of file system object, the attribute `common::object_type`.
"Declared attributes" are those in the list a type's `Declaration` gives, whether `metadata!` or the caller wrote it.
A type "describes objects" or "describes volumes" as the kind its `Declaration` gives says, whatever other traits it implements.
"Requested attributes" are the declared attributes plus those the library adds, as META-LAYOUT-001 and META-LAYOUT-002 state.
"The mismatch error" is the error that building a `Metadata` from an entry's bytes yields when the bytes do not have the expected layout.

## Declaring a type

- [x] **META-DECL-001**: When `metadata!` is given a type name and sections naming attributes, it shall generate a type with that name and visibility for which `Metadata<'_, Name>` provides exactly the declared attributes.
- [x] **META-DECL-002**: The order in which sections, and attributes within them, are listed in a `metadata!` declaration shall not affect the generated type's layout or behaviour.
- [x] **META-DECL-003**: The type `metadata!` generates shall carry the documentation and attributes written on the declaration.
- [x] **META-DECL-004**: The type `metadata!` generates shall have no values.
- [x] **META-DECL-005**: If a `metadata!` declaration lists an attribute its section does not have, or lists an attribute twice, then compilation shall fail with a message that names the attribute.
- [x] **META-DECL-006**: If a `metadata!` declaration has a `volume` section and an attribute not allowed for volume types (CAT-MARK-005), then compilation shall fail at the declaration with a message that names the attribute.
- [x] **META-DECL-007**: If a type is used for a bulk read and declares an attribute not allowed in bulk reads (CAT-MARK-004), then compilation shall fail with a message that names the attribute.
- [x] **META-DECL-008**: If a type is used for a bulk read and does not declare `common::name`, then compilation shall fail with a message that names `name`.
- [x] **META-DECL-009**: When a `metadata!` declaration lists a deprecated attribute, compilation shall produce exactly one deprecation warning for that attribute at the declaration.
- [x] **META-DECL-010**: `metadata!` shall work in a crate that depends on this library and on none of its dependencies.
- [x] **META-DECL-011**: `Declares<A>` shall be public and implemented for exactly the attributes a type declares, and `DescribesObjects` and `DescribesVolumes` shall be public and implemented for object declarations and volume declarations respectively, so that a function generic over a type with these bounds can call the accessor of `A` on `Metadata<'_, D>` or on the view for `A`'s section.

## Layout

- [x] **META-LAYOUT-001**: The attributes requested for an object declaration shall be those declared, `ATTR_CMN_RETURNED_ATTRS`, `ATTR_CMN_ERROR`, and `ATTR_CMN_OBJTYPE`.
- [x] **META-LAYOUT-002**: The attributes requested for a volume declaration shall be those declared, `ATTR_CMN_RETURNED_ATTRS`, and `ATTR_VOL_INFO`.
- [x] **META-LAYOUT-003**: Each accessor shall read its attribute from the position at which the kernel places it in an entry returned for the type's requested attributes with `FSOPT_PACK_INVAL_ATTRS`.
- [x] **META-LAYOUT-004**: The accessors of a type shall read from the same positions whether the entry came from a single read or a bulk read.
- [x] **META-LAYOUT-005**: The library shall give the largest size an entry of a declared type can have, as a constant: its length field, returned set, and common slots; the larger of its directory and file slots, or its volume slots; its extended slots; and the largest variable-length data of each declared attribute (CAT-TABLE-012), rounded up to a multiple of 4.
- [x] **META-LAYOUT-006**: `metadata!` shall give each declared type a byte array type of the size META-LAYOUT-005 gives.

## Checking a buffer

- [x] **META-CHECK-001**: If an entry's bytes differ in number from the entry's length field, or end before the last common slot, then building a `Metadata` from them shall yield the mismatch error.
- [x] **META-CHECK-002**: If an entry of an object declaration was returned without its object type but with a directory, file, or extended attribute, then building a `Metadata` from it shall yield the mismatch error.
- [x] **META-CHECK-003**: When an entry from a single read was requested with `finder_info` and returned without it, every accessor for an attribute that follows `finder_info` in the kernel's order shall return `None`, and accessors for earlier attributes shall be unaffected.
- [x] **META-CHECK-004**: When an entry from a bulk read was requested with `finder_info` and returned without it, the accessors for other attributes shall be unaffected.
- [x] **META-CHECK-005**: If an entry whose object type was returned, or an entry of a volume declaration, ends before the last slot its layout has, then building a `Metadata` from it shall yield the mismatch error.
- [x] **META-CHECK-006**: The library shall not reject an entry because of where its variable-length data lies.
- [x] **META-CHECK-009**: The metadata types component shall contain no `unsafe` code except in its tests.
- [x] **META-CHECK-010**: No public item of the library, including one hidden from the documentation, shall build a `Metadata` or a section view from bytes that the caller supplies.

## Soundness

- [x] **META-SOUND-001**: The library shall define, for every type that implements `Declaration` and by an implementation the declaring crate cannot override, a constant that evaluates without error only if the types it gives for its common section, directory section, file section, and largest entry each have exactly the size the library computes for the type's requested attributes (META-LAYOUT-001, META-LAYOUT-002, META-LAYOUT-005).
- [x] **META-SOUND-002**: Giving the attributes to request for a type (META-LAYOUT-001, META-LAYOUT-002) and building a `Metadata` from an entry's bytes shall each evaluate the constant of META-SOUND-001 for the type, so that a `Declaration` for which any type named in META-SOUND-001 has a size that does not match its requested attributes, or whose declared attributes break META-SOUND-004, fails to compile wherever code that reads the type is built.
- [x] **META-SOUND-003**: No code that `metadata!` generates in the caller's crate shall be `unsafe`, so that the macro can be used in a crate that denies or forbids unsafe code.
- [x] **META-SOUND-004**: The constant of META-SOUND-001 shall evaluate without error only if every one of the type's declared attributes is one the type may request: for a type that describes volumes, one that volume types may request (CAT-TABLE-013), and for a type that describes objects, one in any section except the volume section.
- [x] **META-SOUND-005**: `Declaration` shall require the types it gives for the common section, the directory section, the file section, and the largest entry each to accept any bit pattern, have no padding or interior mutability, and have an alignment of 1, so that an implementation with a type that does not fails to compile.
- [x] **META-SOUND-006**: The library shall take a type's declared attributes only from the list of attribute types its `Declaration` gives, so that the attributes requested, the layout, the `Debug` output, and whether the type can be used for bulk reads all follow from the same list.
- [x] **META-SOUND-007**: The trait that `Declaration` requires of its list shall be sealed and implemented only for lists of the catalogue's attribute marker types (CAT-MARK-001), so that no other crate can implement it for any type.
- [x] **META-SOUND-008**: Giving the attributes to request for a bulk read shall evaluate a constant, defined by an implementation the declaring crate cannot override, that evaluates without error only if the type describes objects and `common::name` is one of its declared attributes, so that a type that breaks either condition fails to compile wherever code that reads it in bulk is built.

## Reading values

- [x] **META-GET-001**: Each accessor shall return `None` when its attribute is not in the entry's returned set or is one META-CHECK-003 excludes, and otherwise the value in the attribute's slot, decoded as the catalogue defines (CAT-VALUE-001 to CAT-VALUE-006).
- [x] **META-GET-002**: If a reference in an entry describes bytes that are not wholly after the entry's last slot and within the entry, then the accessor for its attribute shall return `None`.
- [x] **META-GET-007**: Where META-GET-002 applies to an entry returned without its object type, the entry's last slot shall be its last common slot.
- [x] **META-GET-008**: The library shall make available to its reading component the error code the kernel returned for an entry of an object declaration.
- [x] **META-GET-009**: The public signature of each accessor shall name the type it returns without referring to a trait's associated type.
- [x] **META-GET-003**: If code calls the accessor of an attribute its type does not declare, then compilation shall fail with a message that names the type and the attribute.
- [x] **META-GET-004**: A string or byte slice returned by an accessor shall remain usable after the `Metadata` or view it was read through is dropped, for as long as the buffer is borrowed.
- [x] **META-GET-005**: Each accessor shall carry the documentation and any deprecation of its attribute's row in the catalogue.
- [x] **META-GET-010**: When compiled with optimizations, the accessor of an attribute in the common, directory, or file section whose slot holds the value itself shall have no conditional branch except the test of the attribute's bit in the returned set, and shall call no function.
- [x] **META-GET-006**: `Metadata` and every view shall be `Copy`, whatever type parameter they have.

## Section views

- [x] **META-VIEW-001**: `directory()` shall return a view when the entry's object type was returned and is `VDIR`, and otherwise `None`.
- [x] **META-VIEW-002**: `file()` shall return a view when the entry's object type was returned and is not `VDIR`, and otherwise `None`.
- [x] **META-VIEW-003**: `extended()` on an object declaration, and `volume()` on a volume declaration, shall always return a view.
- [x] **META-VIEW-004**: `directory()`, `file()`, and `extended()` shall be callable on every object declaration, including one that declares no attribute in that section.
- [x] **META-VIEW-005**: If code calls `directory()`, `file()`, or `extended()` on a volume declaration, or `volume()` on an object declaration, then compilation shall fail with a message that names the type and says what it does not describe.
- [x] **META-VIEW-007**: If the catalogue gives an attribute in the directory or file section a slot that holds a reference, then compilation of the library shall fail.
- [x] **META-VIEW-006**: The views `Directory`, `File`, `Extended`, and `Volume` shall be public in the library's `views` module and not at its top level.

## Debug output

- [x] **META-DEBUG-001**: The `Debug` output of a `Metadata` shall show the declared type's name, then each declared common attribute as its accessor's name and result, in the catalogue's order.
- [x] **META-DEBUG-002**: The `Debug` output of a `Metadata` shall show, after the common attributes, the result of the view method of each section in which the type declares an attribute, and no other section.
- [x] **META-DEBUG-003**: The `Debug` output of a view shall show the view's name and each attribute the type declares in that section as its accessor's name and result, in the catalogue's order.
- [x] **META-DEBUG-004**: The `Debug` output of a `Metadata` shall show the object type only when the type declares `common::object_type`.
