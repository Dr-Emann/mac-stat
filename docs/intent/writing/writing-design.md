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

Some attributes behave in ways their values do not suggest, and their documentation says so:

- `access_mask` ignores the file type, so a value read from a file can be set unchanged.
- `changed_time` is ignored by the kernel.
- `backed_up_time` is accepted but not stored by APFS.
- `modified_time` also moves `created_time` back, if it is set to an earlier time and `created_time` is not set in the same call.
- `finder_info` and `flags` both record whether an object is hidden, so setting one changes the other.
  When both are set in one call and disagree, `finder_info` decides.
- `flags` can unlock an object in the same call that changes its other attributes, although changing those alone would fail.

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
| `apply_file(file)` | An open file or directory | — |

These mirror the methods of `Buffer`, and treat paths in the same way.

An open file can be changed even if it was opened only for reading, because the kernel checks the caller's rights to the object rather than how it was opened.

Applying a `Changes` with nothing in it still makes the system call, so a path that does not exist is an error whatever the changes are.

## Errors

A failed call returns the system's error as a `std::io::Error`.
It does not say which attribute was refused.

Apple does not document whether the other changes take effect when one is refused.
The documentation of `Changes` tells callers not to depend on either.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|----------|--------|------------------------|-----------|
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
- The order and size of values, and their conversion to bytes (`attribute-catalogue` § Attribute lists, CAT-TABLE-003, CAT-TABLE-011, CAT-TYPE-003).
  Pinned by `every_attribute_is_set_whatever_the_order` in `tests/writing/main.rs`.
- The options and other constants passed to the system calls come from the catalogue (`attribute-catalogue` § Constants from `libc`).
  Pinned by `every_method_changes_the_right_object` in `tests/writing/main.rs`.
- Handling of paths (`reading` § Paths, READ-ERR-002, READ-ERR-003).
  Pinned by `failures_are_reported` in `tests/writing/main.rs`.
- The format of the values, and the treatment of symbolic links (Apple, `setattrlist(2)` § Description).
  Pinned by `every_attribute_is_set_whatever_the_order` and `every_method_changes_the_right_object` in `tests/writing/main.rs`.
- `changed_time` is ignored, and setting an earlier `modified_time` moves `created_time` (Apple, `setattrlist(2)` § Description).
  The first is pinned by the catalogue's `the_kernel_still_ignores_changed_time`; the second by `attributes_affect_each_other_as_documented` in `tests/writing/main.rs`.

## References

- `high-level-design` § Setting uses one ordinary type, § zerocopy provides the byte-to-type conversions, § `libc` stays internal
