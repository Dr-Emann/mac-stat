---
parent: high-level-design
prefix: READ
---

# Reading

## Context and Design Philosophy

This component makes the system calls that read attributes.
It supplies memory for the kernel to write to, reports errors, and hands what was written to the metadata types, which check it.

It decides nothing about where attributes are.
It is the only part of reading that contains `unsafe` code, and that code is limited to the calls themselves, to viewing a buffer as the bytes the kernel fills, and to treating the bytes it wrote as initialized.

The caller creates the buffers and can reuse them for any number of reads.
There are two kinds: `MetadataBuffer` for one file or volume, and `BulkBuffer` for directories.
Both hold `MaybeUninit` memory, so creating one or reusing one never clears it.
Successful reads reuse this storage without allocating.
Reporting an error can allocate, for example to keep a copy of a directory entry's name.

## Reading one file or volume

```rust
let mut buffer = MetadataBuffer::<ObjectAttrs>::new();
let metadata = mac_stat::metadata("notes.txt", &mut buffer)?;
println!("{:?}", metadata.name());
```

`MetadataBuffer` holds memory for one read with a selection, which is its type parameter.
A read borrows the buffer until its `Metadata` is no longer used, and the next read overwrites it.

| Function | Reads | A symbolic link at the end of the path |
|--------|-------|----------------------------------------|
| `metadata(path, buffer)` | The object at a path | Is followed |
| `symlink_metadata(path, buffer)` | The object at a path | Is read itself |
| `metadata_at(directory, path, buffer)` | The object at a path relative to an open directory | Is followed |
| `symlink_metadata_at(directory, path, buffer)` | The object at a path relative to an open directory | Is read itself |
| `metadata_fd(file, buffer)` | An open file or directory | — |

Paths are anything that converts to a `Path`, and an open file or directory is supplied through `AsFd`.
`metadata_fd` passes the borrowed descriptor to the system call layer as `Target::Fd`.
The compiler infers the selection from the buffer, so a call does not name it.
The same functions read volumes: for a selection that describes volumes, the result is the volume that contains the object.

### Size of the buffer

A `MetadataBuffer` is large enough for any result, so a read never has to be repeated with a larger one.
It reserves one `MaxRecordStorage<S>`, which the metadata types size from the selection's slots and the longest value of each string or byte slice in it.
A selection with a name and a few times and sizes therefore needs a little over 1 KB, which suits the stack.
An access control list adds about 3 KB.

The read asks the kernel to report the full size of the result.
If that is more than the buffer holds, the read is an error, so a cut-off value is never returned.

### Paths

The path is copied to the stack with a NUL added.
A path longer than the system's limit is the error the system itself would give, and one containing a NUL is an invalid input.

## Reading a directory

```rust
let mut buffer = BulkBuffer::<ListingAttrs>::new();
for path in ["Documents", "Downloads"] {
    let directory = File::open(path)?;
    let mut batches = mac_stat::read_directory(&directory, &mut buffer);
    while let Some(batch) = batches.next_batch()? {
        for entry in batch {
            let entry = entry?;
            println!("{:?}", entry.name());
        }
    }
}
```

`BulkBuffer` holds memory for many records read with a selection, and accepts only selections that can be used for bulk reads.
`read_directory` borrows an open directory and the buffer, and returns a `Batches`.
When the `Batches` is no longer used, the caller can reuse the buffer for another directory.

Each call to `next_batch` makes one system call that writes as many records as fit in the buffer.
It returns `None` when there are no more.
Each directory entry except `.` and `..` yields one item in filesystem order.
Hard links to the same object yield separate items with distinct names.
The filesystem determines whether a directory entry added or removed during the read appears.

Reading starts from the position of the open directory, which is the beginning for one that has just been opened.
Two `Batches` that share an open directory also share its position.

After an error from `next_batch`, calling it again tries again from the same position.

### Batches

A `Batch` is an ordinary iterator.
The items it yields can be kept, collected, and compared until the next batch is requested, which overwrites the buffer.
The kernel has already advanced past the directory entries in the batch, so dropping the batch early skips its remaining items.

The metadata for a symbolic link describes the link itself.

### Entries that cannot be read

The items of a batch are `Result`s.
When a record reports an error, that item is an `EntryError` with the directory entry's name and the system's error, and the items after it are unaffected.

A `LayoutMismatch` from the record check becomes an `EntryError` without a name.
If the record's own length is impossible, there is no way to find the next record, so the batch ends after the error.

`EntryError` owns the name, so it can be returned from a function or kept after the batch, which matters for error types that cannot borrow.
It converts to `std::io::Error`, which keeps the system's error code but not the name, so `?` works in functions that return one.

### Size of the buffer

A `BulkBuffer` is on the heap, because it is too large for the stack.
`new` makes one of 32 KB, and `with_capacity` one of another size.
With either, a size too small for the largest possible record of the selection and its padding is raised to that size, so a read cannot fail because one record does not fit.
The kernel starts every record of a bulk read at a multiple of 8 bytes, so a record can be followed by up to 4 bytes of padding, which its length includes.
Apple does not document what happens when a record fits but its padding does not, so the smallest size leaves room for both.

### Mount points

For a directory on which a volume is mounted, a bulk read returns the attributes of the directory underneath, not of the volume's root.
A single read of the same path returns those of the volume's root.

## Errors

Every fallible function returns `std::io::Error`, except that items of a batch have `EntryError`.

| Cause | Error |
|-------|-------|
| The system call fails | The system's error |
| The path contains a NUL | `InvalidInput` |
| The result is larger than the buffer, or fails the layout check | `InvalidData` |

An attribute the filesystem does not support is not an error; its accessor returns `None`.
A path attribute is an exception: if the object's path is longer than the system's limit, the kernel fails the whole read with `ENOSPC`.

A bit that the running version of macOS does not know makes the kernel reject the whole request with `EINVAL`.

## Requests

Single and bulk reads use the full request masks from the metadata component, including any implicit access mask needed to detect a skipped Finder information slot.
Both buffers use the same selection layout to size their storage.
The system calls take the following options.

| Option | Single | Bulk | Purpose |
|--------|--------|------|---------|
| `FSOPT_PACK_INVAL_ATTRS` | Yes | Yes | Keeps a slot for unsupported attributes, which the layout depends on |
| `FSOPT_ATTR_CMN_EXTENDED` | Yes | Yes | Makes the kernel read the fifth mask as extended attributes, and allows `generation_count` and `document_id` |
| `FSOPT_REPORT_FULLSIZE` | Yes | No | Reveals a result that did not fit |
| `FSOPT_NOFOLLOW` | For the `symlink` functions | No | Reads a link rather than its target |

## Where the types are

The reading functions, `MetadataBuffer`, and `BulkBuffer` are at the library's top level.
`Batches`, `Batch`, and `EntryError` are in a `bulk` module, because callers receive them from `read_directory`.
Both follow `high-level-design` § Reading starts from functions and § The top level lists what callers start from.

## What is checked by review

These have no test, so a change that touches them needs a reviewer to check them:

- that memory is treated as initialized only within the length the kernel reported (READ-MEM-002);
- that memory is not cleared (READ-MEM-001);
- where the functions and types are public (READ-API-001);
- the documentation of `read_directory` (READ-API-002).

The first is the most important, because a mistake there could read uninitialized memory.
Tests check only that impossible lengths are rejected.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|----------|--------|------------------------|-----------|
| Order of arguments | What to read, then the buffer | The buffer first | It follows the system calls, and what differs between calls comes first. |
| Name of the function for open files | `metadata_fd` | `metadata_file` | It accepts an open directory too, while `file` elsewhere in the library means an object that is not a directory. |
| Name of the buffer for one result | `MetadataBuffer` | `Buffer` | `Buffer` alone, imported at the top of a file, does not say what it holds. |
| Name of what `read_directory` returns | `Batches` | `Entries` | It yields batches, and is not an iterator of entries. |
| Memory for reads | Buffers the caller creates and reuses | A result that owns its memory; a closure given the metadata | Reuse avoids moving up to several kilobytes per single read, and an allocation per directory when walking a tree. A closure makes early returns and `?` awkward. |
| Uninitialized memory | `MaybeUninit` | Clearing the memory when a buffer is created | Clearing would cost a write of the whole buffer that the kernel then repeats. |
| Size of `MetadataBuffer` | The largest possible result, known at compile time | A size the caller chooses; growing and retrying | The caller cannot choose wrongly and there is no second system call. |
| Iterating a directory | Batches, each an ordinary iterator | One entry at a time from a lending `next` | Iterator adapters work, and entries of a batch can be compared with each other. |
| Unreadable entries | An error item with the name | A `Metadata` with only a name | It cannot be mistaken for a file whose attributes are unsupported. |
| Owner of the directory | Borrowed | Owned by `Batches` | A caller usually needs the open directory during iteration, to open entries relative to it. |
| Default size for bulk reads | 32 KB | 4 KB to 1 MB | Reading 20,000 files on APFS was no faster with more, and 50% slower with 4 KB. |
| Symbolic links | Separate functions | A parameter; following only | The names follow `std::fs::symlink_metadata`, and most callers never see the choice. |
| Name in `EntryError` | Owned | Borrowed from the buffer | A borrowed name would stop `?` from working with `Box<dyn Error>` and similar types. Copying it costs an allocation only when there is an error. |
| Error type | `std::io::Error` | A type of the library's own | Callers already handle it, and the system's error code stays available. |

## Open Questions & Future Decisions

### Deferred

1. Accepting a `CStr` as a path without a copy.
   Names from a bulk read are `CStr`s, and passing one to `metadata_at` means converting it to a `Path` first.

## Relies on

- The masks to request, the record check, the error code, and the bounds on a selection come from the metadata types (`metadata-types` § How the reading component uses this one, § Slots of a section, META-LAYOUT-001, META-LAYOUT-002, META-LAYOUT-007, META-CHECK-001 to META-CHECK-006, META-GET-008, META-DECL-007, META-DECL-008, META-DECL-011, META-SOUND-008).
  Pinned by `every_function_reads_the_right_object` in `tests/reading/single.rs`, `single_and_bulk_reads_include_the_implicit_access_mask` in `tests/reading/bulk.rs`, `an_unreadable_entry_does_not_affect_the_others` in `src/reading/tests.rs`, and the compile-failure tests in `tests/ui/reading`.
- The attributes to request arrive in the catalogue's type for the kernel's `attribute_set_t` (`attribute-catalogue` § Structures).
  Pinned by `every_function_reads_the_right_object` in `tests/reading/single.rs`.
- The name in an `EntryError` is read with the accessor for `name`, which works for an unreadable directory entry (`metadata-types` § Accessors, § Checking a record, META-GET-001, META-GET-007).
  Pinned by `an_unreadable_entry_does_not_affect_the_others` in `src/reading/tests.rs`.
- The options and other constants passed to the system calls come from the catalogue (`attribute-catalogue` § Constants from `libc`).
  Pinned by `every_function_reads_the_right_object` in `tests/reading/single.rs`.
- The size of the largest possible record determines the size of a single-read buffer and the minimum capacity of a bulk buffer before padding (`metadata-types` § Layout, META-LAYOUT-005).
  Pinned by `a_path_of_the_greatest_length_fits` and `a_long_access_control_list_fits` in `tests/reading/single.rs`.
- How the calls report size, errors, and the end of a directory (Apple, `getattrlist(2)` § Description, § Return Values, § Errors; `getattrlistbulk(2)` § Description, § Return Values).
  Pinned by `failures_are_reported` in `tests/reading/single.rs` and `directories_are_read_completely_with_one_buffer` in `tests/reading/bulk.rs`.
- The records of a bulk read follow one another, each starting with its length, and every request must include the returned-attributes set and the name (Apple, `getattrlistbulk(2)` § Description).
  The format is pinned by `directories_are_read_completely_with_one_buffer` in `tests/reading/bulk.rs`; which attributes are required is unpinned.
- Every record of a bulk read starts at a multiple of 8 bytes, which decides the smallest size of a `BulkBuffer` (Apple, `getattrlistbulk(2)` § Description).
  Unpinned.
- A bulk read that fails leaves the open directory's position where it was (Apple, XNU `bsd/vfs/vfs_attrlist.c`; the man page does not say so).
  Pinned by `a_failed_batch_can_be_tried_again` in `tests/reading/bulk.rs`.
- The longest path accepted (Apple, `PATH_MAX` in `<sys/syslimits.h>`, and `ENAMETOOLONG` in `getattrlist(2)` § Errors).
  Pinned by `failures_are_reported` in `tests/reading/single.rs`.

## References

- `high-level-design` § Concepts, § System Design, § Unsupported attributes keep their slot, § Object type decides which section is present, § The buffer is uninitialized until the kernel fills it, § Extended attributes always use the extended option, § `libc` stays internal, § Reading starts from functions, § The top level lists what callers start from
