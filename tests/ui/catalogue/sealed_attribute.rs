//! The attribute trait is sealed, so a foreign type cannot implement it.

// @spec CAT-MARK-008
enum Local {}
impl mac_stat::Attribute for Local {
    const NAME: &'static str = "local";
    const SECTION: mac_stat::__private::Section = mac_stat::__private::Section::Common;
    const BIT: u32 = 1;
    type Value = u32;
}

fn main() {}
