//! The `metadata!` macro must generate no `unsafe` code, so a crate that forbids it can use it.

#![forbid(unsafe_code)]

use mac_stat::{Buffer, metadata};

metadata! {
    struct Entry {
        common { name, modified_time }
        file { data_length }
    }
}

// @spec META-SOUND-003
#[test]
fn the_macro_expands_without_unsafe() {
    let mut buffer = Buffer::<Entry>::new();
    let entry = buffer.read("Cargo.toml").expect("Cargo.toml is readable");
    assert_eq!(entry.name(), Some(c"Cargo.toml"));
}
