//! A hand-written declaration that follows the rules can be used to read.

use mac_stat::__private::{
    AttributeList, AttributeSet, Kind, common_size, file_size, largest_entry,
};
use mac_stat::{Buffer, Declaration, Declares, DescribesObjects, common, file};

const KIND: Kind = Kind::Objects;
type Attributes = (common::file_id, (file::data_length, ()));
const DECLARED: AttributeSet = <Attributes as AttributeList>::SET;

enum Valid {}

// @spec META-SOUND-001, META-SOUND-004, META-SOUND-005
impl Declaration for Valid {
    const NAME: &'static str = "Valid";
    const KIND: Kind = KIND;
    type Common = [u8; common_size(DECLARED, KIND)];
    type Directory = [u8; 0];
    type File = [u8; file_size(DECLARED)];
    type Largest = [u8; largest_entry(DECLARED, KIND)];
    type Attributes = Attributes;
}

impl Declares<common::file_id> for Valid {}
impl Declares<file::data_length> for Valid {}
impl DescribesObjects for Valid {}

fn main() {
    let mut buffer = Buffer::<Valid>::new();
    let entry = buffer
        .read(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .unwrap();
    assert!(entry.file_id().is_some());
    assert!(entry.file().unwrap().data_length().is_some());
}
