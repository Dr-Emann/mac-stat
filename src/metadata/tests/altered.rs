//! Checks entries altered to be ones the kernel rarely or never returns.

use super::kernel::{Entry, directory, single};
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
/// Object type, Finder information, owner, and file ID.
const COMMON_END: usize = OBJECT_TYPE + 4 + 32 + 4 + 8;
/// File length and clone ID.
const SLOTS_END: usize = COMMON_END + 8 + 8;
const ATTR_CMN_ERROR: u32 = 0x2000_0000;

fn file(name: &str) -> Entry {
    single::<Listed>(&directory(name).join("file.txt"))
}

fn remove(entry: &mut Entry, at: usize, bit: u32) {
    entry.set_word(at, entry.word(at) & !bit);
}

/// Makes the entry look like one the kernel could not read.
fn make_unreadable(entry: &mut Entry) {
    entry.set_word(RETURNED_COMMON, common::name::BIT | ATTR_CMN_ERROR);
    entry.set_word(RETURNED_FILE, 0);
    entry.set_word(RETURNED_EXTENDED, 0);
    entry.set_word(ERROR, 13);
}

// @spec META-CHECK-001, META-CHECK-005
#[test]
fn entries_of_the_wrong_length_are_rejected() {
    for length in [0, 3, 23, NAME, SLOTS_END - 4] {
        let mut entry = file("length");
        entry.bytes.truncate(length);
        if length >= 4 {
            entry.set_word(LENGTH, length as u32);
        }
        assert!(entry.check::<Listed>().is_err(), "{length}");
    }
    let mut entry = file("length");
    entry.set_word(LENGTH, entry.word(LENGTH) + 4);
    assert!(entry.check::<Listed>().is_err());
}

// @spec META-VIEW-001, META-VIEW-002
#[test]
fn an_unrecognized_object_type_uses_the_file_section() {
    let mut entry = file("unknown");
    entry.set_word(OBJECT_TYPE, u32::MAX);
    let entry = entry.check::<Listed>().unwrap();
    assert!(entry.directory().is_none());
    assert_eq!(entry.file().unwrap().data_length(), Some(5));
}

// @spec META-CHECK-002, META-GET-008, META-VIEW-003
#[test]
fn an_unreadable_entry_has_only_its_name_and_error() {
    let mut entry = file("unreadable");
    make_unreadable(&mut entry);
    {
        let entry = entry.check::<Listed>().unwrap();
        assert_eq!(entry.name(), Some(c"file.txt"));
        assert_eq!(error_code(entry), Some(13));
        assert_eq!(entry.file_id(), None);
        assert!(entry.file().is_none() && entry.directory().is_none());
        assert!(entry.extended().section.is_none());
        assert_eq!(entry.extended().clone_id(), None);
    }

    entry.set_word(RETURNED_EXTENDED, 1);
    assert!(entry.check::<Listed>().is_err());

    entry.set_word(RETURNED_EXTENDED, 0);
    entry.bytes.truncate(COMMON_END);
    entry.set_word(LENGTH, COMMON_END as u32);
    assert_eq!(entry.check::<Listed>().unwrap().extended().clone_id(), None);
}

// @spec META-CHECK-002, META-CHECK-003
#[test]
fn missing_finder_information_cannot_hide_an_inconsistent_returned_set() {
    let mut entry = file("inconsistent");
    remove(
        &mut entry,
        RETURNED_COMMON,
        common::object_type::BIT | common::finder_info::BIT,
    );
    assert_ne!(entry.word(RETURNED_FILE) & crate::file::data_length::BIT, 0);
    assert!(entry.check::<Listed>().is_err());
}

// @spec META-CHECK-003, META-CHECK-005, META-GET-002
#[test]
fn missing_finder_information_does_not_shorten_the_requested_layout() {
    let mut entry = file("finder_bounds");
    remove(&mut entry, RETURNED_COMMON, common::finder_info::BIT);
    entry.set_word(NAME, (SLOTS_END - 1 - NAME) as u32);
    entry.set_word(NAME + 4, 1);
    entry.bytes[SLOTS_END - 1] = 0;
    assert_eq!(entry.check::<Listed>().unwrap().name_bytes(), None);

    entry.bytes.truncate(SLOTS_END - 4);
    entry.set_word(LENGTH, entry.bytes.len() as u32);
    assert!(entry.check::<Listed>().is_err());
}

// @spec META-CHECK-003
#[test]
fn missing_finder_information_hides_later_values() {
    let mut entry = file("finder");
    remove(&mut entry, RETURNED_COMMON, common::finder_info::BIT);
    let entry = entry.check::<Listed>().unwrap();
    assert_eq!(entry.name(), Some(c"file.txt"));
    assert_eq!(entry.finder_info(), None);
    assert_eq!((entry.owner_id(), entry.file_id()), (None, None));
    assert_eq!(entry.file().unwrap().data_length(), None);
    assert_eq!(entry.extended().clone_id(), None);
}

// @spec META-GET-002, META-GET-007, META-GET-012
#[test]
fn references_to_slots_or_past_the_end_are_not_followed() {
    let end = file("references").bytes.len();
    for target in [0, NAME, SLOTS_END - 4, end] {
        let mut entry = file("references");
        // Every byte is NUL-terminated on its own, so only its position can be rejected.
        entry.bytes[SLOTS_END - 4] = 0;
        entry.set_word(NAME, (target as i32 - NAME as i32) as u32);
        entry.set_word(NAME + 4, 1);
        let entry = entry.check::<Listed>().unwrap();
        assert_eq!(entry.name(), None, "{target}");
        assert_eq!(entry.name_bytes(), None, "{target}");
    }

    let mut entry = file("references");
    make_unreadable(&mut entry);
    entry.set_word(NAME, 8);
    entry.bytes[NAME + 8] = 0;
    entry.set_word(NAME + 4, 1);
    let entry = entry.check::<Listed>().unwrap();
    assert_eq!((entry.name(), entry.name_bytes()), (None, None));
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
        let mut entry = file("malformed");
        entry.set_word(NAME + 4, length);
        let entry = entry.check::<Listed>().unwrap();
        assert_eq!(entry.name_bytes(), Some(bytes));
        assert_eq!(entry.name().is_some(), length == 9, "{length}");
    }
}

// @spec META-CHECK-006
#[test]
fn a_gap_before_the_variable_length_data_is_accepted() {
    let mut entry = file("gap");
    entry.bytes.splice(SLOTS_END..SLOTS_END, [0xff; 8]);
    entry.set_word(LENGTH, entry.word(LENGTH) + 8);
    entry.set_word(NAME, entry.word(NAME) + 8);
    assert_eq!(entry.check::<Listed>().unwrap().name(), Some(c"file.txt"));
}
