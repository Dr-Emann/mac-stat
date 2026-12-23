//! A hand-written type for files and directories cannot request volume attributes.
//!
//! The array sizes are right, so only the attributes can be rejected.

// @spec META-SOUND-002, META-SOUND-004
use mac_stat::__private::{AttributeList, AttributeSet, Kind, common_size, largest_entry};

const KIND: Kind = Kind::Objects;
type Attributes = (mac_stat::volume::size, ());
const DECLARED: AttributeSet = <Attributes as AttributeList>::SET;

enum Bad {}
impl mac_stat::Declaration for Bad {
    const NAME: &'static str = "Bad";
    const KIND: Kind = KIND;
    type Common = [u8; common_size(DECLARED, KIND)];
    type Directory = [u8; 0];
    type File = [u8; 0];
    type Largest = [u8; largest_entry(DECLARED, KIND)];
    type Attributes = Attributes;
}

fn main() {
    let _ = mac_stat::Buffer::<Bad>::new().read("/");
}
