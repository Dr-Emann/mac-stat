//! A volume type cannot declare file attributes.

// @spec META-DECL-006
mac_stat::metadata! { struct Disk { file { data_length } volume { size } } }

fn main() {}
