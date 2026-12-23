//! A hand-written type cannot request a bit that is not in the catalogue.
//!
//! The array sizes are right, so only the attributes can be rejected.

// @spec META-SOUND-002, META-SOUND-004
use mac_stat::__private::{AttributeSet, Kind, common_size, largest_entry};

const KIND: Kind = Kind::Objects;
const DECLARED: AttributeSet = AttributeSet {
    common: 0x100,
    ..AttributeSet::EMPTY
};

enum Bad {}
impl mac_stat::Declaration for Bad {
    const NAME: &'static str = "Bad";
    const KIND: Kind = KIND;
    const DECLARED: AttributeSet = DECLARED;
    type Common = [u8; common_size(DECLARED, KIND)];
    type Largest = [u8; largest_entry(DECLARED, KIND)];
    type Attributes = ();
}

fn main() {
    let _ = mac_stat::Buffer::<Bad>::new().read("/");
}
