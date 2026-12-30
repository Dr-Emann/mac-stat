---
parent: high-level-design
prefix: META
---

# Metadata Types

## Context and Design Philosophy

This component turns a list of attribute names into typed access to a record the kernel wrote.
It owns the `selection!` macro, the layout computed from a selection, the check that a record has that layout, the accessors, and `Debug` output.

It makes no system calls.
The reading component does that, and uses this one to choose what to request and to check what comes back.

A wrong offset would silently return another attribute's value, so offsets are never written by hand.
The compiler lays out structs generated from the catalogue, and each record is checked to be long enough for them before any accessor can use it.
The component performs no unsafe operations: it has no `unsafe` blocks, so a mistake in its own code cannot read outside the record.
Only its tests have any, to call the kernel directly.
Nothing it generates in a caller's crate is `unsafe` either, so a crate that forbids unsafe code can declare selections and read with them; how it stays sound without trusting the caller is covered under *Soundness of a selection*.

## Declaring a selection

```rust
mac_stat::selection! {
    /// What the indexer needs to know about each file.
    pub struct IndexAttrs {
        common { name, modified_time, file_id }
        file { data_length }
        extended { clone_id }
    }
}

mac_stat::selection! {
    struct VolumeAttrs {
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
It exists to be a type parameter, as in `Metadata<'_, IndexAttrs>`.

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
- which attributes are selected, one implementation of `Selects` per attribute;
- whether the selection describes objects or volumes.

The library works out the layout from the list and the kind of selection.

### Functions over several selections

`Selects` is public, so a function can accept the metadata of any selection that has the attributes it needs:

```rust
fn is_large<S>(metadata: Metadata<'_, S>) -> bool
where
    S: DescribesObjects + Selects<file::data_length>,
{
    metadata.file().and_then(|file| file.data_length()).is_some_and(|length| length > 1 << 30)
}
```

The bound `DescribesObjects` is needed because the compiler cannot infer it from the attribute's section.
Its counterpart for volumes is `DescribesVolumes`, and `BulkReadable` covers selections that can be used for bulk reads.

`Selection` is the trait every selection implements.
It is public because it appears in the library's signatures, but its items are hidden from the documentation, as are the other generated implementations.

### Soundness of a selection

The code `selection!` generates has no special access, so a caller can also implement `Selection` by hand, and get it wrong.
A wrong implementation must not cause undefined behaviour, return a value from the wrong place, or make a request the library must never make, such as the volume request for `name` that faults the kernel (`attribute-catalogue` § A kernel bug excludes `name` from volume selections).

An implementation gives only the selection's name, its attributes, and whether it describes objects or volumes.
The library works out everything else, including the masks, the layout, and the largest record size, so an implementation cannot get those wrong.

The attributes are given as a list of types.
The trait for such a list is sealed, and the library implements it only for lists of the catalogue's attributes, so a list cannot name anything else.
Listing an attribute twice is the same as listing it once.
The kind is one of two types, whose trait is also sealed.

The one mistake left is a list with attributes that the kind does not allow.
A private constant function checks that every attribute in the list is one the catalogue allows for the kind.
Volume selections may request volume attributes and the common attributes allowed for volumes.
Object selections may request any attribute except a volume attribute.

Choosing the attributes to request and building a `Metadata` each call the function in a `const` block.
Every read builds a request, so a forbidden selection fails to compile even if the caller ignores the result.
The compiler evaluates the block when it builds code that reads with the selection, so `cargo build` reports the error and `cargo check` does not.

The bounds on bulk reads require an object selection and `Selects<common::name>`.
A hand-written implementation of `Selects` can claim a name the attribute list omits, so building a bulk request also checks for `name` in that list at compile time.
A list that includes a path cannot be used for a bulk read, where the kernel can leave out the path's slot, because the bounds check the list itself.

The caller cannot override these checks, so the guarantee holds for a hand-written `Selection` as much as for the macro's.
The checks need no `unsafe` code, which keeps the library usable from a crate that forbids unsafe code.

The bounds on a public accessor let generic callers express which attributes they need.
When the compiler builds the accessor it also checks the selection's attribute list in a constant, so a hand-written `Selects` implementation cannot expose an implicit slot.
Internal reads of the object type use the slot directly.
Omitting a `Selects` implementation on a hand-written selection prevents calling that accessor, but `Debug` still follows the attribute list.
`DescribesObjects` and `DescribesVolumes` require the matching selection kind, so a caller cannot use a hand-written implementation to obtain a view of the wrong kind.
Only `Attribute` adds a requirement on its contents, and the catalogue seals it so that callers cannot implement it at all (`attribute-catalogue` § Attribute markers).

## Layout

### Slots of a section

Each section has one generic struct, private to the library and generated from the catalogue.
It has a field for every attribute the section can have, in the catalogue's order.
Each field is an array of the attribute's stored type, with length 1 if requested and length 0 otherwise.
The internal `FieldStorage` trait gives the field type through `WithStorage` for a one-element array and `NoStorage` for a zero-length array.
The same distinction applies to the header's error field and to storage reserved for variable-length data.
Values are wrapped to have an alignment of 1, so the struct has no padding.
An attribute's offset in the section is the offset of its field, and the section's size is the size of the struct.
For example, a selection of `file { data_length, link_count }` puts `link_count` first and `data_length` immediately after it, because the intervening fields take no space.

For objects, the library prepends `common::object_type` to the selected list.
For volumes, it uses the selected list as given.
Each list supplies the attributes of each section as a list of the same form.
For example, adding `file::data_length` to the front adds it to the file list and leaves the other four lists alone.
Membership in a section's list gives the corresponding field length 1, so neither order nor repetition affects the layout.
The access mask field has length 1 if either `common::access_mask` or `common::finder_info` is present in the common list (§ Detecting a skipped Finder information slot).
The field and its request bit use the same storage choice.

### Record layout

The private type `Record<S>` describes the bytes of one record for selection `S`.

| Field | Size | Content |
|-------|------|---------|
| length | 4 | The record's total length |
| `present_attributes` | 20 | The present set, with one mask each for common, volume, directory, file, and extended attributes |
| error | 4, or 0 for volumes | The error code, for selections that describe objects |
| common | Known at compile time | The slots of the common section |
| `tail_after_common` | The rest | The remaining section slots, then variable-length data |

Every field can be read at any address, so a record can start at any byte in the buffer.

Object selections always request the object type and error code.
An implicit object type or access mask occupies one slot in both single and bulk reads, but only selected attributes have accessors and appear in `Debug` output.

The request sent to the kernel is built from the same structs: it has the bit of every field with length 1, so it always matches the layout.
The library then adds the bits that have no field in a section: `ATTR_CMN_RETURNED_ATTRS`, the error code for selections that describe objects, and `ATTR_VOL_INFO` for selections that describe volumes.

The first section in `tail_after_common` is the volume section, or the directory or file section according to the object type.
For objects the extended section follows the directory or file section, so its position is one of two constants.

`MaxRecordStorage<S>` provides enough space for the largest possible record for selection `S`.
It includes the header and the slots of every section, with the directory and file sections sharing the same space.
The common, extended, and volume sections each have a struct reserving room for variable-length data.
Each struct rounds the bound on each selected attribute's marker up to a multiple of 4.
Directory and file slots hold only fixed-size values (§ Section views).

## Checking a record

`Metadata` is built only by the library and borrows one checked record.
No public item builds one from bytes a caller supplies, not even an item hidden from the documentation, so a `Metadata` always holds what the kernel wrote.
Tests that check bytes of their own are therefore part of the library's source.
Building it establishes everything the accessors rely on:

1. The number of bytes equals the record's own length field, and the bytes reach at least the end of the common section.
2. For an object selection, the kernel's report must include the object type if it reports any directory, file, or extended attribute.
   The library checks the unmodified report before deriving the present set.
3. The library reads the reported set from `Header::returned` and writes the present set back to that field, treating the kernel as having returned that set.
   The present set equals the report unless the library detects a skipped Finder information slot (§ Detecting a skipped Finder information slot).
   In that case it retains only the reported header bits and the reported common attributes packed before Finder information.
4. For volumes and objects with an object type in the report, the record must reach the end of the slots in the requested layout, even when the present set excludes attributes after Finder information.
   When the object type is in the report, only `VDIR` selects the directory layout, and every other value selects the file layout.

`Metadata` keeps the position where the slots end, so that accessors can tell slots from variable-length data.
The requested layout also determines the earliest byte a reference may point to, even when Finder information is missing.
For an object selection with no object type in the report, the slots end at the end of the common section.

A record that fails a check is reported to the reading component as `LayoutMismatch`.

The checks cannot tell that the kernel arranged the slots differently within a record of sufficient length.
Tests compare the layout with the running kernel instead.

### Detecting a skipped Finder information slot

A single read skips the slot when the kernel fails to read the Finder information for a reason other than the object having none or being unable to have any.
A bulk read that uses the filesystem's native implementation keeps the slot.
The kernel otherwise carries out a bulk read by reading each directory entry separately, which can skip the slot.
It does so when the selection includes `access_control_list`, `owner_uuid`, or `group_uuid`, and on filesystems with no native implementation.
The record does not identify the read path.

If the caller selected Finder information and the report omits it, validation inspects the 32 bytes at its requested offset in the checked common section.
It reads the slot directly because the accessor returns `None` whenever the bit is clear.
An all-zero slot preserves the report.
Any nonzero byte indicates a skipped slot.
The same check applies to single and bulk reads and adds no work to accessors.

When a native bulk read omits Finder information from the report, XNU fills the slot with zeros.
On the path that can skip the slot, XNU includes nonzero file-type bits in the access mask even when all permission bits are clear.
Only the four-byte owner and group IDs can intervene, so a skipped slot places the four-byte access mask at byte 0, 4, or 8 of the space reserved for Finder information.
The check uses the raw bytes regardless of whether the kernel reports the access mask.
It uses the result only to decide which attributes are present.
All offsets, size checks, and reference bounds follow the requested layout.

## Reading values

### Accessors

Every attribute has an accessor named after it, generated from the catalogue.
Every string attribute has a second one for its bytes, covered under *Strings and byte slices*.
Common attributes are methods of `Metadata`; the rest are methods of the view for their section.

An accessor:

- compiles only if the selection includes the attribute, with a diagnostic naming both on failure;
- returns `None` if the attribute's bit is not in the present set;
- otherwise reads the slot at a constant offset and converts it as the catalogue defines.

Both accessors of a string follow these rules, and selecting the attribute provides both.

The signature of an accessor names the type it returns, such as `Option<&'a CStr>` or `Option<u64>`, so that documentation and editors show it.
Accessors take `self` by value and carry the documentation and any deprecation of the attribute's row.
Strings and byte slices borrow from the buffer, not from the `Metadata` or view they were read through.

Every slot is read through its section's struct, so an optimized build needs no length check to read one.
The accessor of a fixed-size attribute in the common, directory, or file section is then only a test of its bit and a load of its value.
Accessors on `Extended` and `Volume` share a check for missing slots.
Only an unreadable object can lack those slots, since a volume record shorter than its requested layout fails validation.

### Strings and byte slices

The slot of a name, path, or access control list does not hold the value.
It holds a reference: how far away the value is, and how long it is.
The values themselves are at the end of the record, after all the slots:

```text
[header] [common slots] [file slots] [extended slots] ["notes.txt" ...]
              |                                         ^
              +---- name: 60 bytes from here, 10 long --+
```

Before following a reference, an accessor checks that the bytes it describes lie after the last slot and within the record.
A reference that fails the check gives `None`, so a corrupt one can never return the contents of a slot.

A string has two accessors, named in the catalogue:

```rust
let name: Option<&CStr> = metadata.name();
let bytes: Option<&[u8]> = metadata.name_bytes();   // b"notes.txt\0"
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
| `directory()` | `Option<Directory<'_, S>>` | The kernel omitted the object type or reported a code other than `VDIR` |
| `file()` | `Option<File<'_, S>>` | The kernel omitted the object type or reported `VDIR` |
| `extended()` | `Extended<'_, S>` | — |
| `volume()` | `Volume<'_, S>` | — |

`directory()`, `file()`, and `extended()` exist only for selections that describe objects, and `volume()` only for selections that describe volumes.
Calling one with the wrong kind of selection fails to compile with a message saying what the selection does not describe.

The method of a section can be called even if the selection has no attributes in it, so `file()` and `directory()` also answer what kind of object the metadata describes.

Each section view is created by finding its section's slots and pairing them with the present mask in a `SectionView`.
Creating a section view compares the available record bytes with the size of those slots, so its accessors need no length check for the slots.
The same `SectionView` method checks the present bit and decodes the slot for all four sections.
It receives the bytes after the last slot for sections with references and an empty slice for the others.

For `Directory` and `File` the comparison cannot fail, because `Metadata` already borrows a record known to hold every slot of that section.
The method would return `None` if the comparison failed.
These views hold nothing beyond their slots, so no attribute in either section can have a variable-length value.
The library fails to compile if the catalogue gives one a reference.

`Extended` and `Volume` each hold an optional pair of the `SectionView` and the variable-length data that follows it.
Each is the last section in its layout, so subtracting its size from the checked end of the slots gives its start.
`extended()` gives a view of every object, even if the kernel could not read it and its record has no extended slots.
If the slots do not fit before that boundary, the pair is absent and all the view's accessors return `None`.

### Where the types are

`Metadata` is at the library's top level, beside the macro and the traits a caller can require: `Selection`, `Selects`, `DescribesObjects`, `DescribesVolumes`, and `BulkReadable`.
The four views are in a `views` module.

`Metadata` and the views are `Copy`, whatever the type parameter implements.
They are also `Send`, `Sync`, `UnwindSafe`, and `RefUnwindSafe` for every selection, so code generic over the selection can pass them between threads without adding bounds.
The compiler cannot infer this from a generic selection, whose slots have types it does not yet know, so `FieldStorage` requires these traits of every field.

### Debug

`Debug` shows the selection's name and every selected attribute, in the catalogue's order:

```text
IndexAttrs {
    name: Some("notes.txt"),
    file_id: Some(296568467),
    directory: None,
    file: Some(File { data_length: Some(1024) }),
    extended: Extended { clone_id: Some(296568467) },
}
```

A selected attribute that is not present or cannot be decoded shows as `None`.
A string appears once, as the result of the accessor named after it.
A section appears only if the selection has an attribute in it.
Each view has the same output on its own.

## How the reading component uses this one

The reading component makes the system calls, and this one knows the layout, so a read passes between them:

1. The reading component asks which attributes to request for the caller's selection, in a single or a bulk read, and how large the result can be, and gets one mask per section and a size.
2. It calls the kernel with those masks and receives the record bytes.
3. It passes the bytes back and gets a checked `Metadata` or `LayoutMismatch`.

It also needs two things that are not part of that exchange:

- Traits it can require of the caller's selection, so that using one for the wrong kind of read does not compile: one for selections that describe objects, one for selections that describe volumes, and one for selections that can be used for bulk reads.
- The error code in the record for an unreadable directory entry.

Only the traits are visible to callers, because they appear in the signatures of public functions.

## What is checked by review

These have no test, so a change that touches them needs a reviewer to check them:

- that documentation reaches the generated type and the accessors, and that the accessors' signatures are readable (META-DECL-003, META-GET-005, META-GET-009);
- that a deprecated attribute gives one warning, while the catalogue has none (META-DECL-009);
- that no public item builds a `Metadata` from a caller's bytes (META-CHECK-010);
- that the accessor of a fixed-size common, directory, or file attribute compiles to a bit test and a load (META-GET-010);
- that a bytes accessor reads none of the bytes it returns, and that its documentation describes the NUL (META-GET-013, META-GET-014);
- that `selection!` works in a crate without this library's dependencies, which would take a separate crate to test (META-DECL-010).

To see the compiled code of an accessor, call it from a function in a library crate that depends on this one, such as these for a selection `IndexAttrs` that includes `file_id` and `data_length`:

```rust
#[unsafe(no_mangle)]
pub fn file_id(metadata: Metadata<'_, IndexAttrs>) -> Option<u64> {
    metadata.file_id()
}

#[unsafe(no_mangle)]
pub fn data_length(file: File<'_, IndexAttrs>) -> Option<i64> {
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
| Offsets | The compiler's, for generic structs the library generates from the catalogue | `const` functions that add up slot sizes from the catalogue rows; structs generated in the caller's crate | The compiled code is the same. Adding up sizes repeats the compiler's work and reads every value from untyped bytes. Structs in the caller's crate would need the whole catalogue exported to it. |
| Deciding which fields are zero-sized | Traits in the library, applied to the list of attributes | The macro passes a count or a type for every attribute; an array whose length is a constant of the selection | Passing one item per attribute would export the catalogue's names to callers, and a hand-written selection could pass wrong ones. Stable Rust cannot use a generic parameter's constant as an array length. The cost is that the library implements a trait for each attribute that lists every attribute in its section, which a macro writes, and that code using a selection takes longer to compile, by a fraction of a second for a selection of many attributes. |
| Type of a field | `[T; 1]` if the attribute is requested and `[T; 0]` if not | `T` and `()` | Both arrays convert to a slice, so the same code reads either. `T` and `()` would need a trait for that. |
| Thread and unwind safety of a field | Required by the trait that chooses the field's type | Leaving it to the compiler to infer; requiring it of every stored type in the catalogue | Inference works only once the selection is known, so generic code would need bounds that name private types. The catalogue's stored types are plain values that already qualify, so a requirement there would add a rule for the catalogue without protecting anything more. |
| Source of the request | The fields with length 1 plus header and control bits | The selected attributes' bits, with those always requested added separately | The request and the layout cannot disagree. |
| Attributes after a skipped slot | Excluded from the present set once | A flag checked by each accessor; an error for the whole record | Accessors already check the present set, so there is no further cost, and the attributes before the slot stay readable. |
| Detecting a skipped Finder information slot | Request the access mask with Finder information and check for a zero-filled slot | Always suppress later attributes, always trust the report, or request the mask only when later attributes are selected | Blanket suppression loses valid values on native bulk reads. A skipped slot can yield plausible wrong values, and the shifted data can start with zeros. Always including the mask keeps the storage decision local to one field. Classifying later attributes across sections would save four bytes only when Finder information is last. |
| Pairing a section's slots and presence mask | A private `SectionView` | Separate fields in each section view | Accessors need both the slots and the section's present mask; pairing them keeps that data together without making slot location another attribute state. |
| Checking where the slots end | Only that the record is long enough | Comparing with the first reference, which points there on current macOS | The placement of variable-length data is not documented, so a macOS release could change it and make valid records fail. |
| Where a reference may point | Only after the last slot | Anywhere in the record after the common slots | The wider range would let a corrupt reference return the contents of a slot. Keeping the position costs one word in `Metadata` and a comparison per string access. |
| `name` in bulk reads | The selection must include it | Always request it for objects | A selection used only for single reads would pay for a string it does not want. |
| Soundness of a hand-written selection | The trait takes only a list of attributes and a kind, and the library checks at compile time that they belong together | An `unsafe` trait; a sealed trait; types of the right sizes given by the macro and checked by the library | A declarative macro has no privilege a hand-written implementation lacks, so sealing the trait would stop the macro as well. An `unsafe` trait would need an `unsafe impl` in the macro, which would break a caller crate that forbids unsafe code. Sizes that an implementation does not give cannot be wrong. |
| Implementing `DescribesObjects` and `DescribesVolumes` | By the macro, for the selection it declares | By the library, for every selection of the matching kind | The error for using the wrong kind of selection would report a type mismatch instead of saying what the selection does not describe. The associated kind bound rejects conflicting hand-written implementations. |
| Statement of the selected attributes | A list of types, from which the masks are computed | A mask beside the list, with a check that they agree; a mask alone, checked against the catalogue before a bulk read | One statement cannot disagree with itself, and a list of sealed types cannot name a bit the catalogue lacks. A mask alone could not give the error that names the attribute when a selection is used for a bulk read it does not allow. |
| Attributes of a hand-written selection | Private checks in inline `const` blocks | Associated constants on a private trait, checks in the macro alone, or runtime checks | Inline constants enforce the checks at compile time for every selection without a second trait or any reliance on caller implementations. |
| Tests that check bytes of their own | Inside the library's source | In `tests`, reaching the check through a hidden public item, a Cargo feature, or an `unsafe` function | A hidden item or a feature would let any crate build a `Metadata` from bytes the kernel never wrote. Marking the check `unsafe` would claim a risk of undefined behaviour that it does not have. |
| Accessor eligibility | Check the attribute list at compile time | Trust `Selects` alone | A caller can implement the trait for an implicit attribute absent from the list. |
| Object type in `Debug` and accessors | Only if selected | Always, since it is always requested | A selection shows and offers what its author listed. `file()` and `directory()` answer the common question without it. |
| Views of a record with no extended slots | The view holds no slots, and each accessor tests for that | `extended()` returns an `Option`; a view of slots that are all zero | An `Option` would be a case for every caller to handle, although bulk reads already report the unreadable directory entry as an error. A reference to zeroed slots would point outside the record. Only `Extended` and `Volume` pay for the test. |
| Reading a string without searching it | A second accessor, such as `name_bytes` | A generic method, as in `entry.bytes::<common::name>()`; a string type that converts to a `CStr` on request | Documentation and editors list the accessor beside the one for the `CStr`, and needs no bounds to reject other attributes. A string type would give every caller who wants a `CStr` a second failure to handle. |
| Contents of a string's bytes | Everything the reference describes, unchecked | Without the terminating NUL; `None` if the last byte is not a NUL | The caller gets what the kernel wrote and can pass it to a C function without a copy. Removing the NUL is easy for the caller, but it cannot be put back. |
| Place of the views | A `views` module | The top level | Callers receive them from the methods of `Metadata`, so they are in a module (`high-level-design` § The top level lists what callers start from). |

## Relies on

- The structs that give offsets and section sizes are generated from the table, with its rows in order and each value's stored type (`attribute-catalogue` § Table macro, CAT-TABLE-003, CAT-TABLE-004, CAT-TABLE-006).
  Pinned by `an_attribute_has_the_same_value_whatever_else_is_selected` in `src/metadata/tests/objects.rs`.
- Record sizing uses the catalogue's variable-length data bounds (`attribute-catalogue` § Variable-length data bounds, CAT-TABLE-012).
  Pinned by `record_size_uses_the_selected_attributes_variable_length_data_bounds` in `src/metadata/tests/layout.rs`.
- The directory and file views hold no variable-length data, because no attribute the catalogue lists in those sections has a reference in its slot (`attribute-catalogue` § Catalogue rows, CAT-TABLE-011).
  Pinned by a compile-time assertion in `src/metadata/views.rs`.
- Which attributes a selection may request follows the availability the catalogue rows give (`attribute-catalogue` § Catalogue rows, § A kernel bug excludes `name` from volume selections, CAT-TABLE-011, CAT-TABLE-013, CAT-SAFE-001).
  Pinned by the compile-failure tests in `tests/ui/metadata`.
- The selected, requested, and present masks use the catalogue's type for the kernel's `attribute_set_t`; validation reads the kernel's report in that type (`attribute-catalogue` § Structures).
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
- The four-byte access mask follows Finder information closely enough to fit within its 32 bytes if the kernel skips that slot (`attribute-catalogue` § The table, CAT-TABLE-003, CAT-TABLE-004).
  Pinned by `finder_information_always_reserves_one_access_mask` in `src/metadata/tests/layout.rs` for every combination of owner and group IDs.
- XNU zero-fills an unreported Finder information slot in native bulk reads and writes nonzero file-type bits into the access mask on the single-read path that can skip the slot (Apple, XNU [Finder information packing](https://github.com/apple-oss-distributions/xnu/blob/f6217f891ac0bb64f3d375211650a4c1ff8ca1ea/bsd/vfs/vfs_attrlist.c#L1924-L1980) and [file-type bits](https://github.com/apple-oss-distributions/xnu/blob/f6217f891ac0bb64f3d375211650a4c1ff8ca1ea/bsd/vfs/vfs_attrlist.c#L3010-L3040)).
  Pinned by `kernel_skips_unreadable_finder_information` in `src/metadata/tests/unreadable.rs`, which checks the displaced file-type bits in single and fallback bulk reads against an independent read without Finder information on a damaged FAT volume.
  If the kernel starts preserving the slot, the test fails so the workaround can be reviewed.
  The native zero-fill behavior is unpinned on a live filesystem.
- Byte conversions for a type with an unsized tail (`zerocopy` crate, docs.rs).
  Unpinned.

## References

- `high-level-design` § Concepts, § System Design, § Metadata is a view of the kernel buffer, § The macro is declarative and builds no new names, § Record fields are private to the library, § Accessors follow the sections, § Volumes have their own selections, § Object type decides which section is present, § The layout rests on documented rules, § Detecting a skipped Finder information slot, § `libc` stays internal, § The top level lists what callers start from
