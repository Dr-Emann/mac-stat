//! An implicit slot does not give a caller access to the attribute.

// @spec META-GET-003
use mac_stat::{MetadataBuffer, Selects, common, selection};

selection! { struct Empty {} }
impl Selects<common::object_type> for Empty {}
impl Selects<common::name> for Empty {}

fn main() {
    let mut buffer = MetadataBuffer::<Empty>::new();
    let entry = mac_stat::metadata("Cargo.toml", &mut buffer).unwrap();
    let _ = entry.object_type();
    let _ = entry.name_bytes();

    selection! { struct WithFinder { common { finder_info, file_id } } }
    impl Selects<common::access_mask> for WithFinder {}
    let mut buffer = MetadataBuffer::<WithFinder>::new();
    let entry = mac_stat::metadata("Cargo.toml", &mut buffer).unwrap();
    let _ = entry.access_mask();
}
