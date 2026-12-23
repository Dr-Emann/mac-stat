//! A result cannot be used after the next read overwrites its buffer.

// @spec READ-SINGLE-006
mac_stat::selection! { struct Entry { common { name } } }

fn main() {
    let mut buffer = mac_stat::MetadataBuffer::<Entry>::new();
    let first = mac_stat::metadata("/", &mut buffer).unwrap();
    let second = mac_stat::metadata("/dev", &mut buffer).unwrap();
    first.name();
}
