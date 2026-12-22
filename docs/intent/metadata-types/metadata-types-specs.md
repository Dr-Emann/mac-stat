# Metadata Types Specs

Design: `metadata-types-design.md`.

An "object declaration" is a type declared with `metadata!` that has no `volume` section, and a "volume declaration" is one that has.
"Object type" always means the kind of file system object, the attribute `common::object_type`.
"Requested attributes" are the declared attributes plus those the library adds, as META-LAYOUT-001 and META-LAYOUT-002 state.
"The mismatch error" is the error that building a `Metadata` from an entry's bytes yields when the bytes do not have the expected layout.

## Declaring a type

- [ ] **META-DECL-001**: When `metadata!` is given a type name and sections naming attributes, it shall generate a type with that name and visibility for which `Metadata<'_, Name>` provides exactly the declared attributes.
- [ ] **META-DECL-002**: The order in which sections, and attributes within them, are listed in a `metadata!` declaration shall not affect the generated type's layout or behaviour.
- [ ] **META-DECL-003**: The type `metadata!` generates shall carry the documentation and attributes written on the declaration.
- [ ] **META-DECL-004**: The type `metadata!` generates shall have no values.
- [ ] **META-DECL-005**: If a `metadata!` declaration lists an attribute its section does not have, or lists an attribute twice, then compilation shall fail with a message that names the attribute.
- [ ] **META-DECL-006**: If a `metadata!` declaration has a `volume` section and an attribute not allowed for volume types (CAT-MARK-005), then compilation shall fail at the declaration with a message that names the attribute.
- [ ] **META-DECL-007**: If a type is used for a bulk read and declares an attribute not allowed in bulk reads (CAT-MARK-004), then compilation shall fail with a message that names the attribute.
- [ ] **META-DECL-008**: If a type is used for a bulk read and does not declare `common::name`, then compilation shall fail with a message that names `name`.
- [ ] **META-DECL-009**: When a `metadata!` declaration lists a deprecated attribute, compilation shall produce exactly one deprecation warning for that attribute at the declaration.
- [ ] **META-DECL-010**: `metadata!` shall work in a crate that depends on this library and on none of its dependencies.
- [ ] **META-DECL-011**: `Declares<A>` shall be public and implemented for exactly the attributes a type declares, so that a function generic over `D: Declares<A>` can call the accessor of `A` on `Metadata<'_, D>` or on the view for `A`'s section.

## Layout

- [ ] **META-LAYOUT-001**: The attributes requested for an object declaration shall be those declared, `ATTR_CMN_RETURNED_ATTRS`, `ATTR_CMN_ERROR`, and `ATTR_CMN_OBJTYPE`.
- [ ] **META-LAYOUT-002**: The attributes requested for a volume declaration shall be those declared, `ATTR_CMN_RETURNED_ATTRS`, and `ATTR_VOL_INFO`.
- [ ] **META-LAYOUT-003**: Each accessor shall read its attribute from the position at which the kernel places it in an entry returned for the type's requested attributes with `FSOPT_PACK_INVAL_ATTRS`.
- [ ] **META-LAYOUT-004**: The accessors of a type shall read from the same positions whether the entry came from a single read or a bulk read.

## Checking a buffer

- [ ] **META-CHECK-001**: If an entry's bytes are not aligned to 4, differ in number from the entry's length field, or end before the last common slot, then building a `Metadata` from them shall yield the mismatch error.
- [ ] **META-CHECK-002**: If an entry of an object declaration was returned without its object type but with a directory, file, or extended attribute, then building a `Metadata` from it shall yield the mismatch error.
- [ ] **META-CHECK-003**: When an entry from a single read was requested with `finder_info` and returned without it, every accessor for an attribute that follows `finder_info` in the kernel's order shall return `None`, and accessors for earlier attributes shall be unaffected.
- [ ] **META-CHECK-004**: When an entry from a bulk read was requested with `finder_info` and returned without it, the accessors for other attributes shall be unaffected.
- [ ] **META-CHECK-005**: If the slots of an entry do not end at the position the type's layout gives for the entry's object type, or the one position it gives for a volume declaration, then building a `Metadata` from it shall yield the mismatch error with the expected and actual positions.
- [ ] **META-CHECK-006**: If an entry of an object declaration was returned without its object type and its slots end neither where they would for a directory nor where they would for any other object, then building a `Metadata` from it shall yield the mismatch error.
- [ ] **META-CHECK-007**: For META-CHECK-005 and META-CHECK-006, the end of an entry's slots shall be the position its first returned reference points to, or the entry's length when no reference was returned.
- [ ] **META-CHECK-008**: Where META-CHECK-003 applies and no returned reference precedes `finder_info`, META-CHECK-005 and META-CHECK-006 shall not apply.
- [ ] **META-CHECK-009**: The metadata types component shall contain no `unsafe` code.

## Reading values

- [ ] **META-GET-001**: Each accessor shall return `None` when its attribute is not in the entry's returned set, and otherwise the value in the attribute's slot, decoded as the catalogue defines (CAT-VALUE-001 to CAT-VALUE-006).
- [ ] **META-GET-002**: If a reference in an entry describes bytes that are not wholly after the entry's last slot and within the entry, then the accessor for its attribute shall return `None`.
- [ ] **META-GET-003**: If code calls the accessor of an attribute its type does not declare, then compilation shall fail with a message that names the type and the attribute.
- [ ] **META-GET-004**: A string or byte slice returned by an accessor shall remain usable after the `Metadata` or view it was read through is dropped, for as long as the buffer is borrowed.
- [ ] **META-GET-005**: Each accessor shall carry the documentation and any deprecation of its attribute's row in the catalogue.
- [ ] **META-GET-006**: `Metadata` and every view shall be `Copy`, whatever type parameter they have.

## Section views

- [ ] **META-VIEW-001**: `directory()` shall return a view when the entry's object type was returned and is `VDIR`, and otherwise `None`.
- [ ] **META-VIEW-002**: `file()` shall return a view when the entry's object type was returned and is not `VDIR`, and otherwise `None`.
- [ ] **META-VIEW-003**: `extended()` on an object declaration, and `volume()` on a volume declaration, shall always return a view.
- [ ] **META-VIEW-004**: `directory()`, `file()`, and `extended()` shall be callable on every object declaration, including one that declares no attribute in that section.
- [ ] **META-VIEW-005**: If code calls `directory()`, `file()`, or `extended()` on a volume declaration, or `volume()` on an object declaration, then compilation shall fail with a message that names the type and says which kind it is.
- [ ] **META-VIEW-006**: The views `Directory`, `File`, `Extended`, and `Volume` shall be public in the library's `views` module and not at its top level.

## Debug output

- [ ] **META-DEBUG-001**: The `Debug` output of a `Metadata` shall show the declared type's name, then each declared common attribute as its accessor's name and result, in the catalogue's order.
- [ ] **META-DEBUG-002**: The `Debug` output of a `Metadata` shall show, after the common attributes, the result of the view method of each section in which the type declares an attribute, and no other section.
- [ ] **META-DEBUG-003**: The `Debug` output of a view shall show the view's name and each attribute the type declares in that section as its accessor's name and result, in the catalogue's order.
- [ ] **META-DEBUG-004**: The `Debug` output of a `Metadata` shall show the object type only when the type declares `common::object_type`.
