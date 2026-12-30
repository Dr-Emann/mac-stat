# Reading Specs

Design: `reading-design.md`.

Shared terms follow the HLD's [Concepts](../../high-level-design.md#concepts).
A "single read" is a call to `metadata`, `symlink_metadata`, `metadata_at`, `symlink_metadata_at`, or `metadata_fd`, and a "bulk read" is the sequence of batches from one call to `read_directory`.
The selection of a buffer or a read is the type parameter of the buffer.

## Single reads

- [x] **READ-SINGLE-001**: When `metadata` is given a path and a `MetadataBuffer`, it shall return the `Metadata` of the object at that path, following a symbolic link at the end of the path.
- [x] **READ-SINGLE-002**: When `symlink_metadata` is given a path and a `MetadataBuffer`, it shall return the `Metadata` of the object at that path, and of the link itself if the object is a symbolic link.
- [x] **READ-SINGLE-003**: When `metadata_at` or `symlink_metadata_at` is given an open directory, a relative path, and a `MetadataBuffer`, it shall behave as `metadata` or `symlink_metadata` respectively, with the path resolved from that directory.
- [x] **READ-SINGLE-004**: When `metadata_fd` is given a descriptor for an open file or directory and a `MetadataBuffer`, it shall return the `Metadata` of that object.
- [x] **READ-SINGLE-005**: When a single read is made with a selection that describes volumes, it shall return the `Metadata` of the volume that contains the object.
- [x] **READ-SINGLE-006**: When a single read is made with a `MetadataBuffer` that has been used before, its result shall not depend on the earlier reads.
- [x] **READ-SINGLE-007**: `MetadataBuffer` shall hold at least as many bytes as the largest result its selection can have (META-LAYOUT-005).
- [x] **READ-SINGLE-008**: If the kernel reports that the full size of a single read's result is more than the `MetadataBuffer` holds, then the read shall return an error of kind `InvalidData`.

## Bulk reads

- [x] **READ-BULK-001**: `BulkBuffer` shall accept only selections that can be used for bulk reads (META-DECL-007, META-DECL-008).
- [x] **READ-BULK-002**: A bulk read of a directory opened for the purpose shall yield exactly one item for each directory entry present throughout the read, counting hard links separately, excluding `.` and `..`, and leaving the inclusion of entries added or removed during the read to the filesystem.
- [x] **READ-BULK-003**: `Batches::next_batch` shall return `None` when the directory has no more entries, and a batch otherwise.
- [x] **READ-BULK-004**: When a bulk read ends or is abandoned, the same `BulkBuffer` shall be usable to read the same or another directory.
- [x] **READ-BULK-005**: The items yielded by a batch shall remain usable until the next batch is requested, including while other items of the batch are in use.
- [x] **READ-BULK-006**: `BulkBuffer::new` shall make the buffer that `BulkBuffer::with_capacity` makes for 32 KB (READ-BULK-007).
- [x] **READ-BULK-007**: `BulkBuffer::with_capacity` shall make a buffer of the requested size, or of the size of the largest record its selection can have (META-LAYOUT-005) with the kernel's padding if that is larger.
- [x] **READ-BULK-008**: When the kernel reports an error in a record of a batch, the batch shall yield for it an `EntryError` with the directory entry's name and the kernel's error, and shall yield the items after it.
- [x] **READ-BULK-009**: If a record of a batch fails the layout check (META-CHECK-001, META-CHECK-002, META-CHECK-005) but its length is at least 4 bytes and lies within the buffer, then the batch shall yield for it an `EntryError` without a name and of kind `InvalidData`, and shall yield the items after it.
- [x] **READ-BULK-010**: If the length of a record of a batch is less than 4 bytes or extends beyond the buffer, then the batch shall yield an `EntryError` without a name and of kind `InvalidData`, and then end.
- [x] **READ-BULK-011**: `EntryError` shall implement `std::error::Error` and convert to a `std::io::Error` that has the same kind and, for an error from the kernel, the same system error code.
- [x] **READ-BULK-012**: `EntryError` shall own the directory entry's name, so that it can outlive the batch it came from.
- [x] **READ-BULK-013**: When a batch is dropped with items remaining, the next batch shall start after the dropped batch's last record.
- [x] **READ-BULK-014**: When an object in a directory is a symbolic link, a bulk read shall yield the attributes of the link itself.
- [x] **READ-BULK-015**: When `Batches::next_batch` is called after a call that returned an error, it shall read from the open directory's current position, which the failed call shall not have moved.

## Errors and paths

- [x] **READ-ERR-001**: If a system call made by a single read or by `Batches::next_batch` fails, then the read shall return a `std::io::Error` with the system's error code.
- [x] **READ-ERR-002**: If a path given to a single read contains a NUL, then the read shall return an error of kind `InvalidInput` without making a system call.
- [x] **READ-ERR-003**: If a path given to a single read is longer than the system's limit, then the read shall return an error with the system error code `ENAMETOOLONG`.
- [x] **READ-ERR-004**: If the result of a single read fails the layout check (META-CHECK-001, META-CHECK-002, META-CHECK-005), then the read shall return an error of kind `InvalidData`.

## Memory

- [x] **READ-MEM-001**: `MetadataBuffer` and `BulkBuffer` shall hold their memory as `MaybeUninit`, and shall not clear it when they are created or reused.
- [x] **READ-MEM-002**: The library shall treat memory in a `MetadataBuffer` or `BulkBuffer` as initialized only where it lies within the length the kernel reported for a record held in the buffer.
- [x] **READ-MEM-003**: Single reads and bulk reads shall not allocate memory, except to report an error.

## Requests

- [x] **READ-REQ-001**: Single reads and bulk reads shall use the full request including implicit attributes (META-LAYOUT-001, META-LAYOUT-002, META-LAYOUT-007, and for bulk reads META-SOUND-008) with `FSOPT_PACK_INVAL_ATTRS` and `FSOPT_ATTR_CMN_EXTENDED`, and single reads also with `FSOPT_REPORT_FULLSIZE`.

## Public items

- [x] **READ-API-001**: `metadata`, `symlink_metadata`, `metadata_at`, `symlink_metadata_at`, `metadata_fd`, `read_directory`, `MetadataBuffer`, and `BulkBuffer` shall be public at the library's top level, and `Batches`, `Batch`, and `EntryError` in its `bulk` module and not at its top level.
- [x] **READ-API-002**: The documentation of `read_directory` shall state that reading starts from the open directory's position, and that a mount point is described by the directory underneath the mounted volume.
