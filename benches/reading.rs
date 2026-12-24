//! Compares reading with this library, with direct system calls, and with the standard library.
//!
//! ```sh
//! cargo bench
//! ```

use std::ffi::{CString, OsStr, c_void};
use std::fs::{self, File};
use std::hint::black_box;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use mac_stat::types::Timespec;
use mac_stat::{BulkBuffer, Metadata, MetadataBuffer, selection};

const FILES: u32 = 5_000;
const ATTR_CMN_ERROR: u32 = 0x2000_0000;

selection! {
    struct Entry {
        common { name, modified_time, file_id }
        file { data_length }
    }
}

/// The buffer's contents for a file when requesting the attributes of `Entry`.
#[derive(Clone, Copy)]
#[repr(C, packed(4))]
struct RawEntry {
    length: u32,
    returned: libc::attribute_set_t,
    error: u32,
    name: libc::attrreference_t,
    object_type: u32,
    modified_time: libc::timespec,
    file_id: u64,
    data_length: i64,
}

/// A value that depends on every attribute read, so that none of the reads can be skipped.
fn combine(name: &[u8], seconds: i64, nanoseconds: i64, file_id: u64, length: i64) -> u64 {
    (name.len() as u64)
        .wrapping_add(seconds as u64)
        .wrapping_add(nanoseconds as u64)
        .wrapping_add(file_id)
        .wrapping_add(length as u64)
}

fn combine_entry(entry: Metadata<'_, Entry>) -> Option<u64> {
    let Timespec {
        seconds,
        nanoseconds,
    } = entry.modified_time()?;
    let [name @ .., _nul] = entry.name_bytes()? else {
        return None;
    };
    Some(combine(
        name,
        seconds,
        nanoseconds,
        entry.file_id()?,
        entry.file()?.data_length()?,
    ))
}

/// # Safety
///
/// `entry` must point to an entry the kernel wrote for the attributes of `Entry`.
unsafe fn combine_raw(entry: *const u8) -> Option<u64> {
    const COMMON: u32 = libc::ATTR_CMN_NAME | libc::ATTR_CMN_MODTIME | libc::ATTR_CMN_FILEID;
    let raw = unsafe { entry.cast::<RawEntry>().read_unaligned() };
    let returned = raw.returned;
    if returned.commonattr & COMMON != COMMON || returned.fileattr & libc::ATTR_FILE_DATALENGTH == 0
    {
        return None;
    }
    let (name, time) = (raw.name, raw.modified_time);
    let name = unsafe {
        let start = entry
            .add(std::mem::offset_of!(RawEntry, name))
            .offset(name.attr_dataoffset as isize);
        std::slice::from_raw_parts(start, name.attr_length as usize - 1)
    };
    Some(combine(
        name,
        time.tv_sec,
        time.tv_nsec,
        raw.file_id,
        raw.data_length,
    ))
}

fn raw_request() -> libc::attrlist {
    libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_RETURNED_ATTRS
            | ATTR_CMN_ERROR
            | libc::ATTR_CMN_NAME
            | libc::ATTR_CMN_OBJTYPE
            | libc::ATTR_CMN_MODTIME
            | libc::ATTR_CMN_FILEID,
        volattr: 0,
        dirattr: 0,
        fileattr: libc::ATTR_FILE_DATALENGTH,
        forkattr: 0,
    }
}

fn batches_with_library(path: &Path, buffer: &mut BulkBuffer<Entry>) -> u64 {
    let directory = File::open(path).unwrap();
    let mut batches = mac_stat::read_directory(&directory, buffer);
    let mut total = 0_u64;
    while let Some(batch) = batches.next_batch().unwrap() {
        for entry in batch {
            total = total.wrapping_add(combine_entry(entry.unwrap()).unwrap());
        }
    }
    total
}

fn batches_with_system_calls(path: &Path, buffer: &mut [u64]) -> u64 {
    let directory = File::open(path).unwrap();
    let mut request = raw_request();
    let mut total = 0_u64;
    loop {
        let count = unsafe {
            libc::getattrlistbulk(
                directory.as_raw_fd(),
                (&raw mut request).cast::<c_void>(),
                buffer.as_mut_ptr().cast::<c_void>(),
                size_of_val(buffer),
                u64::from(libc::FSOPT_PACK_INVAL_ATTRS | libc::FSOPT_ATTR_CMN_EXTENDED),
            )
        };
        assert!(count >= 0);
        if count == 0 {
            return total;
        }
        let mut entry = buffer.as_ptr().cast::<u8>();
        for _ in 0..count {
            unsafe {
                total = total.wrapping_add(combine_raw(entry).unwrap());
                entry = entry.add(entry.cast::<u32>().read() as usize);
            }
        }
    }
}

fn files_with_library(path: &Path, buffer: &mut MetadataBuffer<Entry>) -> u64 {
    let directory = File::open(path).unwrap();
    let mut total = 0_u64;
    for entry in fs::read_dir(path).unwrap() {
        let name = entry.unwrap().file_name();
        let metadata = mac_stat::metadata_at(&directory, name, buffer).unwrap();
        total = total.wrapping_add(combine_entry(metadata).unwrap());
    }
    total
}

fn directory_with_std(path: &Path) -> u64 {
    let mut total = 0_u64;
    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        total = total.wrapping_add(combine_std(&entry.file_name(), &entry.metadata().unwrap()));
    }
    total
}

fn combine_std(name: &OsStr, metadata: &fs::Metadata) -> u64 {
    combine(
        name.as_bytes(),
        metadata.mtime(),
        metadata.mtime_nsec(),
        metadata.ino(),
        metadata.size() as i64,
    )
}

/// Returns a directory of `FILES` files, which is kept between runs.
fn files() -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reading-benchmark");
    fs::create_dir_all(&directory).unwrap();
    for index in 0..FILES {
        let path = directory.join(format!("a file with number {index:05}"));
        if !path.exists() {
            fs::write(path, format!("{index}")).unwrap();
        }
    }
    directory
}

fn read_directory(criterion: &mut Criterion) {
    let path = files();
    let mut buffer = BulkBuffer::new();
    let mut file_buffer = MetadataBuffer::new();
    let mut raw_buffer = vec![0_u64; 32 * 1024 / size_of::<u64>()];
    let expected = directory_with_std(&path);
    assert_eq!(batches_with_library(&path, &mut buffer), expected);
    assert_eq!(batches_with_system_calls(&path, &mut raw_buffer), expected);
    assert_eq!(files_with_library(&path, &mut file_buffer), expected);

    let mut group = criterion.benchmark_group("directory");
    group.throughput(Throughput::Elements(FILES.into()));
    group.bench_function("batches, system calls", |bencher| {
        bencher.iter(|| batches_with_system_calls(black_box(&path), &mut raw_buffer));
    });
    group.bench_function("batches, mac-stat", |bencher| {
        bencher.iter(|| batches_with_library(black_box(&path), &mut buffer));
    });
    group.bench_function("one at a time, mac-stat", |bencher| {
        bencher.iter(|| files_with_library(black_box(&path), &mut file_buffer));
    });
    group.bench_function("one at a time, std", |bencher| {
        bencher.iter(|| directory_with_std(black_box(&path)));
    });
    group.finish();
}

fn file_with_system_call(path: &Path, buffer: &mut [u64]) -> u64 {
    let path = CString::new(path.as_os_str().as_bytes()).unwrap();
    let mut request = raw_request();
    unsafe {
        let status = libc::getattrlist(
            path.as_ptr(),
            (&raw mut request).cast::<c_void>(),
            buffer.as_mut_ptr().cast::<c_void>(),
            size_of_val(buffer),
            libc::FSOPT_PACK_INVAL_ATTRS
                | libc::FSOPT_ATTR_CMN_EXTENDED
                | libc::FSOPT_REPORT_FULLSIZE,
        );
        assert_eq!(status, 0);
        combine_raw(buffer.as_ptr().cast::<u8>()).unwrap()
    }
}

fn read_file(criterion: &mut Criterion) {
    let path = files().join("a file with number 00000");
    let mut buffer = MetadataBuffer::<Entry>::new();
    let mut raw_buffer = [0_u64; 256];
    let name = path.file_name().unwrap();
    let expected = combine_std(name, &fs::metadata(&path).unwrap());
    assert_eq!(
        combine_entry(mac_stat::metadata(&path, &mut buffer).unwrap()),
        Some(expected)
    );
    assert_eq!(file_with_system_call(&path, &mut raw_buffer), expected);

    let mut group = criterion.benchmark_group("file");
    group.bench_function("system call", |bencher| {
        bencher.iter(|| file_with_system_call(black_box(&path), &mut raw_buffer));
    });
    group.bench_function("mac-stat", |bencher| {
        bencher.iter(|| combine_entry(mac_stat::metadata(black_box(&path), &mut buffer).unwrap()));
    });
    group.bench_function("std", |bencher| {
        bencher.iter(|| combine_std(name, &fs::metadata(black_box(&path)).unwrap()));
    });
    group.finish();
}

criterion_group! {
    name = reading;
    config = Criterion::default()
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(4));
    targets = read_directory, read_file
}
criterion_main!(reading);
