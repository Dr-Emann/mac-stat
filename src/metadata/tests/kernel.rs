//! Reads records directly from the kernel, without the reading component.

use std::ffi::{CString, c_void};
use std::fs::{self, File};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::{env, io};

use crate::catalogue::types::AttributeSet;
use crate::metadata::check::{LayoutMismatch, check};
use crate::metadata::layout::requested;
use crate::{BulkReadable, Metadata, Selection};

const PACK_INVAL_ATTRS: u32 = 0x8;
const ATTR_CMN_EXTENDED: u32 = 0x20;
const OPTIONS: u32 = PACK_INVAL_ATTRS | ATTR_CMN_EXTENDED;

/// The bytes of one record, which tests can alter before checking them.
pub(super) struct RecordBytes {
    pub(super) bytes: Vec<u8>,
}

impl RecordBytes {
    pub(super) fn check<S: Selection>(&mut self) -> Result<Metadata<'_, S>, LayoutMismatch> {
        check(&mut self.bytes)
    }

    pub(super) fn word(&self, at: usize) -> u32 {
        u32::from_ne_bytes(self.bytes[at..at + 4].try_into().unwrap())
    }

    pub(super) fn set_word(&mut self, at: usize, word: u32) {
        self.bytes[at..at + 4].copy_from_slice(&word.to_ne_bytes());
    }
}

fn request<S: Selection>() -> libc::attrlist {
    let AttributeSet {
        common,
        volume,
        directory,
        file,
        extended,
    } = requested::<S>();
    libc::attrlist {
        bitmapcount: 5,
        reserved: 0,
        commonattr: common,
        volattr: volume,
        dirattr: directory,
        fileattr: file,
        forkattr: extended,
    }
}

pub(super) fn single<S: Selection>(path: &Path) -> RecordBytes {
    let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
    let mut list = request::<S>();
    let mut bytes = vec![0; 8192];
    let status = unsafe {
        libc::getattrlist(
            c_path.as_ptr(),
            (&raw mut list).cast::<c_void>(),
            bytes.as_mut_ptr().cast(),
            bytes.len(),
            OPTIONS,
        )
    };
    assert_eq!(status, 0, "{path:?}: {}", io::Error::last_os_error());
    let length = u32::from_ne_bytes(bytes[..4].try_into().unwrap()) as usize;
    bytes.truncate(length);
    RecordBytes { bytes }
}

pub(super) fn bulk<S: BulkReadable>(directory: &Path) -> Vec<RecordBytes> {
    let directory = File::open(directory).unwrap();
    let mut list = request::<S>();
    let mut records = Vec::new();
    loop {
        let mut bytes = vec![0_u8; 65536];
        let count = unsafe {
            libc::getattrlistbulk(
                directory.as_raw_fd(),
                (&raw mut list).cast::<c_void>(),
                bytes.as_mut_ptr().cast(),
                bytes.len(),
                u64::from(OPTIONS),
            )
        };
        assert!(count >= 0, "{}", io::Error::last_os_error());
        if count == 0 {
            return records;
        }
        let mut rest = bytes.as_slice();
        for _ in 0..count {
            let length = u32::from_ne_bytes(rest[..4].try_into().unwrap()) as usize;
            let (record, after) = rest.split_at(length);
            records.push(RecordBytes {
                bytes: record.to_vec(),
            });
            rest = after;
        }
    }
}

/// Creates a directory holding `file.txt`, which contains "hello", and the directory `inner`,
/// which has two entries.
pub(super) fn directory(name: &str) -> PathBuf {
    let directory = env::temp_dir().join("mac-stat-metadata").join(name);
    fs::create_dir_all(directory.join("inner/a")).unwrap();
    fs::create_dir_all(directory.join("inner/b")).unwrap();
    fs::write(directory.join("file.txt"), "hello").unwrap();
    directory.canonicalize().unwrap()
}
