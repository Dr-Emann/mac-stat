//! Reads batches and results made by hand, for cases the kernel rarely produces.

use std::error::Error;
use std::io::{self, ErrorKind};

use super::bulk::batch;
use super::system::checked_length;
use crate::bulk::EntryError;
use crate::metadata::check::check;
use crate::{Attribute, common, selection};

selection! { struct Name { common { name } } }

const ATTR_CMN_ERROR: u32 = 0x2000_0000;

/// Makes a record for a named regular file or an unreadable directory entry.
fn record(name: &str, error: i32) -> Vec<u8> {
    let object_type = if error == 0 {
        common::object_type::BIT
    } else {
        0
    };
    let mut name = name.as_bytes().to_vec();
    name.push(0);
    let length = name.len() as u32;
    name.resize(name.len().next_multiple_of(4), 0);
    let words = [
        40 + name.len() as u32,
        ATTR_CMN_ERROR | common::name::BIT | object_type,
        0,
        0,
        0,
        0,
        error as u32,
        12,
        length,
        1,
    ];
    let mut record: Vec<u8> = words.into_iter().flat_map(u32::to_ne_bytes).collect();
    record.extend(name);
    record
}

/// Returns the name of each entry, or the kind and name of its error.
type Item = Result<String, (ErrorKind, Option<String>)>;

fn items(records: &[Vec<u8>]) -> Vec<Item> {
    let mut bytes = records.concat();
    let string = |name: &std::ffi::CStr| name.to_str().unwrap().to_owned();
    batch::<Name>(&mut bytes, records.len() as u32)
        .map(|entry| match entry {
            Ok(entry) => Ok(string(entry.name().unwrap())),
            Err(error) => Err((error.error().kind(), error.name().map(string))),
        })
        .collect()
}

fn ok(name: &str) -> Item {
    Ok(name.to_owned())
}

// @spec READ-BULK-008
#[test]
fn an_unreadable_entry_does_not_affect_the_others() {
    let records = [record("a", 0), record("b", libc::EACCES), record("c", 0)];
    let error = Err((ErrorKind::PermissionDenied, Some("b".to_owned())));
    assert_eq!(items(&records), [ok("a"), error, ok("c")]);
}

// @spec READ-BULK-009, READ-BULK-010
#[test]
fn a_malformed_record_ends_the_batch_only_if_its_length_is_impossible() {
    let invalid = || Err((ErrorKind::InvalidData, None));
    let short = |length: u32| length.to_ne_bytes().to_vec();
    let records = [record("a", 0), short(4), record("b", 0)];
    assert_eq!(items(&records), [ok("a"), invalid(), ok("b")]);
    for length in [0, 3, 1000, u32::MAX] {
        let records = [record("a", 0), short(length), record("b", 0)];
        assert_eq!(items(&records), [ok("a"), invalid()], "{length}");
    }
    let mut cut_off = record("a", 0);
    cut_off.extend([0, 0]);
    assert_eq!(items(&[cut_off, Vec::new()]), [ok("a"), invalid()]);
}

// @spec READ-BULK-011, READ-BULK-012
#[test]
fn an_entry_error_outlives_its_batch_and_converts() {
    fn first() -> Result<(), Box<dyn Error>> {
        let mut bytes = record("secret", libc::EACCES);
        for entry in batch::<Name>(&mut bytes, 1) {
            entry?;
        }
        Ok(())
    }
    let error = first().unwrap_err().downcast::<EntryError>().unwrap();
    assert!(error.to_string().starts_with("secret: "), "{error}");
    let error = io::Error::from(*error);
    assert_eq!(error.raw_os_error(), Some(libc::EACCES));
}

// @spec READ-SINGLE-008, READ-ERR-004
#[test]
fn a_single_result_that_does_not_fit_or_is_malformed_is_an_error() {
    assert_eq!(checked_length(100, 100).unwrap(), 100);
    assert_eq!(
        checked_length(101, 100).unwrap_err().kind(),
        ErrorKind::InvalidData
    );

    let mut bytes = record("a", 0);
    assert!(check::<Name>(&mut bytes).is_ok());
    bytes.pop();
    let error = io::Error::from(check::<Name>(&mut bytes).unwrap_err());
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}
