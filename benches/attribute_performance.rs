use criterion::{Criterion, criterion_group, criterion_main};
use mac_stat::{AttributeSet, attr, get_children_metadata, get_metadata_cstr, get_metadata_fd};
use std::ffi::{CStr, CString};
use std::fs::File;
use std::hint::black_box;
use std::mem::MaybeUninit;
use std::os::unix::io::{AsRawFd, RawFd};
use tempfile::{NamedTempFile, TempDir};

const ATTRS: AttributeSet = AttributeSet::from_attrs(&[
    attr::cmn::RETURNED_ATTRS,
    attr::cmn::ERROR,
    attr::cmn::NAME,
    attr::cmn::DEVID,
    attr::cmn::CRTIME,
    attr::cmn::MODTIME,
    attr::cmn::ACCTIME,
    attr::cmn::ADDEDTIME,
    attr::cmn::BKUPTIME,
    attr::cmn::CHGTIME,
    attr::file::ALLOCSIZE,
    attr::file::DATALENGTH,
    attr::file::LINKCOUNT,
    attr::file::RSRCLENGTH,
    attr::dir::ALLOCSIZE,
    attr::dir::ENTRYCOUNT,
]);

fn just_call_getattrs(path: &CStr, buf: &mut [MaybeUninit<u8>]) {
    let mut attrlist = black_box(libc::attrlist::from(ATTRS));
    unsafe {
        let res = libc::getattrlist(
            path.as_ptr(),
            (&raw mut attrlist).cast(),
            buf.as_mut_ptr().cast(),
            buf.len(),
            libc::FSOPT_ATTR_CMN_EXTENDED | libc::FSOPT_REPORT_FULLSIZE,
        );
        assert_eq!(
            res,
            0,
            "getattrlist failed: {}",
            std::io::Error::last_os_error()
        );
        black_box(&buf[..]);
    }
}

fn just_call_fgetattrs(fd: RawFd, buf: &mut [MaybeUninit<u8>]) {
    let mut attrlist = black_box(libc::attrlist::from(ATTRS));
    unsafe {
        let res = libc::fgetattrlist(
            fd,
            (&raw mut attrlist).cast(),
            buf.as_mut_ptr().cast(),
            buf.len(),
            libc::FSOPT_ATTR_CMN_EXTENDED | libc::FSOPT_REPORT_FULLSIZE,
        );
        assert_eq!(
            res,
            0,
            "fgetattrlist failed: {}",
            std::io::Error::last_os_error()
        );
        black_box(&buf[..]);
    }
}

fn attribute_performance_comparison(c: &mut Criterion) {
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");
    std::fs::write(temp_file.path(), b"test content").expect("Failed to write test file");

    let request = black_box(ATTRS);

    let path_cstr = CString::new(temp_file.path().to_str().expect("Invalid UTF-8 in path"))
        .expect("Invalid path");
    let file_handle = File::open(temp_file.path()).expect("Failed to open file");
    let fd = file_handle.as_raw_fd();
    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];

    let mut group = c.benchmark_group("attribute_performance");

    group.bench_function("syscall_only", |b| {
        b.iter(|| {
            just_call_getattrs(&path_cstr, &mut buffer);
        });
    });

    group.bench_function("mac_stat_with_buffer_reuse", |b| {
        b.iter(|| {
            let metadata = get_metadata_cstr(&mut buffer, &path_cstr, request)
                .expect("Failed to get metadata");
            black_box(metadata);
        });
    });

    group.bench_function("std_fs_metadata", |b| {
        b.iter(|| {
            let metadata = std::fs::metadata(temp_file.path()).expect("Failed to get metadata");
            black_box(metadata);
        });
    });

    group.bench_function("fd_syscall_only", |b| {
        b.iter(|| {
            just_call_fgetattrs(fd, &mut buffer);
        });
    });

    group.bench_function("mac_stat_fd_with_buffer_reuse", |b| {
        b.iter(|| {
            let metadata = get_metadata_fd(&mut buffer, &file_handle, request)
                .expect("Failed to get metadata");
            black_box(metadata);
        });
    });

    group.bench_function("std_fs_file_metadata", |b| {
        b.iter(|| {
            let metadata = file_handle.metadata().expect("Failed to get metadata");
            black_box(metadata);
        });
    });

    group.finish();
}

fn directory_performance_comparison(c: &mut Criterion) {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Populate the directory with a few items
    for i in 0..10 {
        std::fs::write(
            temp_dir.path().join(format!("file_{}.txt", i)),
            b"test content",
        )
        .expect("Failed to write test file");
    }
    for i in 0..5 {
        std::fs::create_dir(temp_dir.path().join(format!("subdir_{}", i)))
            .expect("Failed to create subdirectory");
    }

    let request = black_box(ATTRS);

    let path_cstr = CString::new(temp_dir.path().to_str().expect("Invalid UTF-8 in path"))
        .expect("Invalid path");
    let dir_handle = File::open(temp_dir.path()).expect("Failed to open directory");
    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];

    let mut group = c.benchmark_group("directory_performance");

    group.bench_function("syscall_only", |b| {
        b.iter(|| {
            just_call_getattrs(&path_cstr, black_box(&mut buffer));
        });
    });

    group.bench_function("mac_stat_with_buffer_reuse", |b| {
        b.iter(|| {
            let metadata = get_metadata_cstr(black_box(&mut buffer), &path_cstr, request)
                .expect("Failed to get metadata");
            black_box(metadata);
        });
    });

    group.bench_function("std_fs_metadata", |b| {
        b.iter(|| {
            let metadata =
                std::fs::metadata(black_box(temp_dir.path())).expect("Failed to get metadata");
            black_box(metadata);
        });
    });

    group.bench_function("fd_syscall_only", |b| {
        b.iter(|| {
            just_call_fgetattrs(dir_handle.as_raw_fd(), black_box(&mut buffer));
        });
    });

    group.bench_function("mac_stat_fd_with_buffer_reuse", |b| {
        b.iter(|| {
            let metadata = get_metadata_fd(black_box(&mut buffer), &dir_handle, request)
                .expect("Failed to get metadata");
            black_box(metadata);
        });
    });

    group.bench_function("std_fs_file_metadata", |b| {
        b.iter(|| {
            let metadata = black_box(&dir_handle)
                .metadata()
                .expect("Failed to get metadata");
            black_box(metadata);
        });
    });

    group.finish();
}

fn read_dir_performance_comparison(c: &mut Criterion) {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Populate the directory with items
    for i in 0..500 {
        std::fs::write(
            temp_dir.path().join(format!("file_{}.txt", i)),
            b"test content",
        )
        .expect("Failed to write test file");
    }
    for i in 0..200 {
        std::fs::create_dir(temp_dir.path().join(format!("subdir_{}", i)))
            .expect("Failed to create subdirectory");
    }

    let dir_handle = File::open(temp_dir.path()).expect("Failed to open directory");
    let fd = dir_handle.as_raw_fd();

    let mut group = c.benchmark_group("read_dir_performance");

    group.bench_function("std_fs_read_dir", |b| {
        b.iter(|| {
            let entries = std::fs::read_dir(temp_dir.path()).expect("Failed to read directory");
            for entry in entries {
                let entry = entry.expect("Failed to get entry");
                let metadata = entry.metadata().expect("Failed to get metadata");
                black_box(metadata);
            }
        });
    });

    group.bench_function("getattrlistbulk_syscall_only", |b| {
        b.iter(|| {
            let mut buffer = [0u8; 65536];
            let mut attrlist = black_box(libc::attrlist::from(ATTRS));

            loop {
                let result = unsafe {
                    libc::getattrlistbulk(
                        fd,
                        (&raw mut attrlist).cast(),
                        buffer.as_mut_ptr().cast(),
                        buffer.len(),
                        0,
                    )
                };
                if result == 0 {
                    break;
                }
                assert!(
                    result >= 0,
                    "Failed to get attrlist: {}",
                    std::io::Error::last_os_error()
                );
                black_box(&buffer[..]);
            }

            // Reset directory position for next iteration
            unsafe {
                libc::lseek(fd, 0, libc::SEEK_SET);
            }
        });
    });

    group.bench_function("mac_stat_iter_dir_metadata", |b| {
        b.iter(|| {
            let mut buffer = [MaybeUninit::uninit(); 65536];
            let mut iter =
                get_children_metadata(&dir_handle, ATTRS).expect("Failed to create iterator");

            while let Some(chunk) = iter.next_entries(&mut buffer).expect("Failed to get chunk") {
                for result in chunk {
                    let metadata = result.expect("Failed to parse entry");
                    black_box(metadata);
                }
            }
            iter.rewind().unwrap();
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    attribute_performance_comparison,
    directory_performance_comparison,
    read_dir_performance_comparison
);
criterion_main!(benches);
