//! The kind of a selection cannot be one the library did not make, which could change the layout.

// @spec META-SOUND-009
use mac_stat::__private::{AttributeList, Kind, Objects, SelectionKind};

enum Local {}
impl SelectionKind for Local {
    const KIND: Kind = Kind::Objects;
    type AttributesWithSlots<L: AttributeList> = L;
    type Error = <Objects as SelectionKind>::Error;
}

fn main() {}
