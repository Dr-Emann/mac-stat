# Writing Specs

Design: `writing-design.md`.

A "settable attribute" is one the catalogue's lists give as one that can be set (CAT-TABLE-011).
"Applying" a `Changes` is a call to any of its `apply` methods.

## Collecting changes

- [x] **WRITE-COLLECT-001**: `Changes` shall have, for each settable attribute and for no other attribute, a method with the attribute's name that takes a value of the attribute's value type and returns the `Changes` with that attribute set to that value.
- [x] **WRITE-COLLECT-002**: When a method of `Changes` is called for an attribute that has already been added, the new value shall replace the earlier one and the other attributes shall be unaffected.
- [x] **WRITE-COLLECT-003**: The order in which attributes are added to a `Changes` shall not affect the result of applying it.
- [x] **WRITE-COLLECT-004**: Each method of `Changes` that adds an attribute shall carry the documentation and any deprecation of the attribute's row in the catalogue.
- [x] **WRITE-COLLECT-005**: `Changes` shall be `Copy`, and `Changes::new` and its default shall give one with no attributes.
- [x] **WRITE-COLLECT-006**: The `Debug` output of a `Changes` shall show each attribute that has been added, as its name and value, in the catalogue's order, and no other attribute.

## Applying changes

- [x] **WRITE-APPLY-001**: When `Changes::apply` is given a path, it shall set the attributes that have been added on the object at that path, following a symbolic link at the end of the path.
- [x] **WRITE-APPLY-002**: When `Changes::apply_symlink` is given a path, it shall set the attributes that have been added on the object at that path, and on the link itself if the object is a symbolic link.
- [x] **WRITE-APPLY-003**: When `Changes::apply_at` or `Changes::apply_symlink_at` is given an open directory and a relative path, it shall behave as `Changes::apply` or `Changes::apply_symlink` respectively, with the path resolved from that directory.
- [x] **WRITE-APPLY-004**: When `Changes::apply_file` is given an open file or directory, it shall set the attributes that have been added on that object, including when it was opened only for reading.
- [x] **WRITE-APPLY-005**: Applying a `Changes` shall not change any attribute that has not been added to it, other than those the kernel changes as a consequence.
- [x] **WRITE-APPLY-006**: Applying a `Changes` shall leave it unchanged, so that it can be applied again to the same or another object.
- [x] **WRITE-APPLY-007**: When a `Changes` with no attributes is applied, the system call shall still be made and its error, if any, returned.
- [x] **WRITE-APPLY-008**: Applying a `Changes` shall make one system call and shall not allocate memory, except to report an error.

## Errors

- [x] **WRITE-ERR-001**: If the system call that applies a `Changes` fails, then the `apply` method shall return a `std::io::Error` with the system's error code.
- [x] **WRITE-ERR-002**: The methods of `Changes` that take a path shall treat one that contains a NUL or is too long as READ-ERR-002 and READ-ERR-003 state for single reads.
- [x] **WRITE-ERR-003**: The documentation of `Changes` shall tell callers not to depend on whether other changes take effect when the system refuses one.

## Public items

- [x] **WRITE-API-001**: `Changes` shall be public at the library's top level.
- [x] **WRITE-API-002**: The public signature of each method that adds an attribute shall name the type it takes without referring to a trait's associated type.
