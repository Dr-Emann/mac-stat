//! A hand-written selection that follows the rules can be used to read.

use mac_stat::__private::{
    AttributeList, AttributeSet, Kind, common_size, file_size, largest_entry,
};
use mac_stat::{MetadataBuffer, Selection, Selects, DescribesObjects, common, file};

const KIND: Kind = Kind::Objects;
type Attributes = (common::file_id, (file::data_length, ()));
const SELECTED: AttributeSet = <Attributes as AttributeList>::SET;

enum Valid {}

// @spec META-SOUND-001, META-SOUND-004, META-SOUND-005
impl Selection for Valid {
    const NAME: &'static str = "Valid";
    const KIND: Kind = KIND;
    type Common = [u8; common_size(SELECTED, KIND)];
    type Directory = [u8; 0];
    type File = [u8; file_size(SELECTED)];
    type Largest = [u8; largest_entry(SELECTED, KIND)];
    type Attributes = Attributes;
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
