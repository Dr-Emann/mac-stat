//! A volume selection cannot include a common attribute that volumes do not have.

// @spec META-DECL-006
mac_stat::selection! { struct Disk { volume { size } common { full_path } } }

fn main() {}
