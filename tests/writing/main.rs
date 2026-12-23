use std::fs::{self, File};
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use mac_stat::types::{AccessMask, FileFlags, MountFlags, Timespec};
use mac_stat::{Changes, MetadataBuffer, selection};

selection! {
    #[derive(Debug)]
    struct Settable {
        common {
            created_time, modified_time, accessed_time, backed_up_time, finder_info, owner_id,
            group_id, access_mask, flags, owner_uuid, group_uuid, added_time,
            data_protection_class,
        }
    }
}

selection! {
    struct Disk {
        volume { mount_flags }
    }
}

/// The UUID macOS gives the built-in group `staff`, which has ID 20.
const STAFF: [u8; 16] = [
    0xab, 0xcd, 0xef, 0xab, 0xcd, 0xef, 0xab, 0xcd, 0xef, 0xab, 0xcd, 0xef, 0, 0, 0, 20,
];

const fn time(seconds: i64) -> Timespec {
    Timespec {
        seconds,
        nanoseconds: 123,
    }
}

fn empty_directory(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("writing")
        .join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory).unwrap();
    }
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn new_file(directory: &Path, name: &str) -> PathBuf {
    let path = directory.join(name);
    fs::write(&path, "").unwrap();
    path
}

/// Describes every settable attribute of an object, one per line.
fn describe(path: &Path) -> String {
    format!(
        "{:#?}",
        mac_stat::symlink_metadata(path, &mut MetadataBuffer::<Settable>::new()).unwrap()
    )
}

fn modified(path: &Path) -> Option<Timespec> {
    mac_stat::symlink_metadata(path, &mut MetadataBuffer::<Settable>::new())
        .unwrap()
        .modified_time()
}

fn has_data_protection(path: &Path) -> bool {
    let mut buffer = MetadataBuffer::<Disk>::new();
    let flags = mac_stat::metadata(path, &mut buffer)
        .unwrap()
        .volume()
        .mount_flags()
        .unwrap();
    flags.contains(MountFlags::MNT_CPROTECT)
}

unsafe extern "C" {
    fn mbr_uid_to_uuid(id: libc::uid_t, uuid: *mut u8) -> libc::c_int;
}

fn own_uuid() -> [u8; 16] {
    let mut uuid = [0; 16];
    let status = unsafe { mbr_uid_to_uuid(libc::getuid(), uuid.as_mut_ptr()) };
    assert_eq!(status, 0);
    uuid
}

// @spec WRITE-COLLECT-001, WRITE-COLLECT-003, WRITE-APPLY-001, CAT-SET-002
#[test]
fn every_attribute_is_set_whatever_the_order() {
    let root = empty_directory("every");
    let owner = unsafe { libc::getuid() };
    let owner_uuid = own_uuid();
    let mut finder_info = [0; 32];
    finder_info[..4].copy_from_slice(b"TEXT");
    let access_mask = AccessMask::S_IRUSR | AccessMask::S_IWUSR;
    // Without data protection, a file keeps the class it was created with, which is 3.
    let class = if has_data_protection(&root) { 2 } else { 3 };
    let mut additions: [&dyn Fn(Changes) -> Changes; 14] = [
        &|changes| changes.created_time(time(1_100_000_001)),
        &|changes| changes.modified_time(time(1_100_000_002)),
        &|changes| changes.changed_time(time(1_100_000_003)),
        &|changes| changes.accessed_time(time(1_100_000_004)),
        &|changes| changes.backed_up_time(time(1_100_000_005)),
        &|changes| changes.finder_info(finder_info),
        &|changes| changes.owner_id(owner),
        &|changes| changes.group_id(20),
        &|changes| changes.access_mask(access_mask),
        &|changes| changes.flags(FileFlags::UF_NODUMP),
        &|changes| changes.owner_uuid(owner_uuid),
        &|changes| changes.group_uuid(STAFF),
        &|changes| changes.added_time(time(1_100_000_006)),
        &|changes| changes.data_protection_class(class),
    ];
    // Forwards, backwards, and then from the middle outwards.
    for _ in 0..3 {
        let path = new_file(&root, "file");
        let changes = additions
            .iter()
            .fold(Changes::new(), |changes, add| add(changes));
        changes.apply(&path).unwrap();

        let mut buffer = MetadataBuffer::<Settable>::new();
        let entry = mac_stat::metadata(&path, &mut buffer).unwrap();
        assert_eq!(entry.created_time(), Some(time(1_100_000_001)));
        assert_eq!(entry.modified_time(), Some(time(1_100_000_002)));
        assert_eq!(entry.accessed_time(), Some(time(1_100_000_004)));
        // APFS accepts a backup time but does not store it.
        assert_eq!(entry.backed_up_time().map(|time| time.seconds), Some(0));
        assert_eq!(entry.finder_info(), Some(finder_info));
        assert_eq!(entry.owner_id(), Some(owner));
        assert_eq!(entry.group_id(), Some(20));
        let permissions = entry.access_mask().unwrap() & AccessMask::ACCESSPERMS;
        assert_eq!(permissions, access_mask);
        assert_eq!(entry.flags(), Some(FileFlags::UF_NODUMP));
        assert_eq!(entry.owner_uuid(), Some(owner_uuid));
        assert_eq!(entry.group_uuid(), Some(STAFF));
        assert_eq!(entry.added_time(), Some(time(1_100_000_006)));
        assert_eq!(entry.data_protection_class(), Some(class));

        fs::remove_file(&path).unwrap();
        additions.reverse();
        additions[..7].reverse();
    }
}

// @spec WRITE-COLLECT-002, WRITE-APPLY-005, WRITE-APPLY-006
#[test]
fn only_the_added_attributes_change_on_each_file() {
    let root = empty_directory("only");
    let changes = Changes::new()
        .added_time(time(1))
        .flags(FileFlags::UF_HIDDEN)
        .added_time(time(2))
        .flags(FileFlags::UF_NODUMP);
    for name in ["a", "b"] {
        let path = new_file(&root, name);
        let before = describe(&path);
        changes.apply(&path).unwrap();
        let after = describe(&path);
        let changed: Vec<_> = before
            .lines()
            .zip(after.lines())
            .filter(|(before, after)| before != after)
            .map(|(_, after)| after.trim())
            .collect();
        assert_eq!(
            changed,
            ["FileFlags(UF_NODUMP),", "seconds: 2,", "nanoseconds: 123,"]
        );
    }
}

// @spec WRITE-APPLY-001, WRITE-APPLY-002, WRITE-APPLY-003, WRITE-APPLY-004
#[test]
fn every_method_changes_the_right_object() {
    let root = empty_directory("methods");
    let target = new_file(&root, "target");
    let link = root.join("link");
    symlink("target", &link).unwrap();
    let directory = File::open(&root).unwrap();
    let read_only = File::open(&target).unwrap();
    let changes = |seconds| Changes::new().modified_time(time(seconds));

    changes(1).apply(&link).unwrap();
    changes(2).apply_symlink(&link).unwrap();
    assert_eq!(
        (modified(&target), modified(&link)),
        (Some(time(1)), Some(time(2)))
    );
    changes(3).apply_at(&directory, "link").unwrap();
    changes(4).apply_symlink_at(&directory, "link").unwrap();
    assert_eq!(
        (modified(&target), modified(&link)),
        (Some(time(3)), Some(time(4)))
    );
    changes(5).apply_fd(&read_only).unwrap();
    assert_eq!(
        (modified(&target), modified(&link)),
        (Some(time(5)), Some(time(4)))
    );
}

// @spec WRITE-COLLECT-005, WRITE-APPLY-007, WRITE-ERR-001, WRITE-ERR-002
#[test]
fn failures_are_reported() {
    let path = new_file(&empty_directory("failures"), "file");
    let before = describe(&path);
    assert!(Changes::new().apply(&path).is_ok());
    assert!(Changes::default().apply(&path).is_ok());
    assert_eq!(describe(&path), before);

    let error = Changes::new().apply("/does/not/exist").unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::ENOENT));
    let error = Changes::new().apply("with\0nul").unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidInput);
    let error = Changes::new().apply("/".repeat(1024)).unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::ENAMETOOLONG));
    let error = Changes::new().owner_id(0).apply(&path).unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::EPERM));
}

// @spec WRITE-COLLECT-006
#[test]
fn debug_shows_what_was_added() {
    assert_eq!(format!("{:?}", Changes::new()), "Changes");
    let changes = Changes::new()
        .flags(FileFlags::UF_HIDDEN)
        .group_id(20)
        .created_time(time(1));
    assert_eq!(
        format!("{changes:?}"),
        "Changes { created_time: Timespec { seconds: 1, nanoseconds: 123 }, group_id: 20, \
         flags: FileFlags(UF_HIDDEN) }"
    );
}

// @spec CAT-SET-006, WRITE-ERR-001
#[test]
fn some_classes_need_data_protection() {
    let path = new_file(&empty_directory("class"), "file");
    let result = Changes::new().data_protection_class(2).apply(&path);
    let result = result.map_err(|error| error.raw_os_error());
    let mut buffer = MetadataBuffer::<Settable>::new();
    let stored = mac_stat::metadata(&path, &mut buffer)
        .unwrap()
        .data_protection_class();
    if has_data_protection(&path) {
        assert_eq!((result, stored), (Ok(()), Some(2)));
    } else {
        assert_eq!((result, stored), (Err(Some(libc::EINVAL)), Some(3)));
    }
}

/// The documentation of the attributes describes these.
// @spec CAT-SET-003, CAT-SET-004, CAT-SET-005
#[test]
fn attributes_affect_each_other_as_documented() {
    let root = empty_directory("interactions");
    let mut buffer = MetadataBuffer::<Settable>::new();

    let path = new_file(&root, "times");
    Changes::new()
        .modified_time(time(1000))
        .apply(&path)
        .unwrap();
    assert_eq!(
        mac_stat::metadata(&path, &mut buffer)
            .unwrap()
            .created_time(),
        Some(time(1000))
    );
    let both = Changes::new()
        .created_time(time(2000))
        .modified_time(time(500));
    both.apply(&path).unwrap();
    let entry = mac_stat::metadata(&path, &mut buffer).unwrap();
    assert_eq!(
        (entry.created_time(), entry.modified_time()),
        (Some(time(2000)), Some(time(500)))
    );

    let path = new_file(&root, "hidden");
    let mut hidden = [0; 32];
    hidden[8] = 0x40;
    let both = Changes::new().finder_info(hidden).flags(FileFlags::empty());
    both.apply(&path).unwrap();
    assert_eq!(
        mac_stat::metadata(&path, &mut buffer).unwrap().flags(),
        Some(FileFlags::UF_HIDDEN)
    );
    Changes::new()
        .flags(FileFlags::empty())
        .apply(&path)
        .unwrap();
    assert_eq!(
        mac_stat::metadata(&path, &mut buffer)
            .unwrap()
            .finder_info(),
        Some([0; 32])
    );

    let path = new_file(&root, "locked");
    Changes::new()
        .flags(FileFlags::UF_IMMUTABLE)
        .apply(&path)
        .unwrap();
    let change = Changes::new().modified_time(time(3000));
    assert!(change.apply(&path).is_err());
    change.flags(FileFlags::empty()).apply(&path).unwrap();
    assert_eq!(modified(&path), Some(time(3000)));
}
