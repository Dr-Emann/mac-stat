//! Comparisons with the buffers the running kernel returns.

use std::ffi::{CStr, CString, c_void};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use mac_stat::__private::{ATTR_VOL_INFO, Access, Row, Section, SlotContents, rows};
use mac_stat::types::{ObjectType, Timespec};
use mac_stat::{Attribute, common};
use zerocopy::{FromBytes, IntoBytes};

const SECTIONS: [Section; 5] = [
    Section::Common,
    Section::Directory,
    Section::File,
    Section::Extended,
    Section::Volume,
];
const HEADER: usize = 24;
const RETURNED_ATTRS: u32 = 0x8000_0000;
const PACK_INVAL_ATTRS: u32 = 0x8;
const ATTR_CMN_EXTENDED: u32 = 0x20;

/// The UUID macOS gives the built-in group `staff`, which has ID 20.
const STAFF: [u8; 16] = [
    0xab, 0xcd, 0xef, 0xab, 0xcd, 0xef, 0xab, 0xcd, 0xef, 0xab, 0xcd, 0xef, 0, 0, 0, 20,
];

fn request(section: Section, bits: u32) -> libc::attrlist {
    let mut list = libc::attrlist {
        bitmapcount: 5,
        reserved: 0,
        commonattr: RETURNED_ATTRS,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    match section {
        Section::Common => list.commonattr |= bits,
        Section::Directory => list.dirattr = bits,
        Section::File => list.fileattr = bits,
        Section::Extended => list.forkattr = bits,
        Section::Volume => list.volattr = bits | ATTR_VOL_INFO,
    }
    list
}

fn c_path(path: &Path) -> CString {
    CString::new(path.as_os_str().as_bytes()).unwrap()
}

/// Reads the attributes in `bits` and returns the buffer after its header.
fn read(path: &Path, section: Section, bits: u32) -> Vec<u8> {
    let mut list = request(section, bits);
    let mut buffer = vec![0_u32; 4096];
    let path = c_path(path);
    let status = unsafe {
        libc::getattrlist(
            path.as_ptr(),
            (&raw mut list).cast::<c_void>(),
            buffer.as_mut_ptr().cast::<c_void>(),
            size_of_val(&buffer[..]),
            PACK_INVAL_ATTRS | ATTR_CMN_EXTENDED,
        )
    };
    assert_eq!(
        status,
        0,
        "{path:?} {section:?} {bits:#x}: {}",
        io::Error::last_os_error()
    );
    let length = buffer[0] as usize;
    zerocopy::IntoBytes::as_bytes(&buffer[..])[HEADER..length].to_vec()
}

/// Returns the value of a row whose slot is at `at`, following its reference if it has one.
fn value<'a>(row: &Row, bytes: &'a [u8], at: usize) -> Option<&'a [u8]> {
    let slot = bytes.get(at..at + row.size)?;
    match row.slot_contents {
        SlotContents::Value => Some(slot),
        SlotContents::Reference => {
            let offset = i32::from_ne_bytes(slot[..4].try_into().unwrap());
            let length = u32::from_ne_bytes(slot[4..].try_into().unwrap()) as usize;
            let start = at.checked_add_signed(offset as isize)?;
            bytes.get(start..start.checked_add(length)?)
        }
    }
}

struct Objects {
    file: PathBuf,
    clone: PathBuf,
    directory: PathBuf,
}

/// Creates objects whose neighbouring attributes differ as far as possible.
fn objects(name: &str) -> Objects {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if directory.exists() {
        fs::remove_dir_all(&directory).unwrap();
    }
    fs::create_dir_all(&directory).unwrap();
    let file = directory.join("file");
    let clone = directory.join("clone");
    fs::write(&file, vec![7; 5000]).unwrap();
    let (from, to) = (c_path(&file), c_path(&clone));
    assert_eq!(unsafe { libc::clonefile(from.as_ptr(), to.as_ptr(), 0) }, 0);
    for path in [&file, &clone] {
        set_xattr(path, c"com.apple.ResourceFork", &[3; 10_000]);
        set_xattr(path, c"com.apple.FinderInfo", &[b'F'; 32]);
        let acl = Command::new("/bin/chmod")
            .args(["+a", "everyone allow read"])
            .arg(path)
            .status();
        assert!(acl.unwrap().success());
        let mut times = Vec::new();
        for seconds in [
            1_000_000_000_i64,
            1_100_000_000,
            1_200_000_000,
            1_300_000_000,
        ] {
            times.extend(seconds.to_ne_bytes());
            times.extend(0_i64.to_ne_bytes());
        }
        // Both UUIDs read as zero until one is set.
        assert_eq!(set(path, common::group_uuid::BIT, &STAFF), Ok(()));
        // Created, modified, accessed and backed up.
        assert_eq!(set(path, 0x200 | 0x400 | 0x1000 | 0x2000, &times), Ok(()));
    }
    Objects {
        file,
        clone,
        directory,
    }
}

fn set_xattr(path: &Path, name: &CStr, value: &[u8]) {
    let path = c_path(path);
    let status = unsafe {
        libc::setxattr(
            path.as_ptr(),
            name.as_ptr(),
            value.as_ptr().cast(),
            value.len(),
            0,
            0,
        )
    };
    assert_eq!(status, 0, "{name:?}: {}", io::Error::last_os_error());
}

fn set(path: &Path, bits: u32, bytes: &[u8]) -> Result<(), i32> {
    let mut list = request(Section::Common, bits);
    list.commonattr = bits;
    let path = c_path(path);
    let status = unsafe {
        libc::setattrlist(
            path.as_ptr(),
            (&raw mut list).cast::<c_void>(),
            bytes.as_ptr().cast_mut().cast::<c_void>(),
            bytes.len(),
            0,
        )
    };
    if status != 0 {
        return Err(io::Error::last_os_error().raw_os_error().unwrap());
    }
    Ok(())
}

fn paths_for(section: Section, objects: &Objects) -> Vec<PathBuf> {
    match section {
        Section::Common | Section::Extended => vec![
            objects.file.clone(),
            objects.clone.clone(),
            objects.directory.clone(),
            PathBuf::from("/dev/null"),
        ],
        Section::File => vec![
            objects.file.clone(),
            objects.clone.clone(),
            PathBuf::from("/dev/null"),
        ],
        Section::Directory => vec![
            objects.directory.clone(),
            PathBuf::from("/"),
            PathBuf::from("/usr/bin"),
        ],
        Section::Volume => vec![
            PathBuf::from("/"),
            PathBuf::from("/dev"),
            PathBuf::from("/System/Volumes/Data"),
            PathBuf::from("/System/Volumes/VM"),
        ],
    }
}

// @spec CAT-TABLE-004, CAT-TABLE-011
#[test]
fn stored_types_have_the_size_of_the_kernels_slots() {
    let objects = objects("slot-sizes");
    for section in SECTIONS {
        for path in paths_for(section, &objects) {
            for row in rows(section) {
                let bytes = read(&path, section, row.bit);
                let size = match row.slot_contents {
                    SlotContents::Value => bytes.len(),
                    // The slot's own size cannot be told apart from the data it refers to.
                    SlotContents::Reference => continue,
                };
                assert_eq!(size, row.size, "{} of {}", row.name, path.display());
            }
        }
    }
}

// @spec CAT-TABLE-002, CAT-TABLE-003, CAT-TABLE-005
#[test]
fn rows_are_in_the_order_the_kernel_packs_them() {
    let objects = objects("order");
    for section in SECTIONS {
        for path in paths_for(section, &objects) {
            // Free space and similar values can change between two reads.
            let mut mismatched = None;
            for _ in 0..50 {
                mismatched = first_mismatch(section, &path);
                if mismatched.is_none() {
                    break;
                }
            }
            assert_eq!(mismatched, None, "{}", path.display());
        }
    }
}

/// Returns the first row whose value, read alone, is not at the table's position when the whole
/// section is read together.
fn first_mismatch(section: Section, path: &Path) -> Option<&'static str> {
    let all = rows(section).iter().fold(0, |bits, row| bits | row.bit);
    let together = read(path, section, all);
    let mut at = 0;
    for row in rows(section) {
        let alone = read(path, section, row.bit);
        if value(row, &together, at) != value(row, &alone, 0) {
            return Some(row.name);
        }
        at += row.size;
    }
    None
}

// @spec CAT-TYPE-004
#[test]
fn object_types_match_real_objects() {
    let objects = objects("object-types");
    let cases = [
        (objects.file.as_path(), ObjectType::VREG),
        (objects.directory.as_path(), ObjectType::VDIR),
        (Path::new("/dev/null"), ObjectType::VCHR),
    ];
    for (path, expected) in cases {
        let bytes = read(path, Section::Common, common::object_type::BIT);
        assert_eq!(
            ObjectType::read_from_bytes(&bytes),
            Ok(expected),
            "{}",
            path.display()
        );
    }
}

// @spec CAT-TYPE-003, CAT-SET-001
#[test]
fn settable_values_read_from_a_file_can_be_set_as_bytes() {
    let objects = objects("settable");
    for row in rows(Section::Common) {
        match row.access {
            Access::Settable => {}
            Access::ReadOnly => continue,
        }
        let before = read(&objects.file, Section::Common, row.bit);
        assert_eq!(set(&objects.file, row.bit, &before), Ok(()), "{}", row.name);
        if row.name == "changed_time" {
            continue;
        }
        let after = read(&objects.file, Section::Common, row.bit);
        assert_eq!(before, after, "{}", row.name);
    }
}

// @spec CAT-CHANGED-001
#[test]
fn the_kernel_still_ignores_changed_time() {
    let objects = objects("changed-time");
    let mut wanted = 1_000_000_000_i64.to_ne_bytes().to_vec();
    wanted.extend(0_i64.to_ne_bytes());
    let bit = common::changed_time::BIT;
    let before = read(&objects.file, Section::Common, bit);
    assert_eq!(set(&objects.file, bit, &wanted), Ok(()));
    let after = read(&objects.file, Section::Common, bit);
    assert_eq!(
        before, after,
        "macOS now honours changed_time: update its documentation"
    );
}

// @spec CAT-TYPE-014, CAT-TYPE-016
#[test]
fn the_kernel_and_system_time_agree_on_times() {
    let file = objects("system-time").file;
    let bit = common::modified_time::BIT;
    for (seconds, nanoseconds) in [
        (1_000_000_000, 123_456_789),
        (5, 1_500_000_000),
        (0, -100_000_000),
        (-2, 500_000_000),
    ] {
        let time = Timespec {
            seconds,
            nanoseconds,
        };
        assert_eq!(set(&file, bit, time.as_bytes()), Ok(()));
        let modified = fs::metadata(&file).unwrap().modified().unwrap();
        assert_eq!(SystemTime::from(time), modified, "{time:?}");
        let read = read(&file, Section::Common, bit);
        assert_eq!(Timespec::from(modified).as_bytes(), read, "{time:?}");
    }
}
