//! Adds up the disk space used by a directory and everything in it, as `du` does.
//!
//! One buffer serves the whole tree.
//!
//! ```sh
//! cargo run --release --example disk_usage -- ~/Documents
//! ```

use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use mac_stat::types::{MountStatus, ObjectType};
use mac_stat::{BulkBuffer, selection};

selection! {
    struct UsageAttrs {
        common { name, object_type, file_id }
        directory { mount_status }
        file { allocated_size, link_count }
    }
}

#[derive(Default)]
struct Usage {
    bytes: i64,
    files: u64,
    /// The files with several names that have been counted.
    linked: HashSet<u64>,
}

fn main() {
    let root = env::args_os().nth(1).unwrap_or_else(|| ".".into());
    let mut buffer = BulkBuffer::new();
    let mut usage = Usage::default();
    let mut pending = vec![PathBuf::from(root)];
    while let Some(path) = pending.pop() {
        if let Err(error) = add_directory(&path, &mut buffer, &mut usage, &mut pending) {
            eprintln!("{}: {error}", path.display());
        }
    }
    let Usage { bytes, files, .. } = usage;
    println!("{files} files use {bytes} bytes");
}

/// Adds the files in a directory to `usage`, and its subdirectories to `pending`.
fn add_directory(
    path: &Path,
    buffer: &mut BulkBuffer<UsageAttrs>,
    usage: &mut Usage,
    pending: &mut Vec<PathBuf>,
) -> io::Result<()> {
    let directory = File::open(path)?;
    let mut batches = mac_stat::read_directory(&directory, buffer);
    while let Some(batch) = batches.next_batch()? {
        for entry in batch {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    eprintln!("{}: {error}", path.display());
                    continue;
                }
            };
            if let Some(file) = entry.file() {
                let has_other_names = file.link_count() > Some(1);
                let id = entry.file_id().unwrap_or(0);
                if has_other_names && !usage.linked.insert(id) {
                    continue;
                }
                usage.files += 1;
                usage.bytes += file.allocated_size().unwrap_or(0);
            }
            if entry.object_type() != Some(ObjectType::VDIR) {
                continue;
            }
            // Another volume's files are not part of this directory's usage.
            let mount_status = entry
                .directory()
                .and_then(|directory| directory.mount_status());
            if mount_status
                .is_some_and(|status| status.contains(MountStatus::DIR_MNTSTATUS_MNTPOINT))
            {
                continue;
            }
            if let Some(name) = entry.name() {
                pending.push(path.join(OsStr::from_bytes(name.to_bytes())));
            }
        }
    }
    Ok(())
}
