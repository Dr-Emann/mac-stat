//! Checks records altered to be ones the kernel rarely or never returns.

use super::kernel::{RecordBytes, directory, single};
use crate::metadata::error_code;
use crate::{Attribute, common, selection};

selection! {
    struct Listed {
        common { name, file_id, finder_info, owner_id }
        directory { entry_count }
        file { data_length }
        extended { clone_id }
    }
}

const LENGTH: usize = 0;
const RETURNED_COMMON: usize = 4;
const RETURNED_FILE: usize = 16;
const RETURNED_EXTENDED: usize = 20;
const ERROR: usize = 24;
const NAME: usize = 28;
const OBJECT_TYPE: usize = NAME + 8;
const FINDER: usize = OBJECT_TYPE + 4;
/// Finder information, owner, implicit access mask, and file ID.
const COMMON_END: usize = FINDER + 32 + 4 + 4 + 8;
/// File length and clone ID.
const SLOTS_END: usize = COMMON_END + 8 + 8;
const ATTR_CMN_ERROR: u32 = 0x2000_0000;

fn file(name: &str) -> RecordBytes {
    single::<Listed>(&directory(name).join("file.txt"))
}

fn remove(record: &mut RecordBytes, at: usize, bit: u32) {
    record.set_word(at, record.word(at) & !bit);
}

/// Makes the record look like the result for an unreadable directory entry.
fn make_unreadable(record: &mut RecordBytes) {
    record.set_word(RETURNED_COMMON, common::name::BIT | ATTR_CMN_ERROR);
    record.set_word(RETURNED_FILE, 0);
    record.set_word(RETURNED_EXTENDED, 0);
    record.set_word(ERROR, 13);
}

// @spec META-CHECK-001, META-CHECK-005
#[test]
fn records_of_the_wrong_length_are_rejected() {
    for length in [0, 3, 23, NAME, SLOTS_END - 4] {
        let mut record = file("length");
        record.bytes.truncate(length);
        if length >= 4 {
            record.set_word(LENGTH, length as u32);
        }
        assert!(record.check::<Listed>().is_err(), "{length}");
    }
    let mut record = file("length");
    record.set_word(LENGTH, record.word(LENGTH) + 4);
    assert!(record.check::<Listed>().is_err());
}

// @spec META-VIEW-001, META-VIEW-002
#[test]
fn an_unrecognized_object_type_uses_the_file_section() {
    let mut record = file("unknown");
    record.set_word(OBJECT_TYPE, u32::MAX);
    let metadata = record.check::<Listed>().unwrap();
    assert!(metadata.directory().is_none());
    assert_eq!(metadata.file().unwrap().data_length(), Some(5));
}

// @spec META-CHECK-002, META-GET-008, META-VIEW-003
#[test]
fn an_unreadable_entry_has_only_its_name_and_error() {
    let mut record = file("unreadable");
    make_unreadable(&mut record);
    {
        let metadata = record.check::<Listed>().unwrap();
        assert_eq!(metadata.name(), Some(c"file.txt"));
        assert_eq!(error_code(metadata), Some(13));
        assert_eq!(metadata.file_id(), None);
        assert!(metadata.file().is_none() && metadata.directory().is_none());
        assert!(metadata.extended().section.is_none());
        assert_eq!(metadata.extended().clone_id(), None);
    }

    record.set_word(RETURNED_EXTENDED, 1);
    assert!(record.check::<Listed>().is_err());

    record.set_word(RETURNED_EXTENDED, 0);
    record.bytes.truncate(COMMON_END);
    record.set_word(LENGTH, COMMON_END as u32);
    assert_eq!(
        record.check::<Listed>().unwrap().extended().clone_id(),
        None
    );
}

// @spec META-CHECK-002, META-CHECK-003
#[test]
fn missing_finder_information_cannot_hide_an_inconsistent_returned_set() {
    let mut record = file("inconsistent");
    record.set_word(FINDER, 1);
    remove(
        &mut record,
        RETURNED_COMMON,
        common::object_type::BIT | common::finder_info::BIT,
    );
    assert_ne!(
        record.word(RETURNED_FILE) & crate::file::data_length::BIT,
        0
    );
    assert!(record.check::<Listed>().is_err());
}

// @spec META-CHECK-003, META-CHECK-005, META-GET-002
#[test]
fn missing_finder_information_does_not_shorten_the_requested_layout() {
    let mut record = file("finder_bounds");
    remove(&mut record, RETURNED_COMMON, common::finder_info::BIT);
    record.set_word(FINDER, 1);
    record.set_word(NAME, (SLOTS_END - 1 - NAME) as u32);
    record.set_word(NAME + 4, 1);
    record.bytes[SLOTS_END - 1] = 0;
    assert_eq!(record.check::<Listed>().unwrap().name_bytes(), None);

    record.bytes.truncate(SLOTS_END - 4);
    record.set_word(LENGTH, record.bytes.len() as u32);
    assert!(record.check::<Listed>().is_err());
}

// @spec META-CHECK-004, META-GET-001, META-DEBUG-004
#[test]
fn an_unreported_zero_filled_finder_slot_preserves_later_values() {
    let mut record = file("finder");
    record.bytes[FINDER..FINDER + 32].fill(0);
    let original = record.check::<Listed>().unwrap();
    let owner = original.owner_id().unwrap();
    let id = original.file_id().unwrap();
    let clone_id = original.extended().clone_id();
    remove(&mut record, RETURNED_COMMON, common::finder_info::BIT);
    let bytes = record.bytes.clone();
    let metadata = record.check::<Listed>().unwrap();
    assert_eq!(metadata.name(), Some(c"file.txt"));
    assert_eq!(metadata.finder_info(), None);
    assert_eq!(metadata.owner_id(), Some(owner));
    assert_eq!(metadata.file_id(), Some(id));
    assert_eq!(metadata.file().unwrap().data_length(), Some(5));
    assert_eq!(metadata.extended().clone_id(), clone_id);
    assert!(!format!("{metadata:?}").contains("access_mask"));
    assert_eq!(record.bytes, bytes);
}

// @spec META-CHECK-003, META-CHECK-004
#[test]
fn only_unreported_nonzero_finder_slots_hide_later_values() {
    let mut record = file("shifted");
    record.bytes[FINDER..FINDER + 32].fill(0);
    record.set_word(FINDER + 4, u32::from(libc::S_IFREG));
    let entry = record.check::<Listed>().unwrap();
    assert!(entry.finder_info().is_some());
    assert_eq!(entry.file().unwrap().data_length(), Some(5));

    remove(
        &mut record,
        RETURNED_COMMON,
        common::finder_info::BIT | common::access_mask::BIT,
    );
    let original = record.bytes.clone();
    for index in 0..32 {
        record.bytes.copy_from_slice(&original);
        record.bytes[FINDER..FINDER + 32].fill(0);
        record.bytes[FINDER + index] = 1;
        let metadata = record.check::<Listed>().unwrap();
        assert_eq!(metadata.name(), Some(c"file.txt"));
        assert_eq!(metadata.finder_info(), None);
        assert_eq!((metadata.owner_id(), metadata.file_id()), (None, None));
        assert_eq!(metadata.file().unwrap().data_length(), None);
        assert_eq!(metadata.extended().clone_id(), None);
    }
}

// @spec META-GET-002, META-GET-007, META-GET-012
#[test]
fn references_to_slots_or_past_the_end_are_not_followed() {
    let end = file("references").bytes.len();
    for target in [0, NAME, SLOTS_END - 4, end] {
        let mut record = file("references");
        // Every byte is NUL-terminated on its own, so only its position can be rejected.
        record.bytes[SLOTS_END - 4] = 0;
        record.set_word(NAME, (target as i32 - NAME as i32) as u32);
        record.set_word(NAME + 4, 1);
        let metadata = record.check::<Listed>().unwrap();
        assert_eq!(metadata.name(), None, "{target}");
        assert_eq!(metadata.name_bytes(), None, "{target}");
    }

    let mut record = file("references");
    make_unreadable(&mut record);
    record.set_word(NAME, 8);
    record.bytes[NAME + 8] = 0;
    record.set_word(NAME + 4, 1);
    let metadata = record.check::<Listed>().unwrap();
    assert_eq!((metadata.name(), metadata.name_bytes()), (None, None));
}

// @spec META-GET-001, META-GET-012
#[test]
fn bytes_of_a_malformed_string_are_returned_as_they_are() {
    let cases = [
        (0, &b""[..]),
        (4, &b"file"[..]),
        (9, &b"file.txt\0"[..]),
        (10, &b"file.txt\0\0"[..]),
    ];
    for (length, bytes) in cases {
        let mut record = file("malformed");
        record.set_word(NAME + 4, length);
        let metadata = record.check::<Listed>().unwrap();
        assert_eq!(metadata.name_bytes(), Some(bytes));
        assert_eq!(metadata.name().is_some(), length == 9, "{length}");
    }
}

// @spec META-CHECK-006
#[test]
fn a_gap_before_the_variable_length_data_is_accepted() {
    let mut record = file("gap");
    record.bytes.splice(SLOTS_END..SLOTS_END, [0xff; 8]);
    record.set_word(LENGTH, record.word(LENGTH) + 8);
    record.set_word(NAME, record.word(NAME) + 8);
    assert_eq!(record.check::<Listed>().unwrap().name(), Some(c"file.txt"));
}
