//! The type for the largest entry must be plain bytes, even if it has the right size.

// @spec META-SOUND-005
use mac_stat::__private::{AttributeList, AttributeSet, Kind, common_size, largest_entry};

const KIND: Kind = Kind::Objects;
type Attributes = ();
const DECLARED: AttributeSet = <Attributes as AttributeList>::SET;

enum Bad {}
impl mac_stat::Declaration for Bad {
    const NAME: &'static str = "Bad";
    const KIND: Kind = KIND;
    type Common = [u8; common_size(DECLARED, KIND)];
    type Directory = [u8; 0];
    type File = [u8; 0];
    type Largest = [bool; largest_entry(DECLARED, KIND)];
    type Attributes = Attributes;
}

fn main() {}
