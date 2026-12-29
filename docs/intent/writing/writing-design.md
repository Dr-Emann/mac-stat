---
parent: high-level-design
prefix: WRITE
---

# Writing

## Context and Design Philosophy

This component sets attributes of files, directories, and other objects.
It has one public type, `Changes`, which collects the attributes to set and applies them in one system call.

Setting several attributes in one call is its advantage over `chmod`, `chown`, `utimes`, and `chflags`, along with reaching attributes those cannot set, such as the creation time.

## Collecting changes

```rust
let changes = Changes::new()
    .modified_time(time)
    .flags(FileFlags::UF_HIDDEN);

for path in paths {
    changes.apply(path)?;
}
```

`Changes` has a method for each attribute the catalogue marks as settable, with the attribute's name and documentation.
A method takes the attribute's value and returns the `Changes` with it added, or replaced if it was already there.
The order in which the methods are called makes no difference.

An attribute that cannot be set has no method.

`Changes` is `Copy`, and can be applied any number of times.
Its `Debug` output shows the attributes that have been added, in the catalogue's order.

### Values

A value replaces the attribute's current value as a whole.
Adding one flag to those a file already has means reading the flags first and setting the combination.

Setting some attributes does something their values do not suggest, such as changing another attribute.
The catalogue describes these effects (`attribute-catalogue` § Effects of setting), and each method's documentation includes those of its attribute.

### Storage

The kernel expects the values one after another in its own order, with nothing between them.
`Changes` keeps them that way at all times: adding a value moves the later ones along to make room.
Applying it passes the values to the kernel as they are.

The values are in an array large enough for every settable attribute, whose size is computed from the catalogue.
The array is cleared when a `Changes` is created, which costs less than a hundredth of the system call and lets the code that manages the values be free of `unsafe`.

## Applying changes

| Method | Changes | A symbolic link at the end of the path |
|--------|---------|----------------------------------------|
| `apply(path)` | The object at a path | Is followed |
| `apply_symlink(path)` | The object at a path | Is changed itself |
| `apply_at(directory, path)` | The object at a path relative to an open directory | Is followed |
| `apply_symlink_at(directory, path)` | The object at a path relative to an open directory | Is changed itself |
| `apply_fd(file)` | An open file or directory | — |

These mirror the functions that read one file, and treat paths in the same way.

`apply_fd` passes the borrowed descriptor to the system call layer as `Target::Fd`.
An open file or directory can be changed even if it was opened only for reading, because the kernel checks the caller's rights to the object rather than how it was opened.

Applying a `Changes` with nothing in it still makes the system call, so a path that does not exist is an error whatever the changes are.

## Errors

A failed call returns the system's error as a `std::io::Error`.
It does not say which attribute was refused.

Apple does not document whether the other changes take effect when one is refused.
The documentation of `Changes` tells callers not to depend on either.

## What is checked by review

These have no test, so a change that touches them needs a reviewer to check them:

- the documentation of `Changes` and of its methods, and that the methods' signatures are readable (WRITE-COLLECT-004, WRITE-ERR-003, WRITE-API-002);
- where `Changes` is public (WRITE-API-001).

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|----------|--------|------------------------|-----------|
| Separate from `Metadata` | `Changes` collects only what the caller sets | Setters on `Metadata`, written back to the file | Writing back what was read could overwrite another program's changes to attributes the caller never touched. `setattrlist` also rejects the layout of what was read, so the values would be packed again. |
| Name of the method for open files | `apply_fd` | `apply_file` | It accepts an open directory too, while `file` elsewhere in the library means an object that is not a directory. |
| Style of the methods | Take and return `Changes` by value | Take `&mut self`, as `std::fs::OpenOptions` does | A chain can be stored in a variable. It is also the style of `std::fs::FileTimes`. |
| When values are packed | As they are added | When applied, into a second buffer; once, by a `build` method that ends the chain | Applying to many files then does no work beyond the system call. Moving values to make room takes about 4 ns for two attributes and 120 ns for all of them in the least favourable order, against several microseconds for the call, which does not justify a second type and a further step. |
| Memory for the values | A cleared array | `MaybeUninit` | Clearing 180 bytes takes a few nanoseconds, and no `unsafe` code is needed to track which are initialized. |
| Applying nothing | Makes the system call | Returns at once | The result for a missing path does not depend on what was added. |
| Volumes | Not supported | Setting a volume's name | It is the only volume attribute that can be set, and renaming volumes is a non-goal. |

## Open Questions & Future Decisions

### Deferred

1. Building a `Changes` from what was read, to copy attributes from one file to another.
   A caller can do this with one accessor and one method per attribute.

## Relies on

- Which attributes have a method, and the methods' names, types, documentation, and deprecation (`attribute-catalogue` § Table macro, § Facts recorded for each attribute, CAT-TABLE-006, CAT-TABLE-010, CAT-DEPR-002).
  Pinned by `every_attribute_is_set_whatever_the_order` in `tests/writing/main.rs` and the compile-failure test in `tests/ui/writing`; documentation and deprecation are unpinned.
- The order and size of values, and their conversion to bytes (`attribute-catalogue` § Catalogue rows, CAT-TABLE-003, CAT-TABLE-011, CAT-TYPE-003).
  Pinned by `every_attribute_is_set_whatever_the_order` in `tests/writing/main.rs`.
- The options and other constants passed to the system calls come from the catalogue (`attribute-catalogue` § Constants from `libc`).
  Pinned by `every_method_changes_the_right_object` in `tests/writing/main.rs`.
- Handling of paths (`reading` § Paths, READ-ERR-002, READ-ERR-003).
  Pinned by `failures_are_reported` in `tests/writing/main.rs`.
- The format of the values, and the treatment of symbolic links (Apple, `setattrlist(2)` § Description).
  Pinned by `every_attribute_is_set_whatever_the_order` and `every_method_changes_the_right_object` in `tests/writing/main.rs`.
- What setting an attribute does beyond its value, including to other attributes (`attribute-catalogue` § Effects of setting).
  Pinned by `attributes_affect_each_other_as_documented`, `every_attribute_is_set_whatever_the_order`, and `some_classes_need_data_protection` in `tests/writing/main.rs`.

## References

- `high-level-design` § Concepts, § Setting uses one ordinary type, § zerocopy provides the byte-to-type conversions, § `libc` stays internal
