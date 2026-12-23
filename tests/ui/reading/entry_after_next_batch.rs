//! An entry cannot be used after the next batch overwrites its buffer.

// @spec READ-BULK-005
mac_stat::metadata! { struct Entry { common { name } } }

fn main() {
    let directory = std::fs::File::open("/").unwrap();
    let mut buffer = mac_stat::BulkBuffer::<Entry>::new();
    let mut entries = buffer.read_directory(&directory);
    let first = entries
        .next_batch()
        .unwrap()
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    let second = entries.next_batch().unwrap();
    first.name();
}
