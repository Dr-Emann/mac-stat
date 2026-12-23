//! A result cannot be used after the next read overwrites its buffer.

// @spec READ-SINGLE-006
mac_stat::metadata! { struct Entry { common { name } } }

fn main() {
    let mut buffer = mac_stat::Buffer::<Entry>::new();
    let first = buffer.read("/").unwrap();
    let second = buffer.read("/dev").unwrap();
    first.name();
}
