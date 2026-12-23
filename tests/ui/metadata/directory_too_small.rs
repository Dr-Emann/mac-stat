//! A hand-written type for the directory section must have the size of that section.

// @spec META-SOUND-001, META-SOUND-002
use mac_stat::__private::{
    AttributeList, AttributeSet, Kind, common_size, directory_size, largest_entry,
};

const KIND: Kind = Kind::Objects;
type Attributes = (mac_stat::directory::entry_count, ());
const SELECTED: AttributeSet = <Attributes as AttributeList>::SET;

enum Bad {}
impl mac_stat::Selection for Bad {
    const NAME: &'static str = "Bad";
    const KIND: Kind = KIND;
    type Common = [u8; common_size(SELECTED, KIND)];
    type Directory = [u8; directory_size(SELECTED) - 4];
    type File = [u8; 0];
    type Largest = [u8; largest_entry(SELECTED, KIND)];
    type Attributes = Attributes;
}

fn main() {
    let _ = mac_stat::metadata("/", &mut mac_stat::MetadataBuffer::<Bad>::new());
}
