//! A volume type cannot declare the common `name`, which avoids a macOS kernel bug.

// @spec CAT-SAFE-001
mac_stat::metadata! { struct Disk { volume { size } common { name } } }

fn main() {}
