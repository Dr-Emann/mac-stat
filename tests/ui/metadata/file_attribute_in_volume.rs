//! A volume selection cannot include file attributes.

// @spec META-DECL-006
mac_stat::selection! { struct Disk { file { data_length } volume { size } } }

fn main() {}
