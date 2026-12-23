//! The type for the largest entry must be plain bytes, even if it has the right size.

// @spec META-SOUND-005
use mac_stat::__private::{AttributeSet, Kind, common_size, largest_entry};

const KIND: Kind = Kind::Objects;
const DECLARED: AttributeSet = AttributeSet::EMPTY;

enum Bad {}
impl mac_stat::Declaration for Bad {
    const NAME: &'static str = "Bad";
    const KIND: Kind = KIND;
    const DECLARED: AttributeSet = DECLARED;
    type Common = [u8; common_size(DECLARED, KIND)];
    type Largest = [bool; largest_entry(DECLARED, KIND)];
    type Attributes = ();
}

fn main() {}
