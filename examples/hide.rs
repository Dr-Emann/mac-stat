//! Hides files in Finder, or shows them again if they are hidden.
//!
//! ```sh
//! cargo run --example hide -- notes.txt
//! ```

use std::env;
use std::io;

use mac_stat::types::FileFlags;
use mac_stat::{Changes, MetadataBuffer, selection};

selection! {
    struct FlagAttrs {
        common { flags }
    }
}

fn main() -> io::Result<()> {
    let mut buffer = MetadataBuffer::<FlagAttrs>::new();
    for path in env::args_os().skip(1) {
        let Some(flags) = mac_stat::metadata(&path, &mut buffer)?.flags() else {
            eprintln!("{} does not support flags", path.display());
            continue;
        };
        // Setting flags replaces all of them, so this starts from the ones the file has.
        let flags = flags ^ FileFlags::UF_HIDDEN;
        Changes::new().flags(flags).apply(&path)?;
        println!("{}: {flags:?}", path.display());
    }
    Ok(())
}
