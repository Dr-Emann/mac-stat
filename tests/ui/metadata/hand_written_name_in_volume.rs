//! A hand-written volume selection cannot request the common `name`, which could panic the kernel.
//!
//! The array sizes are right, so only the attributes can be rejected.

// @spec META-SOUND-002, META-SOUND-004
use mac_stat::__private::{AttributeList, AttributeSet, Kind, common_size, largest_entry};

const KIND: Kind = Kind::Volumes;
type Attributes = (mac_stat::common::name, ());
const SELECTED: AttributeSet = <Attributes as AttributeList>::SET;

enum Bad {}
impl mac_stat::Selection for Bad {
    const NAME: &'static str = "Bad";
    const KIND: Kind = KIND;
    type Common = [u8; common_size(SELECTED, KIND)];
    type Directory = [u8; 0];
    type File = [u8; 0];
    type Largest = [u8; largest_entry(SELECTED, KIND)];
    type Attributes = Attributes;
}

fn main() {
    let _ = mac_stat::metadata("/", &mut mac_stat::MetadataBuffer::<Bad>::new());
}
