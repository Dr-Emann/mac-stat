//! A list of attributes cannot be one the library did not make, which could request any bit.

// @spec META-SOUND-007
use mac_stat::__private::{AttributeList, AttributeSet};

enum Local {}
impl AttributeList for Local {
    const SET: AttributeSet = AttributeSet {
        common: 0x100,
        ..AttributeSet::EMPTY
    };
    type common = ();
    type directory = ();
    type file = ();
    type extended = ();
    type volume = ();
}

fn main() {}
