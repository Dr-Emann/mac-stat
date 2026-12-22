use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::Path;
use std::process::{Command, Stdio};

use mac_stat::types::ObjectType;
use mac_stat::{Buffer, metadata};

use crate::empty_directory;

metadata! {
    struct Entry {
        common { name, object_type, file_id, access_control_list, full_path }
        file { data_length }
        extended { relative_path, no_firmlink_path, clone_id }
    }
}

metadata! { struct Volume { volume { mount_point, size } } }

// @spec READ-SINGLE-001, READ-SINGLE-002, READ-SINGLE-003, READ-SINGLE-004, READ-SINGLE-006
// @spec READ-REQ-001
#[test]
fn every_method_reads_the_right_object() {
    let root = empty_directory("methods");
    let (target, link) = (root.join("target"), root.join("link"));
    fs::write(&target, "hello").unwrap();
    symlink("target", &link).unwrap();
    let target_id = fs::metadata(&target).unwrap().ino();
    let link_id = fs::symlink_metadata(&link).unwrap().ino();
    let directory = File::open(&root).unwrap();
    let file = File::open(&target).unwrap();

    let mut buffer = Buffer::<Entry>::new();
    for (entry, id) in [
        (buffer.read(&link).unwrap().file_id(), target_id),
        (buffer.read_symlink(&link).unwrap().file_id(), link_id),
        (
            buffer.read_at(&directory, "link").unwrap().file_id(),
            target_id,
        ),
        (
            buffer
                .read_symlink_at(&directory, "link")
                .unwrap()
                .file_id(),
            link_id,
        ),
        (buffer.read_file(&file).unwrap().file_id(), target_id),
    ] {
        assert_eq!(entry, Some(id));
    }

    let entry = buffer.read(&target).unwrap();
    assert_eq!(entry.name(), Some(c"target"));
    assert_eq!(entry.file().unwrap().data_length(), Some(5));
    assert_eq!(entry.object_type(), Some(ObjectType::VREG));
    assert!(entry.extended().clone_id().is_some());
}

// @spec READ-SINGLE-005
#[test]
fn a_volume_is_read_through_any_object_on_it() {
    let mut buffer = Buffer::<Volume>::new();
    let volume = buffer.read("/dev/null").unwrap().volume();
    assert_eq!(volume.mount_point(), Some(c"/dev"));
    assert!(buffer.read("/").unwrap().volume().size() > Some(0));
}

// The path without firmlinks is left out because it is longer, and would not fit the limit.
metadata! { struct Paths { common { full_path } extended { relative_path } } }

// @spec READ-SINGLE-007, CAT-TABLE-012, META-LAYOUT-005, META-LAYOUT-006
#[test]
fn a_path_of_the_greatest_length_fits() {
    let mut path = empty_directory("long").canonicalize().unwrap();
    let limit = 1023;
    while path.as_os_str().len() + 1 < limit {
        let left = limit - path.as_os_str().len() - 1;
        // Leaves room for at least one more component, unless this is the last.
        let length = if left > 255 { left.min(250) } else { left };
        path.push("x".repeat(length));
        fs::create_dir(&path).unwrap();
    }
    assert_eq!(path.as_os_str().len(), limit);
    let mut buffer = Buffer::<Paths>::new();
    let entry = buffer.read(&path).unwrap();
    assert_eq!(
        entry.full_path().unwrap().to_bytes(),
        path.as_os_str().as_bytes()
    );
    assert!(entry.extended().relative_path().is_some());
}

metadata! { struct AccessControlList { common { access_control_list } } }

// @spec READ-SINGLE-007, CAT-TABLE-012, META-LAYOUT-005, META-LAYOUT-006
#[test]
fn a_long_access_control_list_fits() {
    let path = empty_directory("acl").join("file");
    fs::write(&path, "").unwrap();
    // The system allows 128 entries, but `chmod` only 126.
    let mut chmod = Command::new("chmod")
        .arg("-E")
        .arg(&path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let entries = "group:everyone allow read\n".repeat(126);
    chmod
        .stdin
        .take()
        .unwrap()
        .write_all(entries.as_bytes())
        .unwrap();
    assert!(chmod.wait().unwrap().success());

    let mut buffer = Buffer::<AccessControlList>::new();
    let entry = buffer.read(&path).unwrap();
    assert_eq!(entry.access_control_list().unwrap().len(), 44 + 126 * 24);
}

// @spec READ-ERR-001, READ-ERR-002, READ-ERR-003
#[test]
fn failures_are_reported() {
    let mut buffer = Buffer::<Entry>::new();
    let error = buffer.read("/does/not/exist").unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::ENOENT));
    let error = buffer.read("with\0nul").unwrap_err();
    assert_eq!(
        (error.kind(), error.raw_os_error()),
        (ErrorKind::InvalidInput, None)
    );
    for length in [1024, 5000] {
        let error = buffer.read(Path::new(&"/".repeat(length))).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(libc::ENAMETOOLONG));
    }
    assert!(buffer.read("/".repeat(1023)).is_ok());
}
