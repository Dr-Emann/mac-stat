//! Reads a file whose Finder information the kernel fails to read.
//!
//! FAT has no extended attributes, so macOS keeps the Finder information of `DAMAGED` in
//! `._DAMAGED`.
//! The tests mount a volume whose directory gives that file a size but no first cluster, so reading
//! it fails.

use std::ffi::{CStr, CString};
use std::fs;
use std::os::macos::fs::MetadataExt;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, io, iter, ptr};

use super::kernel::{bulk, single};
use crate::{BulkReadable, DescribesObjects, Metadata, Selects, common, file, selection};

selection! {
    struct Plain {
        common { name, finder_info, owner_id, group_id, file_id }
        file { data_length }
    }
}

selection! {
    struct WithoutFinder {
        common { name, owner_id, group_id, file_id }
        file { data_length }
    }
}

selection! {
    /// The access control list keeps the kernel from using the filesystem's own bulk reads.
    struct ReadSingly {
        common { name, finder_info, owner_id, group_id, access_control_list, file_id }
        file { data_length }
    }
}

const SECTOR: usize = 512;
const SECTORS: u8 = 16;

/// Returns a FAT12 volume with one sector per cluster, whose sectors are the boot sector, the file
/// allocation table, the root directory, and then the clusters, numbered from 2.
fn image() -> Vec<u8> {
    let mut image = vec![0; SECTOR * usize::from(SECTORS)];
    let mut write = |at: usize, bytes: &[u8]| image[at..at + bytes.len()].copy_from_slice(bytes);

    write(0, b"\xeb\x3c\x90MAC-STAT");
    // Bytes per sector, sectors per cluster, reserved sectors, tables, and entries in the root.
    write(11, &[0, 2, 1, 1, 0, 1, 16, 0]);
    // Sectors, media type, sectors per table, sectors per track, and heads.
    write(19, &[SECTORS, 0, 0xf8, 1, 0, 1, 0, 1, 0]);
    write(36, b"\x80\0\x29\0\0\0\0MAC-STAT   FAT12   ");
    write(SECTOR - 2, b"\x55\xaa");

    // Two reserved entries, then clusters 2 and 3, each the last of its file.
    write(SECTOR, b"\xf8\xff\xff\xff\xff\xff");

    let root = 2 * SECTOR;
    let short_name = b"_DAMAG~1   ";
    write(root, &directory_entry(b"INTACT     ", 2, 5));
    write(root + 32, &directory_entry(b"DAMAGED    ", 3, 5));
    write(root + 64, &long_name("._DAMAGED", short_name));
    write(root + 96, &directory_entry(short_name, 0, 4096));

    write(3 * SECTOR, b"hello");
    write(4 * SECTOR, b"hello");
    image
}

fn directory_entry(name: &[u8; 11], first_cluster: u16, size: u32) -> [u8; 32] {
    let mut entry = [0; 32];
    entry[..11].copy_from_slice(name);
    entry[26..28].copy_from_slice(&first_cluster.to_le_bytes());
    entry[28..].copy_from_slice(&size.to_le_bytes());
    entry
}

/// Returns the entry that gives the file in the entry after it a name of up to 12 characters.
fn long_name(name: &str, short_name: &[u8; 11]) -> [u8; 32] {
    let mut entry = [0; 32];
    entry[0] = 0x41;
    entry[11] = 0x0f;
    for byte in short_name {
        entry[13] = u8::rotate_right(entry[13], 1).wrapping_add(*byte);
    }
    let units = name.encode_utf16().chain([0]).chain(iter::repeat(0xffff));
    let positions = (1..11).chain(14..26).chain(28..32).step_by(2);
    for (at, unit) in positions.zip(units) {
        entry[at..at + 2].copy_from_slice(&unit.to_le_bytes());
    }
    entry
}

struct Volume {
    mount_point: PathBuf,
}

impl Volume {
    fn mount(name: &str) -> Self {
        let directory = env::temp_dir().join("mac-stat-unreadable").join(name);
        let mount_point = directory.join("volume");
        fs::create_dir_all(&mount_point).unwrap();
        let mount_point = mount_point.canonicalize().unwrap();
        // A run that was killed leaves the volume mounted.
        detach(&mount_point);

        let path = directory.join("volume.img");
        fs::write(&path, image()).unwrap();
        let output = Command::new("/usr/bin/hdiutil")
            .args(["attach", "-readonly", "-nobrowse", "-mountpoint"])
            .args([&mount_point, &path])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        Self { mount_point }
    }
}

impl Drop for Volume {
    fn drop(&mut self) {
        let Self { mount_point } = self;
        detach(mount_point);
    }
}

fn detach(mount_point: &Path) {
    let _ = Command::new("/usr/bin/hdiutil")
        .args(["detach", "-force"])
        .arg(mount_point)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn finder_info_error(path: &Path) -> Option<i32> {
    let path = CString::new(path.as_os_str().as_bytes()).unwrap();
    let name = c"com.apple.FinderInfo";
    let size = unsafe { libc::getxattr(path.as_ptr(), name.as_ptr(), ptr::null_mut(), 0, 0, 0) };
    if size >= 0 {
        return None;
    }
    io::Error::last_os_error().raw_os_error()
}

/// The values of the attributes after the Finder information.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Later {
    owner_id: Option<u32>,
    group_id: Option<u32>,
    file_id: Option<u64>,
    data_length: Option<i64>,
}

fn later<S>(entry: Metadata<'_, S>) -> Later
where
    S: DescribesObjects
        + Selects<common::owner_id>
        + Selects<common::group_id>
        + Selects<common::file_id>
        + Selects<file::data_length>,
{
    Later {
        owner_id: entry.owner_id(),
        group_id: entry.group_id(),
        file_id: entry.file_id(),
        data_length: entry.file().unwrap().data_length(),
    }
}

fn read_in_bulk<S>(volume: &Volume, name: &CStr) -> (Option<[u8; 32]>, Later)
where
    S: BulkReadable
        + Selects<common::finder_info>
        + Selects<common::owner_id>
        + Selects<common::group_id>
        + Selects<common::file_id>
        + Selects<file::data_length>,
{
    for record in bulk::<S>(&volume.mount_point) {
        let bytes = record.bytes.clone();
        let entry = record.check::<S>().unwrap();
        if entry.name() == Some(name) {
            let result = (entry.finder_info(), later(entry));
            assert_eq!(record.bytes, bytes);
            return result;
        }
    }
    panic!("missing directory entry {name:?}")
}

// @spec META-LAYOUT-003, META-LAYOUT-004
#[test]
fn kernel_skips_unreadable_finder_information() {
    let volume = Volume::mount("kernel");
    let damaged = volume.mount_point.join("DAMAGED");

    // The kernel supplies zeros for these errors, so the rest of the test would prove nothing.
    let error = finder_info_error(&damaged).expect("the Finder information can be read");
    assert!(
        ![libc::ENOATTR, libc::ENOENT, libc::ENOTSUP, libc::EPERM].contains(&error),
        "macOS no longer reports the damage as an unusual error: {error}",
    );

    // Length, returned masks, error, name reference and object type precede Finder information.
    const START: usize = 4 + 20 + 4 + 8 + 4;
    let control = single::<WithoutFinder>(&damaged);
    let expected = &control.bytes[START..START + 24];
    let check = |kind: &str, bytes: &[u8], acl_size: usize| {
        let matches = |at: usize| {
            let id = at + 8 + acl_size;
            bytes[at..at + 8] == expected[..8] && bytes[id..id + 16] == expected[8..]
        };
        assert!(
            !matches(START + 32),
            "{kind} now preserves the Finder information slot. Review the kernel bug warning on common::finder_info."
        );
        assert!(matches(START), "{kind} has an unexpected record layout");
    };
    check("single read", &single::<Plain>(&damaged).bytes, 0);
    for record in bulk::<ReadSingly>(&volume.mount_point) {
        if record.check::<ReadSingly>().unwrap().name() == Some(c"DAMAGED") {
            check("fallback bulk read", &record.bytes, 8);
            return;
        }
    }
    panic!("missing directory entry DAMAGED");
}

// @spec META-CHECK-004, META-GET-001
#[test]
fn unreadable_finder_information_preserves_the_kernel_report() {
    let volume = Volume::mount("library");
    let damaged = volume.mount_point.join("DAMAGED");
    let intact = volume.mount_point.join("INTACT");
    let correct = |path: &Path| {
        let metadata = fs::metadata(path).unwrap();
        Later {
            owner_id: Some(metadata.st_uid()),
            group_id: Some(metadata.st_gid()),
            file_id: Some(metadata.st_ino()),
            data_length: Some(5),
        }
    };

    let record = single::<Plain>(&intact);
    let entry = record.check::<Plain>().unwrap();
    assert_eq!(entry.finder_info(), Some([0; 32]));
    assert_eq!(later(entry), correct(&intact));
    let read = read_in_bulk::<ReadSingly>(&volume, c"INTACT");
    assert_eq!(read, (Some([0; 32]), correct(&intact)));

    let control = single::<WithoutFinder>(&damaged);
    let expected = correct(&damaged);
    assert_eq!(later(control.check::<WithoutFinder>().unwrap()), expected);

    let record = single::<Plain>(&damaged);
    let bytes = record.bytes.clone();
    let entry = record.check::<Plain>().unwrap();
    assert_eq!(entry.name(), Some(c"DAMAGED"));
    let single = (entry.finder_info(), later(entry));
    assert_eq!(record.bytes, bytes);
    let fallback = read_in_bulk::<ReadSingly>(&volume, c"DAMAGED");
    let plain = read_in_bulk::<Plain>(&volume, c"DAMAGED");
    eprintln!("Without Finder information: {expected:?}");
    eprintln!("Single: {single:?}, fallback bulk: {fallback:?}, plain bulk: {plain:?}");
}
