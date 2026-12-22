//! Hides files in Finder, or shows them again if they are hidden.
//!
//! ```sh
//! cargo run --example hide -- notes.txt
//! ```

use std::env;
use std::io;

use mac_stat::types::FileFlags;
use mac_stat::{Buffer, Changes, metadata};

metadata! {
    struct Entry {
        common { flags }
    }
}

fn main() -> io::Result<()> {
    let mut buffer = Buffer::<Entry>::new();
    for path in env::args_os().skip(1) {
        let Some(flags) = buffer.read(&path)?.flags() else {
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
