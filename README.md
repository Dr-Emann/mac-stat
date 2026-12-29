# mac-stat

Fast, safe access to file, directory, and volume attributes on macOS.

macOS can return exactly the attributes you ask for, for one file or for a whole directory at once, and can set several in one call.
This library wraps the system calls that do so: `getattrlist`, `getattrlistbulk`, and `setattrlist`.
It reads values directly from the memory the system wrote, so it costs about the same as calling them from C.

## Reading a file

Declare a selection, a type that names the attributes you want, and read them into a buffer:

```rust
use mac_stat::{MetadataBuffer, selection};

selection! {
    struct ObjectAttrs {
        common { name, modified_time }
        file { data_length }
        directory { entry_count }
    }
}

fn main() -> std::io::Result<()> {
    let mut buffer = MetadataBuffer::<ObjectAttrs>::new();
    let entry = mac_stat::metadata("Cargo.toml", &mut buffer)?;
    println!("{:?} was modified at {:?}", entry.name(), entry.modified_time());
    if let Some(file) = entry.file() {
        println!("It holds {:?} bytes", file.data_length());
    }
    Ok(())
}
```

Every accessor returns an `Option`, because not every filesystem supports every attribute.
Using an attribute that the selection does not include is a compile error.

## Reading a directory

`read_directory` fills a `BulkBuffer` with a batch of entries per system call.

```rust
use std::fs::File;

use mac_stat::{BulkBuffer, selection};

selection! {
    struct ListingAttrs {
        common { name }
        file { data_length }
    }
}

fn main() -> std::io::Result<()> {
    let directory = File::open("src")?;
    let mut buffer = BulkBuffer::<ListingAttrs>::new();
    let mut batches = mac_stat::read_directory(&directory, &mut buffer);
    while let Some(batch) = batches.next_batch()? {
        for entry in batch {
            let entry = entry?;
            println!("{:?}: {:?}", entry.name(), entry.file().and_then(|file| file.data_length()));
        }
    }
    Ok(())
}
```

You can reuse one buffer for any number of directories.
Reads allocate memory only to report errors.

## Reading a volume

A selection with a `volume` section describes the volume that contains a path:

```rust
use mac_stat::{MetadataBuffer, selection};

selection! {
    struct UsageAttrs {
        volume { name, size, space_available }
    }
}

fn main() -> std::io::Result<()> {
    let mut buffer = MetadataBuffer::<UsageAttrs>::new();
    let disk = mac_stat::metadata("/", &mut buffer)?.volume();
    println!("{:?} has {:?} bytes available", disk.name(), disk.space_available());
    Ok(())
}
```

## Setting attributes

`Changes` collects attributes and sets them in one call:

```rust,no_run
use std::time::SystemTime;

use mac_stat::Changes;
use mac_stat::types::FileFlags;

fn main() -> std::io::Result<()> {
    let now = SystemTime::now();
    let changes = Changes::new().modified_time(now.into()).flags(FileFlags::UF_HIDDEN);
    changes.apply("notes.txt")?;
    Ok(())
}
```

Times are read and set as `Timespec`, which converts to and from `SystemTime`.

## Examples

The `examples` directory has complete programs:

- `list` lists a directory with sizes and permissions.
- `disk_usage` adds up the space used by a directory tree, reusing one buffer.
- `volume` describes a volume and what it supports.
- `hide` changes one flag of a file and keeps the others.

Run one with `cargo run --example list -- /Applications`.

## Platforms

The library compiles only for macOS.
A project that also builds for other systems can depend on it for macOS alone:

```toml
[target.'cfg(target_os = "macos")'.dependencies]
mac-stat = "1.0"
```

## macOS versions

The library offers the attributes of the newest version of macOS, but does not require that version.
On an older one, types and changes that use only attributes it has work as usual, and a request that includes any other fails with the system's error.
Tests run only on the newest version.

## License

Licensed under either the [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0) or the [MIT license](https://opensource.org/licenses/MIT), at your option.
