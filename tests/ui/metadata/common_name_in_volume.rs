//! A volume selection cannot include the common `name`, which avoids a macOS kernel bug.

// @spec CAT-SAFE-001
mac_stat::selection! { struct Disk { volume { size } common { name } } }

fn main() {}
