# High-Level Design: mac-stat

## Problem

macOS can return exactly the attributes a program asks for, for one file or volume (`getattrlist`) or a whole directory (`getattrlistbulk`), and can set several at once (`setattrlist`).
This avoids a `stat` call per directory entry and reaches attributes `stat` does not have, such as added time, clone ID, and data protection class.

The calls are hard to use safely.
The result is a packed buffer whose layout depends on what was requested, what the filesystem supports, and what kind of object was found.
Values are only 4-byte aligned, and names are stored by relative offset.
Hand-written parsers either get these rules wrong or pay for a decoding pass that discards much of the performance the calls offer.

## Approach

The caller names the attributes they want in a macro.
From their list the macro generates a type with the name the caller chose, called a selection, which carries the set of attributes it names and has no values.
A read returns the library's own `Metadata` type with the selection as its parameter, such as `Metadata<'_, Entry>`.
It borrows the buffer the kernel wrote, whose layout the library computes from that set at compile time.
Accessors are grouped by the kind of object they apply to.
Reading an attribute is a check of the returned-attributes bitset and a load from the buffer the kernel wrote; there is no decoding pass.

Setting needs no selection.
The library's `Changes` type has a method for each attribute that can be set, and applies the ones the caller chose in one system call.

## Target Users

Rust developers writing macOS software that reads metadata for many files, such as file indexers, backup and sync tools, disk-usage analysers, and `ls` or `find` replacements.
They need speed close to hand-written C without writing `unsafe` code or learning the buffer format.

## Goals

- Reading a selected attribute costs no more than equivalent hand-written C.
- A successful bulk read borrows entries in place without allocating per entry.
  Reporting an error can allocate owned error information.
- Safe code cannot read uninitialized memory, read outside an entry, or get a value the kernel did not report as returned.
- Safe code cannot cause undefined behaviour through any public item, including those hidden from the documentation.
- A crate that denies or forbids unsafe code can use the whole library, including the `selection!` macro, because nothing the macro generates is `unsafe`.
- An entry too short for the expected layout, or a reference that leads outside an entry's variable-length data, produces an error or `None`, never a wrong value.
- Selecting an unsupported combination of attributes is a compile error where the combination can be known at compile time.

## Non-Goals

- **Fork information.** The deprecated `ATTR_FORK_*` attributes, the fork count and fork list, and the resource fork's sizes are not supported.
  Extended common attributes, which the kernel requests through the same field, are supported.
- **Renaming volumes.** Volume attributes are read-only here, although the kernel can set a volume's name.
- **Access control list parsing.**
- **Paths in bulk reads.** Full, relative, and no-firmlink paths are available only when reading a single file.
- **Platforms other than macOS,** and emulation on filesystems that do not support these calls.
  Compiling the library for another platform fails with an error that says so.
- **Directory tree walking.** The library reads one directory; recursion belongs to the caller.

## Tenets

When two conflict, the higher one wins.

- **A provably correct layout over the last few cycles.** Spend a branch or a comparison to rule out a misread buffer, even on a hot path.
- **The kernel's representation over a friendlier one.** Expose the types and meanings the system calls use, and leave conversion to the caller.
- **Compile-time rejection over runtime flexibility.** Prefer a narrower API that cannot express a mistake to a broader one that reports it.

## System Design

```mermaid
graph TD
    A[Attribute catalogue] --> M[Metadata types]
    A --> W[Writing]
    M --> R[Reading]
    R --> K[(getattrlist / getattrlistbulk)]
    W --> S[(setattrlist)]
```

- **Attribute catalogue:** one definition per supported attribute, giving its request bit, value type, section, position in kernel order (which is not always bit order), whether it can be set, and where it can be requested.
  Everything else derives from it.
- **Metadata types:** the macro for declaring a selection, the generated layout, the layout check, the accessors, and `Debug` output.
  `Debug` on an entry or a section view shows every selected attribute, with `None` for those not returned.
- **Reading:** the functions that read a file or volume by path, by descriptor, or relative to a directory, and the one that reads a directory's entries in bulk; and the reusable buffers they fill and lend results from.
- **Writing:** the type that collects changes to attributes, and the calls that send them to the kernel.

### Buffer layout

```text
file:       [length | returned set | error | common] [file section]      [extended section] [names, paths]
directory:  [length | returned set | error | common] [directory section] [extended section] [names, paths]
volume:     [length | returned set | common]         [volume section]                       [names, paths]
```

The library describes each section as a struct with a field for every attribute the section can have, in the catalogue's order.
Fields for attributes that were not requested are zero-sized.
The kernel packs the requested attributes in the same order, so the struct's field offsets, which are known at compile time, are also the offsets in the kernel's buffer.

One entry's buffer is a fixed header and common section followed by an unsized tail of bytes.
The remaining sections are found within the tail, so a reference to the buffer covers exactly the bytes the kernel wrote for that entry.
`Metadata` holds that reference.
A section the selection does not request takes no space.

### Access by section

```rust
let modified = entry.modified_time();                  // common: Option<T>
let length = entry.file()?.data_length()?;             // file: Option<section>, then Option<T>
let children = entry.directory()?.entry_count()?;      // directory: the same
let clone = entry.extended().clone_id();               // extended: section always present
let free = volume.volume().space_available();          // volume selections only: section always present
```

`Metadata` and the section views are small `Copy` values that borrow the buffer.
A view, or a string read from it, can outlive the `Metadata` it came from, but not the buffer.
The views are ordinary library types with the same parameter as `Metadata`, such as `File<'_, Entry>`, so callers can name them in their own signatures.
Calling an accessor for an attribute the selection does not include is a compile error that names the attribute.

## Key Design Decisions

### Metadata is a view of the kernel buffer

Accessors read directly from the bytes the kernel wrote and return values by copy, because the kernel aligns to only 4 bytes.
Decoding into a naturally aligned struct would allow references to fields but costs a branch and a copy per attribute per entry.
Computing every offset from the returned set on each access avoids both but makes every read slower.

### The macro is declarative and builds no new names

`selection!` is a `macro_rules!` macro, and every name it uses is either one the caller wrote or one the library defines.
The name of an attribute is also the name of a catalogue item, so the macro looks up its bit and value type by path.
The macro expands to little more than the set of attributes the caller named.
The library defines one generic struct per section, and uses that set to decide which fields are zero-sized.
The order in which the caller lists attributes therefore does not affect the layout, and the catalogue does not have to be visible to other crates.

The library's types would be simpler if the macro generated the structs, or said for every attribute whether it is selected.
But then every selection would repeat the whole catalogue, and the macro holding the catalogue would have to be exported.

A procedural macro could sort attributes, build names, and give more precise errors, but needs a second crate and slows every dependent's build.
Joining identifiers in a declarative macro needs an unstable language feature or another dependency.

### Buffer fields are private to the library

Callers reach the buffer only through accessors, which check the returned set.
Code that a declarative macro generates belongs to the module that called it, so private fields on a generated type would still be readable there, including values the kernel did not return.
The types holding kernel data are therefore defined in the library, and the macro supplies only the selection they are parameterized by.

`Metadata` holds the reference to the buffer rather than being the buffer type itself.
The buffer type must be convertible from bytes, and that conversion is public on any public type, so exposing it would let callers build metadata from bytes the kernel never wrote.

A generated type wrapping the library's would let callers write `Entry<'_>` instead of `Metadata<'_, Entry>`, at the cost of a second copy of every accessor.

### Unsupported attributes keep their slot

Every read requests the returned-attributes set and passes `FSOPT_PACK_INVAL_ATTRS`, so attributes the filesystem does not support still occupy space.
This is what makes offsets within a section constant.
The returned set alone decides whether a value is meaningful; an accessor for an attribute that was not returned yields `None`.

### Accessors follow the sections

`file()` and `directory()` return `None` when the object is of the other kind, and an attribute accessor returns `None` when the filesystem did not supply that attribute.
Keeping the two apart tells the caller which happened, and the section is located once however many of its attributes are read.
Flat accessors on the entry would be shorter to call but would merge the two cases and repeat the object type check.
Common attributes stay directly on the entry because they apply to every object.

### Volumes have their own selections

A selection has either volume attributes or file, directory, and extended attributes, never both.
The kernel rejects a volume request that includes file or directory attributes, and silently omits extended ones, so the macro rejects all three combinations.
Volume selections may include the common attributes the kernel can safely supply for volumes, which describe the volume's root, and cannot be used for bulk reads.
The common `name` is not among them, because a bug in macOS can panic the kernel when a volume request asks for it; the volume section has a `name` of its own.

A read of a volume always returns the same sections, so every offset in it is constant.
Reading one through a path that is not a mount point describes the volume containing that path.

### Object type decides which section is present

The kernel writes the directory section for directories and the file section for everything else.
The returned set cannot stand in for the object type: `/dev` returns no bits for a request of only `ATTR_DIR_ENTRYCOUNT`, yet the section's 4 bytes are present.

Every read except a volume read therefore requests the object type, whether or not the caller selected it.
It determines whether each section is present and where the extended section starts, and without it a bulk read does not use the filesystem's native implementation.

Every read except a volume read also requests the error code that a bulk read reports for each entry.
Both values occupy space in the buffer, so requesting them always, rather than only where they are needed, gives a selection one layout for single and bulk reads.
The cost is 8 bytes per entry.

In a bulk read, an entry the kernel could not read has no object type returned.
The caller receives `Err(EntryError)` with the error and any available name in place of a `Metadata` view.

### The layout rests on documented rules

The library computes where each attribute is from what `getattrlist(2)` promises: attributes are packed in a fixed order, each is aligned to 4 bytes, and with `FSOPT_PACK_INVAL_ATTRS` every requested attribute is present.

The library checks each entry against the kernel's original returned set before excluding attributes it cannot locate.
It checks the length of the entry before exposing a view and the bounds of each reference when decoding it.
It does not compare the layout with where the kernel happened to put variable-length data, because the position of that data is not documented and could change.
An unexpected layout of sufficient length would therefore go unnoticed at runtime, so tests compare the layout with the running kernel.

Two cases where a slot may be missing are handled separately: paths are excluded from bulk reads, and when Finder information is not returned from a single-file read, everything after it is treated as unavailable.

### The buffer is uninitialized until the kernel fills it

Read buffers are `MaybeUninit` as a whole.
A successful call initializes every slot, including those of unsupported attributes, so individual fields need no separate tracking.
The returned length bounds what may be read, because the kernel truncates silently when the buffer is too small and still reports the truncated attributes as returned.

### Setting uses one ordinary type

Only 14 attributes can be set, all of them common, and their values take 180 bytes together.
One type therefore holds any combination, and the caller can decide at runtime which attributes to set.
An attribute that cannot be set has no method, so attempting to set it does not compile.

A selection, as for reading, would save part of those 180 bytes.
Reading needs a selection because the layout and the accessors follow from it; setting has no such need.

`setattrlist` accepts only the attributes being set, with no gaps, and rejects the returned-attributes set, so what was read cannot be passed to it.

### Extended attributes always use the extended option

Every read that includes extended attributes passes `FSOPT_ATTR_CMN_EXTENDED`.
The kernel uses one request field for either extended or fork attributes, and fork attributes are not supported.

### zerocopy provides the byte-to-type conversions

Conversions between kernel bytes and Rust types go through the `zerocopy` crate, so that layout requirements are checked by the compiler and `unsafe` code is confined to the system calls and the memory they fill.

The library's value types implement `zerocopy`'s traits publicly, so an incompatible release of `zerocopy` may require one here.
Hiding the traits would mean a second, private copy of each type.

### `libc` stays internal

The library uses the `libc` crate for the system's functions and constants, but no component's public API includes a type from it.
Callers therefore neither need `libc` nor have to match its version.
Where the system defines a structure that callers see, the library defines its own.

### Reading starts from functions

Every read is a function at the library's top level that takes what to read and the buffer to fill, such as `metadata(path, &mut buffer)` and `read_directory(&directory, &mut buffer)`.
A new user looking through the documentation finds the operations themselves, without first having to guess which type provides them.
The single reads are named after `std::fs::metadata` and `std::fs::symlink_metadata`, because a function named `read` would suggest that it returns a file's contents.

The buffer's type carries the selection, so the caller does not repeat it in each call.
The maximum entry size is known at compile time.
A bulk buffer's capacity is chosen at runtime.
Methods on the buffers would be as short to call, but would present storage as the way into the library.
Offering both would give two ways to do everything.

Applying a `Changes` remains a method, because the value the caller has built is what the operation acts on.

### The top level lists what callers start from

The library's top level holds the items a caller names to begin a task: the macro, the reading functions, the buffers, `Metadata`, `Changes`, the attribute modules, and the traits a caller can require.
Types that callers mostly receive from those items are in a module for their kind, such as `types`, `views`, and `bulk`.
Putting every type at the top level would give shorter paths, but would hide the few items a new user needs among many they rarely name.

### Attributes come from the newest macOS, and older versions still work

The library offers the attributes the newest version of macOS has, whichever version a program runs on.
On an older version, a selection or a `Changes` works if that version has every attribute it names and everything the library adds to requests.
Otherwise the kernel rejects the whole request, and the caller gets its error.

The library does not record which version introduced each attribute, so neither the compiler nor the documentation warns about one that is too new.
One program can run on several versions, so the compiler cannot know which attributes will be there.
A check when the program runs would only repeat the kernel's own, and would need a history of every attribute kept correct.

Tests run only on the newest version.

## Relies on

Each component's design says which of these its tests check.

- Section presence, attribute order, and slot packing follow macOS's own rules (Apple, `getattrlist(2)` § Attribute Buffer, § Volume Attributes, § Directory Attributes, § File Attributes; implementation in XNU `bsd/vfs/vfs_attrlist.c`).
- Bulk entry format and required attributes (Apple, `getattrlistbulk(2)` § Description).
- Settable attributes and the set buffer format (Apple, `setattrlist(2)` § Description).
- Conversion traits for packed types and types with an unsized tail (`zerocopy` crate, docs.rs).

## Success Metrics

- Bulk-reading a large directory is within 5% of an equivalent C program.
  `benches/reading.rs` measures this against the same system calls made directly.
- In an optimized build, the accessor of a fixed-size attribute in the common, directory, or file section compiles to a test of its bit and a load of its value.
  Reviewers check this in the compiled code.
- Layout tests pass on the newest macOS version against APFS and `/dev`, including a request whose section is present with no bits returned.

The project would be judged broken if any combination of selected attributes returned a value belonging to a different attribute.

## References

- `getattrlist(2)`, `getattrlistbulk(2)`, `setattrlist(2)`, and `<sys/attr.h>`
- XNU source: <https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_attrlist.c>
- `zerocopy`: <https://docs.rs/zerocopy>
