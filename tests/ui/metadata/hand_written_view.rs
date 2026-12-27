//! A marker trait cannot change the selection kind.

// @spec META-VIEW-005
use mac_stat::{DescribesVolumes, MetadataBuffer, selection};

selection! { struct Object {} }
impl DescribesVolumes for Object {}

fn main() {
    let mut buffer = MetadataBuffer::<Object>::new();
    let entry = mac_stat::metadata("Cargo.toml", &mut buffer).unwrap();
    let _ = entry.volume();
}
