use std::collections::BTreeMap;
use std::fs::{self, File, Permissions};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::Path;

use mac_stat::bulk::EntryError;
use mac_stat::types::ObjectType;
use mac_stat::{BulkBuffer, Metadata, selection};

use crate::empty_directory;

// @spec READ-REQ-001
#[test]
fn single_and_bulk_reads_include_the_implicit_access_mask() {
    selection! {
        struct WithFinder {
            common { name, finder_info }
            file { data_length }
        }
    }
    let root = empty_directory("implicit-mask");
    let path = root.join("file");
    fs::write(&path, b"hello").unwrap();
    let mut single = mac_stat::MetadataBuffer::<WithFinder>::new();
    let entry = mac_stat::metadata(&path, &mut single).unwrap();
    assert_eq!(entry.file().unwrap().data_length(), Some(5));
    let directory = File::open(root).unwrap();
    let mut buffer = BulkBuffer::<WithFinder>::with_capacity(1);
    let mut batches = mac_stat::read_directory(&directory, &mut buffer);
    let mut batch = batches.next_batch().unwrap().unwrap();
    let entry = batch.next().unwrap().unwrap();
    assert_eq!(entry.name(), Some(c"file"));
    assert_eq!(entry.file().unwrap().data_length(), Some(5));
}

selection! {
    struct Entry {
        common { name, object_type, file_id, modified_time }
        file { data_length }
    }
}

/// Returns the file ID of each entry by name, and the number of batches they came in.
fn read(buffer: &mut BulkBuffer<Entry>, path: &Path) -> (BTreeMap<Vec<u8>, u64>, usize) {
    let directory = File::open(path).unwrap();
    let mut batches = mac_stat::read_directory(&directory, buffer);
    let (mut ids, mut count) = (BTreeMap::new(), 0);
    while let Some(batch) = batches.next_batch().unwrap() {
        count += 1;
        for entry in batch {
            let entry = entry.unwrap();
            let name = entry.name().unwrap().to_bytes().to_vec();
            assert_eq!(ids.insert(name, entry.file_id().unwrap()), None);
        }
    }
    assert!(batches.next_batch().unwrap().is_none());
    (ids, count)
}

fn expected(path: &Path) -> BTreeMap<Vec<u8>, u64> {
    let entries = fs::read_dir(path).unwrap().map(|entry| {
        let entry = entry.unwrap();
        let id = fs::symlink_metadata(entry.path()).unwrap().ino();
        (entry.file_name().into_vec(), id)
    });
    entries.collect()
}

// @spec READ-BULK-002, READ-BULK-003, READ-BULK-004, READ-BULK-006, READ-BULK-007
#[test]
fn directories_are_read_completely_with_one_buffer() {
    let many = empty_directory("many");
    for index in 0..300 {
        fs::write(many.join(format!("a file with number {index}")), "").unwrap();
    }
    fs::hard_link(many.join("a file with number 0"), many.join("another name")).unwrap();
    symlink("missing", many.join("link")).unwrap();
    let few = empty_directory("few");
    fs::create_dir(few.join("inner")).unwrap();
    let empty = empty_directory("empty");

    // Too small for a record, so it is raised to the smallest size that works.
    let mut small = BulkBuffer::<Entry>::with_capacity(1);
    for path in [&many, &few, &empty] {
        assert_eq!(read(&mut small, path).0, expected(path));
    }
    let (_, small_batches) = read(&mut small, &many);
    let (ids, batches) = read(&mut BulkBuffer::new(), &many);
    assert_eq!(ids, expected(&many));
    assert!(batches < small_batches, "{batches} {small_batches}");
}

// @spec READ-BULK-005, READ-BULK-013, READ-BULK-014
#[test]
fn entries_of_a_batch_can_be_used_together() {
    let root = empty_directory("together");
    for (name, content) in [("a", "1"), ("b", "22"), ("c", "333")] {
        fs::write(root.join(name), content).unwrap();
    }
    symlink("a", root.join("d")).unwrap();
    let directory = File::open(&root).unwrap();
    let mut buffer = BulkBuffer::<Entry>::new();
    let mut batches = mac_stat::read_directory(&directory, &mut buffer);
    let batch = batches.next_batch().unwrap().unwrap();
    let mut batch: Vec<_> = batch.map(Result::unwrap).collect();
    batch.sort_by_key(|entry| entry.name());
    let found: Vec<_> = batch
        .iter()
        .map(|entry| {
            (
                entry.name().unwrap(),
                entry.file().unwrap().data_length().unwrap(),
            )
        })
        .collect();
    assert_eq!(found[..3], [(c"a", 1), (c"b", 2), (c"c", 3)]);
    assert_eq!(batch[3].object_type(), Some(ObjectType::VLNK));

    let directory = File::open(&root).unwrap();
    let mut batches = mac_stat::read_directory(&directory, &mut buffer);
    // This batch is dropped before any of its entries are read.
    assert!(batches.next_batch().unwrap().is_some());
    assert!(batches.next_batch().unwrap().is_none());
}

// @spec READ-BULK-015, READ-ERR-001
#[test]
fn a_failed_batch_can_be_tried_again() {
    let root = empty_directory("again");
    for index in 0..50 {
        fs::write(root.join(format!("file {index}")), "").unwrap();
    }
    let expected: Vec<_> = expected(&root).into_keys().collect();
    let directory = File::open(&root).unwrap();
    let mut buffer = BulkBuffer::<Entry>::with_capacity(1);
    let mut batches = mac_stat::read_directory(&directory, &mut buffer);
    let name = |entry: Result<Metadata<'_, Entry>, EntryError>| {
        entry.unwrap().name().unwrap().to_bytes().to_vec()
    };

    let mut names: Vec<_> = batches.next_batch().unwrap().unwrap().map(name).collect();
    assert!(names.len() < expected.len());

    // The kernel checks permission on every call, even for a directory that is already open.
    fs::set_permissions(&root, Permissions::from_mode(0o000)).unwrap();
    let error = batches.next_batch().map(|_| ()).unwrap_err();
    fs::set_permissions(&root, Permissions::from_mode(0o700)).unwrap();
    assert_eq!(error.raw_os_error(), Some(libc::EACCES));

    while let Some(batch) = batches.next_batch().unwrap() {
        names.extend(batch.map(name));
    }
    names.sort();
    assert_eq!(names, expected);
}

// @spec READ-ERR-001
#[test]
fn reading_something_other_than_a_directory_fails() {
    let file = File::open("/dev/null").unwrap();
    let mut buffer = BulkBuffer::<Entry>::new();
    let error = mac_stat::read_directory(&file, &mut buffer)
        .next_batch()
        .unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::ENOTDIR));
}
