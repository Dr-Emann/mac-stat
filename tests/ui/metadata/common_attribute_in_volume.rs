//! A volume type cannot declare a common attribute that volumes do not have.

// @spec META-DECL-006
mac_stat::metadata! { struct Disk { volume { size } common { full_path } } }

fn main() {}
