//! A hand-written selection that follows the rules can be used to read.

use mac_stat::__private::Objects;
use mac_stat::{DescribesObjects, MetadataBuffer, Selection, Selects, common, file};

enum Valid {}

// @spec META-SOUND-004, META-SOUND-006
impl Selection for Valid {
    const NAME: &'static str = "Valid";
    type Kind = Objects;
    type Attributes = (common::file_id, (file::data_length, ()));
}

impl Selects<common::file_id> for Valid {}
impl Selects<file::data_length> for Valid {}
impl DescribesObjects for Valid {}

fn main() {
    let mut buffer = MetadataBuffer::<Valid>::new();
    let entry = mac_stat::metadata(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"), &mut buffer)
        .unwrap();
    assert!(entry.file_id().is_some());
    assert!(entry.file().unwrap().data_length().is_some());
}
