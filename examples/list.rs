//! Lists a directory, with the size and permissions of each entry.
//!
//! ```sh
//! cargo run --example list -- /Applications
//! ```

use std::env;
use std::fs::File;
use std::io;

use mac_stat::types::{AccessMask, ObjectType};
use mac_stat::{BulkBuffer, selection};

selection! {
    struct ListingAttrs {
        common { name, object_type, access_mask }
        directory { entry_count }
        file { data_length }
    }
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).unwrap_or_else(|| ".".into());
    let directory = File::open(path)?;
    let mut buffer = BulkBuffer::<ListingAttrs>::new();
    let mut batches = mac_stat::read_directory(&directory, &mut buffer);
    while let Some(batch) = batches.next_batch()? {
        for entry in batch {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    eprintln!("{error}");
                    continue;
                }
            };
            let Some(name) = entry.name() else { continue };
            let permissions = entry.access_mask().unwrap_or_default() & AccessMask::ACCESSPERMS;
            // Only one of these sections is present, depending on the type of the object.
            let size = if let Some(directory) = entry.directory() {
                format!("{} entries", directory.entry_count().unwrap_or(0))
            } else if let Some(file) = entry.file() {
                format!("{} bytes", file.data_length().unwrap_or(0))
            } else {
                String::new()
            };
            let suffix = match entry.object_type() {
                Some(ObjectType::VDIR) => "/",
                Some(ObjectType::VLNK) => "@",
                Some(_) | None => "",
            };
            println!(
                "{:03o} {size:>18}  {}{suffix}",
                permissions.bits(),
                name.to_string_lossy()
            );
        }
    }
    Ok(())
}
