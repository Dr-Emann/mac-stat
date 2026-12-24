---
parent: high-level-design
prefix: META
---

# Metadata Types

## Context and Design Philosophy

This component turns a list of attribute names into typed access to a buffer the kernel wrote.
It owns the `selection!` macro, the layout computed from a selection, the check that a buffer has that layout, the accessors, and `Debug` output.

It makes no system calls.
The reading component does that, and uses this one to choose what to request and to check what comes back.

A wrong offset would silently return another attribute's value, so offsets are never written by hand.
They are computed from the catalogue, and every buffer is checked to be long enough for them before any accessor can use it.
The component performs no unsafe operations: it has no `unsafe` blocks, so a mistake in its own code cannot read outside the entry.
Only its tests have any, to call the kernel directly.
Nothing it generates in a caller's crate is `unsafe` either, so a crate that forbids unsafe code can declare selections and read with them; how it stays sound without trusting the caller is covered under *Soundness of a selection*.

## Declaring a selection

```rust
mac_stat::selection! {
    /// What the indexer needs to know about each file.
    pub struct Entry {
        common { name, modified_time, file_id }
        file { data_length }
        extended { clone_id }
    }
}

mac_stat::selection! {
    struct Disk {
        common { device_id, created_time }
        volume { name, space_available }
    }
}
```

One macro declares both kinds of selection.
A selection with a `volume` section, even an empty one, describes volumes, and its common attributes are those of the volume's root directory; any other selection describes objects, meaning files, directories, and everything else with a path.

The sections are `common`, `directory`, `file`, `extended`, and `volume`.
Sections, and attributes within them, may be listed in any order.
Attributes and documentation written on the declaration are kept on the generated type.

The generated type, which the rest of this document also calls the selection, is an empty enum that is never constructed.
It exists to be a type parameter, as in `Metadata<'_, Entry>`.

### Rejected selections

Each of these fails to compile:

| Selection | Message |
|-------------|---------|
| An attribute the section does not have | The compiler's own, naming the attribute |
| An attribute listed twice | Conflicting implementations, naming the attribute and the selection |
| `volume` together with `directory`, `file`, or `extended` attributes | "the attribute `data_length` cannot be read for a volume" |
| `volume` together with a common attribute not allowed for volumes, because the kernel cannot supply it or, for `name`, cannot be asked for it safely (`attribute-catalogue` § A kernel bug excludes `name` from volume selections) | The same |

A selection can be used for bulk reads if every attribute in it is allowed in them and it includes `name`, which macOS requires in every bulk request.
A selection that does not meet this is still valid, and is rejected only where it is used for a bulk read, with a message naming the attribute.

A deprecated attribute causes one warning where it is selected and one at each use.

### What the macro generates

For the generated type, the macro implements traits that give:

- a list of the attributes selected, as types;
- the selection's name, for `Debug`;
- byte array types with the sizes of the common section, the directory section, the file section, and the largest possible entry;
- which attributes are selected, one implementation of `Selects` per attribute;
- whether the selection describes objects or volumes.

The array types have to come from the macro, because stable Rust cannot use a generic parameter's constant as an array length.
Everything else about the layout is computed in the library, starting with the set of attributes selected, as one mask per section, which comes from the list.

### Functions over several selections

`Selects` is public, so a function can accept the metadata of any selection that has the attributes it needs:

```rust
fn is_large<S>(entry: Metadata<'_, S>) -> bool
where
    S: DescribesObjects + Selects<file::data_length>,
{
    entry.file().and_then(|file| file.data_length()).is_some_and(|length| length > 1 << 30)
}
```

The bound `DescribesObjects` is needed because the compiler cannot infer it from the attribute's section.
Its counterpart for volumes is `DescribesVolumes`, and `BulkReadable` covers selections that can be used for bulk reads.

`Selection` is the trait every selection implements.
It is public because it appears in the library's signatures, but its items are hidden from the documentation, as are the other generated implementations.

### Soundness of a selection

`Selection` carries types whose sizes the rest of the library computes with:

| Type | Size |
|------|------|
| `Common` | The common section, with the error code for selections that describe objects |
| `Directory` | The directory section |
| `File` | The file section |
| `Largest` | The largest possible entry |

If `Largest` were too small, a read would ask the kernel to write past the buffer.
If one of the others had the wrong size, accessors would miss slots or read them from the wrong place.
It also carries the list of attributes to request and whether the selection describes objects or volumes.
A pair that do not belong together would let a read make a request the library must never make, such as the volume request for `name` that faults the kernel (`attribute-catalogue` § A kernel bug excludes `name` from volume selections).
A list that includes a path would give wrong values if it were used for a bulk read, where the kernel can leave out the path's slot.
`selection!` always sets them all correctly, but a declarative macro can grant no privilege a hand-written implementation lacks, so the library cannot assume they are right.

The library therefore checks them rather than trusting them.

The list of attributes is the only statement of what a selection includes.
The masks, the layout, and whether the selection can be used for bulk reads all come from it, so they cannot disagree.
The trait for such a list is sealed, and the library implements it only for lists of the catalogue's attributes, so a list cannot name anything else.

The trait requires all four to be plain bytes: every bit pattern is valid, there is no padding or interior mutability, and the alignment is 1.
`selection!` makes each of them a byte array, but any type that meets these requirements behaves the same.

A library-defined blanket implementation gives every `Selection` a constant that holds only if both of these are true:

- Every attribute in the list is one the catalogue allows for the selection's `KIND`: for volumes, the volume attributes and the common attributes allowed for volumes; for objects, any attribute except the volume ones.
- `Common`, `Directory`, `File`, and `Largest` have exactly the sizes computed for the list and `KIND`.

Choosing the attributes to request evaluates that constant, and so does the check that builds a `Metadata`.
Every system call that reads needs the first, even if the caller never looks at the result, so a selection that breaks either rule fails to compile instead of causing undefined behaviour or a forbidden request.
The compiler evaluates the constant when it builds code that reads with the selection, so `cargo build` reports the error and `cargo check` does not.

Choosing the attributes to request for a bulk read also evaluates a second constant, which holds only if the selection describes objects and its list includes `name`.
The bounds on bulk reads already require the traits that say so, but a hand-written selection can implement those falsely.

The caller cannot override the blanket implementations, so the guarantee holds for a hand-written `Selection` as much as for the macro's, and it needs no `unsafe` code, which keeps the library usable from a crate that forbids unsafe code.

The other generated traits need no such check.
`Selects`, `DescribesObjects`, and `DescribesVolumes` carry no size, and every read through them is guarded by the returned set and bounds-checked against the buffer.
A false implementation therefore gives `None` for an attribute that was not requested, and cannot read outside the entry.
Only `Attribute` adds a requirement on its contents, and the catalogue seals it so that callers cannot implement it at all (`attribute-catalogue` § Attribute markers).

## Layout

A buffer is described by one generic type, private to the library:

| Field | Size | Content |
|-------|------|---------|
| length | 4 | The entry's total length |
| returned set | 20 | One mask each for common, volume, directory, file, and extended attributes |
| common | Known at compile time | The error code, for selections that describe objects, then the common attributes |
| tail | The rest | The remaining sections, then variable-length data |

Every field can be read at any address, so the buffer does not have to be aligned.

The set requested from the kernel is the set selected, plus the object type and error code for selections that describe objects, and `ATTR_VOL_INFO` for selections that describe volumes.
The object type and error code take space whether or not the caller selected them, and callers can read the object type only if they selected it.

Within a section, an attribute's offset is the sum of the slot sizes of the requested attributes before it in the catalogue's order.
Slot sizes are all multiples of 4, so there is no padding to account for.

The first section in the tail is the volume section, or the directory or file section according to the object type.
The extended section follows it, so its position is one of two constants.

The largest possible entry has the larger of the directory and file sections, and the longest value of every string and byte slice, each rounded up to a multiple of 4.

## Checking a buffer

`Metadata` is built only by the library, from the bytes of one entry and whether they came from a single or a bulk read.
No public item builds one from bytes a caller supplies, not even an item hidden from the documentation, so a `Metadata` always holds what the kernel wrote.
Tests that check bytes of their own are therefore part of the library's source.
Building it establishes everything the accessors rely on:

1. The number of bytes equals the entry's own length field, and the bytes reach at least the end of the common section.
2. If the object type of an object was not returned, no directory, file, or extended attribute was returned either.
   This is the state of a bulk entry the kernel could not read.
3. If Finder information was requested in a single read but not returned, the attributes after it are removed from the returned set.
   The kernel then skips its slot, so their positions are unknown; in a bulk read it keeps the slot.
4. The entry is long enough to hold every slot the layout has for its object type.

`Metadata` keeps the position where the slots end, so that accessors can tell slots from variable-length data.
The position comes from the layout, not from the buffer.
When the object type is unknown, no attribute after the common section was returned, and the position is the end of the common section.

A buffer that fails a check is reported to the reading component as a mismatch.

The checks cannot tell that the kernel arranged the slots differently within an entry of sufficient length.
Tests compare the layout with the running kernel instead.

## Reading values

### Accessors

Every attribute has an accessor named after it, generated from the catalogue.
Every string attribute has a second one for its bytes, covered under *Strings and byte slices*.
Common attributes are methods of `Metadata`; the rest are methods of the view for their section.

An accessor:

- compiles only if the selection includes the attribute, and otherwise the message is "`Entry` does not select the attribute `flags`";
- returns `None` if the attribute's bit is not in the returned set;
- otherwise reads the slot at a constant offset and converts it as the catalogue defines.

Both accessors of a string follow these rules, and selecting the attribute provides both.

The signature of an accessor names the type it returns, such as `Option<&'a CStr>` or `Option<u64>`, so that documentation and editors show it.
Accessors take `self` by value and carry the documentation and any deprecation of the attribute's row.
Strings and byte slices borrow from the buffer, not from the `Metadata` or view they were read through.

The common, directory, and file slots are each read through a type of known size, so an optimized build needs no length check to read one.
The accessor of a fixed-size attribute in those sections is then only a test of its bit and a load of its value.
An accessor on `Extended` or `Volume` also compares the length of the view's bytes, because they come from the part of the entry whose size varies.

### Strings and byte slices

The slot of a name, path, or access control list does not hold the value.
It holds a reference: how far away the value is, and how long it is.
The values themselves are at the end of the entry, after all the slots:

```text
[header] [common slots] [file slots] [extended slots] ["notes.txt" ...]
              |                                         ^
              +---- name: 60 bytes from here, 10 long --+
```

Before following a reference, an accessor checks that the bytes it describes lie after the last slot and within the entry.
A reference that fails the check gives `None`, so a corrupt one can never return the contents of a slot.

A string has two accessors, named in the catalogue:

```rust
let name: Option<&CStr> = entry.name();
let bytes: Option<&[u8]> = entry.name_bytes();   // b"notes.txt\0"
```

`name` searches the string for NULs, because a `CStr` promises that its only NUL is the last byte.
`name_bytes` makes no search, so its cost does not depend on the string's length.
It returns exactly the bytes the reference describes, which for a string the kernel wrote correctly include the terminating NUL.

The bytes accessor does not check for that NUL.
If the string is malformed, `name` returns `None` and `name_bytes` returns the bytes as they are.
Its documentation says that the terminating NUL is included and that it is not checked, because a caller who passes the pointer to a C function relies on it.

### Section views

| Method on `Metadata` | Returns | `None` when |
|----------------------|---------|-------------|
| `directory()` | `Option<Directory<'_, S>>` | The object is not a directory, or its type is unknown |
| `file()` | `Option<File<'_, S>>` | The object is a directory, or its type is unknown |
| `extended()` | `Extended<'_, S>` | — |
| `volume()` | `Volume<'_, S>` | — |

`directory()`, `file()`, and `extended()` exist only for selections that describe objects, and `volume()` only for selections that describe volumes.
Calling one with the wrong kind of selection fails to compile with a message saying what the selection does not describe.

The method of a section can be called even if the selection has no attributes in it, so `file()` and `directory()` also answer what kind of object an entry is.

Every view holds its section's returned mask.
Locating a section happens once, when the view is created.

`Directory` and `File` also hold a reference to the selection's type of the same name, which is their section's slots.
Creating one compares the length of the entry with the size of that type, so its accessors need not.
The comparison cannot fail for a `Metadata`, whose entry is already known to hold every slot; if it did, the method would return `None`.
These views hold nothing beyond their slots, so no attribute in either section can have a variable-length value.
The library fails to compile if the catalogue gives one a reference.

`Extended` and `Volume` instead hold the bytes from the start of their section to the end of the entry, and where the variable-length data starts, because both sections have strings.

### Where the types are

`Metadata` is at the library's top level, beside the macro and the traits a caller can require: `Selection`, `Selects`, `DescribesObjects`, `DescribesVolumes`, and `BulkReadable`.
The four views are in a `views` module.

`Metadata` and the views are `Copy`, whatever the type parameter implements.

### Debug

`Debug` shows the selection's name and every selected attribute, in the catalogue's order:

```text
Entry {
    name: Some("notes.txt"),
    file_id: Some(296568467),
    directory: None,
    file: Some(File { data_length: Some(1024) }),
    extended: Extended { clone_id: Some(296568467) },
}
```

An attribute that was not returned shows as `None`.
A string appears once, as the result of the accessor named after it.
A section appears only if the selection has an attribute in it.
Each view has the same output on its own.

## How the reading component uses this one

The reading component makes the system calls, and this one knows the layout, so a read passes between them:

1. The reading component asks which attributes to request for the caller's selection, in a single or a bulk read, and how large the result can be, and gets one mask per section and a size.
2. It calls the kernel with those masks and receives the bytes of an entry.
3. It passes the bytes back, with whether they came from a single or a bulk read, and gets a checked `Metadata` or a mismatch.

It also needs two things that are not part of that exchange:

- Traits it can require of the caller's selection, so that using one for the wrong kind of read does not compile: one for selections that describe objects, one for selections that describe volumes, and one for selections that can be used for bulk reads.
- The error code of a bulk entry the kernel could not read.

Only the traits are visible to callers, because they appear in the signatures of public functions.

## What is checked by review

These have no test, so a change that touches them needs a reviewer to check them:

- that documentation reaches the generated type and the accessors, and that the accessors' signatures are readable (META-DECL-003, META-GET-005, META-GET-009);
- that a deprecated attribute gives one warning, while the catalogue has none (META-DECL-009);
- that no public item builds a `Metadata` from a caller's bytes (META-CHECK-010);
- that the accessor of a fixed-size common, directory, or file attribute compiles to a bit test and a load (META-GET-010);
- that a bytes accessor reads none of the bytes it returns, and that its documentation describes the NUL (META-GET-013, META-GET-014);
- that `selection!` works in a crate without this library's dependencies, which would take a separate crate to test (META-DECL-010).

To see the compiled code of an accessor, call it from a function in a library crate that depends on this one, such as these for a selection `Entry` that includes `file_id` and `data_length`:

```rust
#[unsafe(no_mangle)]
pub fn file_id(entry: Metadata<'_, Entry>) -> Option<u64> {
    entry.file_id()
}

#[unsafe(no_mangle)]
pub fn data_length(file: File<'_, Entry>) -> Option<i64> {
    file.data_length()
}
```

Then run `cargo rustc --release --lib -- --emit asm` and find the functions in the `.s` file under `target`.
Each should have at most one conditional branch, on the attribute's bit, and no call.

That other attributes written on a selection reach the generated type is tested.
The compiler enforces that the component has no `unsafe` code (META-CHECK-009).

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|----------|--------|------------------------|-----------|
| Name of the macro | `selection!`, after the trait it implements | `metadata!` | The macro produces a set of attributes, not metadata. Sharing a name with the function `metadata` would also make one `use` import both. |
| Names of the traits | `Selection` and `Selects` | `Declaration` and `Declares` | They say what the type is, a selection of attributes, rather than how it was written. |
| Telling volume selections apart | By the presence of a `volume` section | A second macro; a keyword | The section already says it, and a selection without volume attributes reads the same values through an ordinary read. |
| Form of the generated type | Empty enum | Unit struct; a struct with the attributes as fields | It cannot be constructed, so it cannot be mistaken for the metadata. Fields would suggest values that are not there. |
| Volume restrictions | Checked where it is declared | Checked where the selection is read | No read could make the selection both useful and safe, so the error belongs there. |
| Bulk restrictions | Checked at the bulk read | A keyword marking selections for bulk use | The same selection may be valid for single reads. |
| Offsets | `const` functions over the catalogue's lists | `offset_of!` on generated structs | The compiled code is the same, and generated structs would need the whole catalogue exported to callers' crates. |
| Attributes after a skipped slot | Removed from the returned set once | A flag checked by each accessor; an error for the whole entry | Accessors already check the returned set, so there is no further cost, and the attributes before the slot stay readable. |
| Checking where the slots end | Only that the entry is long enough | Comparing with the first reference, which points there on current macOS | The placement of variable-length data is not documented, so a macOS release could change it and make valid entries fail. |
| Where a reference may point | Only after the last slot | Anywhere in the entry after the common slots | The wider range would let a corrupt reference return the contents of a slot. Keeping the position costs one word in `Metadata` and a comparison per string access. |
| `name` in bulk reads | The selection must include it | Always request it for objects | A selection used only for single reads would pay for a string it does not want. |
| Soundness of a hand-written selection | A library-enforced compile-time check that the sizes match the attributes | An `unsafe` trait; a sealed trait | A declarative macro has no privilege a hand-written implementation lacks, so a plain seal would not stop wrong sizes. An `unsafe` trait would, but its `unsafe impl` in the macro would break a caller crate that forbids unsafe code. The size check rejects a wrong selection at compile time and needs no `unsafe`. |
| Statement of the selected attributes | A list of types, from which the masks are computed | A mask beside the list, with a check that they agree; a mask alone, checked against the catalogue before a bulk read | One statement cannot disagree with itself, and a list of sealed types cannot name a bit the catalogue lacks. A mask alone could not give the error that names the attribute when a selection is used for a bulk read it does not allow. |
| Attributes of a hand-written selection | Checked in the same constant as the sizes | Checking in the macro only; removing forbidden bits from the request; an error when reading | The macro's check does not run for a hand-written implementation. Removing bits would hide the mistake, and an error at run time would go against the tenet preferring compile-time rejection. |
| Tests that check bytes of their own | Inside the library's source | In `tests`, reaching the check through a hidden public item, a Cargo feature, or an `unsafe` function | A hidden item or a feature would let any crate build a `Metadata` from bytes the kernel never wrote. Marking the check `unsafe` would claim a risk of undefined behaviour that it does not have. |
| Object type in `Debug` and accessors | Only if selected | Always, since it is always requested | A selection shows and offers what its author listed. `file()` and `directory()` answer the common question without it. |
| Slots of the directory and file views | A reference to a type of the section's size, given by the selection | The bytes from the section's start, as in the other views; those bytes cut to the section's size; a type for the other views too | With a slice, each accessor compares lengths, and cutting it to size avoids that only where the accessor is inlined beside the call that makes the view. File sizes are among the attributes read most in bulk, so they are worth two more types on the selection. An entry the kernel could not read may have no extended slots although `extended()` always gives a view, and a volume is seldom read more than once. |
| Reading a string without searching it | A second accessor, such as `name_bytes` | A generic method, as in `entry.bytes::<common::name>()`; a string type that converts to a `CStr` on request | Documentation and editors list the accessor beside the one for the `CStr`, and needs no bounds to reject other attributes. A string type would give every caller who wants a `CStr` a second failure to handle. |
| Contents of a string's bytes | Everything the reference describes, unchecked | Without the terminating NUL; `None` if the last byte is not a NUL | The caller gets what the kernel wrote and can pass it to a C function without a copy. Removing the NUL is easy for the caller, but it cannot be put back. |
| Place of the views | A `views` module | The top level | Callers receive them from the methods of `Metadata`, so they are in a module (`high-level-design` § The top level lists what callers start from). |

## Relies on

- Offsets and section sizes come from the attributes' order, bits, slot sizes, and slot kinds (`attribute-catalogue` § Attribute lists, CAT-TABLE-003, CAT-TABLE-004, CAT-TABLE-011, CAT-TABLE-012).
  Pinned by `an_attribute_has_the_same_value_whatever_else_is_selected` in `src/metadata/tests/objects.rs`.
- The directory and file views hold no variable-length data, because no attribute the catalogue lists in those sections has a reference in its slot (`attribute-catalogue` § Attribute lists, CAT-TABLE-011).
  Pinned by a compile-time assertion in `src/metadata/views.rs`.
- Which attributes a selection may request follows the availability the catalogue's lists give (`attribute-catalogue` § Attribute lists, § A kernel bug excludes `name` from volume selections, CAT-TABLE-011, CAT-TABLE-013, CAT-SAFE-001).
  Pinned by the compile-failure tests in `tests/ui/metadata`.
- The set of attributes selected, requested, and returned is held in the catalogue's type for the kernel's `attribute_set_t` (`attribute-catalogue` § Structures).
  Pinned by `values_match_stat` in `src/metadata/tests/objects.rs`.
- Accessors and `Debug` are generated from the table, with each row's documentation and deprecation (`attribute-catalogue` § Table macro, § Facts recorded for each attribute, CAT-TABLE-006, CAT-TABLE-010, CAT-TABLE-014, CAT-DEPR-002).
  Pinned by `debug_shows_what_is_selected` in `src/metadata/tests/objects.rs`, for order; documentation and deprecation are unpinned.
- Every request for a volume includes the bit macOS requires, and an object is a directory when its type has the catalogue's code for one (`attribute-catalogue` § Volume, § Structures, CAT-TABLE-005, CAT-TYPE-004).
  Pinned by `values_match_statfs` in `src/metadata/tests/volumes.rs` and `values_match_stat` in `src/metadata/tests/objects.rs`.
- Slots are converted to values, and corrupt references rejected (`attribute-catalogue` § What an accessor returns, CAT-VALUE-001 to CAT-VALUE-006).
  Pinned by `references_to_slots_or_past_the_end_are_not_followed` in `src/metadata/tests/altered.rs`.
- Rejected selections and bulk use follow the attributes' markers, which are sealed (`attribute-catalogue` § Attribute markers, § A kernel bug excludes `name` from volume selections, CAT-MARK-001, CAT-MARK-004, CAT-MARK-005, CAT-MARK-006, CAT-MARK-008, CAT-SAFE-001).
  Pinned by the compile-failure tests in `tests/ui/metadata`.
- Attributes are packed in order, aligned to 4 bytes, and present even when unsupported, and a reference's offset is relative to itself (Apple, `getattrlist(2)` § Attribute Buffer, and `FSOPT_PACK_INVAL_ATTRS` under its options).
  Pinned by `values_match_stat` in `src/metadata/tests/objects.rs` and `values_match_statfs` in `src/metadata/tests/volumes.rs`.
- The slot of missing Finder information may be absent in a single read (Apple, XNU `bsd/vfs/vfs_attrlist.c`).
  Unpinned.
- Byte conversions for a type with an unsized tail (`zerocopy` crate, docs.rs).
  Unpinned.

## References

- `high-level-design` § System Design, § Metadata is a view of the kernel buffer, § The macro is declarative and builds no new names, § Buffer fields are private to the library, § Accessors follow the sections, § Volumes have their own selections, § Object type decides which section is present, § The layout rests on documented rules, § `libc` stays internal, § The top level lists what callers start from
